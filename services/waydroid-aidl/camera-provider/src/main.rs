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
//! MVP (0158 ranking): `getCameraIdList` + hand-serialized
//! `camera_metadata_table_t` static blobs (ANDROID_LENS_FACING_
//! BACK, sensor array sizes) -> container `dumpsys media.camera`
//! reports the devices; `ICameraDeviceSession` streaming
//! against the camss `/dev/videoN` nodes comes later, first on
//! the C5-proven `ov64b` path.
//!
//! Depends on `waydroid-host-sm` owning a host handle 0, which
//! 0209 showed needs an owner-side in-tree-binderfs boot Image.

use std::io::Error;

pub mod device;
pub mod metadata;
pub mod provider;

fn main() -> Result<(), Error> {
    for cam in provider::CAMERAS {
        println!("ICameraProvider/internal/0: {} ({})", cam.id, cam.label);
    }
    Ok(())
}
