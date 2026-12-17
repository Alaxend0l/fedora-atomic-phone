// SPDX-License-Identifier: AGPL-3.0-or-later
//! 0158 plan (ADR 0007): hand-rolled binder wire codec - the
//! "truest Asahi parallel" option from
//! `evidence/research/20261214-0158-host-aidl-protocol-grounding.md`.
//!
//! Pure std, no AOSP crates: `BINDER_WRITE_READ` ioctl framing
//! (`binder_write_read`), `BC_*`/`BR_*` command words computed
//! with the kernel `_IO`/`_IOWR` macro formula (uapi
//! `linux/binder.h`, Android 13 era - the same numbers the
//! archived 0015 libbinder patch speaks), and the AIDL
//! `Parcel` primitive framing (little-endian, 4/8-byte
//! alignment, UTF-16 strings with NUL terminator).
//!
//! Unit tests are hermetic (no /dev/binder, no network).

pub mod serve;

/// Kernel `_IO(_type, _nr)` encoding.
pub const fn io(type_: u32, nr: u32) -> u32 {
    nr | (type_ << 8)
}

/// Kernel `_IOW(_type, _nr, size)`.
pub const fn iow(type_: u32, nr: u32, size: u32) -> u32 {
    (1 << 30) | (size << 16) | (type_ << 8) | nr
}

/// Kernel `_IOR(_type, _nr, size)`.
pub const fn ior(type_: u32, nr: u32, size: u32) -> u32 {
    (2 << 30) | (size << 16) | (type_ << 8) | nr
}

/// Kernel `_IOWR(_type, _nr, size)`.
pub const fn iowr(type_: u32, nr: u32, size: u32) -> u32 {
    (3 << 30) | (size << 16) | (type_ << 8) | nr
}

pub mod driver {
    //! binder driver ioctls + `binder_write_read` layout.
    //! `sizeof(binder_write_read)` = 6 x u64 = 48 on aarch64.
    pub const BINDER_WRITE_READ: u32 = super::iowr(b'b' as u32, 1, 48);
    pub const BINDER_SET_CONTEXT_MGR_EXT: u32 = super::iowr(b'b' as u32, 13, 16); // flat_binder_object
    pub const BINDER_SET_CONTEXT_MGR: u32 = super::io(b'b' as u32, 7);
    pub const BINDER_THREAD_EXIT: u32 = super::io(b'b' as u32, 8);
    pub const BINDER_VERSION: u32 = super::ior(b'b' as u32, 9, 4);

    /// `struct binder_write_read` (uapi): the `BINDER_WRITE_READ`
    /// ioctl argument. 6 x u64 = 48 B on aarch64/x86_64, which
    /// is the size baked into `BINDER_WRITE_READ`.
    #[repr(C)]
    #[derive(Default, Debug)]
    pub struct BinderWriteRead {
        pub write_size: u64,
        pub write_consumed: u64,
        pub write_buffer: u64, // binder_uintptr_t
        pub read_size: u64,
        pub read_consumed: u64,
        pub read_buffer: u64, // binder_uintptr_t
    }
}

pub mod bc {
    //! Outgoing command words (uapi enum, `_IO('c', n)` family;
    //! `sizeof(binder_transaction_data)` = 64 on aarch64,
    //! `sizeof(binder_uintptr_t)` = 8).
    pub const BC_TRANSACTION: u32 = super::iowr(b'c' as u32, 0, 64);
    pub const BC_REPLY: u32 = super::iowr(b'c' as u32, 1, 64);
    pub const BC_FREE_BUFFER: u32 = super::io(b'c' as u32, 3);
    pub const BC_INCREFS: u32 = super::io(b'c' as u32, 4);
    pub const BC_ACQUIRE: u32 = super::io(b'c' as u32, 5);
    pub const BC_RELEASE: u32 = super::io(b'c' as u32, 6);
    pub const BC_DECREFS: u32 = super::io(b'c' as u32, 7);
    pub const BC_INCREFS_DONE: u32 = super::io(b'c' as u32, 8);
    pub const BC_ACQUIRE_DONE: u32 = super::io(b'c' as u32, 9);
    pub const BC_REGISTER: u32 = super::iowr(b'c' as u32, 11, 8);
    pub const BC_REQUEST_DEATH_NOTIFICATION: u32 = super::iowr(b'c' as u32, 14, 16);
    pub const BC_CLEAR_DEATH_NOTIFICATION: u32 = super::iowr(b'c' as u32, 15, 16);
    pub const BC_DEAD_BINDER_DONE: u32 = super::io(b'c' as u32, 16);
}

