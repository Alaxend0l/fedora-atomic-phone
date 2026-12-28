// SPDX-License-Identifier: AGPL-3.0-or-later
//! 0158 step 3: the `BnCameraProvider` half of
//! `waydroid-camera-provider` - decodes AIDL requests on the
//! `ICameraProvider/internal/0` service and answers the MVP
//! enumeration surface, kept free of `/dev/binder` so it is
//! unit-testable while the host handle-0 domain waits on the
//! owner's in-tree-binderfs boot Image (0209).
//!
//! AIDL surface (`android.hardware.camera.provider.ICameraProvider`,
//! codes pinned as assumptions in `binder-core::aidl` until
//! 0210): the container's cameraserver calls `setCallback`
//! once at connect, then `getCameraIdList` to enumerate, then
//! `getCameraDeviceInterface` per id to obtain the
//! `ICameraDevice` proxy. `getCameraCharacteristics` lives on
//! `ICameraDevice` (a later crate); this module exposes the
//! per-id static metadata blob builder so 0210 can wire it
//! straight into that reply.

use binder_core::aidl;
use binder_core::{Parcel, ParcelReader};

use crate::metadata::{self, MetadataTable};

/// Full instance name the 0015 `hostaidls.conf` whitelist
/// matches and `queryHostService` looks up on the host
/// domain's handle 0 (0213 registration).
pub const SERVICE_NAME: &str = "android.hardware.camera.provider.ICameraProvider/internal/0";

/// Local-object identities this process stamps on
/// `BINDER_TYPE_BINDER` cookies (0213 re-key): the driver
/// echoes the OWNING process's cookie in every incoming
/// `BR_TRANSACTION`, while `target_handle` is per-process
/// node numbering (0 = context manager = `waydroid-host-sm`,
/// so the 0212 "creation order provider=0" assumption is
/// falsified). These constants are the robust routing key;
/// the on-device gate confirms the echo. MUST match
/// `binder_core::aidl::HOST_PROVIDER_COOKIE`, which
/// `waydroid-host-sm`'s registry consults when handing this
/// node to querying domains (0213 side-channel).
pub const PROVIDER_COOKIE: u64 = 1;
/// Device `N` (0-based id order) -> `DEVICE_COOKIE_BASE + N`.
pub const DEVICE_COOKIE_BASE: u64 = 10;
/// Session of device `N` -> `SESSION_COOKIE_BASE + N`
/// (mirrors the 0212 `SESSION_HANDLE_BASE` layout).
pub const SESSION_COOKIE_BASE: u64 = 100;

/// One rear sensor: id, human label, and the static
/// characteristics inputs.
pub struct Camera {
    pub id: &'static str,
    pub label: &'static str,
    /// `ANDROID_SENSOR_INFO_PIXEL_ARRAY_SIZE` (w, h).
    ///
    /// Datasheet full-array sizes for the three rear sensors;
    /// PINNED AS AN ASSUMPTION for 0210 - cross-check against
    /// the vendor `camxoverridesettings`/`msm_camerasensors`
    /// dimension tables on the image before shipping.
    pub pixel_array: (i32, i32),
    /// `ANDROID_SENSOR_ORIENTATION` (clockwise degrees the
    /// device must rotate the image for upright output).
    /// Rear sensors mounted landscape-native -> 90 on a
    /// portrait phone; PINNED AS AN ASSUMPTION for 0210.
    pub orientation: i32,
}

/// The three rear sensors (0157 owner re-scope: standard,
/// telephoto, ultrawide). The id order matches the AIDL doc
/// "0 being the main back-facing camera"; the framework reads
/// `LENS_FACING` from static characteristics, not the id.
pub const CAMERAS: [Camera; 3] = [
    Camera {
        id: "device@1.0/internal/0",
        label: "lyt808 (standard, CSID1)",
        pixel_array: (8160, 6120),
        orientation: 90,
    },
    Camera {
        id: "device@1.0/internal/1",
        label: "ov64b (telephoto, CSID0)",
        pixel_array: (9248, 6936),
        orientation: 90,
    },
    Camera {
        id: "device@1.0/internal/2",
        label: "imx581 (ultrawide, CSID2)",
        pixel_array: (8000, 6000),
        orientation: 90,
    },
];

/// `BnCameraProvider` state + request dispatch.
#[derive(Default)]
pub struct CameraProvider;

/// Errors the caller maps to binder-level failures.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    BadToken(String),
    BadArg,
    Unsupported(u32),
}

impl CameraProvider {
    pub fn new() -> Self {
        Self
    }

