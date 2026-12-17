// SPDX-License-Identifier: AGPL-3.0-or-later
//! 0158 step 4 (first slice): the `BpCameraDeviceCallback`
//! proxy - the `ICameraDeviceCallback` object the provider
//! passes to the camera service in `ICameraDevice::open`
//! (`device.rs` accepts the handle today; sending frames back
//! is the streaming half of step 4).
//!
//! Codes and the descriptor `android.hardware.camera.device.
//! ICameraDeviceCallback` come from the archived 0158 surface
//! (4 methods in declaration order - `binder_core::aidl::CC_*`,
//! pinned as assumptions, re-verify at 0213).
//!
//! MVP scope: the request-parcel framing (interface token +
//! argument primitives) for the codes whose replies are void
//! (`notify`, `processCaptureResult`, `returnStreamBuffers`).
//! The nested parcelables they carry (`NotifyMsg`,
//! `CaptureResult`, `StreamBuffer` incl. its `buffer`
//! `native_handle`/fd) are passed through as pre-encoded
//! `byte[]`-style bodies for now - grounding those field lists
//! is the next step-4 slice on the C5-proven `ov64b` path.
//! `requestStreamBuffers`' reply (`BufferRequestStatus` with an
//! array of fd-carrying `StreamBuffer`s) needs the on-device
//! fd-translation cross-check first, so it is `Unsupported`.

use binder_core::aidl;
use binder_core::Parcel;

/// Errors the caller maps to binder-level failures.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Unsupported(u32),
}

/// `BpCameraDeviceCallback`: builds the outgoing transaction
/// parcels for handle `callback_handle` (the value
/// `read_binder` decoded from `ICameraDevice::open`'s argument).
#[derive(Default)]
pub struct CameraDeviceCallback {
    handle: u32,
}

impl CameraDeviceCallback {
    pub fn new(handle: u32) -> Self {
        Self { handle }
    }

    pub fn handle(&self) -> u32 {
        self.handle
    }

    fn request(code: u32) -> Parcel {
        let mut p = Parcel::new();
        p.write_interface_token(aidl::CAMERA_DEVICE_CALLBACK_DESCRIPTOR);
        let _ = code; // code travels in binder_transaction_data.code
        p
    }

    /// void notify(in NotifyMsg[] msgs) - `msgs` as the
    /// already-encoded AIDL array body (length + elements);
    /// grounding the `NotifyMsg`/`CameraMetadata` tag lists is
    /// step-4 follow-up work.
    pub fn build_notify(&self, msgs_body: &[u8]) -> Parcel {
        let mut p = Self::request(aidl::CC_NOTIFY);
        p.append_raw(msgs_body);
        p
    }

    /// void processCaptureResult(in CaptureResult[] results) -
    /// same pre-encoded-body contract as `notify`.
    pub fn build_process_capture_result(&self, results_body: &[u8]) -> Parcel {
        let mut p = Self::request(aidl::CC_PROCESS_CAPTURE_RESULT);
        p.append_raw(results_body);
        p
    }

    /// void returnStreamBuffers(in StreamBuffer[] buffers) -
    /// one buffer: int32 streamId, int32 bufferIndex, then the
    /// `buffer` native_handle as one `BINDER_TYPE_FD` object
    /// (`write_fd`, binder-core 0213: fd words gain a new entry
    /// in `offsets` - the C5 `ov64b` V4L2 path's exported buffer
    /// fd is the payload this carries).
    ///
    /// DEVIATION (commented per D27): AOSP's `StreamBuffer` also
    /// carries `acquisitionTimestamp`/`releaseTimestamp`
    /// (int64 pair, MONOTONIC/BOOTTIME semantics); their
    /// position relative to the fd object is pinned from the
    /// archived `.aidl` field order and MUST be re-verified
    /// against the live camera service at 0213 before frames
    /// flow.
    pub fn build_return_stream_buffer(&self, stream_id: i32, buffer_index: i32, fd: i32) -> Parcel {
        let mut p = Self::request(aidl::CC_RETURN_STREAM_BUFFERS);
        p.write_int32(1); // array length
        p.write_int32(stream_id);
        p.write_int32(buffer_index);
        p.write_int64(0); // acquisitionTimestamp (not yet timestamped)
        p.write_int64(0); // releaseTimestamp
        p.write_fd(fd); // native_handle -> one fd word
        p
    }

    /// BufferRequestStatus requestStreamBuffers(in BufferRequest[])
    /// - reply decoding (status enum + `StreamBuffer[]` with
    ///   driver-translated fds) waits for the 0213 fd cross-check.
    pub fn request_stream_buffers(&self, _requests_body: &[u8]) -> Result<Parcel, Error> {
        Err(Error::Unsupported(aidl::CC_REQUEST_STREAM_BUFFERS))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use binder_core::{flat, ParcelReader};

    #[test]
    fn request_frames_carry_descriptor_token() {
        for p in [
            CameraDeviceCallback::new(7).build_notify(&[3, 0, 0, 0]),
            CameraDeviceCallback::new(7).build_process_capture_result(&[1, 0, 0, 0]),
        ] {
            let mut r = ParcelReader::new(p.data());
            assert_eq!(
                r.read_interface_token().as_deref(),
                Some(aidl::CAMERA_DEVICE_CALLBACK_DESCRIPTOR)
            );
        }
    }

    #[test]
    fn return_stream_buffer_encodes_fd_object() {
        let p = CameraDeviceCallback::new(7).build_return_stream_buffer(2, 5, 42);
        let mut r = ParcelReader::new(p.data());
        assert_eq!(
            r.read_interface_token().as_deref(),
            Some(aidl::CAMERA_DEVICE_CALLBACK_DESCRIPTOR)
        );
        assert_eq!(r.read_int32(), Some(1)); // one element
        assert_eq!(r.read_int32(), Some(2)); // streamId
        assert_eq!(r.read_int32(), Some(5)); // bufferIndex
        assert_eq!(r.read_int64(), Some(0)); // acquisitionTimestamp
        assert_eq!(r.read_int64(), Some(0)); // releaseTimestamp
        assert_eq!(
            &p.data()[p.offsets()[0] as usize..][0..4],
            &flat::TYPE_FD.to_le_bytes()
        );
        assert_eq!(
            r.read_binder_object(),
            Some(binder_core::BinderObject::Fd(42))
        );
    }

    #[test]
    fn request_stream_buffers_deferred() {
        assert_eq!(
            CameraDeviceCallback::new(7)
                .request_stream_buffers(&[])
                .err(),
            Some(Error::Unsupported(aidl::CC_REQUEST_STREAM_BUFFERS))
        );
    }
}
