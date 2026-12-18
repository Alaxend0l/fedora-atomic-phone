// SPDX-License-Identifier: AGPL-3.0-or-later
//! 0158 step 3 (reply half): the `BnCameraDevice` surface of
//! `waydroid-camera-provider` - one `ICameraDevice` per rear
//! sensor, keyed by the handles `ICameraProvider::
//! getCameraDeviceInterface` issued (`provider.rs`, 1-based).
//!
//! Method codes come straight from the archived 0158 surface
//! (`ICameraDevice.aidl` declaration order -
//! getCameraCharacteristics=1 .. getTorchStrengthLevel=9,
//! `binder_core::aidl::CD_*`; no close/dumpState here, they
//! live on `ICameraDeviceSession`).
//!
//! MVP: `getCameraCharacteristics` answers the hand-built
//! `camera_metadata_t` blob (`metadata.rs`) as the
//! `CameraMetadata` parcelable (`byte[]`); `open` returns a
//! placeholder `ICameraDeviceSession` handle (streaming on
//! the C5-proven `ov64b` V4L2 path is 0158 step 4); torch
//! calls answer `false`/`-1` because the MVP does not claim
//! the flash (deviation commented per D27's reconcile
//! convention).

use binder_core::aidl;
use binder_core::{Parcel, ParcelReader};

use crate::provider::{CameraProvider, CAMERAS};

/// Errors the caller maps to binder-level failures.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    BadToken(String),
    /// unknown device handle (never issued by
    /// getCameraDeviceInterface)
    UnknownHandle(u32),
    BadArg,
    Unsupported(u32),
}

/// `BnCameraDevice`: the stateless per-handle dispatcher
/// (handle N == CAMERAS[N-1]).
#[derive(Default)]
pub struct CameraDevice;

impl CameraDevice {
    pub fn new() -> Self {
        Self
    }

    pub fn dispatch(&self, code: u32, req: &[u8]) -> Result<Parcel, Error> {
        let mut r = ParcelReader::new(req);
        let token = r.read_interface_token();
        if token.as_deref() != Some(aidl::CAMERA_DEVICE_DESCRIPTOR) {
            return Err(Error::BadToken(token.unwrap_or_default()));
        }
        // The binder routes by handle, so the MVP resolves
        // the device from the BC_TRANSACTION's
        // target_handle (IncomingTransaction) - passed to
        // dispatch_handle by serve; this token-only entry
        // defaults to the first device for unit tests.
        self.dispatch_handle(1, code, req)
    }