    /// Decode one request and produce the reply Parcel.
    pub fn dispatch(&self, code: u32, req: &[u8]) -> Result<Parcel, Error> {
        // Raw `IBinder` codes carry no interface token - they
        // must bypass the AIDL token check or the serve loop
        // answers with an error/empty reply and libbinder
        // caches an empty `getInterfaceDescriptor()` (0213,
        // 0158 step 3: `Number of camera devices: 0`).
        if let Some(rep) = binder_core::raw_ibinder_reply(code, aidl::CAMERA_PROVIDER_DESCRIPTOR) {
            return Ok(rep);
        }
        let mut r = ParcelReader::new(req);
        let token = r.read_interface_token();
        if token.as_deref() != Some(aidl::CAMERA_PROVIDER_DESCRIPTOR) {
            return Err(Error::BadToken(token.unwrap_or_default()));
        }
        match code {
            // void setCallback(ICameraProviderCallback) - the
            // framework registers its callback proxy at
            // connect; we accept and drop it for the MVP.
            aidl::CP_SET_CALLBACK => {
                let _callback = r.read_binder().ok_or(Error::BadArg)?;
                Ok(empty_success())
            }
            // String[] getCameraIdList()
            aidl::CP_GET_CAMERA_ID_LIST => {
                let ids: Vec<&str> = CAMERAS.iter().map(|c| c.id).collect();
                let mut rep = Parcel::new();
                rep.write_exception(aidl::STATUS_NONE);
                // AIDL String[]: int32 count then each.
                rep.write_int32(ids.len() as i32);
                for id in ids {
                    rep.write_string16(Some(id));
                }
                Ok(rep)
            }
            // ICameraDevice getCameraDeviceInterface(String id)
            // -> the per-id device proxy handle. The MVP
            // hands out one distinct handle per id so the
            // framework can bind each `ICameraDevice`; the
            // real handle values come from the driver on
            // 0210.
            aidl::CP_GET_CAMERA_DEVICE_INTERFACE => {
                let id = r
                    .read_string16()
                    .ok_or(Error::BadArg)?
                    .ok_or(Error::BadArg)?;
                let idx = CAMERAS
                    .iter()
                    .position(|c| c.id == id)
                    .ok_or(Error::BadArg)?;
                let mut rep = Parcel::new();
                rep.write_exception(aidl::STATUS_NONE);
                // local object, not a received handle: the
                // driver creates the container-side node and
                // echoes our cookie back on later calls
                // (0213 re-key).
                rep.write_binder_local(DEVICE_COOKIE_BASE + idx as u64);
                Ok(rep)
            }
            // VendorTagDescriptor[] getVendorTags() - none for
            // the MVP.
            aidl::CP_GET_VENDOR_TAGS => {
                let mut rep = Parcel::new();
                rep.write_exception(aidl::STATUS_NONE);
                rep.write_int32(0); // empty list
                Ok(rep)
            }
            aidl::CP_NOTIFY_DEVICE_STATE_CHANGE => {
                // void notifyDeviceStateChange(long deviceState).
                // Accept the framework's state notification; this
                // MVP does not publish availability callbacks.
                let _state = r.read_int64().ok_or(Error::BadArg)?;
                Ok(empty_success())
            }
            // This provider advertises three independent rear
            // devices, but does not claim a concurrent-camera
            // combination. CameraProviderManager calls this
            // during init; an empty parcelable array is the
            // valid AIDL answer, not an empty BC_REPLY (which
            // Android reports as a transaction error and then
            // drops the otherwise valid camera ID list).
            aidl::CP_GET_CONCURRENT_CAMERA_IDS => {
                let mut rep = Parcel::new();
                rep.write_exception(aidl::STATUS_NONE);
                rep.write_int32(0); // ConcurrentCameraIdCombination[] length
                Ok(rep)
            }
            aidl::CP_IS_CONCURRENT_STREAM_COMBINATION_SUPPORTED => {
                // No combination was advertised above, so no
                // requested combination can be supported.
                let mut rep = Parcel::new();
                rep.write_exception(aidl::STATUS_NONE);
                rep.write_int32(0); // false
                Ok(rep)
            }
            _ => Err(Error::Unsupported(code)),
        }
    }

    /// Static characteristics blob for one id (the
    /// `camera_metadata_t` a later `ICameraDevice::
    /// getCameraCharacteristics` reply carries).
    pub fn characteristics(id: &str) -> Option<metadata::MetadataTable> {
        let cam = CAMERAS.iter().find(|c| c.id == id)?;
        let mut t = MetadataTable::new();
        t.add_byte(metadata::ANDROID_LENS_FACING, metadata::LENS_FACING_BACK);
        t.add_int32(
            metadata::ANDROID_SENSOR_INFO_PIXEL_ARRAY_SIZE,
            &[cam.pixel_array.0, cam.pixel_array.1],
        );
        t.add_int32(
            metadata::ANDROID_SENSOR_INFO_ACTIVE_ARRAY_SIZE,
            &[cam.pixel_array.0, cam.pixel_array.1],
        );
        t.add_int32(metadata::ANDROID_SENSOR_ORIENTATION, &[cam.orientation]);
        Some(t)
    }
}

