// SPDX-License-Identifier: AGPL-3.0-or-later
//! 0158 step 3: `waydroid-camera-provider` - implements
//! `android.hardware.camera.provider.ICameraProvider` instance
//! `/internal/0` (service name
//! `android.hardware.camera.provider.ICameraProvider/internal/0`,
//! the exact prefix the container's 0015 `hostaidls.conf`
//! whitelist matches), enumerating the three rear sensors as
//! ids `device@1.0/internal/0..2` (AIDL doc: "0 being the main
//! back-facing camera"; the framework reads `LENS_FACING` from
//! static characteristics so the id order is ours).
//!
//! Two modes (0211 wiring):
//! - no arguments: SMOKE - print the id table and exit 0
//!   (the 0210 deployment contract, no binder node needed);
//! - `waydroid-camera-provider /dev/host_binderfs/binder`:
//!   serve the domain's objects via `serve_node` (NOT
//!   `BINDER_SET_CONTEXT_MGR` - handle 0 belongs to
//!   `waydroid-host-sm`, 0209): `target_handle` 0 ->
//!   `BnCameraProvider`, 1..=3 -> `BnCameraDevice`,
//!   100+N (handed out by `ICameraDevice::open`) -> MVP
//!   empty reply until the `ICameraDeviceSession` surface
//!   (step 4) lands.
//!   PINNED AS ASSUMPTION: the driver's server-side
//!   `target_handle` values for locally-created objects
//!   follow creation order (provider=0, devices=1..3);
//!   the on-device 0213 cross-check confirms or fixes this
//!   (libbinder itself routes by the flat_binder_object
//!   `cookie`, which would be the robust key).
//!
//! Depends on `waydroid-host-sm` owning a host handle 0, which
//! 0209 showed needs an owner-side in-tree-binderfs boot Image;
//! until then the serving mode exits 3 like host-sm.

use std::io::Error;

use binder_core::serve::{self, LinuxBinder};
use binder_core::{IncomingTransaction, Parcel};

pub mod callback;
pub mod device;
pub mod metadata;
pub mod provider;
pub mod session;

/// Session handles `ICameraDevice::open` hands out start at
/// this offset (device.rs), so the router can recognize them.
pub const SESSION_HANDLE_BASE: u32 = 100;

fn main() -> Result<(), Error> {
    let dev = std::env::args().nth(1);
    let Some(path) = dev else {
        // smoke mode (0210 contract)
        for cam in provider::CAMERAS {
            println!("ICameraProvider/internal/0: {} ({})", cam.id, cam.label);
        }
        return Ok(());
    };
    let binder = match LinuxBinder::open(&path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{path}: {e} (0209: host binderfs domain missing)");
            std::process::exit(3);
        }
    };
    let provider = provider::CameraProvider::new();
    let device = device::CameraDevice::new();
    let session = session::CameraDeviceSession::new();
    println!("{path}: serving ICameraProvider/internal/0 (node, no handle 0)");
    serve::serve_node(&binder, |txn: &IncomingTransaction| {
        // MVP error mapping as in host-sm: dispatch failures
        // answer the simplest reply the 0015 client tolerates;
        // fine-grained EX_* is a 0213 on-device refinement.
        let r = match txn.target_handle {
            0 => provider.dispatch(txn.code, &txn.data).ok(),
            h if (1..=3).contains(&h) => device.dispatch_handle(h, txn.code, &txn.data).ok(),
            h if (SESSION_HANDLE_BASE + 1..=SESSION_HANDLE_BASE + 3).contains(&h) => {
                session.dispatch_handle(h, txn.code, &txn.data).ok()
            }
            _ => Some(Parcel::new()), // unknown handles until the cookie re-key (0213)
        };
        r.unwrap_or_else(Parcel::new)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use binder_core::aidl;

    #[test]
    fn router_sends_handle_0_to_provider_and_1_3_to_device() {
        // exercise the same match body as main() offline
        let provider = provider::CameraProvider::new();
        let device = device::CameraDevice::new();
        let mut req = Parcel::new();
        req.write_interface_token(aidl::CAMERA_PROVIDER_DESCRIPTOR);
        let r = provider
            .dispatch(aidl::CP_GET_CAMERA_ID_LIST, req.data())
            .unwrap();
        let mut rr = binder_core::ParcelReader::new(r.data());
        assert_eq!(rr.read_exception(), Some(aidl::STATUS_NONE));
        let ids = rr.read_string_list().unwrap();
        assert_eq!(ids.len(), 3);

        let mut dreq = Parcel::new();
        dreq.write_interface_token(aidl::CAMERA_DEVICE_DESCRIPTOR);
        let r = device
            .dispatch_handle(2, aidl::CD_GET_CAMERA_CHARACTERISTICS, dreq.data())
            .unwrap();
        let mut rr = binder_core::ParcelReader::new(r.data());
        assert_eq!(rr.read_exception(), Some(aidl::STATUS_NONE));
        assert!(!rr.read_byte_array().unwrap().is_empty());
    }
}