    /// Full dispatch with the driver's `target_handle`.
    pub fn dispatch_handle(&self, handle: u32, code: u32, req: &[u8]) -> Result<Parcel, Error> {
        let idx = (handle.checked_sub(1)).ok_or(Error::UnknownHandle(handle))?;
        let cam = CAMERAS
            .get(idx as usize)
            .ok_or(Error::UnknownHandle(handle))?;
        // re-read the token from the start for argument
        // parsing (validated again for clarity)
        let mut r = ParcelReader::new(req);
        let token = r.read_interface_token();
        if token.as_deref() != Some(aidl::CAMERA_DEVICE_DESCRIPTOR) {
            return Err(Error::BadToken(token.unwrap_or_default()));
        }
        match code {
            // CameraMetadata getCameraCharacteristics()
            aidl::CD_GET_CAMERA_CHARACTERISTICS => {
                let table = CameraProvider::characteristics(cam.id).expect("known id");
                let mut rep = Parcel::new();
                rep.write_exception(aidl::STATUS_NONE);
                rep.write_camera_metadata(&table.build());
                Ok(rep)
            }
            // ICameraDeviceSession open(ICameraDeviceCallback)
            // - MVP hands out a session handle (offset by the
            // device handle so ids stay distinct); the
            // callback proxy is accepted + dropped until
            // step 4 streaming.
            aidl::CD_OPEN => {
                let _callback = r.read_binder().ok_or(Error::BadArg)?;
                let mut rep = Parcel::new();
                rep.write_exception(aidl::STATUS_NONE);
                // local session object (0213 cookie re-key):
                // `write_binder_local`, keyed to this device's
                // index, not a symbolic handle number.
                rep.write_binder_local(crate::provider::SESSION_COOKIE_BASE + (handle - 1) as u64);
                Ok(rep)
            }
            // void setTorchMode(boolean)
            // - the MVP does not drive the flash LED (no
            // flash sub-driver claim yet); Android's answer
            // when the torch is not supported is EX_
            // UNSUPPORTED_OPERATION at the binder level, so
            // report unsupported rather than silently
            // accepting (D27: never fake success).
            aidl::CD_SET_TORCH_MODE => {
                let _on = r.read_int32().ok_or(Error::BadArg)?;
                Err(Error::Unsupported(code))
            }
            // int getTorchStrengthLevel()
            aidl::CD_GET_TORCH_STRENGTH_LEVEL => {
                let mut rep = Parcel::new();
                rep.write_exception(aidl::STATUS_NONE);
                // AOSP returns -1 (TORCH_STRENGTH_LEVEL_NONE)
                // when no torch is present.
                rep.write_int32(-1);
                Ok(rep)
            }
            aidl::CD_GET_PHYSICAL_CAMERA_CHARACTERISTICS
            | aidl::CD_GET_RESOURCE_COST
            | aidl::CD_IS_STREAM_COMBINATION_SUPPORTED
            | aidl::CD_OPEN_INJECTION_SESSION
            | aidl::CD_TURN_ON_TORCH_WITH_STRENGTH_LEVEL => Err(Error::Unsupported(code)),
            _ => Err(Error::Unsupported(code)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata;

    fn req(extra: impl FnOnce(&mut Parcel)) -> Vec<u8> {
        let mut p = Parcel::new();
        p.write_interface_token(aidl::CAMERA_DEVICE_DESCRIPTOR);
        extra(&mut p);
        p.data().to_vec()
    }

    #[test]
    fn characteristics_reply_carries_metadata_blob() {
        let dev = CameraDevice::new();
        for handle in 1..=3u32 {
            let req = req(|_| {});
            let rep = dev
                .dispatch_handle(handle, aidl::CD_GET_CAMERA_CHARACTERISTICS, &req)
                .unwrap();
            let mut r = ParcelReader::new(rep.data());
            assert_eq!(r.read_exception(), Some(aidl::STATUS_NONE));
            let blob = r.read_byte_array().unwrap();
            // 4 entries (LENS_FACING, PIXEL_ARRAY,
            // ACTIVE_ARRAY, ORIENTATION) per metadata.rs
            assert_eq!(metadata::entry_count(&blob), Some(4));
            assert_eq!(&blob[0..4], &1u32.to_le_bytes()); // version
        }
    }

    #[test]
    fn open_returns_session_handle() {
        let dev = CameraDevice::new();
        let req = req(|q| q.write_binder(5)); // callback
        let rep = dev.dispatch_handle(2, aidl::CD_OPEN, &req).unwrap();
        let mut r = ParcelReader::new(rep.data());
        assert_eq!(r.read_exception(), Some(aidl::STATUS_NONE));
        // 0213 cookie re-key: local session object for device
        // idx 1 (handle 2) -> SESSION_COOKIE_BASE + 1.
        assert_eq!(
            r.read_binder_object(),
            Some(binder_core::BinderObject::Binder(
                crate::provider::SESSION_COOKIE_BASE + 1
            ))
        );
    }

    #[test]
    fn unknown_handle_rejected() {
        let dev = CameraDevice::new();
        let req = req(|_| {});
        assert_eq!(
            dev.dispatch_handle(0, aidl::CD_GET_CAMERA_CHARACTERISTICS, &req)
                .err(),
            Some(Error::UnknownHandle(0))
        );
        assert_eq!(
            dev.dispatch_handle(9, aidl::CD_GET_CAMERA_CHARACTERISTICS, &req)
                .err(),
            Some(Error::UnknownHandle(9))
        );
    }

    #[test]
    fn torch_unsupported_and_strength_none() {
        let dev = CameraDevice::new();
        let q1 = req(|q| q.write_int32(1));
        assert_eq!(
            dev.dispatch_handle(1, aidl::CD_SET_TORCH_MODE, &q1).err(),
            Some(Error::Unsupported(aidl::CD_SET_TORCH_MODE))
        );
        let q2 = req(|_| {});
        let rep = dev
            .dispatch_handle(1, aidl::CD_GET_TORCH_STRENGTH_LEVEL, &q2)
            .unwrap();
        let mut r = ParcelReader::new(rep.data());
        r.read_exception().unwrap();
        assert_eq!(r.read_int32(), Some(-1)); // AOSP no-torch value
    }

    #[test]
    fn bad_token_rejected() {
        let dev = CameraDevice::new();
        let mut q = Parcel::new();
        q.write_interface_token("bogus");
        assert_eq!(
            dev.dispatch_handle(1, aidl::CD_OPEN, q.data()).err(),
            Some(Error::BadToken("bogus".into()))
        );
    }
}