pub mod br {
    //! Incoming command words (`_IO('r', n)` family, modern
    //! uapi ordering). PINNED AS ASSUMPTIONS alongside the
    //! BC_/SM/ICameraProvider codes - re-verify against the
    //! host kernel's `linux/binder.h` at 0210 (no copy of the
    //! header is in any offline tree; an earlier draft of
    //! this table used a stale Android-5-era numbering).
    pub const BR_UNDEFINED_BR_COMMAND: u32 = super::io(b'r' as u32, 0);
    pub const BR_NOOP: u32 = super::io(b'r' as u32, 1);
    pub const BR_TRANSACTION_COMPLETE: u32 = super::io(b'r' as u32, 2);
    pub const BR_INCREFS: u32 = super::io(b'r' as u32, 3);
    pub const BR_ACQUIRE: u32 = super::io(b'r' as u32, 4);
    pub const BR_RELEASE: u32 = super::io(b'r' as u32, 5);
    pub const BR_DECREFS: u32 = super::io(b'r' as u32, 6);
    pub const BR_ATTEMPT_ACQUIRE: u32 = super::io(b'r' as u32, 7); // legacy
    pub const BR_FINISHED: u32 = super::io(b'r' as u32, 8); // legacy
    pub const BR_DEAD_REPLY: u32 = super::io(b'r' as u32, 9);
    pub const BR_TRANSACTION: u32 = super::io(b'r' as u32, 10);
    pub const BR_REPLY: u32 = super::io(b'r' as u32, 11);
    pub const BR_ACQUIRE_RESULT: u32 = super::io(b'r' as u32, 12); // legacy
    pub const BR_FAILED_REPLY: u32 = super::io(b'r' as u32, 13);
    pub const BR_DEAD_BINDER: u32 = super::io(b'r' as u32, 14);
    pub const BR_CLEAR_DEATH_NOTIFICATION_DONE: u32 = super::io(b'r' as u32, 15);
    pub const BR_GET_DEBUG_INFO: u32 = super::io(b'r' as u32, 16);
}

pub mod flat {
    //! `flat_binder_object` header types/flags (uapi).
    pub const TYPE_BINDER: u32 = 0x01; // local: cookie = ptr
    pub const TYPE_HANDLE: u32 = 0x02; // remote: handle = index
    pub const TYPE_FD: u32 = 0x05; // fd: handle field = fd index
    pub const FLAG_PRIV: u32 = 0;
    pub const FLAG_WEAK: u32 = 1 << 1;
}

pub mod aidl {
    //! AIDL (aidl3, Android 13) call/reply framing constants.
    //! `BpBinder::transact(code, ...)` sends `code` in the
    //! `binder_transaction_data.code` field; the reply body
    //! starts with an int32 exception code.
    pub const FIRST_CALL_TRANSACTION: u32 = 1;
    pub const STATUS_NONE: u32 = 0; // reply: no exception
    pub const EX_TRANSACTION_FAILED: u32 = 1;
    pub const EX_SECURITY: u32 = 2;
    pub const EX_BAD_PARCELABLE: u32 = 3;
    pub const EX_ILLEGAL_ARGUMENT: u32 = 4;
    pub const EX_NULL_POINTER: u32 = 5;
    pub const EX_ILLEGAL_STATE: u32 = 6;
    pub const EX_NETWORK_MAIN_THREAD: u32 = 7;
    pub const EX_UNSUPPORTED_OPERATION: u32 = 8;
    pub const EX_SERVICE_SPECIFIC: u32 = 9;
    pub const EX_PARCELABLE: u32 = 10;

    /// `android.os.IServiceManager` (framework AIDL) method
    /// codes in declaration order (0158 grounding names
    /// addService/getService/checkService/
    /// registerForNotifications/isDeclared; the numeric
    /// order MUST be re-verified against the image's
    /// `IServiceManager.aidl` at 0210 integration - pinned
    /// as an assumption here).
    pub const SM_GET_SERVICE: u32 = FIRST_CALL_TRANSACTION; // 1
    pub const SM_ADD_SERVICE: u32 = FIRST_CALL_TRANSACTION + 1; // 2
    pub const SM_GET_DECLARED_INSTANCES: u32 = FIRST_CALL_TRANSACTION + 2; // 3
    pub const SM_CAN_SKIP_INTERNAL_SERVICE_CHECK: u32 = FIRST_CALL_TRANSACTION + 3; // 4
    pub const SM_REGISTER_FOR_NOTIFICATIONS: u32 = FIRST_CALL_TRANSACTION + 4; // 5
    pub const SM_UNREGISTER_FOR_NOTIFICATIONS: u32 = FIRST_CALL_TRANSACTION + 5; // 6
    pub const SM_IS_DECLARED: u32 = FIRST_CALL_TRANSACTION + 6; // 7
    pub const SM_GET_INTERFACE_DEBUG: u32 = FIRST_CALL_TRANSACTION + 7; // 8
    pub const SM_CHECK_SERVICE: u32 = FIRST_CALL_TRANSACTION + 8; // 9 -
                                                                  // NOT in the 0158 decoded list; the 0015 `queryHostService`
                                                                  // path calls checkService, so its real code MUST be
                                                                  // re-verified against the image's .aidl at 0210.

    pub const SERVICE_MANAGER_DESCRIPTOR: &str = "android.os.IServiceManager";
    pub const CAMERA_PROVIDER_DESCRIPTOR: &str = "android.hardware.camera.provider.ICameraProvider";

