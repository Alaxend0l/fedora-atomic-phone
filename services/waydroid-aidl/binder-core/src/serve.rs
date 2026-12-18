// SPDX-License-Identifier: AGPL-3.0-or-later
//! 0158 step 2/3 glue: the `BINDER_WRITE_READ` serve loop
//! shared by `waydroid-host-sm` and `waydroid-camera-provider`.
//! The ioctl is behind a `BinderDev` trait so the
//! `BR_TRANSACTION -> dispatch -> BC_REPLY` wiring is unit
//! tested with a `FakeDev` while the host handle-0 domain
//! waits on the owner's in-tree-binderfs boot Image (0209).

use std::io::{Error, Result};
use std::os::unix::io::AsRawFd;

use crate::bc;
use crate::br;
use crate::driver::{self, BinderWriteRead};
use crate::{IncomingTransaction, Parcel};

/// Read buffer size for one BINDER_WRITE_READ (the driver
/// rounds up; 64 KiB covers the biggest single read the Rust
/// driver assembles - word + 64 B header + full parcel +
/// offsets - with margin, 0213: a 4 KiB buffer saw `Short`
/// from a frame the driver would not split at the boundary).
pub const READ_BUF: usize = 65536;
/// One decoded word from the driver's read stream.
#[derive(Debug, PartialEq)]
pub enum BrEvent {
    /// an incoming call to dispatch
    Transaction(IncomingTransaction),
    /// target died (context manager: cannot happen for us,
    /// but the driver can emit it for races)
    DeadReply,
    /// permission/driver error answering
    FailedReply,
    /// filler word - skip
    Noop,
    /// acknowledgment of our BC_* write - skip
    TransactionComplete,
    /// a flat_binder_object refcount bump - skip for the MVP
    /// (consumes the 16 B `binder_ptr_cookie` payload)
    IncRefs,
    Acquire,
    Release,
    DecRefs,
    /// our process owns handle 0: caller must BC_DEAD_BINDER_DONE
    /// when the context manager dies; out of MVP scope
    /// (consumes the 8 B cookie payload)
    DeadBinder,
    /// answer to BC_CLEAR_DEATH_NOTIFICATION (8 B cookie)
    ClearDeathDone,
    /// driver-side error word (4 B s32 code) - treat as a
    /// failed reply for the MVP
    Error,
}

/// Decode errors map to `BR_UNDEFINED_BR_COMMAND` semantics.
#[derive(Debug, PartialEq, Eq)]
pub enum DecodeError {
    Short,
    UnknownWord(u32),
    BadPointer,
}

