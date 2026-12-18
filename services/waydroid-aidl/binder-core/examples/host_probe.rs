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
use binder_core::serve::{call, decode_br, BinderDev, BrEvent, LinuxBinder};
use binder_core::{IncomingTransaction, Parcel};

/// One `BINDER_WRITE_READ` with a raw BC_* stream (4-byte
/// words + args), returning the read size.
fn bc_write(dev: &LinuxBinder, stream: &[u8]) -> Result<(), Error> {
    let mut read = [0u8; 64];
    dev.write_read(stream, &mut read)?;
    Ok(())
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
    let mut rlen =
        binder_core::serve::encode_bc_transaction_into(&mut write, target_handle, 0, code, 0, data);
    dev.enter_looper()?;
    let mut read = vec![0u8; 65536];
    loop {
        let n = dev.write_read(&write[..rlen], &mut read)?;
        write.clear();
        rlen = 0;
        let (map, map_base) = dev.mapping();
        for ev in decode_br(&read[..n], map, map_base)
            .map_err(|e| Error::other(format!("BR decode: {e:?}")))?
        {
            if let BrEvent::Transaction(txn) = ev {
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

    let dreply = call(&dev, handle, aidl::INTERFACE_TRANSACTION, &dreq)?;
    let mut dr = binder_core::ParcelReader::new(&dreply);
    let desc = dr.read_string16().expect("no string16");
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