    /// `ICameraProvider` method codes in declaration order
    /// (0158 decoded surface: setCallback, getCameraIdList,
    /// getCameraDeviceInterface, getVendorTags,
    /// notifyDeviceStateChange, getConcurrentCameraIds,
    /// dumpState, close; verification-pinned at 0210 like
    /// the SM codes).
    pub const CP_SET_CALLBACK: u32 = FIRST_CALL_TRANSACTION; // 1
    pub const CP_GET_CAMERA_ID_LIST: u32 = FIRST_CALL_TRANSACTION + 1; // 2
    pub const CP_GET_CAMERA_DEVICE_INTERFACE: u32 = FIRST_CALL_TRANSACTION + 2; // 3
    pub const CP_GET_VENDOR_TAGS: u32 = FIRST_CALL_TRANSACTION + 3; // 4
    pub const CP_NOTIFY_DEVICE_STATE_CHANGE: u32 = FIRST_CALL_TRANSACTION + 4; // 5
    pub const CP_GET_CONCURRENT_CAMERA_IDS: u32 = FIRST_CALL_TRANSACTION + 5; // 6
    pub const CP_DUMP_STATE: u32 = FIRST_CALL_TRANSACTION + 6; // 7
    pub const CP_CLOSE: u32 = FIRST_CALL_TRANSACTION + 7; // 8

    /// `ICameraDevice` method codes in declaration order,
    /// read off the archived 0158 surface
    /// (`20261214-0158-host-aidl-surface/ICameraDevice.aidl`):
    /// getCameraCharacteristics, getPhysicalCameraCharacteristics,
    /// getResourceCost, isStreamCombinationSupported, open,
    /// openInjectionSession, setTorchMode,
    /// turnOnTorchWithStrengthLevel, getTorchStrengthLevel
    /// (interface ends after #9 - no close/dumpState on the
    /// AIDL ICameraDevice; `close` lives on
    /// `ICameraDeviceSession`).
    pub const CD_GET_CAMERA_CHARACTERISTICS: u32 = FIRST_CALL_TRANSACTION; // 1
    pub const CD_GET_PHYSICAL_CAMERA_CHARACTERISTICS: u32 = FIRST_CALL_TRANSACTION + 1; // 2
    pub const CD_GET_RESOURCE_COST: u32 = FIRST_CALL_TRANSACTION + 2; // 3
    pub const CD_IS_STREAM_COMBINATION_SUPPORTED: u32 = FIRST_CALL_TRANSACTION + 3; // 4
    pub const CD_OPEN: u32 = FIRST_CALL_TRANSACTION + 4; // 5
    pub const CD_OPEN_INJECTION_SESSION: u32 = FIRST_CALL_TRANSACTION + 5; // 6
    pub const CD_SET_TORCH_MODE: u32 = FIRST_CALL_TRANSACTION + 6; // 7
    pub const CD_TURN_ON_TORCH_WITH_STRENGTH_LEVEL: u32 = FIRST_CALL_TRANSACTION + 7; // 8
    pub const CD_GET_TORCH_STRENGTH_LEVEL: u32 = FIRST_CALL_TRANSACTION + 8; // 9

    pub const CAMERA_DEVICE_DESCRIPTOR: &str = "android.hardware.camera.provider.ICameraDevice";

    /// `android.hardware.camera.device.ICameraDeviceSession`
    /// method codes in declaration order, read off the archived
    /// 0158 surface (`ICameraDeviceSession.aidl`: close,
    /// configureStreams, constructDefaultRequestSettings, flush,
    /// getCaptureRequestMetadataQueue, getCaptureResultMetadata-
    /// Queue, isReconfigurationRequired, processCaptureRequest,
    /// signalStreamFlush, switchToOffline, repeatingRequestEnd -
    /// 11 methods, no dumpState). PINNED AS ASSUMPTION like the
    /// other code tables: re-verify on-device at 0213.
    pub const CS_CLOSE: u32 = FIRST_CALL_TRANSACTION; // 1
    pub const CS_CONFIGURE_STREAMS: u32 = FIRST_CALL_TRANSACTION + 1; // 2
    pub const CS_CONSTRUCT_DEFAULT_REQUEST_SETTINGS: u32 = FIRST_CALL_TRANSACTION + 2; // 3
    pub const CS_FLUSH: u32 = FIRST_CALL_TRANSACTION + 3; // 4
    pub const CS_GET_CAPTURE_REQUEST_METADATA_QUEUE: u32 = FIRST_CALL_TRANSACTION + 4; // 5
    pub const CS_GET_CAPTURE_RESULT_METADATA_QUEUE: u32 = FIRST_CALL_TRANSACTION + 5; // 6
    pub const CS_IS_RECONFIGURATION_REQUIRED: u32 = FIRST_CALL_TRANSACTION + 6; // 7
    pub const CS_PROCESS_CAPTURE_REQUEST: u32 = FIRST_CALL_TRANSACTION + 7; // 8
    pub const CS_SIGNAL_STREAM_FLUSH: u32 = FIRST_CALL_TRANSACTION + 8; // 9 oneway
    pub const CS_SWITCH_TO_OFFLINE: u32 = FIRST_CALL_TRANSACTION + 9; // 10
    pub const CS_REPEATING_REQUEST_END: u32 = FIRST_CALL_TRANSACTION + 10; // 11