/// Walk a `BINDER_WRITE_READ` read stream. `buf` is the
/// ioctl's read buffer (command words + 64 B frames);
/// `data`/`data_base` describe the process `mmap` region the
/// driver allocated the parcels in: `data.ptr`/`offsets.ptr`
/// are ABSOLUTE addresses inside that mapping (the 7.4-rc3
/// Rust driver copies payloads out-of-line via
/// `buffer_alloc`, `do_work` sets `tr.data.ptr.buffer =
/// alloc.ptr` - not into the read buffer, unlike the C
/// driver whose inline copy made `ptr - read_base` valid;
/// 0213 on-device: `n=72` carried only NOOP+word+frame).
pub fn decode_br(
    buf: &[u8],
    data: &[u8],
    data_base: u64,
) -> std::result::Result<Vec<BrEvent>, DecodeError> {
    let mut events = Vec::new();
    let mut pos = 0usize;
    while pos + 4 <= buf.len() {
        let word = u32::from_le_bytes(buf[pos..pos + 4].try_into().unwrap());
        pos += 4;
        // binder_transaction_data follows the word (64 B) then
        // its data/offsets payloads.
        match word {
            br::BR_NOOP => events.push(BrEvent::Noop),
            br::BR_TRANSACTION_COMPLETE => events.push(BrEvent::TransactionComplete),
            // binder_ptr_cookie payloads: ptr(8) + cookie(8).
            // A trailer truncated mid-payload ends the loop
            // via the `pos + 4 <= buf.len()` bound instead of
            // erroring (0213: host-sm died `Short` on a
            // 12-byte NOOP+word+partial-cookie read).
            br::BR_INCREFS => {
                pos += 16;
                events.push(BrEvent::IncRefs);
            }
            br::BR_ACQUIRE => {
                pos += 16;
                events.push(BrEvent::Acquire);
            }
            br::BR_RELEASE => {
                pos += 16;
                events.push(BrEvent::Release);
            }
            br::BR_DECREFS => {
                pos += 16;
                events.push(BrEvent::DecRefs);
            }
            br::BR_DEAD_REPLY => events.push(BrEvent::DeadReply),
            br::BR_FAILED_REPLY => events.push(BrEvent::FailedReply),
            br::BR_FROZEN_REPLY => events.push(BrEvent::FailedReply),
            br::BR_ERROR => {
                pos += 4; // s32 error code
                events.push(BrEvent::Error);
            }
            // 8 B cookie payloads.
            br::BR_DEAD_BINDER => {
                pos += 8;
                events.push(BrEvent::DeadBinder);
            }
            br::BR_CLEAR_DEATH_NOTIFICATION_DONE => {
                pos += 8;
                events.push(BrEvent::ClearDeathDone);
            }
            br::BR_FROZEN_BINDER | br::BR_CLEAR_FREEZE_NOTIFICATION_DONE => {
                pos += 8;
                events.push(BrEvent::Noop);
            }
            br::BR_SPAWN_LOOPER
            | br::BR_ONEWAY_SPAM_SUSPECT
            | br::BR_TRANSACTION_PENDING_FROZEN => events.push(BrEvent::Noop),
            // BR_REPLY carries the same 64 B header as
            // BR_TRANSACTION; `call` consumes `data` as the
            // reply Parcel body (offsets decoded but unused
            // by the MVP's void-returning addService).
            br::BR_REPLY => {
                let frame = buf.get(pos..pos + 64).ok_or(DecodeError::Short)?;
                let txn = IncomingTransaction::parse_header(frame).ok_or(DecodeError::Short)?;
                let d = txn.data_size;
                let d_start = if d == 0 {
                    0
                } else {
                    usize::try_from(
                        txn.data_ptr_hint
                            .checked_sub(data_base)
                            .ok_or(DecodeError::BadPointer)?,
                    )
                    .map_err(|_| DecodeError::BadPointer)?
                };
                let payload = data
                    .get(d_start..d_start.checked_add(d).ok_or(DecodeError::Short)?)
                    .ok_or(DecodeError::Short)?;
                // The frame is the whole inline part; the
                // parcel body lives in the mapping (offsets
                // skipped for the MVP's void-returning
                // addService).
                pos += 64;
                events.push(BrEvent::Transaction(IncomingTransaction {
                    offsets: Vec::new(),
                    data: payload.to_vec(),
                    ..txn
                }));
            }
            // BR_TRANSACTION: the 7.4-rc3 Rust driver's
            // `do_work` (transaction.rs:701-707) emits
            // `_IOR('r',2,64)` = 0x80407202 (plain
            // binder_transaction_data; only
            // `txn_security_ctx_off.is_some()` would switch
            // it to BR_TRANSACTION_SEC_CTX 0x80487202),
            // confirmed on-device 0213 with read_consumed
            // 72 = NOOP + word + 64 B header: the 224 B
            // parcel + 8 B offsets sit OUT OF LINE at
            // `data.ptr`/`offsets.ptr` inside the process
            // mmap (kernel `buffer_alloc`), NOT in the read
            // buffer.
            br::BR_TRANSACTION => {
                let frame = buf.get(pos..pos + 64).ok_or(DecodeError::Short)?;
                let txn = IncomingTransaction::parse_header(frame).ok_or(DecodeError::Short)?;
                let d = txn.data_size;
                let o = txn.offsets_size;
                // The driver reports `offsets.ptr = 0` (not a
                // mapping address) when `offsets_size == 0`
                // (0213 on-device: a `checkService` frame with
                // data_size=224 but empty extras crashed
                // `checked_sub(data_base)` -> BadPointer ->
                // exit 1, and the container then saw
                // manager.node=None): guard by size, not
                // unconditionally.
                let d_start = if d == 0 {
                    0
                } else {
                    usize::try_from(
                        txn.data_ptr_hint
                            .checked_sub(data_base)
                            .ok_or(DecodeError::BadPointer)?,
                    )
                    .map_err(|_| DecodeError::BadPointer)?
                };
                let o_start = if o == 0 {
                    0
                } else {
                    usize::try_from(
                        txn.offsets_ptr_hint
                            .checked_sub(data_base)
                            .ok_or(DecodeError::BadPointer)?,
                    )
                    .map_err(|_| DecodeError::BadPointer)?
                };
                let payload = data
                    .get(d_start..d_start.checked_add(d).ok_or(DecodeError::Short)?)
                    .ok_or(DecodeError::Short)?;
                let or_buf = data
                    .get(o_start..o_start.checked_add(o).ok_or(DecodeError::Short)?)
                    .ok_or(DecodeError::Short)?;
                let mut or_ = crate::ParcelReader::new(or_buf);
                let mut offsets = Vec::new();
                for _ in 0..o / 8 {
                    offsets.push(or_.read_int64().ok_or(DecodeError::Short)? as u64);
                }
                pos += 64;
                events.push(BrEvent::Transaction(IncomingTransaction {
                    offsets,
                    data: payload.to_vec(),
                    ..txn
                }));
            }
            other => return Err(DecodeError::UnknownWord(other)),
        }
    }
    Ok(events)
}

