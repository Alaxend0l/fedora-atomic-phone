// SPDX-License-Identifier: AGPL-3.0-or-later
//! 0158 step 4 (first slice): the `ICameraDeviceSession` surface
//! of `waydroid-camera-provider` - the object
//! `ICameraDevice::open` hands out (`device.rs`, handle
//! `SESSION_HANDLE_BASE + N` for `CAMERAS[N-1]`).
//!
//! Method codes and the descriptor
//! `android.hardware.camera.device.ICameraDeviceSession` come
//! from the archived 0158 surface (`ICameraDeviceSession.aidl`,
//! 11 methods in declaration order - `binder_core::aidl::CS_*`,
//! pinned as assumptions like the other tables, re-verify at
//! 0213).
//!
//! MVP scope: the codes whose arguments/replies are only
//! scalars or `CameraMetadata` (`byte[]`) - `close`, `flush`,
//! `signalStreamFlush` (oneway), `constructDefaultRequestSettings`
//! (answers the same hand-built characteristics table as
//! `ICameraDevice`, standing in for AOSP's template-derived
//! settings until per-template defaults are grounded) and
//! `isReconfigurationRequired` (answers `false`: the MVP never
//! reconfigures a live session, so no reconfiguration is ever
//! "required" - commented deviation per D27).
//!
//! NOT yet implemented (deferred with the heavy parcelables -
//! `StreamConfiguration`/`HalStream`, `CaptureRequest`,
//! `MQDescriptor`, `ICameraOfflineSession`): `configureStreams`,
//! `getCapture{Request,Result}MetadataQueue`,
//! `processCaptureRequest`, `switchToOffline`. They return
//! `Error::Unsupported` (serve maps it to the MVP empty reply);
//! streaming on the C5-proven `ov64b` V4L2 path is the next
//! step-4 slice.

use binder_core::aidl;
use binder_core::{Parcel, ParcelReader};

use crate::provider::CameraProvider;

/// Errors the caller maps to binder-level failures.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    BadToken(String),
    /// unknown session handle (never handed out by `open`)
    UnknownHandle(u32),
    BadArg,
    Unsupported(u32),
}

/// `BnCameraDeviceSession`: the stateless per-handle dispatcher
/// (handle `SESSION_HANDLE_BASE + N` == `CAMERAS[N-1]`).
#[derive(Default)]
pub struct CameraDeviceSession;

impl CameraDeviceSession {
    pub fn new() -> Self {
        Self
    }

    fn check_token(req: &[u8]) -> Result<ParcelReader<'_>, Error> {
        let mut r = ParcelReader::new(req);
        let token = r.read_interface_token();
        if token.as_deref() != Some(aidl::CAMERA_DEVICE_SESSION_DESCRIPTOR) {
            return Err(Error::BadToken(token.unwrap_or_default()));
        }
        Ok(r)
    }

    pub fn dispatch_handle(&self, handle: u32, code: u32, req: &[u8]) -> Result<Parcel, Error> {
        // session of device N (1-based) - mirror device.rs keying
        let idx = handle
            .checked_sub(crate::SESSION_HANDLE_BASE + 1)
            .ok_or(Error::UnknownHandle(handle))?;
        let cam = crate::provider::CAMERAS
            .get(idx as usize)
            .ok_or(Error::UnknownHandle(handle))?;
        let mut r = Self::check_token(req)?;
        match code {
            // void close()
            aidl::CS_CLOSE => Ok(void_reply()),
            // CameraMetadata constructDefaultRequestSettings(RequestTemplate)
            aidl::CS_CONSTRUCT_DEFAULT_REQUEST_SETTINGS => {
                let _template = r.read_int32().ok_or(Error::BadArg)?;
                let table = CameraProvider::characteristics(cam.id).expect("known id");
                let mut rep = Parcel::new();
                rep.write_exception(aidl::STATUS_NONE);
                rep.write_camera_metadata(&table.build());
                Ok(rep)
            }
            // void flush()
            aidl::CS_FLUSH => Ok(void_reply()),
            // boolean isReconfigurationRequired(CameraMetadata, CameraMetadata)
            // - DEVIATION (D27): the MVP holds no live stream
            // configuration to compare against, so it never
            // demands a reconfiguration; AOSP byte-compares the
            // session params. Re-verify at 0213 with a real
            // configureStreams in play.
            aidl::CS_IS_RECONFIGURATION_REQUIRED => {
                let _old = r.read_byte_array().ok_or(Error::BadArg)?;
                let _new = r.read_byte_array().ok_or(Error::BadArg)?;
                let mut rep = Parcel::new();
                rep.write_exception(aidl::STATUS_NONE);
                rep.write_int32(0); // false
                Ok(rep)
            }
            // oneway void signalStreamFlush(int[], int)
            aidl::CS_SIGNAL_STREAM_FLUSH => Ok(void_reply()),
            // deferred until their parcelables are grounded:
            // HalStream[] configureStreams(in StreamConfiguration)
            // MQDescriptor<..> getCapture{Request,Result}MetadataQueue()
            // int processCaptureRequest(in CaptureRequest[], in BufferCache[])
            // ICameraOfflineSession switchToOffline(...)
            aidl::CS_CONFIGURE_STREAMS
            | aidl::CS_GET_CAPTURE_REQUEST_METADATA_QUEUE
            | aidl::CS_GET_CAPTURE_RESULT_METADATA_QUEUE
            | aidl::CS_PROCESS_CAPTURE_REQUEST
            | aidl::CS_SWITCH_TO_OFFLINE => Err(Error::Unsupported(code)),
            _ => Err(Error::Unsupported(code)),
        }
    }
}