    /// `android.hardware.camera.device.ICameraDeviceCallback`
    /// method codes in declaration order (archived surface:
    /// notify, processCaptureResult, requestStreamBuffers,
    /// returnStreamBuffers - 4 methods). PINNED ASSUMPTION as
    /// above.
    pub const CC_NOTIFY: u32 = FIRST_CALL_TRANSACTION; // 1
    pub const CC_PROCESS_CAPTURE_RESULT: u32 = FIRST_CALL_TRANSACTION + 1; // 2
    pub const CC_REQUEST_STREAM_BUFFERS: u32 = FIRST_CALL_TRANSACTION + 2; // 3
    pub const CC_RETURN_STREAM_BUFFERS: u32 = FIRST_CALL_TRANSACTION + 3; // 4

    pub const CAMERA_DEVICE_SESSION_DESCRIPTOR: &str =
        "android.hardware.camera.device.ICameraDeviceSession";
    pub const CAMERA_DEVICE_CALLBACK_DESCRIPTOR: &str =
        "android.hardware.camera.device.ICameraDeviceCallback";
}

/// AIDL `Parcel` buffer: little-endian scalars, 4-byte
/// alignment for int32/string-length and 8-byte for int64/
/// binder objects, UTF-16 strings NUL-terminated, object
/// offsets appended after the data section.
#[derive(Default, Debug)]
pub struct Parcel {
    data: Vec<u8>,
    offsets: Vec<u64>, // byte positions of flat_binder_objects
}

impl Parcel {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    pub fn offsets(&self) -> &[u64] {
        &self.offsets
    }

    fn align(&mut self, to: usize) {
        let pad = (to - (self.data.len() % to)) % to;
        self.data.resize(self.data.len() + pad, 0);
    }