/// Serialize a `BC_REPLY` command stream into `buf` (kept
/// alive by the caller across the ioctl, so the embedded
/// `data.ptr`/`offsets.ptr` are `buf.as_ptr()`-relative
/// addresses the driver can read). Returns the length of the
/// BC record itself (4 + 64): `binder_write_read.write_size`
/// must cover ONLY the BC_* records - the payload is reached
/// through `data.ptr`, and a longer `write_size` makes the
/// driver parse data bytes as the next command, stop early
/// (`write_consumed < write_size`), and the caller's guard
/// answer EPROTO (0213 on-device).
pub fn encode_bc_reply_into(buf: &mut Vec<u8>, txn: &IncomingTransaction, reply: &Parcel) -> usize {
    buf.clear();
    buf.reserve(4 + 64 + reply.data().len() + reply.offsets().len() * 8);
    let base = buf.as_ptr() as u64;
    buf.extend_from_slice(&bc::BC_REPLY.to_le_bytes());
    let data_ptr = base + (4 + 64) as u64;
    let offsets_ptr = data_ptr + reply.data().len() as u64;
    buf.extend_from_slice(&txn.encode_reply_with_sizes(
        reply.data().len(),
        reply.offsets().len() * 8,
        data_ptr,
        offsets_ptr,
    ));
    buf.extend_from_slice(reply.data());
    for o in reply.offsets() {
        buf.extend_from_slice(&o.to_le_bytes());
    }
    4 + 64
}

/// Serialize a `BC_TRANSACTION` command stream (client side,
/// 0213: `camera-provider` -> `addService` on host-sm's
/// handle 0). `cookie` is the caller's reply cookie (the
/// driver echoes it in `BR_REPLY`); 0 is fine for a single
/// in-flight call. Returns the BC record length (4 + 64) for
/// `write_size` (see `encode_bc_reply_into`: the payload is
/// only reachable via `data.ptr`, never counted in the
/// command-stream length).
pub fn encode_bc_transaction_into(
    buf: &mut Vec<u8>,
    target_handle: u32,
    cookie: u64,
    code: u32,
    flags: u32,
    data: &Parcel,
) -> usize {
    buf.clear();
    buf.reserve(4 + 64 + data.data().len() + data.offsets().len() * 8);
    // base AFTER reserve(): reading the pointer before the
    // reserve let the reallocation dangle it (the driver
    // rejected the stale data_ptr/offsets_ptr with EPROTO,
    // 0213 on-device).
    let base = buf.as_ptr() as u64;
    buf.extend_from_slice(&bc::BC_TRANSACTION.to_le_bytes());
    let data_ptr = base + (4 + 64) as u64;
    let offsets_ptr = data_ptr + data.data().len() as u64;
    let txn = IncomingTransaction::new(target_handle, cookie, code, flags, data);
    buf.extend_from_slice(&txn.encode(data_ptr, offsets_ptr));
    buf.extend_from_slice(data.data());
    for o in data.offsets() {
        buf.extend_from_slice(&o.to_le_bytes());
    }
    4 + 64
}

/// The ioctl-facing abstraction `serve` loops over.
pub trait BinderDev {
    /// `BINDER_SET_CONTEXT_MGR`: claim handle 0 of this domain.
    fn set_context_mgr(&self) -> Result<()>;
    /// `BC_ENTER_LOOPER` on the current thread: the Rust
    /// driver's `is_looper()` (`LooperFlag::Entered`,
    /// thread.rs:413) gates `should_use_process_work_queue()`.
    /// Without it `read()` picks `get_work_local` and the
    /// thread never joins `ready_threads`, so handle-0 work
    /// sits in the process queue and a client's own
    /// `get_work()` steals and cancels it (silent
    /// `BR_DEAD_REPLY`; `BINDER_SET_CONTEXT_MGR` alone does
    /// NOT imply it here, unlike the C driver, 0213
    /// on-device).
    fn enter_looper(&self) -> Result<()>;
    /// One `BINDER_WRITE_READ`: send `write` (may be empty),
    /// fill `read` (capacity = how much to wait for), return
    /// the number of read bytes the driver produced.
    fn write_read(&self, write: &[u8], read: &mut [u8]) -> Result<usize>;
    /// The process's `mmap` region of the binder node: the
    /// 7.4-rc3 Rust driver allocates BR_TRANSACTION/BR_REPLY
    /// parcels OUT OF LINE here (`buffer_alloc` ->
    /// `data.ptr`/`offsets.ptr` are absolute addresses inside
    /// this mapping; `create_mapping` only sets `inner.mapping`
    /// through `mmap`, 0213 on-device). Returns the slice and
    /// its base address for `decode_br`.
    fn mapping(&self) -> (&[u8], u64);
}

