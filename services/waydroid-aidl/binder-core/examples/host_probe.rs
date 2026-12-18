// SPDX-License-Identifier: AGPL-3.0-or-later
//! 0213 on-device probe: the exact `queryHostService` ->
//! `BpBinder::getInterfaceDescriptor` client sequence
//! (`checkService` handle, then `_NTF` on it), run through
//! this crate's static-musl build INSIDE the container
//! (`/dev/host_binder`) or on the host
//! (`/dev/host_binderfs/binder`). Isolates kernel `BC_REPLY`
//! routing for a container-namespace requester from the
//! 0015-patched libbinder's parcel handling: `call()` turns
//! `BR_FAILED_REPLY` into `ExDEV`, so an `Err` here where
//! the host-side run succeeds pins the reply path to the
//! requester's namespace/credentials, not libbinder.
use std::io::Error;

use binder_core::aidl;
use binder_core::bc;
use binder_core::br;
use binder_core::serve::{call, decode_br, BinderDev, BrEvent, LinuxBinder};
use binder_core::{IncomingTransaction, Parcel};

/// One `BINDER_WRITE_READ` with a raw BC_* stream (4-byte
/// words + args), returning the read size.
fn bc_write_read(dev: &LinuxBinder, stream: &[u8], rbuf: usize) -> Result<(), Error> {
    // 0215: same enter_looper() precondition as call_raw -
    // without `is_looper`, `should_use_process_work_queue()`
    // defers the context manager's BR_TRANSACTION delivery
    // (it lands on the process queue for a ready thread that
    // never exists here: BR_TRANSACTION(196) missing,
    // (104) only at delivery time 1862.467089, BR_REPLY(0)
    // never written, timeout 124).
    dev.enter_looper()?;
    let mut read = vec![0u8; rbuf];
    let n = dev.write_read(stream, &mut read)?;
    if std::env::var_os("ATLH_BINDER_TRACE").is_some() {
        let words: Vec<String> = read[..n]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|w| format!("{:#010x}", u32::from_le_bytes(*w)))
            .collect();
        eprintln!("bc_write_read: n={n} words={words:?}");
    }
    Ok(())
}

fn bc_write(dev: &LinuxBinder, stream: &[u8]) -> Result<(), Error> {
    bc_write_read(dev, stream, 64)
}