    pub fn write_int32(&mut self, v: i32) {
        self.align(4);
        self.data.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_int64(&mut self, v: i64) {
        self.align(8);
        self.data.extend_from_slice(&v.to_le_bytes());
    }

    /// AIDL Java/Kotlin String: int32 length (in UTF-16 code
    /// units, -1 for null) then UTF-16LE units + NUL.
    pub fn write_string16(&mut self, s: Option<&str>) {
        match s {
            None => self.write_int32(-1),
            Some(s) => {
                let units: Vec<u16> = s.encode_utf16().chain(std::iter::once(0)).collect();
                self.write_int32(units.len() as i32 - 1);
                self.align(2);
                for u in units {
                    self.data.extend_from_slice(&u.to_le_bytes());
                }
            }
        }
    }

    /// `IInterface::writeInterfaceToken`: the interface
    /// descriptor string at the head of every AIDL
    /// transaction body (the 0015 `BpBinder` path writes
    /// this before any arguments).
    pub fn write_interface_token(&mut self, descriptor: &str) {
        self.write_string16(Some(descriptor));
    }

    /// AIDL reply header: int32 exception code
    /// (`aidl::STATUS_NONE` for success) before the return
    /// values.
    pub fn write_exception(&mut self, code: u32) {
        self.write_int32(code as i32);
    }

    /// AIDL reply: `String[]` (`getCameraIdList`) - int32
    /// length then each string.
    pub fn write_string_list(&mut self, items: &[&str]) {
        self.write_int32(items.len() as i32);
        for s in items {
            self.write_string16(Some(s));
        }
    }

    /// `byte[]` (AIDL `in parcelable`/raw blobs, e.g. the
    /// `CameraMetadata` container): int32 length then raw
    /// bytes, no extra alignment.
    pub fn write_byte_array(&mut self, bytes: &[u8]) {
        self.write_int32(bytes.len() as i32);
        self.data.extend_from_slice(bytes);
    }

    /// `CameraMetadata` AIDL parcelable: its generated
    /// `writeToParcel` body is exactly one `byte[]` (the flat
    /// `camera_metadata_t` buffer), so this is `write_byte_array`
    /// under a domain name.
    pub fn write_camera_metadata(&mut self, buf: &[u8]) {
        self.write_byte_array(buf);
    }

    /// `flat_binder_object` (uapi, 24 B on 64-bit: `type`+
    /// `flags`+`cookie` u64+`ref_count`+pad, 8-byte aligned):
    /// for `TYPE_HANDLE` the remote index sits in the cookie's
    /// low half. (Supersedes the 0210-era 32-byte draft that
    /// split the union into 4+4 words - the aarch64 uapi struct
    /// is 24 B; the 0213 on-device cross-check pins this like
    /// every other wire constant here.)
    pub fn write_binder(&mut self, handle: u32) {
        self.align(8);
        self.offsets.push(self.data.len() as u64);
        self.data
            .extend_from_slice(&flat::TYPE_HANDLE.to_le_bytes());
        self.data.extend_from_slice(&flat::FLAG_PRIV.to_le_bytes());
        self.data.extend_from_slice(&(handle as u64).to_le_bytes()); // cookie low half
        self.data.extend_from_slice(&0u32.to_le_bytes()); // ref_count
        self.data.extend_from_slice(&0u32.to_le_bytes()); // tail pad
    }

    /// Local `flat_binder_object` (`TYPE_BINDER`, `cookie` =
    /// the server-side pointer libbinder keys on): the driver
    /// replaces it with a `TYPE_HANDLE` in the receiver's
    /// namespace and sends the server `BR_ACQUIRE`/`BR_INCREFS`
    /// with the same cookie - the robust identity when the
    /// creation-order `target_handle` assumption (0212) fails.
    /// `cookie` must stay valid for the object's lifetime;
    /// ref-count bookkeeping (BR_*_DONE replies) is 0158 step-4
    /// scope.
    pub fn write_binder_local(&mut self, cookie: u64) {
        self.align(8);
        self.offsets.push(self.data.len() as u64);
        self.data
            .extend_from_slice(&flat::TYPE_BINDER.to_le_bytes());
        self.data.extend_from_slice(&flat::FLAG_PRIV.to_le_bytes());
        // `struct binder_object_header` (type+flags) is followed
        // by ONE 8-byte `cookie` member for every type: for
        // TYPE_BINDER it is the local pointer, for TYPE_HANDLE
        // the 32-bit index sits in its low half (`write_binder`)
        // and for TYPE_FD the fd number does (`write_fd`).
        self.data.extend_from_slice(&cookie.to_le_bytes());
        self.data.extend_from_slice(&0u32.to_le_bytes()); // ref_count
        self.data.extend_from_slice(&0u32.to_le_bytes()); // tail pad
    }

    /// `BINDER_TYPE_FD` object: the `cookie` low half carries
    /// THIS process's fd number; the driver installs a dup'd fd
    /// in the receiver and rewrites the word (`ParcelFileDescriptor`
    /// parcelable = one int32 fd index, which is this same value
    /// post-translation). Needed for `MQDescriptor` (step 4's
    /// capture request/result metadata queues) and
    /// `StreamBuffer`.
    pub fn write_fd(&mut self, fd: i32) {
        self.align(8);
        self.offsets.push(self.data.len() as u64);
        self.data.extend_from_slice(&flat::TYPE_FD.to_le_bytes());
        self.data.extend_from_slice(&flat::FLAG_PRIV.to_le_bytes());
        self.data.extend_from_slice(&(fd as u64).to_le_bytes()); // cookie low half
        self.data.extend_from_slice(&0u32.to_le_bytes()); // ref_count
        self.data.extend_from_slice(&0u32.to_le_bytes()); // tail pad
    }

    /// Raw pre-encoded AIDL body bytes appended as-is (used to
    /// splice already-grounded parcelable encodings, e.g. a
    /// `NotifyMsg[]` array body, without re-deriving their
    /// field lists - alignment is the caller's contract).
    pub fn append_raw(&mut self, bytes: &[u8]) {
        self.data.extend_from_slice(bytes);
    }

    // --- read side -------------------------------------------------
    // (see `ParcelReader`, a top-level type: items may not nest
    // inside `impl` blocks)
}

/// One decoded `flat_binder_object` (which union arm is live
/// depends on `hdr.type`).
#[derive(Debug, PartialEq, Eq)]
pub enum BinderObject {
    /// local object: `cookie` is the emitting server's key
    Binder(u64),
    /// remote handle index in the receiver's namespace
    Handle(u32),
    /// translated file descriptor
    Fd(i32),
}

/// Sequential cursor over a written `Parcel` buffer.
pub struct ParcelReader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> ParcelReader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }
    fn align(&mut self, to: usize) {
        self.pos += (to - (self.pos % to)) % to;
    }
    /// Advance `n` bytes (bounded).
    pub fn skip(&mut self, n: usize) -> Option<()> {
        let end = self.pos.checked_add(n)?;
        if end > self.buf.len() {
            return None;
        }
        self.pos = end;
        Some(())
    }
    pub fn read_int32(&mut self) -> Option<i32> {
        self.align(4);
        let v = self.buf.get(self.pos..self.pos + 4)?.try_into().ok()?;
        self.pos += 4;
        Some(i32::from_le_bytes(v))
    }
    pub fn read_int64(&mut self) -> Option<i64> {
        self.align(8);
        let v = self.buf.get(self.pos..self.pos + 8)?.try_into().ok()?;
        self.pos += 8;
        Some(i64::from_le_bytes(v))
    }
    pub fn read_string16(&mut self) -> Option<Option<String>> {
        let len = self.read_int32()?;
        if len < 0 {
            return Some(None);
        }
        self.align(2);
        let end = self.pos + (len as usize) * 2;
        // the write side stores len+1 units (NUL-terminated);
        // consume len units for the value + the 2-byte NUL so
        // the cursor lands on the next field.
        let nul_end = end.checked_add(2)?;
        if self.buf.get(end..nul_end) != Some([0, 0].as_slice()) {
            return None; // missing/invalid NUL terminator
        }
        let units: Vec<u16> = (self.pos..end)
            .step_by(2)
            .map(|i| u16::from_le_bytes([self.buf[i], self.buf[i + 1]]))
            .collect();
        self.pos = nul_end;
        Some(String::from_utf16(&units).ok())
    }
    /// AIDL transaction body head: the interface descriptor
    /// token (verify it matches the expected service).
    pub fn read_interface_token(&mut self) -> Option<String> {
        self.read_string16().flatten()
    }
    /// AIDL reply head: int32 exception code.
    pub fn read_exception(&mut self) -> Option<u32> {
        Some(self.read_int32()? as u32)
    }
    /// AIDL reply: `String[]`.
    pub fn read_string_list(&mut self) -> Option<Vec<String>> {
        let n = self.read_int32()?;
        if n < 0 {
            return Some(Vec::new());
        }
        let mut out = Vec::with_capacity(n as usize);
        for _ in 0..n {
            out.push(self.read_string16()??);
        }
        Some(out)
    }
    /// `byte[]` reply value: int32 length then raw bytes.
    pub fn read_byte_array(&mut self) -> Option<Vec<u8>> {
        let n = self.read_int32()?;
        if n < 0 {
            return Some(Vec::new());
        }
        let end = self.pos.checked_add(n as usize)?;
        let out = self.buf.get(self.pos..end)?.to_vec();
        self.pos = end;
        Some(out)
    }
    /// A `flat_binder_object` in one of the three wire forms the
    /// driver emits/accepts (offset-table entry consumed by
    /// `skip`-style traversal): the typed view step 4 needs -
    /// session/callback objects arrive as `Handle`, MQDescriptor
    /// and StreamBuffer fds as `Fd`, and a locally-created
    /// object bouncing back (e.g. in `switchToOffline` replies)
    /// as `Binder(cookie)`.
    pub fn read_binder_object(&mut self) -> Option<BinderObject> {
        self.align(8);
        let type_ = u32::from_le_bytes(self.buf.get(self.pos..self.pos + 4)?.try_into().ok()?);
        self.pos += 4; // type
        self.pos += 4; // flags
        let union = u32::from_le_bytes(self.buf.get(self.pos..self.pos + 4)?.try_into().ok()?);
        let cookie = u64::from_le_bytes(self.buf.get(self.pos..self.pos + 8)?.try_into().ok()?);
        self.pos += 8; // cookie (handle/fd/binder low half + high half)
        self.pos += 4; // ref_count
        self.pos += 4; // tail pad
        match type_ {
            flat::TYPE_BINDER => Some(BinderObject::Binder(cookie)),
            flat::TYPE_HANDLE => Some(BinderObject::Handle(union)),
            flat::TYPE_FD => Some(BinderObject::Fd(union as i32)),
            _ => None,
        }
    }

    /// `flat_binder_object` (uapi 24 B) as a remote handle:
    /// type, flags, cookie low half, ref_count+pad. Rejects
    /// `TYPE_BINDER` (a local object the driver would have
    /// translated) - the caller would need to issue
    /// BC_ACQUIRE, out of scope for the MVP.
    pub fn read_binder(&mut self) -> Option<u32> {
        self.align(8);
        let type_ = u32::from_le_bytes(self.buf.get(self.pos..self.pos + 4)?.try_into().ok()?);
        if type_ != flat::TYPE_HANDLE {
            return None;
        }
        self.pos += 4; // type
        self.pos += 4; // flags
        let handle = u32::from_le_bytes(self.buf.get(self.pos..self.pos + 4)?.try_into().ok()?);
        self.pos += 8; // cookie low half (handle) + high half
        self.pos += 4; // ref_count
        self.pos += 4; // tail pad
        Some(handle)
    }
}