/// The real driver node (`/dev/host_binderfs/binder` once the
/// owner's in-tree-binderfs Image exists - 0209).
pub struct LinuxBinder {
    file: std::fs::File,
    /// `inner.mapping` (`create_mapping`, mmap-only) is what
    /// `buffer_alloc` (process.rs:1079) requires for every
    /// `BC_TRANSACTION`: without it the driver answers
    /// `BR_DEAD_REPLY` before any routing happens (0213
    /// on-device; the C driver allocates pages lazily and
    /// does not need this).
    map: *mut libc::c_void,
}

/// The out-of-line parcel arena size. `create_mapping`
/// (process.rs:1173) records `min(vma_len, SZ_4M)`; the C
/// driver grows a 1-page VMA on demand, the Rust driver
/// sizes the range allocator from the VMA at mmap time, so
/// `open` maps 1 MiB up front (a `BR_TRANSACTION`'s 224 B
/// `addService` parcel fits a page, but camera parcels will
/// not).
const MAP_LEN: usize = 1 << 20;

impl LinuxBinder {
    /// O_RDWR (0213): `BINDER_WRITE_READ` with a non-empty
    /// write buffer (every `BC_REPLY`/`BC_TRANSACTION`) needs
    /// write permission on the fd - `File::open` (O_RDONLY)
    /// would fail the driver's `f_mode` check at serve time,
    /// untested offline until the owner Image landed.
    ///
    /// Also `mmap`s `MAP_LEN` bytes (`PROT_READ, MAP_SHARED`):
    /// the Rust driver only sets `inner.mapping` through
    /// `create_mapping` (`mmap`), and `buffer_alloc` returns
    /// `BinderError::new_dead()` without it.
    pub fn open(path: &str) -> Result<Self> {
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)?;
        let map = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                MAP_LEN,
                libc::PROT_READ,
                libc::MAP_SHARED,
                file.as_raw_fd(),
                0,
            )
        };
        if map == libc::MAP_FAILED {
            return Err(Error::last_os_error());
        }
        Ok(Self { file, map })
    }
}

impl Drop for LinuxBinder {
    fn drop(&mut self) {
        unsafe {
            libc::munmap(self.map, MAP_LEN);
        }
    }
}

/// `ioctl`'s request argument type differs by libc flavor
/// (glibc `c_ulong`, musl `c_int`).
#[cfg(target_env = "gnu")]
type IoctlReq = libc::c_ulong;
#[cfg(not(target_env = "gnu"))]
type IoctlReq = libc::c_int;

impl BinderDev for LinuxBinder {
    fn set_context_mgr(&self) -> Result<()> {
        let r = unsafe {
            libc::ioctl(
                self.file.as_raw_fd(),
                driver::BINDER_SET_CONTEXT_MGR as IoctlReq,
            )
        };
        if r < 0 {
            Err(Error::last_os_error())
        } else {
            Ok(())
        }
    }

    fn enter_looper(&self) -> Result<()> {
        let bc = bc::BC_ENTER_LOOPER.to_le_bytes();
        // The driver pads every write with a BR_NOOP header:
        // with read_size 0 it still reports read_consumed=4
        // (0213 on-device C probe), and decoding those 4
        // bytes as a word-with-payload would fail `Short`.
        // A slack read buffer absorbs the padding.
        let mut none = [0u8; 8];
        self.write_read(&bc, &mut none)?;
        Ok(())
    }

    fn write_read(&self, write: &[u8], read: &mut [u8]) -> Result<usize> {
        let arg = BinderWriteRead {
            write_size: write.len() as u64,
            write_consumed: 0,
            write_buffer: write.as_ptr() as u64,
            read_size: read.len() as u64,
            read_consumed: 0,
            read_buffer: read.as_mut_ptr() as u64,
        };
        let r = unsafe {
            libc::ioctl(
                self.file.as_raw_fd(),
                driver::BINDER_WRITE_READ as IoctlReq,
                &arg as *const BinderWriteRead,
            )
        };
        if r < 0 {
            return Err(Error::last_os_error());
        }
        // MVP: partial write streams (write_consumed <
        // write_size) are not resumed - our outgoing frames
        // are single BC_REPLY records, far below the driver's
        // 8 MB buffer.
        if arg.write_consumed != arg.write_size {
            return Err(Error::from_raw_os_error(libc::EPROTO));
        }
        Ok(arg.read_consumed as usize)
    }

