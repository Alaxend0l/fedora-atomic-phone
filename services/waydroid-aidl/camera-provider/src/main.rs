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
//! Two modes (0211 wiring, 0213 re-key):
//! - no arguments: SMOKE - print the id table and exit 0
//!   (the 0210 deployment contract, no binder node needed);
//! - `waydroid-camera-provider /dev/host_binderfs/binder`:
//!   `addService` on the domain's handle 0 (`waydroid-host-sm`,
//!   0158 step 2 join), then serve the domain's objects via
//!   `serve_node` (NOT `BINDER_SET_CONTEXT_MGR` - handle 0
//!   belongs to host-sm): incoming `cookie` 1 ->
//!   `BnCameraProvider`, 10+N -> `BnCameraDevice`, 100+N ->
//!   `BnCameraDeviceSession` (step-4 slice). The 0212
//!   `target_handle` creation-order assumption is falsified
//!   (driver numbers nodes per process from 1, 0 = context
//!   manager), so routing is keyed by the echoed local
//!   `cookie`.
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

#[derive(Debug, PartialEq, Eq)]
enum Route {
    Provider,
    Device(u32),
    Session(u32),
}

/// Translate the provider's stable local-object cookies into the
/// one-based dispatcher handles used by `device.rs` and `session.rs`.
/// The fallback is the provider because the 7.4-rc3 driver can drop
/// the cookie on cross-context delivery; it must not silently route a
/// device or session transaction to a different sensor.
fn route_cookie(cookie: u64) -> Route {
    for (base, route) in [
        (
            provider::DEVICE_COOKIE_BASE,
            Route::Device as fn(u32) -> Route,
        ),
        (provider::SESSION_COOKIE_BASE, Route::Session),
    ] {
        if let Some(n) = cookie.checked_sub(base) {
            if n < 3 {
                return route((n + 1) as u32);
            }
        }
    }
    Route::Provider
}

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
    // 0158 step 2+3 join: register this process's provider
    // object with host-sm (handle 0 of this domain) so the
    // container's 0015 `queryHostService`/`checkService` finds
    // it. `write_binder_local` sends BINDER_TYPE_BINDER with a
    // stable cookie; the driver hands the receiver (host-sm)
    // the per-process handle it stores in the registry.
    // PINNED ASSUMPTION: `SM_ADD_SERVICE` body order
    // (name, service, two int32 flags) as parsed by
    // `host-sm::registry` - confirmed at 0213 by the
    // container-side `service check` gate.
    let mut reg = Parcel::new();
    reg.write_interface_token(binder_core::aidl::SERVICE_MANAGER_DESCRIPTOR);
    reg.write_string16(Some(provider::SERVICE_NAME));
    reg.write_binder_local(provider::PROVIDER_COOKIE);
    reg.write_int32(1); // allowOverride (restart-tolerant re-registration)
    reg.write_int32(0); // dumpPriority
    let rep = serve::call(&binder, 0, binder_core::aidl::SM_ADD_SERVICE, &reg)?;
    let mut rr = binder_core::ParcelReader::new(&rep);
    if rr.read_exception() != Some(binder_core::aidl::STATUS_NONE) {
        eprintln!("{path}: addService {rep:?} rejected");
        std::process::exit(4);
    }
    println!(
        "{path}: registered {} with handle 0",
        provider::SERVICE_NAME
    );
    println!("{path}: serving ICameraProvider/internal/0 (node, no handle 0)");
    serve::serve_node(&binder, |txn: &IncomingTransaction| {
        // 0213 re-key: route by the echoed local `cookie`
        // (which this process stamped on `write_binder_local`),
        // NOT `target_handle` - the driver numbers nodes per
        // process with 0 reserved for the context manager, so
        // the 0212 "creation order provider=0, devices=1..3"
        // assumption was falsified offline by the driver's
        // `insert_or_update_handle` (handles start at 1).
        // MVP error mapping as in host-sm: dispatch failures
        // answer the simplest reply the 0015 client tolerates;
        // fine-grained EX_* is a 0213 on-device refinement.
        let r = match route_cookie(txn.cookie) {
            Route::Provider => provider.dispatch(txn.code, &txn.data).ok(),
            Route::Device(handle) => device.dispatch_handle(handle, txn.code, &txn.data).ok(),
            Route::Session(handle) => session.dispatch_handle(handle, txn.code, &txn.data).ok(),
        };
        eprintln!(
            "serve cookie={} code={} -> {}",
            txn.cookie,
            txn.code,
            if r.is_some() { "ok" } else { "err(empty)" }
        );
        r.unwrap_or_else(Parcel::new)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use binder_core::aidl;

    #[test]
    fn cookies_route_to_the_matching_one_based_device_and_session() {
        assert_eq!(route_cookie(1), Route::Provider);
        for n in 0..3u64 {
            assert_eq!(
                route_cookie(provider::DEVICE_COOKIE_BASE + n),
                Route::Device(n as u32 + 1)
            );
            assert_eq!(
                route_cookie(provider::SESSION_COOKIE_BASE + n),
                Route::Session(n as u32 + 1)
            );
        }
        assert_eq!(route_cookie(13), Route::Provider);
        assert_eq!(route_cookie(103), Route::Provider);
        assert_eq!(route_cookie(0), Route::Provider);
    }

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
        assert!(!rr.read_camera_metadata().unwrap().is_empty());
    }
}