/// Parsed `binder_transaction_data` header (uapi layout on
/// aarch64: `binder_uintptr_t` = u64, struct = 64 B) - the
/// BR_TRANSACTION / BR_REPLY frame the driver writes around
/// the Parcel buffer.
#[derive(Debug, PartialEq)]
pub struct IncomingTransaction {
    pub target_handle: u32,
    pub cookie: u64,
    pub code: u32,
    pub flags: u32,
    pub sender_pid: i32,
    pub sender_euid: i32,
    pub data_size: usize,
    pub offsets_size: usize,
    pub data: Vec<u8>,
    pub offsets: Vec<u64>,
    /// Raw `data.ptr`/`offsets.ptr` values from the frame
    /// (absolute addresses in the reader's buffer) - kept so
    /// `serve`'s decoder can validate/recompute offsets and
    /// tests can assert the round-trip.
    pub data_ptr_hint: u64,
    pub offsets_ptr_hint: u64,
}

impl IncomingTransaction {
    /// Parse just the 64-byte `binder_transaction_data`
    /// header (raw `data.ptr`/`offsets.ptr` kept as hints,
    /// `data`/`offsets` empty). `serve`'s decoder fills the
    /// payloads with base-relative slices of its read buffer.
    pub fn parse_header(frame: &[u8]) -> Option<Self> {
        let mut r = ParcelReader::new(frame);
        let target_handle = r.read_int32()? as u32;
        r.read_int32()?; // target_descendant (pad for the u64)
        let cookie = r.read_int64()? as u64;
        let code = r.read_int32()? as u32;
        let flags = r.read_int32()? as u32;
        let sender_pid = r.read_int32()?;
        let sender_euid = r.read_int32()?;
        let data_size = r.read_int64()? as usize;
        let offsets_size = r.read_int64()? as usize;
        let data_ptr_hint = r.read_int64()? as u64;
        let offsets_ptr_hint = r.read_int64()? as u64;
        Some(Self {
            target_handle,
            cookie,
            code,
            flags,
            sender_pid,
            sender_euid,
            data_size,
            offsets_size,
            data: Vec::new(),
            offsets: Vec::new(),
            data_ptr_hint,
            offsets_ptr_hint,
        })
    }

