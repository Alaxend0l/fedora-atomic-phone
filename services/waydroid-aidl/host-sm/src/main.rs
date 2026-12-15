// SPDX-License-Identifier: AGPL-3.0-or-later
//! 0158 step 2: `waydroid-host-sm` - the minimal
//! `android.os.IServiceManager` AIDL service owning handle 0 of
//! a host binder domain (0158 grounding: only `addService` from
//! our own daemons + `checkService` from the container's 0015
//! `queryHostService` are strictly needed for the MVP).
//!
//! BLOCKED (0209 empirical): the phone's host runs the Anbox
//! out-of-tree `binder` module (fstype `binder`), which has ONE
//! global domain - the container's own servicemanager claims
//! handle 0 via `/dev/anbox-binder`, and `BINDER_CTL_ADD` on a
//! second `mount -t binder` returns EINVAL for every name.
//! A second host handle-0 domain (`/dev/host_binderfs/binder`)
//! needs an owner-side boot-Image with in-tree binderfs
//! (droidland-style `host_binder`/`host_ns`). Until then this
//! binary only parses its arguments and reports the missing
//! domain; the wire codec (`binder-core`) is exercised by
//! hermetic unit tests.

use std::io::Error;

pub mod registry;

fn main() -> Result<(), Error> {
    let dev = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/dev/host_binderfs/binder".into());
    match std::fs::File::open(&dev) {
        Ok(_) => {
            println!("{dev}: open OK - context-manager claim pending");
        }
        Err(e) => {
            eprintln!("{dev}: {e} (0209: host binderfs domain missing)");
            std::process::exit(3);
        }
    }
    Ok(())
}