/// `call()` without the `Vec<u8>` projection: keeps the
/// full `BR_REPLY` header (`data_ptr_hint`) so the caller
/// can emit A13's `BC_FREE_BUFFER` for that buffer.
fn call_raw(
    dev: &LinuxBinder,
    target_handle: u32,
    code: u32,
    data: &Parcel,
) -> Result<IncomingTransaction, Error> {
    let mut write = Vec::new();
    // 0213: A13 IPCThreadState::transact always ORs
    // TF_ACCEPT_FDS (uapi 0x10) into the BC_TRANSACTION
    // flags; the probe otherwise sends flags=0. If the
    // 7.4-rc3 Rust driver treats TF_ACCEPT_FDS requests
    // differently when placing the BR_REPLY's out-of-line
    // buffer, this single-variable flip reproduces A13's
    // `Reading a NULL string` on the same daemon.
    let flags = if std::env::var_os("PROBE_ACCEPT_FDS").is_some() {
        0x10u32 // TF_ACCEPT_FDS
    } else {
        0
    };
    let mut rlen = binder_core::serve::encode_bc_transaction_into(
        &mut write,
        target_handle,
        0,
        code,
        flags,
        data,
    );
    dev.enter_looper()?;
    // 0213: A13 IPCThreadState allocates mIn with
    // setDataCapacity(256); PROBE_READ_BUF=256 mirrors that
    // exact read_size to test whether the 7.4-rc3 Rust
    // driver sizes the BR_REPLY (or its out-of-line buffer
    // copy) differently for a small read buffer - the only
    // remaining client-side delta vs the probe's 64 KiB.
    // 7.4-rc3 thread.rs:1617 only dequeues work while the
    // remaining read buffer is >=
    // sizeof(binder_transaction_data_secctx)+4 = 68 B; a
    // 64 B read_size NEVER enters the loop, so BR_REPLY
    // stays queued AND the thread never joins ready_threads
    // (get_work_or_register) - a later BC_TRANSACTION's
    // BR_REPLY then blocks forever (probe hang on #6,
    // 1862.467089 BR_TRANSACTION(104) with no BR_REPLY(0)).
    // A13's mIn.setDataCapacity(256) clears the 68 B gate;
    // mirror the floor here.
    let rbuf = std::env::var("PROBE_READ_BUF")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(65536);
    let mut read = vec![0u8; rbuf.max(68)];
    loop {
        let n = dev.write_read(&write[..rlen], &mut read)?;
        write.clear();
        rlen = 0;
        let (map, map_base) = dev.mapping();
        for ev in decode_br(&read[..n], map, map_base)
            .map_err(|e| Error::other(format!("BR decode: {e:?}")))?
        {
            if let BrEvent::Transaction(txn) = ev {
                // 0213: pin whether the kernel's read_consumed
                // (n) covers data_ptr_hint + data_size - A13
                // Parcel::readString16Inplace returns NULL
                // (logs `Reading a NULL string`) when its
                // mIn.setDataSize(n) cuts the payload short.
                if std::env::var_os("PROBE_RAW").is_some() {
                    eprintln!(
                        "BR frame: read_consumed={n} data_size={} \
                         data_ptr_hint={} (rel={}) offsets_size={} \
                         flags=0x{:08x} offsets_ptr_hint={}",
                        txn.data_size,
                        txn.data_ptr_hint,
                        txn.data_ptr_hint as i64 - map_base as i64,
                        txn.offsets_size,
                        txn.flags,
                        txn.offsets_ptr_hint,
                    );
                    // 0213: hex-dump the exact bytes A13's
                    // `mIn.read(&tr, sizeof(tr))` consumes
                    // (4 B BR_REPLY + 64 B header) - pins
                    // the record order (BR_NO_FREE_BUFFER
                    // position) and every header word the
                    // A13 reply Parcel is built from.
                    let hex: String = read[..n]
                        .iter()
                        .map(|b| format!("{b:02x}"))
                        .collect::<Vec<_>>()
                        .join("");
                    eprintln!("BR bytes[{n}]: {hex}");
                    // Decode the 4-byte BR_REPLY code and any
                    // records after the 68-byte header so the
                    // exact kernel record order (where
                    // BR_NO_FREE_BUFFER / BR_TRANSACTION_
                    // COMPLETE sit) is on the record.
                    let u32_at = |p: usize| -> u32 {
                        read.get(p..p + 4)
                            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                            .unwrap_or(0)
                    };
                    let name = |c: u32| match c {
                        br::BR_REPLY => "BR_REPLY",
                        br::BR_NOOP => "BR_NOOP",
                        br::BR_TRANSACTION_COMPLETE => "BR_TRANSACTION_COMPLETE",
                        br::BR_FINISHED => "BR_FINISHED",
                        br::BR_DEAD_REPLY => "BR_DEAD_REPLY",
                        _ => "?",
                    };
                    eprintln!(
                        "BR records: [0]=0x{:08x} {} \
                         [68]=0x{:08x} {} [{}]=0x{:08x} {}",
                        u32_at(0),
                        name(u32_at(0)),
                        u32_at(68),
                        name(u32_at(68)),
                        n - 4,
                        u32_at(n.saturating_sub(4)),
                        name(u32_at(n.saturating_sub(4))),
                    );
                    // 0213: replay A13 Parcel::
                    // readString16Inplace's guard chain on
                    // the raw reply body (readInt32, size
                    // range, (size+1)*2 in-place read,
                    // str[size]==u'\0') and name the exact
                    // guard that yields nullptr - A13 logs
                    // `Reading a NULL string` then returns
                    // '' from getInterfaceDescriptor.
                    let body = &txn.data;
                    let int32_at = |p: usize| -> i32 {
                        body.get(p..p + 4)
                            .map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                            .unwrap_or(0)
                    };
                    let size = int32_at(0);
                    let avail = body.len().saturating_sub(4);
                    let need = (size as usize + 1) * 2;
                    let nul = if size >= 0 && (size as usize) < i32::MAX as usize {
                        if avail >= need {
                            let c = int32_at(4 + size as usize * 2);
                            if c & 0xFFFF == 0 {
                                "OK"
                            } else {
                                "str[size]!=0 (BAD_VALUE)"
                            }
                        } else {
                            "readInplace overrun (NO_MEMORY)"
                        }
                    } else {
                        "size<0||>=INT32_MAX (null string)"
                    };
                    eprintln!(
                        "readString16Inplace emulation: size={size} \
                         avail={avail} need={need} -> {nul}"
                    );
                }
                return Ok(txn);
            }
        }
    }
}