    /// Parse one `binder_transaction_data` from a self-
    /// referential buffer (pointers are offsets into `buf`) -
    /// the shape the round-trip tests use.
    pub fn parse(buf: &[u8]) -> Option<Self> {
        let h = Self::parse_header(buf)?;
        let data = buf
            .get(h.data_ptr_hint as usize..h.data_ptr_hint as usize + h.data_size)?
            .to_vec();
        let mut or_ = ParcelReader::new(
            buf.get(h.offsets_ptr_hint as usize..h.offsets_ptr_hint as usize + h.offsets_size)?,
        );
        let mut offsets = Vec::with_capacity(h.offsets_size / 8);
        for _ in 0..h.offsets_size / 8 {
            offsets.push(or_.read_int64()? as u64);
        }
        Some(Self { offsets, data, ..h })
    }

    /// Serialize one `binder_transaction_data` (for
    /// BC_TRANSACTION/BC_REPLY) referencing a written Parcel.
    pub fn new(target_handle: u32, cookie: u64, code: u32, flags: u32, p: &Parcel) -> Self {
        Self {
            target_handle,
            cookie,
            code,
            flags,
            sender_pid: 0, // driver fills on incoming
            sender_euid: 0,
            data_size: p.data().len(),
            offsets_size: p.offsets().len() * 8,
            data: p.data().to_vec(),
            offsets: p.offsets().to_vec(),
            data_ptr_hint: 0,
            offsets_ptr_hint: 0,
        }
    }

    /// Encode the header for a `BC_REPLY`: echoes the
    /// incoming frame's `cookie`/`target_handle` (the driver
    /// routes the reply back to the caller) with pointers
    /// into the caller's live write buffer.
    pub fn encode_for_reply(&self, data_ptr: u64, offsets_ptr: u64) -> Vec<u8> {
        self.encode(data_ptr, offsets_ptr)
    }

