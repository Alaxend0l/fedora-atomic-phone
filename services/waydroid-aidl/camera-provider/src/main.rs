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

pub mod metadata;

/// The three rear sensors (0157 owner re-scope: standard,
/// telephoto, ultrawide).
pub const CAMERA_IDS: [&str; 3] = [
    "device@1.0/internal/0", // lyt808  (standard, CSID1)
    "device@1.0/internal/1", // ov64b   (telephoto, CSID0, native PASS)
    "device@1.0/internal/2", // imx581  (ultrawide, CSID2)
];

fn main() -> Result<(), Error> {
    for id in CAMERA_IDS {
        println!("ICameraProvider/internal/0: {id}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_rear_ids_distinct() {
        assert_eq!(CAMERA_IDS.len(), 3);
        let mut sorted = CAMERA_IDS.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), 3);
    }
}