/// A reply carrying only the `STATUS_NONE` header (void).
fn empty_success() -> Parcel {
    let mut rep = Parcel::new();
    rep.write_exception(aidl::STATUS_NONE);
    rep
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(extra: impl FnOnce(&mut Parcel)) -> Vec<u8> {
        let mut p = Parcel::new();
        p.write_interface_token(aidl::CAMERA_PROVIDER_DESCRIPTOR);
        extra(&mut p);
        p.data().to_vec()
    }

    #[test]
    fn get_camera_id_list_returns_three() {
        let p = CameraProvider::new();
        let req = req(|_| {});
        let rep = p.dispatch(aidl::CP_GET_CAMERA_ID_LIST, &req).unwrap();
        let mut r = ParcelReader::new(rep.data());
        assert_eq!(r.read_exception(), Some(aidl::STATUS_NONE));
        let ids = r.read_string_list().unwrap();
        assert_eq!(
            ids,
            CAMERAS.iter().map(|c| c.id.to_string()).collect::<Vec<_>>()
        );
    }

    #[test]
    fn get_camera_device_interface_maps_id_to_handle() {
        let p = CameraProvider::new();
        for (i, cam) in CAMERAS.iter().enumerate() {
            let req = req(|q| q.write_string16(Some(cam.id)));
            let rep = p
                .dispatch(aidl::CP_GET_CAMERA_DEVICE_INTERFACE, &req)
                .unwrap();
            let mut r = ParcelReader::new(rep.data());
            r.read_exception().unwrap();
            // 0213 cookie re-key: local device object,
            // cookie = DEVICE_COOKIE_BASE + idx.
            assert_eq!(
                r.read_binder_object(),
                Some(binder_core::BinderObject::Binder(
                    crate::provider::DEVICE_COOKIE_BASE + i as u64
                ))
            );
        }
    }

    #[test]
    fn unknown_id_rejected() {
        let p = CameraProvider::new();
        let req = req(|q| q.write_string16(Some("bogus")));
        assert_eq!(
            p.dispatch(aidl::CP_GET_CAMERA_DEVICE_INTERFACE, &req).err(),
            Some(Error::BadArg)
        );
    }

    #[test]
    fn set_callback_accepts_handle() {
        let p = CameraProvider::new();
        let req = req(|q| q.write_binder(3));
        let rep = p.dispatch(aidl::CP_SET_CALLBACK, &req).unwrap();
        let mut r = ParcelReader::new(rep.data());
        assert_eq!(r.read_exception(), Some(aidl::STATUS_NONE));
    }

    #[test]
    fn concurrent_queries_return_valid_empty_answers() {
        let p = CameraProvider::new();
        let req = req(|_| {});
        let rep = p
            .dispatch(aidl::CP_GET_CONCURRENT_CAMERA_IDS, &req)
            .unwrap();
        let mut r = ParcelReader::new(rep.data());
        assert_eq!(r.read_exception(), Some(aidl::STATUS_NONE));
        assert_eq!(r.read_int32(), Some(0));
        assert_eq!(rep.data().len(), 8);

        let rep = p
            .dispatch(aidl::CP_IS_CONCURRENT_STREAM_COMBINATION_SUPPORTED, &req)
            .unwrap();
        let mut r = ParcelReader::new(rep.data());
        assert_eq!(r.read_exception(), Some(aidl::STATUS_NONE));
        assert_eq!(r.read_int32(), Some(0));
        assert_eq!(rep.data().len(), 8);
    }

    #[test]
    fn raw_ibinder_codes_bypass_token() {
        // 0213: BpBinder::getInterfaceDescriptor() sends
        // `_INT` without an interface token and reads a bare
        // string16; an error reply makes the framework cache
        // an empty descriptor (0158 step 3, 0 devices).
        let p = CameraProvider::new();
        let rep = p.dispatch(aidl::PING_TRANSACTION, &[]).unwrap();
        assert!(ParcelReader::new(rep.data()).read_exception().is_some());

        let rep = p.dispatch(aidl::INTERFACE_TRANSACTION, &[]).unwrap();
        // 48 UTF-16 units + NUL = 98 payload bytes; A13
        // readInplace requires the 100-byte padded allocation.
        assert_eq!(rep.data().len(), 104);
        assert_eq!(&rep.data()[102..104], &[0, 0]);
        assert_eq!(
            ParcelReader::new(rep.data()).read_string16(),
            Some(Some(aidl::CAMERA_PROVIDER_DESCRIPTOR.into()))
        );

        let rep = p.dispatch(aidl::DUMP_TRANSACTION, &[]).unwrap();
        assert_eq!(ParcelReader::new(rep.data()).read_int32(), Some(-1));
    }

    #[test]
    fn bad_token_rejected() {
        let p = CameraProvider::new();
        let mut q = Parcel::new();
        q.write_interface_token("bogus");
        assert_eq!(
            p.dispatch(aidl::CP_GET_CAMERA_ID_LIST, q.data()).err(),
            Some(Error::BadToken("bogus".into()))
        );
    }

    #[test]
    fn characteristics_have_facing_and_size() {
        let t = CameraProvider::characteristics(CAMERAS[1].id).expect("known id");
        let buf = t.build();
        // 4 entries: LENS_FACING, PIXEL_ARRAY, ACTIVE_ARRAY, ORIENTATION
        assert_eq!(metadata::entry_count(&buf), Some(4));
        assert!(CameraProvider::characteristics("bogus").is_none());
    }
}