    /// Write the 64-byte struct (data/offsets pointers are
    /// `binder_uintptr_t` = the buffer's address; for our
    /// ioctl payload the driver reads it back, so the
    /// round-trip test uses a self-consistent dummy).
    pub fn encode(&self, data_ptr: u64, offsets_ptr: u64) -> Vec<u8> {
        let mut out = Vec::with_capacity(64);
        let mut w = Parcel::new();
        w.write_int32(self.target_handle as i32);
        w.write_int32(0); // descendant pad
        w.write_int64(self.cookie as i64);
        w.write_int32(self.code as i32);
        w.write_int32(self.flags as i32);
        w.write_int32(self.sender_pid);
        w.write_int32(self.sender_euid);
        w.write_int64(self.data_size as i64);
        w.write_int64(self.offsets_size as i64);
        w.write_int64(data_ptr as i64);
        w.write_int64(offsets_ptr as i64);
        out.extend_from_slice(w.data());
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ioctl_words_match_uapi_formula() {
        // _IO('c', 3) = 'c'<<8 | 3
        assert_eq!(bc::BC_FREE_BUFFER, 0x0000_6303);
        // _IOWR('c', 0, 64) = 3<<30 | 64<<16 | 'c'<<8
        assert_eq!(bc::BC_TRANSACTION, 0xc040_6300);
        // _IOWR('b', 1, 48) = 3<<30 | 48<<16 | 'b'<<8 | 1
        assert_eq!(driver::BINDER_WRITE_READ, 0xc030_6201);
        // _IO('r', 9)
        assert_eq!(br::BR_DEAD_REPLY, 0x0000_7209);
    }

    #[test]
    fn parcel_alignment_and_framing() {
        let mut p = Parcel::new();
        p.write_int32(7); // 0..4
        p.write_string16(Some("ab")); // len=2 (excl NUL): 4..8, units 8..14
        p.write_int64(-1); // aligned to 16: 16..24
        assert_eq!(&p.data()[0..4], &7i32.to_le_bytes());
        assert_eq!(&p.data()[4..8], &2i32.to_le_bytes());
        assert_eq!(&p.data()[8..14], b"a\0b\0\0\0");
        assert_eq!(&p.data()[16..24], &(-1i64).to_le_bytes());

        let mut r = ParcelReader::new(p.data());
        assert_eq!(r.read_int32(), Some(7));
        assert_eq!(r.read_string16(), Some(Some("ab".into())));
        assert_eq!(r.read_int64(), Some(-1));
    }

    #[test]
    fn parcel_null_string() {
        let mut p = Parcel::new();
        p.write_string16(None);
        let mut r = ParcelReader::new(p.data());
        assert_eq!(r.read_string16(), Some(None));
    }

    #[test]
    fn parcel_binder_object_records_offset() {
        let mut p = Parcel::new();
        p.write_int32(1); // 0..4
        p.write_binder(5); // aligned to 8
        assert_eq!(p.offsets(), &[8]);
        assert_eq!(&p.data()[8..12], &flat::TYPE_HANDLE.to_le_bytes());
        assert_eq!(&p.data()[16..20], &5u32.to_le_bytes());
    }

    #[test]
    fn parcel_binder_local_and_fd_objects() {
        let mut p = Parcel::new();
        p.write_binder_local(0xdead_beef); // TYPE_BINDER, cookie
        p.write_fd(42); // TYPE_FD, fd index in union arm
        assert_eq!(p.offsets().len(), 2);
        assert_eq!(
            &p.data()[p.offsets()[0] as usize..][0..4],
            &flat::TYPE_BINDER.to_le_bytes()
        );
        assert_eq!(&p.data()[8..16], &0xdead_beefu64.to_le_bytes()); // ptr arm
        assert_eq!(
            &p.data()[p.offsets()[1] as usize..][0..4],
            &flat::TYPE_FD.to_le_bytes()
        );
        let mut r = ParcelReader::new(p.data());
        assert_eq!(
            r.read_binder_object(),
            Some(BinderObject::Binder(0xdead_beef))
        );
        assert_eq!(r.read_binder_object(), Some(BinderObject::Fd(42)));
        // legacy handle reader still accepts TYPE_HANDLE only
        let mut q = Parcel::new();
        q.write_binder(7);
        assert_eq!(
            ParcelReader::new(q.data()).read_binder_object(),
            Some(BinderObject::Handle(7))
        );
    }

    #[test]
    fn transaction_and_reply_framing() {
        // request: interface token + args
        let mut req = Parcel::new();
        req.write_interface_token(aidl::CAMERA_PROVIDER_DESCRIPTOR);
        req.write_int32(0); // example arg
        let mut r = ParcelReader::new(req.data());
        assert_eq!(
            r.read_interface_token().as_deref(),
            Some(aidl::CAMERA_PROVIDER_DESCRIPTOR)
        );
        assert_eq!(r.read_int32(), Some(0));

        // reply: exception STATUS_NONE + String[]
        let ids = ["device@1.0/internal/0", "device@1.0/internal/1"];
        let mut rep = Parcel::new();
        rep.write_exception(aidl::STATUS_NONE);
        rep.write_string_list(&ids);
        let mut r = ParcelReader::new(rep.data());
        assert_eq!(r.read_exception(), Some(aidl::STATUS_NONE));
        assert_eq!(
            r.read_string_list(),
            Some(ids.iter().map(|s| s.to_string()).collect())
        );
    }

    #[test]
    fn incoming_transaction_round_trip() {
        let mut p = Parcel::new();
        p.write_interface_token(aidl::SERVICE_MANAGER_DESCRIPTOR);
        p.write_string16(Some("media.camera"));
        p.write_binder(7); // offset recorded
        let txn = IncomingTransaction::new(0, 0x1234, 2, 0, &p);
        // dummy self-consistent pointers: struct(64) then
        // data then offsets, as the driver lays them out
        let buf = [
            txn.encode(64, (64 + p.data().len()) as u64),
            p.data().to_vec(),
            p.offsets().iter().flat_map(|o| o.to_le_bytes()).collect(),
        ]
        .concat();
        let got = IncomingTransaction::parse(&buf).unwrap();
        assert_eq!(got.target_handle, 0);
        assert_eq!(got.cookie, 0x1234);
        assert_eq!(got.code, 2); // SM_ADD_SERVICE
        assert_eq!(got.data_size, p.data().len());
        assert_eq!(got.offsets, p.offsets());
        let mut r = ParcelReader::new(&got.data);
        assert_eq!(
            r.read_interface_token().as_deref(),
            Some(aidl::SERVICE_MANAGER_DESCRIPTOR)
        );
        assert_eq!(r.read_string16(), Some(Some("media.camera".into())));
        assert_eq!(r.read_binder(), Some(7));
    }
}
