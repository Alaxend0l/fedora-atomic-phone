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
//! (droidland-style `host_binder`/`host_ns`) - until then the
//! binary exits 3 (0210 smoke, pinned in
//! `evidence/probes/20261215-0210-rust-daemon-deploy-findings.md`).
//! The `serve()` loop and dispatch are unit-tested offline.

use std::io::Error;

use binder_core::serve::{self, LinuxBinder};
use binder_core::IncomingTransaction;

pub mod registry;

fn main() -> Result<(), Error> {
    let dev = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/dev/host_binderfs/binder".into());
    let binder = match LinuxBinder::open(&dev) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{dev}: {e} (0209: host binderfs domain missing)");
            std::process::exit(3);
        }
    };
    let mut reg = registry::ServiceRegistry::new();
    println!("{dev}: claiming handle 0 (BINDER_SET_CONTEXT_MGR)");
    serve::serve(&binder, |txn: &IncomingTransaction| {
        // MVP: dispatch errors answer an EX_* exception header
        // (a bare empty Parcel is NOT a valid AIDL reply -
        // `readException` would fail the client call, 0213);
        // fine-grained code mapping is a later refinement.
        match reg.dispatch(txn.code, &txn.data) {
            Ok(rep) => {
                if std::env::var_os("ATLH_BINDER_TRACE").is_some() {
                    eprintln!("dispatch code={} -> ok", txn.code);
                }
                rep
            }
            Err(e) => {
                eprintln!("dispatch code={} -> {e:?}", txn.code);
                let mut rep = binder_core::Parcel::new();
                rep.write_exception(binder_core::aidl::EX_TRANSACTION_FAILED);
                rep
            }
        }
    })
}
