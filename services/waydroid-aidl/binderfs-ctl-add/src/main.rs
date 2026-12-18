// SPDX-License-Identifier: AGPL-3.0-or-later
//! 0213 host-AIDL bootstrap (ADR 0007 step 2): allocate
//! `/dev/host_binderfs/binder` on a second in-tree binderfs
//! mount so `waydroid-host-sm` can own that domain's handle 0.
//!
//! The booted `7.4.0-rc3-fap-waffle+` kernel's Rust binder
//! registers fstype `binder` (waffle-voice
//! `drivers/android/binder/rust_binderfs.c:784`), and the 0213
//! probe showed `BINDER_CTL_ADD` succeeds on EVERY mount
//! (minor 2 on the primary `/dev/binderfs`, minor 3 on
//! `/tmp/bf`): the 0209 "one global domain" blocker belonged
//! to the old Anbox module, not to this driver.
//!
//! Why a Rust tool and not the 0209 Python one-liner: CPython
//! `fcntl.ioctl(fd, 0xc0406201, ...)` miscomputes the `_IOWR`
//! size word (strace: `_IOC(RW, 'b', 1, 0x40)` = size 64, not
//! `sizeof(struct binderfs_device)` = 264), and the kernel's
//! size-exact command match answers `EINVAL` - the exact false
//! "EINVAL for every name" that kept 0209 blocked. The size is
//! baked into `binder_core::driver::BINDER_CTL_ADD` here
//! (unit-pinned `0xc040_6201`).
//!
//! Exit codes: 0 node created (`OK major=M minor=N`),
//! 1 ioctl/open failure (strerror on stderr), 2 usage.

use std::io::Error;
use std::os::unix::io::AsRawFd;

use binder_core::driver::BinderfsDevice;

/// `ioctl`'s request word type differs by libc flavor (glibc
/// `c_ulong`, musl `c_int`) - as in `binder-core::serve`.
#[cfg(target_env = "gnu")]
type IoctlReq = libc::c_ulong;
#[cfg(not(target_env = "gnu"))]
type IoctlReq = libc::c_int;

fn main() -> Result<(), Error> {
    let args: Vec<String> = std::env::args().collect();
    let (Some(ctrl), Some(name)) = (args.get(1), args.get(2)) else {
        eprintln!("usage: {} <binder-control path> <name>", args[0]);
        std::process::exit(2);
    };
    if name.len() > 255 {
        eprintln!("{name}: name longer than BINDERFS_MAX_NAME (255)");
        std::process::exit(2);
    }
    // O_RDWR like the C probe: the control node's ioctl is
    // _IOWR (read+write direction bits), and an attempt to
    // create the node as root should fail visibly (EEXIST)
    // rather than silently.
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(ctrl)?;
    let mut req = BinderfsDevice {
        name: [0; 256],
        major: 0,
        minor: 0,
    };
    req.name[..name.len()].copy_from_slice(name.as_bytes());
    let r = unsafe {
        libc::ioctl(
            file.as_raw_fd(),
            binder_core::driver::BINDER_CTL_ADD as IoctlReq,
            &req as *const BinderfsDevice,
        )
    };
    if r < 0 {
        let e = Error::last_os_error();
        // Idempotent for the oneshot unit: the node already
        // exists on this mount (name is per-mount unique, the
        // 0213 probe showed minors increment per call).
        if e.raw_os_error() == Some(libc::EEXIST) {
            println!("EXISTS (name already allocated)");
            return Ok(());
        }
        eprintln!("BINDER_CTL_ADD {ctrl} {name}: {e}");
        return Err(e);
    }
    println!("OK major={} minor={}", req.major, req.minor);
    Ok(())
}