fn void_reply() -> Parcel {
    let mut rep = Parcel::new();
    rep.write_exception(aidl::STATUS_NONE);
    rep
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata;

    fn req(extra: impl FnOnce(&mut Parcel)) -> Vec<u8> {
        let mut p = Parcel::new();
        p.write_interface_token(aidl::CAMERA_DEVICE_SESSION_DESCRIPTOR);
        extra(&mut p);
        p.data().to_vec()
    }

    #[test]
    fn close_flush_signal_flush_void_replies() {
        let s = CameraDeviceSession::new();
        for code in [aidl::CS_CLOSE, aidl::CS_FLUSH, aidl::CS_SIGNAL_STREAM_FLUSH] {
            let q = req(|p| {
                p.write_int32(0); // unused args
            });
            let rep = s.dispatch_handle(101, code, &q).unwrap();
            let mut r = ParcelReader::new(rep.data());
            assert_eq!(r.read_exception(), Some(aidl::STATUS_NONE));
        }
    }

    #[test]
    fn default_request_settings_carries_metadata_blob() {
        let s = CameraDeviceSession::new();
        for handle in 101..=103u32 {
            let q = req(|p| p.write_int32(1)); // RequestTemplate OUTPUT
            let rep = s
                .dispatch_handle(handle, aidl::CS_CONSTRUCT_DEFAULT_REQUEST_SETTINGS, &q)
                .unwrap();
            let mut r = ParcelReader::new(rep.data());
            assert_eq!(r.read_exception(), Some(aidl::STATUS_NONE));
            let blob = r.read_byte_array().unwrap();
            assert_eq!(metadata::entry_count(&blob), Some(4));
        }
    }

    #[test]
    fn is_reconfiguration_required_decodes_both_blobs() {
        let s = CameraDeviceSession::new();
        let q = req(|p| {
            p.write_byte_array(&[1, 2, 3]);
            p.write_byte_array(&[4, 5]);
        });
        let rep = s
            .dispatch_handle(102, aidl::CS_IS_RECONFIGURATION_REQUIRED, &q)
            .unwrap();
        let mut r = ParcelReader::new(rep.data());
        assert_eq!(r.read_exception(), Some(aidl::STATUS_NONE));
        assert_eq!(r.read_int32(), Some(0)); // false (MVP, see comment)
    }

    #[test]
    fn deferred_codes_unsupported() {
        let s = CameraDeviceSession::new();
        let q = req(|_| {});
        for code in [
            aidl::CS_CONFIGURE_STREAMS,
            aidl::CS_GET_CAPTURE_REQUEST_METADATA_QUEUE,
            aidl::CS_GET_CAPTURE_RESULT_METADATA_QUEUE,
            aidl::CS_PROCESS_CAPTURE_REQUEST,
            aidl::CS_SWITCH_TO_OFFLINE,
        ] {
            assert_eq!(
                s.dispatch_handle(101, code, &q).err(),
                Some(Error::Unsupported(code))
            );
        }
    }

    #[test]
    fn unknown_handle_and_bad_token_rejected() {
        let s = CameraDeviceSession::new();
        let q = req(|_| {});
        assert_eq!(
            s.dispatch_handle(100, aidl::CS_CLOSE, &q).err(),
            Some(Error::UnknownHandle(100))
        );
        assert_eq!(
            s.dispatch_handle(104, aidl::CS_CLOSE, &q).err(),
            Some(Error::UnknownHandle(104))
        );
        let mut bad = Parcel::new();
        bad.write_interface_token("bogus");
        assert_eq!(
            s.dispatch_handle(101, aidl::CS_CLOSE, bad.data()).err(),
            Some(Error::BadToken("bogus".into()))
        );
    }
}