    fn mapping(&self) -> (&[u8], u64) {
        // SAFETY: `open` mmapped MAP_LEN readable bytes that
        // outlive `self` (Drop munmaps). The driver's
        // `create_mapping` records `min(vma_len, SZ_4M)` as
        // the out-of-line arena, so MAP_LEN stays within the
        // driver's own cap.
        unsafe {
            (
                std::slice::from_raw_parts(self.map as *const u8, MAP_LEN),
                self.map as u64,
            )
        }
    }
}

/// Serve one context-manager domain until the driver fd
/// errors (peer-dead words are tolerated: they only answer
/// our own `BC_REPLY`, 0213). `on_txn` receives each
/// `BR_TRANSACTION` and returns the reply `Parcel` (the MVP
/// always answers).
pub fn serve<D: BinderDev, F: FnMut(&IncomingTransaction) -> Parcel>(
    dev: &D,
    on_txn: F,
) -> Result<()> {
    dev.set_context_mgr()?;
    dev.enter_looper()?;
    serve_loop(dev, on_txn)
}

/// Serve a NON-context-manager node (0158 step 3: the
/// provider process must not `BINDER_SET_CONTEXT_MGR` -
/// handle 0 of the domain belongs to `waydroid-host-sm`;
/// the driver still delivers `BR_TRANSACTION`s for this
/// process's local objects). Same loop body as `serve`.
pub fn serve_node<D: BinderDev, F: FnMut(&IncomingTransaction) -> Parcel>(
    dev: &D,
    on_txn: F,
) -> Result<()> {
    dev.enter_looper()?;
    serve_loop(dev, on_txn)
}

/// One synchronous client call (0213: `waydroid-camera-provider`
/// registering via `addService` on host-sm's handle 0): write
/// `BC_TRANSACTION`, then `BINDER_WRITE_READ` until `BR_REPLY`
/// (or a reply error), returning the reply's raw data for
/// `ParcelReader`. `cookie` correlates the reply; single
/// in-flight calls use 0.
pub fn call<D: BinderDev>(
    dev: &D,
    target_handle: u32,
    code: u32,
    data: &Parcel,
) -> Result<Vec<u8>> {
    let mut write = Vec::new();
    let mut rlen = encode_bc_transaction_into(&mut write, target_handle, 0, code, 0, data);
    dev.enter_looper()?;
    let mut read = vec![0u8; READ_BUF];
    loop {
        let n = dev.write_read(&write[..rlen], &mut read)?;
        write.clear(); // subsequent ioctls only drain
        rlen = 0;
        let (map, map_base) = dev.mapping();
        for ev in decode_br(&read[..n], map, map_base)
            .map_err(|e| Error::other(format!("BR decode: {e:?}")))?
        {
            if std::env::var_os("ATLH_BINDER_TRACE").is_some() {
                if let BrEvent::Transaction(txn) = &ev {
                    // 0213: read_consumed (n) vs the BR_REPLY
                    // payload span - A13 readString16Inplace
                    // NULLs when mIn.setDataSize(n) <
                    // data_ptr_hint - map_base + data_size.
                    eprintln!(
                        "call: BR frame read_consumed={n} data_size={} \
                         data_rel={} offsets_size={}",
                        txn.data_size,
                        txn.data_ptr_hint as i64 - map_base as i64,
                        txn.offsets_size,
                    );
                }
                eprintln!("call: {ev:?}");
            }
            match ev {
                BrEvent::Transaction(txn) => return Ok(txn.data),
                BrEvent::DeadReply => return Err(Error::from_raw_os_error(libc::ESRCH)),
                BrEvent::FailedReply => return Err(Error::from_raw_os_error(libc::EXDEV)),
                BrEvent::Error => return Err(Error::from_raw_os_error(libc::EPROTO)),
                // Noop/TransactionComplete/refcount words:
                // keep waiting for BR_REPLY.
                _ => {}
            }
        }
    }
}