fn main() -> Result<(), Error> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/dev/host_binderfs/binder".to_string());
    let name = std::env::args().nth(2).unwrap_or_else(|| {
        "android.hardware.camera.provider.ICameraProvider/internal/0".to_string()
    });
    let dev = LinuxBinder::open(&path)?;

    // checkService(name) -> reply [EX_NONE][TYPE_HANDLE obj]
    let mut req = Parcel::new();
    req.write_interface_token(aidl::SERVICE_MANAGER_DESCRIPTOR);
    req.write_string16(Some(&name));
    let rep = call_raw(&dev, 0, aidl::SM_CHECK_SERVICE, &req)?;
    // A13 reply-Parcel destructor: BC_FREE_BUFFER for the
    // BR_REPLY's out-of-line buffer (never sent by `call`).
    let free_buf = |dev: &LinuxBinder, ptr: u64| -> Result<(), Error> {
        let mut fb = Vec::new();
        fb.extend_from_slice(&bc::BC_FREE_BUFFER.to_le_bytes());
        fb.extend_from_slice(&ptr.to_le_bytes());
        bc_write(dev, &fb)
    };
    if std::env::var_os("PROBE_NO_FREE").is_none() && std::env::var_os("PROBE_FREE_LATE").is_none()
    {
        free_buf(&dev, rep.data_ptr_hint)?;
    }
    let mut rr = binder_core::ParcelReader::new(&rep.data);
    assert_eq!(rr.read_exception(), Some(aidl::STATUS_NONE));
    let obj = rr.read_binder_object().expect("no binder object");
    let handle = match obj {
        binder_core::BinderObject::Handle(handle) => handle,
        other => panic!("expected handle, got {other:?}"),
    };
    // A13 getStrongProxyForHandle -> changeHandleState:
    // BC_INCREFS + BC_ACQUIRE for the new proxy's handle.
    if std::env::var_os("PROBE_NO_REFS").is_none() {
        let mut refs = Vec::new();
        refs.extend_from_slice(&bc::BC_INCREFS.to_le_bytes());
        refs.extend_from_slice(&handle.to_le_bytes());
        refs.extend_from_slice(&bc::BC_ACQUIRE.to_le_bytes());
        refs.extend_from_slice(&handle.to_le_bytes());
        bc_write(&dev, &refs)?;
    }
    println!("checkService -> handle={handle}");

    // 0215 v2 #6 capture: the ONLY write to cameraserver in
    // the associateClass window is a stale empty BR_REPLY(0)
    // from BEFORE `ctl.restart` (container sm null), while
    // `debug_mask=0x3ff` shows ZERO host-domain writes -
    // A13 getInterfaceDescriptor's documented fast path
    // (0015 header: setDescriptor/getInterfaceDescriptor
    // return mDescriptor with no transaction) never issues a
    // fresh _NTF, so the next read consumes the queued
    // BR_REPLY(0) -> mDataSize < 4 -> `Reading a NULL
    // string`. PROBE_STALE reproduces the ordering: send a
    // SECOND checkService (host-sm answers an unknown name
    // with an EMPTY BR_REPLY, mirroring A13's null return)
    // WITHOUT draining its BR_REPLY, then _NTF - if the
    // stale empty reply is read first, the signature
    // reproduces in userspace with no kernel change.
    if std::env::var_os("PROBE_STALE").is_some() {
        let mut sreq = Parcel::new();
        sreq.write_interface_token(aidl::SERVICE_MANAGER_DESCRIPTOR);
        sreq.write_string16(Some("stale.probe/0"));
        let mut swrite = Vec::new();
        let slen = binder_core::serve::encode_bc_transaction_into(
            &mut swrite,
            0,
            0,
            aidl::SM_CHECK_SERVICE,
            0,
            &sreq,
        );
        // bc_write's default 64 B read buffer consumes the
        // BR_NOOP+BR_TRANSACTION_COMPLETE (16 B) and drops
        // the trailing BR_REPLY; PROBE_STALE_READ=8 keeps
        // even the BR_NOOP queued (read_size < first record),
        // leaving the FULL empty BR_REPLY on the todo list
        // for the _NTF read to consume first - A13's exact
        // stale mIn ordering.
        bc_write_read(
            &dev,
            &swrite[..slen],
            std::env::var("PROBE_STALE_READ")
                .ok()
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(64),
        )?;
        println!("stale: second checkService sent, BR_REPLY left queued");
    }

    // getInterfaceDescriptor(): data = markForBinder (bare
    // TYPE_BINDER, offsets [0]), reply = bare string16.
    // `read_string16` distinguishes the A13 NULL string
    // (Some(None) - the `Reading a NULL string` signature)
    // from a read failure (None).
    let dreq = Parcel::new();
    // 0213 A13 `Parcel::markForBinder` pin: for a NON-Rpc
    // BpBinder it is a no-op (`if (binder && remoteBinder()
    // && isRpcBinder()) markForRpc(...)` - A13 Parcel.cpp),
    // so `getInterfaceDescriptor`'s `_NTF` request is a
    // totally empty parcel: `data_size=0` and
    // `data.ptr.buffer = data.ipcData() = nullptr` (never
    // written). Send the identical shape (no object).

    // 0213: use `call_raw` (not `call`) so `PROBE_READ_BUF`
    // (A13's `mIn.setDataCapacity(256)`) also applies to the
    // `_NTF` step and the readString16Inplace emulation.
    let dtxn = call_raw(&dev, handle, aidl::INTERFACE_TRANSACTION, &dreq)?;
    let mut dr = binder_core::ParcelReader::new(&dtxn.data);
    // None = readInt32 failed on an empty parcel = A13
    // `Reading a NULL string not supported here` -> nullptr
    // (Some(None) would be an explicit -1 length).
    let desc = dr.read_string16();
    println!("_NTF -> descriptor={desc:?}");
    if std::env::var_os("PROBE_FREE_LATE").is_some() {
        // Free only after the deferred BR_INCREFS/BR_ACQUIRE
        // words for the first reply have been drained by the
        // _NTF read, then do one more call to see whether the
        // proc state survived (0213 trigger minimization).
        free_buf(&dev, rep.data_ptr_hint)?;
        let d2 = call(&dev, handle, aidl::INTERFACE_TRANSACTION, &dreq)?;
        let mut dr2 = binder_core::ParcelReader::new(&d2);
        println!(
            "_NTF2 -> descriptor={:?}",
            dr2.read_string16().expect("no string16")
        );
    }
    Ok(())
}