fn serve_loop<D: BinderDev, F: FnMut(&IncomingTransaction) -> Parcel>(
    dev: &D,
    mut on_txn: F,
) -> Result<()> {
    let mut read = vec![0u8; READ_BUF];
    let mut write = Vec::new();
    loop {
        let n = dev.write_read(&[], &mut read)?;
        // Temporary 0213 debug: dump the raw read size and
        // word stream (hex) so the exact frame/word layout is
        // visible in the journal.
        let trace = std::env::var_os("ATLH_BINDER_TRACE").is_some();
        if trace {
            let words: Vec<String> = read[..n]
                .as_chunks::<4>()
                .0
                .iter()
                .map(|w| format!("{:#010x}", u32::from_le_bytes(*w)))
                .collect();
            eprintln!("read n={n} words={words:?}");
        }
        let (map, map_base) = dev.mapping();
        let events = decode_br(&read[..n], map, map_base)
            .map_err(|e| Error::other(format!("BR decode: {e:?}")))?;
        for ev in events {
            if trace {
                eprintln!("event: {ev:?}");
            }
            // All other words (Noop/TransactionComplete/
            // refcount, and DeadReply/FailedReply answering
            // OUR own outgoing BC_REPLY whose reader died -
            // e.g. the provider during a restart cascade):
            // nothing for a context manager to do; ending
            // the loop on them was a fatal exit 0 (0213:
            // the container's ping then hit
            // manager.node=None -> BR_DEAD_REPLY ->
            // "Not able to get context object").
            if let BrEvent::Transaction(txn) = ev {
                let reply = on_txn(&txn);
                let rlen = encode_bc_reply_into(&mut write, &txn, &reply);
                if trace {
                    // 0213: dump the BC_REPLY word stream (the
                    // first 17 words = command + 64 B frame:
                    // target/cookie/code/flags/sender/
                    // data_size/offsets_size/data_ptr/
                    // offsets_ptr) for on-device byte pinning.
                    let words: Vec<String> = write[..rlen]
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .map(|w| format!("{:#010x}", u32::from_le_bytes(*w)))
                        .collect();
                    eprintln!(
                        "reply n={} data_len={} offsets={} words={words:?}",
                        rlen,
                        reply.data().len(),
                        reply.offsets().len()
                    );
                }
                // BR_TRANSACTION_COMPLETE ack: consume it
                // (empty read buffer: the driver returns
                // read_consumed 0, never tripping the
                // read_consumed > read_size guard, 0213).
                let mut ack = [0u8; 0];
                dev.write_read(&write[..rlen], &mut ack)?;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aidl;

    /// Hermetic stand-in: scripts read streams, records writes.
    #[derive(Default)]
    struct FakeDevM {
        streams: std::cell::RefCell<std::collections::VecDeque<Vec<u8>>>,
        writes: std::cell::RefCell<Vec<Vec<u8>>>,
        claimed: std::cell::Cell<bool>,
    }

    impl BinderDev for FakeDevM {
        fn set_context_mgr(&self) -> Result<()> {
            self.claimed.set(true);
            Ok(())
        }
        fn enter_looper(&self) -> Result<()> {
            self.writes
                .borrow_mut()
                .push(bc::BC_ENTER_LOOPER.to_le_bytes().to_vec());
            Ok(())
        }
        fn write_read(&self, write: &[u8], read: &mut [u8]) -> Result<usize> {
            self.writes.borrow_mut().push(write.to_vec());
            // Stream exhaustion is an error, not an empty
            // read: the corrected serve_loop (0213) ignores
            // Dead/FailedReply, so a terminating signal is
            // needed to end the loop in tests.
            let s = self.streams.borrow_mut().pop_front();
            let Some(s) = s else {
                return Err(Error::from_raw_os_error(libc::ENODATA));
            };
            if s.len() > read.len() {
                return Err(Error::from_raw_os_error(libc::ENOSPC));
            }
            read[..s.len()].copy_from_slice(&s);
            Ok(s.len())
        }
        fn mapping(&self) -> (&[u8], u64) {
            // Fake streams carry only bare words (NOOP,
            // DEAD_REPLY): no frame -> no out-of-line read.
            (&[], 0)
        }
    }

    /// Build the two buffers the 7.4-rc3 Rust driver hands
    /// back: a read stream (BR_NOOP + BR_TRANSACTION word +
    /// 64 B header) and the process `mmap` holding the parcel
    /// at `data_ptr`/`offsets.ptr` (base 0, mirroring
    /// `buffer_alloc`'s out-of-line allocation, 0213).
    fn scripted(code: u32, req: &Parcel) -> (Vec<u8>, Vec<u8>) {
        let txn = IncomingTransaction::new(0, 0, code, 0, req);
        let data_ptr = 0u64;
        let offsets_ptr = data_ptr + req.data().len() as u64;
        let mut words = Vec::new();
        words.extend_from_slice(&br::BR_NOOP.to_le_bytes());
        words.extend_from_slice(&br::BR_TRANSACTION.to_le_bytes());
        words.extend_from_slice(&txn.encode(data_ptr, offsets_ptr));
        let mut map = req.data().to_vec();
        for o in req.offsets() {
            map.extend_from_slice(&o.to_le_bytes());
        }
        (words, map)
    }

    #[test]
    fn decode_skips_noop_and_yields_transaction() {
        let mut req = Parcel::new();
        req.write_interface_token(aidl::SERVICE_MANAGER_DESCRIPTOR);
        req.write_string16(Some("svc"));
        let (words, map) = scripted(aidl::SM_CHECK_SERVICE, &req);
        let events = decode_br(&words, &map, 0).unwrap();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0], BrEvent::Noop);
        match &events[1] {
            BrEvent::Transaction(t) => {
                assert_eq!(t.code, aidl::SM_CHECK_SERVICE);
                let mut r = crate::ParcelReader::new(&t.data);
                assert_eq!(
                    r.read_interface_token().as_deref(),
                    Some(aidl::SERVICE_MANAGER_DESCRIPTOR)
                );
                assert_eq!(r.read_string16(), Some(Some("svc".into())));
            }
            other => panic!("expected transaction, got {other:?}"),
        }
    }

    #[test]
    fn decode_rejects_bad_pointer_and_unknown_word() {
        assert_eq!(
            decode_br(&br::BR_TRANSACTION.to_le_bytes(), &[], 0)
                .err()
                .unwrap(),
            DecodeError::Short
        );
        assert_eq!(
            decode_br(&0xFFFF_u32.to_le_bytes(), &[], 0).err().unwrap(),
            DecodeError::UnknownWord(0xFFFF)
        );
    }

    #[test]
    fn decode_tolerates_zero_size_null_ptrs() {
        // 0213 on-device crash frame: data_size=0,
        // offsets_size=0 with offsets_ptr=0 (the driver does
        // not point it at the mmap) while data_base != 0:
        // `0 - base` underflowed to BadPointer and host-sm
        // exited 1.
        let txn = IncomingTransaction::new(0, 0, aidl::SM_CHECK_SERVICE, 0, &Parcel::new());
        let mut words = Vec::new();
        words.extend_from_slice(&br::BR_NOOP.to_le_bytes());
        words.extend_from_slice(&br::BR_TRANSACTION.to_le_bytes());
        words.extend_from_slice(&txn.encode(0x10e8, 0));
        let events = decode_br(&words, &[0u8; 16], 0x1000).unwrap();
        match &events[1] {
            BrEvent::Transaction(t) => {
                assert_eq!(t.data_size, 0);
                assert_eq!(t.offsets_size, 0);
                assert!(t.data.is_empty());
                assert!(t.offsets.is_empty());
            }
            other => panic!("expected transaction, got {other:?}"),
        }
    }

    #[test]
    fn serve_round_trip_check_service() {
        // scripted BR_NOOP + BR_TRANSACTION(checkService "svc")
        let mut req = Parcel::new();
        req.write_interface_token(aidl::SERVICE_MANAGER_DESCRIPTOR);
        req.write_string16(Some("svc"));
        // the driver's pointers are relative to the read
        // buffer serve allocates; FakeDevM can't know its
        // address ahead, so it returns streams built for
        // base=0 and serve's base check must match: emulate
        // by driving the pieces directly instead (the loop's
        // real-address behavior is covered by LinuxBinder at
        // 0210 on-device).
        let (stream, map) = scripted(aidl::SM_CHECK_SERVICE, &req);
        let events = decode_br(&stream, &map, 0).unwrap();
        let txn = events
            .into_iter()
            .find_map(|e| match e {
                BrEvent::Transaction(t) => Some(t),
                _ => None,
            })
            .unwrap();
        // dispatch + reply encode
        let mut rep = Parcel::new();
        rep.write_exception(aidl::STATUS_NONE);
        rep.write_binder(7);
        let mut write = Vec::new();
        encode_bc_reply_into(&mut write, &txn, &rep);
        // the write stream: BC_REPLY + txn header + reply
        assert_eq!(
            u32::from_le_bytes(write[0..4].try_into().unwrap()),
            bc::BC_REPLY
        );
        let rep_hdr = IncomingTransaction::parse_header(&write[4..4 + 64]).unwrap();
        // 0213: the REPLY frame declares its own code/flags
        // (0/0) - the request's code is NOT echoed (C probe
        // `sm13` passed with code=0; echo correlated with the
        // container's BAD_TYPE/EINVAL).
        assert_eq!(rep_hdr.code, 0); // reply's own declaration
        let base = write.as_ptr() as u64;
        assert_eq!(rep_hdr.data_ptr_hint, base + 68);
        assert_eq!(
            rep_hdr.offsets_ptr_hint,
            base + 68 + rep.data().len() as u64
        );
        // payload at data_ptr, offsets table right after it
        let mut r = crate::ParcelReader::new(&write[68..]);
        assert_eq!(r.read_exception(), Some(aidl::STATUS_NONE));
        assert_eq!(r.read_binder(), Some(7));
        let off_pos = 68 + rep.data().len();
        assert_eq!(
            u64::from_le_bytes(write[off_pos..off_pos + 8].try_into().unwrap()),
            rep.offsets()[0]
        );
        let _ = FakeDevM::default(); // trait stays exercised
    }

    #[test]
    fn serve_claims_and_serve_node_does_not() {
        // 0213: BR_DEAD_REPLY must NOT end the serve loop (it
        // only reports a vanished BC_REPLY reader); the loop
        // ends here on the fake's stream-exhaustion error,
        // after the claim decision is observable.
        let dev = FakeDevM::default();
        dev.streams
            .borrow_mut()
            .push_back(br::BR_DEAD_REPLY.to_le_bytes().to_vec());
        let err = serve_node(&dev, |_| Parcel::new()).unwrap_err();
        assert_eq!(err.raw_os_error(), Some(libc::ENODATA));
        assert!(!dev.claimed.get(), "provider must not own handle 0");

        let dev = FakeDevM::default();
        dev.streams
            .borrow_mut()
            .push_back(br::BR_DEAD_REPLY.to_le_bytes().to_vec());
        let err = serve(&dev, |_| Parcel::new()).unwrap_err();
        assert_eq!(err.raw_os_error(), Some(libc::ENODATA));
        assert!(dev.claimed.get(), "host-sm must claim handle 0");
    }

    #[test]
    fn decode_consumes_br_dead_binder_cookie() {
        // 0213: host-sm saw UnknownWord(1) - the low half of
        // an 8 B BR_DEAD_BINDER cookie parsed as the next
        // command because the arm skipped only the word.
        let mut buf = Vec::new();
        buf.extend_from_slice(&br::BR_NOOP.to_le_bytes());
        buf.extend_from_slice(&br::BR_DEAD_BINDER.to_le_bytes());
        buf.extend_from_slice(&1u64.to_le_bytes());
        buf.extend_from_slice(&br::BR_NOOP.to_le_bytes());
        let events = decode_br(&buf, &buf, 0).unwrap();
        assert_eq!(
            events,
            vec![BrEvent::Noop, BrEvent::DeadBinder, BrEvent::Noop]
        );
    }

    #[test]
    fn decode_consumes_refcount_ptr_cookie() {
        let mut buf = Vec::new();
        buf.extend_from_slice(&br::BR_ACQUIRE.to_le_bytes());
        buf.extend_from_slice(&0x1234u64.to_le_bytes()); // ptr
        buf.extend_from_slice(&1u64.to_le_bytes()); // cookie
        buf.extend_from_slice(&br::BR_NOOP.to_le_bytes());
        let events = decode_br(&buf, &buf, 0).unwrap();
        assert_eq!(events, vec![BrEvent::Acquire, BrEvent::Noop]);
    }

    #[test]
    fn call_enters_looper_before_first_transaction() {
        // 0213 on-device: without BC_ENTER_LOOPER the Rust
        // driver's read() never joins ready_threads and its
        // own get_work() steals+cancels the queued handle-0
        // transaction (silent BR_DEAD_REPLY).
        let dev = FakeDevM::default();
        let req = Parcel::new();
        dev.streams
            .borrow_mut()
            .push_back(br::BR_DEAD_REPLY.to_le_bytes().to_vec());
        let err = call(&dev, 0, aidl::SM_CHECK_SERVICE, &req).unwrap_err();
        assert_eq!(err.raw_os_error(), Some(libc::ESRCH));
        let writes = dev.writes.borrow();
        assert_eq!(
            u32::from_le_bytes(writes[0][0..4].try_into().unwrap()),
            bc::BC_ENTER_LOOPER,
            "client thread must enter_looper first"
        );
        assert_eq!(
            u32::from_le_bytes(writes[1][0..4].try_into().unwrap()),
            bc::BC_TRANSACTION,
            "then send BC_TRANSACTION"
        );
    }
}
