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
    // uapi 7.4-rc (include/uapi/linux/android/binder.h:265,266,270):
    // these are _IOW(..., __s32/flat_binder_object), NOT the legacy
    // pre-2019 _IO words - the Rust driver matches cmd exactly, so a
    // stale `_IO('b', 7)` = 0x6207 falls through to `Err(EINVAL)`
    // (0213: `BINDER_SET_CONTEXT_MGR` on the new kernel). Sizes are
    // 64-bit: __s32 = 4, struct flat_binder_object = 24.
    pub const BINDER_SET_CONTEXT_MGR: u32 = super::iow(b'b' as u32, 7, 4);
    pub const BINDER_SET_CONTEXT_MGR_EXT: u32 = super::iow(b'b' as u32, 13, 24);
    pub const BINDER_THREAD_EXIT: u32 = super::iow(b'b' as u32, 8, 4);
    pub const BINDER_VERSION: u32 = super::iowr(b'b' as u32, 9, 4);
    /// binderfs node allocation (`_IOWR('b', 1, struct
    /// binderfs_device)`; `sizeof` = 256 name + 2 x u32 = 264,
    /// uapi `linux/android/binderfs.h` = `0xc1086201`). 0213
    /// pinned the size word matters: CPython `fcntl.ioctl`
    /// passes `_IOC(..., 0x40)` (size 64 -> `0xc0406201`) and
    /// the kernel's size-exact match answers a false `EINVAL` -
    /// call through Rust/libc (or C), never the 0209 fcntl
    /// one-liner.
    pub const BINDER_CTL_ADD: u32 = super::iowr(b'b' as u32, 1, 264);

    /// `struct binderfs_device` (uapi): in/out argument of
    /// `BINDER_CTL_ADD` - the requested name, then the
    /// allocated major/minor on success.
    #[repr(C)]
    #[derive(Debug)]
    pub struct BinderfsDevice {
        pub name: [u8; 256], // BINDERFS_MAX_NAME + 1
        pub major: u32,
        pub minor: u32,
    }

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
    //! Outgoing command words (uapi 7.4-rc3 enum: every `BC_*`
    //! is `_IOW(type, nr, struct)` except the three `_IO`
    //! LOOPER words; `sizeof(binder_transaction_data)` = 64,
    //! `binder_uintptr_t`/`BC_FREE_BUFFER` = 8,
    //! `binder_ptr_cookie` = 16, `binder_pri_desc` = 8,
    //! `binder_transaction_data_sg` = 72). 0213 pinned the
    //! `_IOWR`/`_IO` lookalikes in the 0210 draft failed the
    //! driver's dir/size-exact `_IOC_DIR(cmd)` match with
    //! EINVAL on the first `BC_TRANSACTION`.
    pub const BC_TRANSACTION: u32 = super::iow(b'c' as u32, 0, 64);
    pub const BC_REPLY: u32 = super::iow(b'c' as u32, 1, 64);
    pub const BC_ACQUIRE_RESULT: u32 = super::iow(b'c' as u32, 2, 4); // legacy
    pub const BC_FREE_BUFFER: u32 = super::iow(b'c' as u32, 3, 8);
    pub const BC_INCREFS: u32 = super::iow(b'c' as u32, 4, 4);
    pub const BC_ACQUIRE: u32 = super::iow(b'c' as u32, 5, 4);
    pub const BC_RELEASE: u32 = super::iow(b'c' as u32, 6, 4);
    pub const BC_DECREFS: u32 = super::iow(b'c' as u32, 7, 4);
    pub const BC_INCREFS_DONE: u32 = super::iow(b'c' as u32, 8, 16);
    pub const BC_ACQUIRE_DONE: u32 = super::iow(b'c' as u32, 9, 16);
    pub const BC_ATTEMPT_ACQUIRE: u32 = super::iow(b'c' as u32, 10, 8); // legacy
    pub const BC_REGISTER_LOOPER: u32 = super::io(b'c' as u32, 11);
    pub const BC_ENTER_LOOPER: u32 = super::io(b'c' as u32, 12);
    pub const BC_EXIT_LOOPER: u32 = super::io(b'c' as u32, 13);
    pub const BC_REQUEST_DEATH_NOTIFICATION: u32 = super::iow(b'c' as u32, 14, 16);
    pub const BC_CLEAR_DEATH_NOTIFICATION: u32 = super::iow(b'c' as u32, 15, 16);
    pub const BC_DEAD_BINDER_DONE: u32 = super::iow(b'c' as u32, 16, 8);
    pub const BC_TRANSACTION_SG: u32 = super::iow(b'c' as u32, 17, 72);
    pub const BC_REPLY_SG: u32 = super::iow(b'c' as u32, 18, 72);
}

pub mod br {
    //! Incoming reply words (uapi 7.4-rc3: `_IO` for
    //! BR_OK/BR_DEAD_REPLY/BR_TRANSACTION_COMPLETE/BR_NOOP/
    //! BR_SPAWN_LOOPER/BR_FINISHED/BR_FAILED_REPLY/
    //! BR_FROZEN_REPLY/BR_ONEWAY_SPAM_SUSPECT/
    //! BR_TRANSACTION_PENDING_FROZEN, `_IOR(size)` for the
    //! rest: `__s32` = 4, `binder_transaction_data` = 64,
    //! `binder_ptr_cookie` = 16, `binder_uintptr_t` = 8).
    //! 0213 re-pinned the numbers against the pinned tree's
    //! header (`include/uapi/linux/android/binder.h:369-484`);
    //! the 0210 draft used a stale Android-5-era ordering
    //! (BR_NOOP 1 vs 12, BR_DEAD_REPLY 9 vs 5,
    //! BR_TRANSACTION 10 vs 2, BR_REPLY 11 vs 3). The driver
    //! emits BR_NOOP padding, BR_TRANSACTION_COMPLETE and
    //! BR_REPLY words the decoder must recognize.
    pub const BR_ERROR: u32 = super::ior(b'r' as u32, 0, 4);
    pub const BR_OK: u32 = super::io(b'r' as u32, 1);
    // uapi `_IOR('r', 2, binder_transaction_data_secctx)`:
    // 64 B binder_transaction_data + binder_uintptr_t secctx
    // = 72 B -> 0x80487202. The 7.4-rc3 Rust driver's
    // `do_work` (transaction.rs:701) only emits this word
    // when `txn_security_ctx_off.is_some()`; for our domains
    // it emits the plain BR_TRANSACTION (`_IOR('r',2,64)` =
    // 0x80407202 = 2151707138, confirmed on-device 0213).
    pub const BR_TRANSACTION_SEC_CTX: u32 = super::ior(b'r' as u32, 2, 72);
    pub const BR_TRANSACTION: u32 = super::ior(b'r' as u32, 2, 64);
    pub const BR_REPLY: u32 = super::ior(b'r' as u32, 3, 64);
    pub const BR_ACQUIRE_RESULT: u32 = super::ior(b'r' as u32, 4, 4); // legacy
    pub const BR_DEAD_REPLY: u32 = super::io(b'r' as u32, 5);
    pub const BR_TRANSACTION_COMPLETE: u32 = super::io(b'r' as u32, 6);
    pub const BR_INCREFS: u32 = super::ior(b'r' as u32, 7, 16);
    pub const BR_ACQUIRE: u32 = super::ior(b'r' as u32, 8, 16);
    pub const BR_RELEASE: u32 = super::ior(b'r' as u32, 9, 16);
    pub const BR_DECREFS: u32 = super::ior(b'r' as u32, 10, 16);
    pub const BR_ATTEMPT_ACQUIRE: u32 = super::ior(b'r' as u32, 11, 24); // legacy
    pub const BR_NOOP: u32 = super::io(b'r' as u32, 12);
    pub const BR_SPAWN_LOOPER: u32 = super::io(b'r' as u32, 13);
    pub const BR_FINISHED: u32 = super::io(b'r' as u32, 14); // legacy
    pub const BR_DEAD_BINDER: u32 = super::ior(b'r' as u32, 15, 8);
    pub const BR_CLEAR_DEATH_NOTIFICATION_DONE: u32 = super::ior(b'r' as u32, 16, 8);
    pub const BR_FAILED_REPLY: u32 = super::io(b'r' as u32, 17);
    pub const BR_FROZEN_REPLY: u32 = super::io(b'r' as u32, 18);
    pub const BR_ONEWAY_SPAM_SUSPECT: u32 = super::io(b'r' as u32, 19);
    pub const BR_TRANSACTION_PENDING_FROZEN: u32 = super::io(b'r' as u32, 20);
    pub const BR_FROZEN_BINDER: u32 = super::ior(b'r' as u32, 21, 8);
    pub const BR_CLEAR_FREEZE_NOTIFICATION_DONE: u32 = super::ior(b'r' as u32, 22, 8);
}

pub mod flat {
    //! `flat_binder_object` header types/flags (uapi
    //! `BINDER_TYPE_* = B_PACK_CHARS(c1,c2,c3,0x85)`, e.g.
    //! `0x73622a85` for 's','b','*'). On aarch64 the uapi
    //! object is 24 B: type u32, flags u32, union binder/handle
    //! u64, cookie u64. The Rust driver's offset-table walker
    //! advances by that same 24 B size. A13's strong-binder
    //! stability int32 follows the object in the Parcel; it is
    //! not a ref_count field in the uapi object.
    pub const TYPE_BINDER: u32 = 0x7362_2a85; // 's','b','*'
    pub const TYPE_WEAK_BINDER: u32 = 0x7762_2a85; // 'w','b','*'
    pub const TYPE_HANDLE: u32 = 0x7368_2a85; // 's','h','*'
    pub const TYPE_WEAK_HANDLE: u32 = 0x7768_2a85; // 'w','h','*'
    pub const TYPE_FD: u32 = 0x6664_2a85; // 'f','d','*'
    pub const FLAG_PRIV: u32 = 0;

    /// A13 `Stability::Level::VINTF` (`0b111111`): the
    /// stability repr `finishFlattenBinder` appends after a
    /// binder object; `setRepr` rejects 0/UNDECLARED on the
    /// receive side ("Can only set known stability, not 0",
    /// 0213). `tryMarkCompilationUnit` maps
    /// `android.hardware.*` descriptors to VINTF.
    pub const STABILITY_VINTF: i32 = 0b111111;
    pub const FLAG_WEAK: u32 = 1 << 1;
}

pub mod aidl {
    //! AIDL (aidl3, Android 13) call/reply framing constants.
    //! `BpBinder::transact(code, ...)` sends `code` in the
    //! `binder_transaction_data.code` field; the reply body
    //! starts with an int32 exception code.
    pub const FIRST_CALL_TRANSACTION: u32 = 1;
    pub const STATUS_NONE: u32 = 0; // reply: no exception
    /// `Parcel::writeData(Parcelable)` / `readData(Parcelable)`
    /// presence marker. This is separate from the generated
    /// parcelable's own leading byte-size word.
    pub const NON_NULL_PARCELABLE: i32 = 1;

    /// Raw (non-AIDL) `IBinder` transaction codes, A14
    /// `libs/binder/include/binder/IBinder.h` - four-char
    /// mnemonics that carry NO interface token. 0213 gate:
    /// `BpBinder::getInterfaceDescriptor()` sends
    /// `INTERFACE_TRANSACTION` and reads a BARE string16
    /// reply (no `EX_NONE` header, `BpBinder.cpp:267-289`);
    /// `pingBinder()` sends `PING_TRANSACTION` (`'_PNG'` =
    /// `1599098439`, observed on the wire answering our sm
    /// node). A `BR_FAILED_REPLY` (what our token check
    /// returned for these codes) makes libbinder treat the
    /// node as dead and `CameraProviderManager` keeps
    /// `Number of camera devices: 0`.
    pub const PING_TRANSACTION: u32 = 0x5F50_4E47; // B_PACK_CHARS('_','P','N','G')
    /// A13 `IBinder.h:61` - `B_PACK_CHARS('_','N','T','F')`
    /// = `0x5F4E_5446`, NOT the ASCII string "_INT" (0213
    /// on-device: cameraserver sent `code=1598968902` and the
    /// mnemonic-derived constant missed the match, leaving
    /// associateClass with descriptor '' - 0158 step 3).
    pub const INTERFACE_TRANSACTION: u32 = 0x5F4E_5446; // ('_','N','T','F')
    pub const DUMP_TRANSACTION: u32 = 0x5F44_4D50; // ('_','D','M','P')
    pub const SHELL_COMMAND_TRANSACTION: u32 = 0x5F43_4D44; // ('_','C','M','D')
    /// A13 `IBinder.h:62` - `B_PACK_CHARS('_','S','P','R')`
    /// = `0x5F53_5052` (same `B_PACK_CHARS` trap as
    /// `INTERFACE_TRANSACTION` above, 0213).
    pub const SYSPROPS_TRANSACTION: u32 = 0x5F53_5052; // ('_','S','P','R')
    /// `'SYST'` int32 in the strict-mode token prefix -
    /// pinned from the wire: A14 `Parcel::writeInterfaceToken`
    /// stamps `0x5359_5354` (`0213-a13-IBinder.h` shows
    /// `String16 kSystransaction = String16("'SYST',")`; the
    /// prefix value was decoded from the container's
    /// `checkService` frame, 0213).
    pub const STRICT_MODE_SYSPROPS_PREFIX: u32 = 0x5359_5354; // 'SYST'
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
    /// codes in declaration order, VERIFIED 0213 against the
    /// A14 `libs/binder/aidl/android/os/IServiceManager.aidl`
    /// (getService, checkService, addService, listServices,
    /// registerForNotifications, unregisterForNotifications,
    /// isDeclared, getDeclaredInstances, registerClientCallback,
    /// tryUnregisterService). The earlier assumed order
    /// (addService=2, checkService=9) was WRONG and is exactly
    /// why the container's `checkService`(2) hit our
    /// `addService` handler -> "not found" (0213 gate).
    pub const SM_GET_SERVICE: u32 = FIRST_CALL_TRANSACTION; // 1
    pub const SM_CHECK_SERVICE: u32 = FIRST_CALL_TRANSACTION + 1; // 2
    pub const SM_ADD_SERVICE: u32 = FIRST_CALL_TRANSACTION + 2; // 3
    pub const SM_LIST_SERVICES: u32 = FIRST_CALL_TRANSACTION + 3; // 4
    pub const SM_REGISTER_FOR_NOTIFICATIONS: u32 = FIRST_CALL_TRANSACTION + 4; // 5
    pub const SM_UNREGISTER_FOR_NOTIFICATIONS: u32 = FIRST_CALL_TRANSACTION + 5; // 6
    pub const SM_IS_DECLARED: u32 = FIRST_CALL_TRANSACTION + 6; // 7
    pub const SM_GET_DECLARED_INSTANCES: u32 = FIRST_CALL_TRANSACTION + 7; // 8
    pub const SM_REGISTER_CLIENT_CALLBACK: u32 = FIRST_CALL_TRANSACTION + 8; // 9
    pub const SM_TRY_UNREGISTER_SERVICE: u32 = FIRST_CALL_TRANSACTION + 9; // 10

    /// Cookie the `waydroid-camera-provider` daemon stamps on
    /// its `ICameraProvider` node (`write_binder_local`, which
    /// also uses it as the object `ptr`).
    ///
    /// 0213 side-channel: the 7.4-rc3 Rust fap driver's
    /// `transfer_binder_object` handle arm (allocation.rs:413)
    /// leaves `newobj.cookie = 0` where the A14 C driver sets
    /// `fp->cookie = node->cookie` (binder.c
    /// `binder_translate_handle`), so `addService`'s wire
    /// `TYPE_HANDLE` carries no cookie and `checkService`
    /// cannot re-key the node (`get_existing_node` -> cookie
    /// mismatch -> `EINVAL`, rendered by libbinder as
    /// `EX_TRANSACTION_FAILED: 'BAD_TYPE'`). Binder is `=y` in
    /// the waffle config, so the kernel fix waits for the next
    /// image flash; until then the registry knows its own
    /// daemons' cookie table out-of-band.
    pub const HOST_PROVIDER_COOKIE: u64 = 1;

    pub const SERVICE_MANAGER_DESCRIPTOR: &str = "android.os.IServiceManager";
    pub const CAMERA_PROVIDER_DESCRIPTOR: &str = "android.hardware.camera.provider.ICameraProvider";

    /// `ICameraProvider` method codes in declaration order,
    /// VERIFIED 0213 against the archived 0158 surface
    /// (`20261214-0158-host-aidl-surface/ICameraProvider.aidl`
    /// = upstream A14: setCallback, getVendorTags,
    /// getCameraIdList, getCameraDeviceInterface,
    /// notifyDeviceStateChange, getConcurrentCameraIds,
    /// isConcurrentStreamCombinationSupported - no
    /// dumpState/close transactions on the AIDL interface).
    pub const CP_SET_CALLBACK: u32 = FIRST_CALL_TRANSACTION; // 1
    pub const CP_GET_VENDOR_TAGS: u32 = FIRST_CALL_TRANSACTION + 1; // 2
    pub const CP_GET_CAMERA_ID_LIST: u32 = FIRST_CALL_TRANSACTION + 2; // 3
    pub const CP_GET_CAMERA_DEVICE_INTERFACE: u32 = FIRST_CALL_TRANSACTION + 3; // 4
    pub const CP_NOTIFY_DEVICE_STATE_CHANGE: u32 = FIRST_CALL_TRANSACTION + 4; // 5
    pub const CP_GET_CONCURRENT_CAMERA_IDS: u32 = FIRST_CALL_TRANSACTION + 5; // 6
    pub const CP_IS_CONCURRENT_STREAM_COMBINATION_SUPPORTED: u32 = FIRST_CALL_TRANSACTION + 6; // 7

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

    // The archived AIDL declares `package android.hardware.camera.device`;
    // `provider` is only the ICameraProvider service's package.
    pub const CAMERA_DEVICE_DESCRIPTOR: &str = "android.hardware.camera.device.ICameraDevice";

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

/// AIDL `Parcel` buffer: little-endian scalars written at the
/// current cursor (A13 `writeAligned`/`readAligned` do *not*
/// insert alignment), UTF-16 strings NUL-terminated, and each
/// `writeInplace` payload padded to a four-byte boundary. Binder
/// objects are the 24-byte uapi `flat_binder_object`; strong
/// binder stability is a separate trailing int32. Object offsets
/// are appended after the data section.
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

    /// A13 `Parcel::writeInplace`: append the payload and reserve
    /// its four-byte tail padding. The padding is part of the
    /// parcel, not alignment before the next field.
    fn write_inplace(&mut self, bytes: &[u8]) {
        let start = self.data.len();
        self.data.extend_from_slice(bytes);
        let padded = (bytes.len() + 3) & !3;
        self.data.resize(start + padded, 0);
    }

    pub fn write_int32(&mut self, v: i32) {
        // A13 writeAligned() memcpy's at mDataPos; it does not
        // align the cursor first.
        self.data.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_int64(&mut self, v: i64) {
        self.data.extend_from_slice(&v.to_le_bytes());
    }

    /// AIDL Java/Kotlin String: int32 length (in UTF-16 code
    /// units, -1 for null) followed by UTF-16LE units + NUL.
    /// A13 `writeString16` calls `writeInplace(2*(len+1))`;
    /// `pad_size` rounds that payload length up to four bytes.
    /// Thus `internal/0` occupies 24 payload bytes (22 bytes of
    /// UTF-16+NUL plus two zero pad bytes), not 22. Omitting the
    /// tail makes A13 `readInplace` reject the last string even
    /// though a same-crate round-trip test still passes.
    pub fn write_string16(&mut self, s: Option<&str>) {
        match s {
            None => self.write_int32(-1),
            Some(s) => {
                let units: Vec<u16> = s.encode_utf16().chain(std::iter::once(0)).collect();
                self.write_int32(units.len() as i32 - 1);
                let mut payload = Vec::with_capacity(units.len() * 2);
                for u in units {
                    payload.extend_from_slice(&u.to_le_bytes());
                }
                self.write_inplace(&payload);
            }
        }
    }

    /// `IInterface::writeInterfaceToken`: A14 libbinder
    /// (0213, decoded from the container's `checkService`
    /// frame) writes a strict-mode RPC prefix before the
    /// descriptor string16: int32 RQ_STRICT_MODE
    /// (`0x8000_0000`), int32 RQ_VERSION (`-1`), int32
    /// SYSPROPS prefix `'SYST'`
    /// (`aidl::STRICT_MODE_SYSPROPS_PREFIX`).
    pub fn write_interface_token(&mut self, descriptor: &str) {
        self.write_int32(0x8000_0000_u32 as i32); // RQ_STRICT_MODE
        self.write_int32(-1); // RQ_VERSION
        self.write_int32(aidl::STRICT_MODE_SYSPROPS_PREFIX as i32); // 'SYST'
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
    /// `CameraMetadata` container): int32 length followed by
    /// `Parcel::write()`'s four-byte-padded payload. The length
    /// excludes the pad bytes; the reader consumes them too.
    pub fn write_byte_array(&mut self, bytes: &[u8]) {
        self.write_int32(bytes.len() as i32);
        self.write_inplace(bytes);
    }

    /// Write the `kNonNullParcelableFlag` inserted by A13's
    /// `Parcel::writeData(Parcelable)`, followed by one generated
    /// AIDL parcelable body. The body has its own leading int32
    /// byte size, which includes that size word but not the
    /// presence marker or any following field.
    pub fn write_parcelable(&mut self, body: impl FnOnce(&mut Parcel)) {
        self.write_int32(aidl::NON_NULL_PARCELABLE);
        let start = self.data.len();
        self.write_int32(0);
        body(self);
        let size = self.data.len() - start;
        self.data[start..start + 4].copy_from_slice(&(size as i32).to_le_bytes());
    }

    /// `CameraMetadata` AIDL parcelable: generated `writeToParcel`
    /// writes an outer size followed by one `byte[]` containing the
    /// flat `camera_metadata_t` buffer.
    pub fn write_camera_metadata(&mut self, buf: &[u8]) {
        self.write_parcelable(|p| p.write_byte_array(buf));
    }

    /// Non-null remote `flat_binder_object` (uapi, 24 B on
    /// aarch64): type, flags, union handle, cookie. For
    /// `TYPE_HANDLE` the remote index is the union's low half.
    /// A13 `Parcel::writeObject` writes at the current cursor;
    /// it does not align the object to eight bytes.
    pub fn write_binder(&mut self, handle: u32) {
        // A successful AIDL reply starts with EX_NONE (4 B), so
        // the object is at offset 4 and the object-offset table
        // contains [4]. The 24 B object is followed by one VINTF
        // stability int32, making the complete reply 32 B.
        self.offsets.push(self.data.len() as u64);
        self.data
            .extend_from_slice(&flat::TYPE_HANDLE.to_le_bytes());
        self.data.extend_from_slice(&flat::FLAG_PRIV.to_le_bytes());
        // uapi `flat_binder_object` on 64-bit = type u32 +
        // flags u32 + union `binder`/`handle` u64 (@8) +
        // `cookie` u64 (@16) = 24 B (binder.h:77; the Rust
        // driver's `newobj = FlatBinderObject::default()`
        // write-back, allocation.rs:382, zeroes only those
        // 24 bytes). TYPE_HANDLE puts the index in the
        // union half. The container's `Parcel::readObject`
        // (stripped `libbinder.so` BuildID a6cea683,
        // `+0x10: adds x8, x4, #0x18`) advances **24** bytes
        // and `finishUnflattenBinder` `readInt32`s the
        // stability repr at `obj+24`. Writing 0 there
        // produced `Stability: Can only set known stability,
        // not 0` -> `Status(-129, EX_TRANSACTION_FAILED):
        // 'BAD_TYPE'` (0213); VINTF (0b111111) is what
        // `tryMarkCompilationUnit` assigns to
        // `android.hardware.*` descriptors.
        self.data.extend_from_slice(&(handle as u64).to_le_bytes()); // union handle @8
        self.data.extend_from_slice(&0u64.to_le_bytes()); // cookie @16 (unused for handles)
        self.data
            .extend_from_slice(&flat::STABILITY_VINTF.to_le_bytes()); // stability @24
    }

    /// A13 `Parcel::flattenBinder(nullptr)`: write a zeroed
    /// `TYPE_BINDER` object and `Stability::UNDECLARED` (0).
    /// `writeObject(obj, false)` deliberately does not add a
    /// null object to the offset table because binder/cookie
    /// are both zero. In particular, do not encode null as a
    /// `TYPE_HANDLE(0)`: handle zero is the domain context
    /// manager, not a null binder.
    pub fn write_null_binder(&mut self) {
        self.data
            .extend_from_slice(&flat::TYPE_BINDER.to_le_bytes());
        self.data.extend_from_slice(&0u32.to_le_bytes()); // flags
        self.data.extend_from_slice(&0u64.to_le_bytes()); // binder
        self.data.extend_from_slice(&0u64.to_le_bytes()); // cookie
        self.data.extend_from_slice(&0i32.to_le_bytes()); // UNDECLARED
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
        // No 8-byte align: see `write_binder` (the
        // container's `Parcel::writeObject` writes at the
        // raw cursor).
        self.offsets.push(self.data.len() as u64);
        self.data
            .extend_from_slice(&flat::TYPE_BINDER.to_le_bytes());
        self.data.extend_from_slice(&flat::FLAG_PRIV.to_le_bytes());
        // uapi offsets: union `binder` @8, `cookie` @16. The
        // container's `Parcel::readObject` (stripped
        // `libbinder.so` BuildID a6cea683, `+0x10: adds x8,
        // x4, #0x18`) advances the cursor **24** bytes and
        // `finishUnflattenBinder` then `readInt32`s the
        // stability repr at `obj+24`. 0 there ->
        // `Stability: Can only set known stability, not 0`
        // -> `Status(-129, EX_TRANSACTION_FAILED):
        // 'BAD_TYPE'` (0213). Write VINTF at obj+24:
        // `transfer_binder_object`'s `newobj`
        // (allocation.rs:382) is the 24-byte uapi
        // `flat_binder_object` (binder.h:77), so the re-key
        // write-back zeroes only bytes 0..24 and leaves the
        // stability word intact.
        self.data.extend_from_slice(&cookie.to_le_bytes()); // union binder @8
        self.data.extend_from_slice(&cookie.to_le_bytes()); // cookie @16
        self.data
            .extend_from_slice(&flat::STABILITY_VINTF.to_le_bytes()); // stability @24
    }

    /// `BINDER_TYPE_FD` object: the union `handle` half (@8)
    /// carries THIS process's fd number; the driver installs a dup'd fd
    /// in the receiver and rewrites the word (`ParcelFileDescriptor`
    /// parcelable = one int32 fd index, which is this same value
    /// post-translation). Needed for `MQDescriptor` (step 4's
    /// capture request/result metadata queues) and
    /// `StreamBuffer`.
    pub fn write_fd(&mut self, fd: i32) {
        // No 8-byte align: `Parcel::writeObject` (same path
        // for `BINDER_TYPE_FD`) writes at the raw cursor
        // (0213: `offsets=[4]` matches the container's
        // `readObject` offsets-table check).
        self.offsets.push(self.data.len() as u64);
        self.data.extend_from_slice(&flat::TYPE_FD.to_le_bytes());
        self.data.extend_from_slice(&flat::FLAG_PRIV.to_le_bytes());
        self.data.extend_from_slice(&(fd as u64).to_le_bytes()); // union handle @8
        self.data.extend_from_slice(&0u64.to_le_bytes()); // cookie @16 (takeOwnership 0: borrowed)
                                                          // `writeFileDescriptor` ends at `writeObject`: 24-byte
                                                          // A13 object, no stability word (0213).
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

/// Answer the raw `IBinder` transactions which `BBinder::transact`
/// handles before an AIDL stub sees them. These requests have no
/// interface token and, for `_NTF`, the reply is a bare String16
/// (not an AIDL exception-prefixed reply).
pub fn raw_ibinder_reply(code: u32, descriptor: &str) -> Option<Parcel> {
    let mut rep = Parcel::new();
    match code {
        aidl::PING_TRANSACTION | aidl::SYSPROPS_TRANSACTION => {
            rep.write_exception(aidl::STATUS_NONE);
        }
        aidl::INTERFACE_TRANSACTION => {
            rep.write_string16(Some(descriptor));
        }
        aidl::DUMP_TRANSACTION | aidl::SHELL_COMMAND_TRANSACTION => {
            // BBinder's default dump/shell implementation has no
            // reply payload. Keep the historical host-sm/provider
            // MVP value for compatibility with its existing probe.
            rep.write_int32(-1);
        }
        _ => return None,
    }
    Some(rep)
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
        // A13 readAligned() reads at mDataPos without inserting
        // alignment. Any required padding was already consumed by
        // read_string16/read_byte_array's readInplace equivalent.
        let v = self
            .buf
            .get(self.pos..self.pos.checked_add(4)?)?
            .try_into()
            .ok()?;
        self.pos += 4;
        Some(i32::from_le_bytes(v))
    }
    pub fn read_int64(&mut self) -> Option<i64> {
        let v = self
            .buf
            .get(self.pos..self.pos.checked_add(8)?)?
            .try_into()
            .ok()?;
        self.pos += 8;
        Some(i64::from_le_bytes(v))
    }

    /// Read `Parcel::readData(Parcelable)`'s non-null marker and
    /// the generated AIDL parcelable size prefix, returning the
    /// absolute end cursor. Every field parser must finish with
    /// `finish_parcelable(end)`, including parsers which do not use
    /// all the fields present in a newer AIDL version.
    pub fn begin_parcelable(&mut self) -> Option<usize> {
        if self.read_int32()? != aidl::NON_NULL_PARCELABLE {
            return None;
        }
        let start = self.pos;
        let size = self.read_int32()?;
        if size < 4 {
            return None;
        }
        let end = start.checked_add(size as usize)?;
        if end > self.buf.len() {
            return None;
        }
        Some(end)
    }

    pub fn finish_parcelable(&mut self, end: usize) -> Option<()> {
        if self.pos > end {
            return None;
        }
        self.pos = end;
        Some(())
    }

    /// Generated `CameraMetadata::readFromParcel`: outer size,
    /// then the padded byte vector, then the mandatory cursor
    /// rewind to the declared parcelable end.
    pub fn read_camera_metadata(&mut self) -> Option<Vec<u8>> {
        let end = self.begin_parcelable()?;
        let metadata = self.read_byte_array()?;
        self.finish_parcelable(end)?;
        Some(metadata)
    }

    pub fn read_string16(&mut self) -> Option<Option<String>> {
        let len = self.read_int32()?;
        if len < 0 {
            return Some(None);
        }
        if len == i32::MAX {
            return None; // A13 rejects size + 1 overflow.
        }
        // readString16Inplace() calls readInplace((len+1)*2).
        // readInplace requires the *padded* allocation to be in
        // the parcel and advances by pad_size(len), including
        // the zero tail bytes. Stopping at the NUL leaves the
        // cursor two bytes early for even-length UTF-16 strings.
        let start = self.pos;
        let value_bytes = (len as usize).checked_mul(2)?;
        let payload_bytes = value_bytes.checked_add(2)?; // UTF-16 NUL
        let padded_bytes = payload_bytes.checked_add(3)? & !3;
        let payload_end = start.checked_add(payload_bytes)?;
        let next = start.checked_add(padded_bytes)?;
        if next > self.buf.len() {
            return None; // missing A13 tail padding
        }
        if self.buf.get(payload_end - 2..payload_end)? != [0, 0] {
            return None; // missing/invalid NUL terminator
        }
        let units: Vec<u16> = (start..payload_end - 2)
            .step_by(2)
            .map(|i| u16::from_le_bytes([self.buf[i], self.buf[i + 1]]))
            .collect();
        self.pos = next;
        Some(String::from_utf16(&units).ok())
    }
    /// AIDL transaction body head: the interface descriptor
    /// token (verify it matches the expected service).
    /// Skips the strict-mode RPC prefix when present (see
    /// `write_interface_token`, 0213): the high bit is never
    /// a valid string16 length, so peeking disambiguates.
    pub fn read_interface_token(&mut self) -> Option<String> {
        let w = u32::from_le_bytes(self.buf.get(self.pos..self.pos + 4)?.try_into().ok()?);
        if w & 0x8000_0000 != 0 {
            self.pos += 4; // RQ_STRICT_MODE
            self.read_int32()?; // RQ_VERSION (-1)
            self.read_int32()?; // SYSPROPS_TRANSACTION
        }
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
    /// `byte[]` reply value: int32 length then the raw bytes
    /// plus A13 `readInplace()`'s four-byte tail padding.
    pub fn read_byte_array(&mut self) -> Option<Vec<u8>> {
        let n = self.read_int32()?;
        if n < 0 {
            return Some(Vec::new());
        }
        let start = self.pos;
        let end = start.checked_add(n as usize)?;
        let next = start.checked_add((n as usize).checked_add(3)? & !3)?;
        if next > self.buf.len() {
            return None;
        }
        let out = self.buf.get(start..end)?.to_vec();
        self.pos = next;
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
        // No 8-byte align: the container's `Parcel::readObject`
        // reads at the raw cursor (matches `writeObject`).
        let type_ = u32::from_le_bytes(self.buf.get(self.pos..self.pos + 4)?.try_into().ok()?);
        self.pos += 4; // type @0
        self.pos += 4; // flags @4
        let union = u64::from_le_bytes(self.buf.get(self.pos..self.pos + 8)?.try_into().ok()?);
        self.pos += 8; // union binder/handle @8
        let cookie = u64::from_le_bytes(self.buf.get(self.pos..self.pos + 8)?.try_into().ok()?);
        self.pos += 8; // cookie @16 (object total 24:
                       // binder.h:77; the container's
                       // `Parcel::readObject` advances
                       // `#0x18`, 0213 disassembly)
        let out = match type_ {
            flat::TYPE_BINDER => Some(BinderObject::Binder(cookie)),
            flat::TYPE_WEAK_BINDER => Some(BinderObject::Binder(cookie)),
            flat::TYPE_HANDLE => Some(BinderObject::Handle(union as u32)),
            flat::TYPE_WEAK_HANDLE => Some(BinderObject::Handle(union as u32)),
            flat::TYPE_FD => Some(BinderObject::Fd(union as i32)),
            _ => None,
        };
        // `finishFlattenBinder` appends the stability int32
        // right after the 24-byte object (`writeFileDescriptor`
        // for TYPE_FD does not). A null TYPE_BINDER still has
        // this word, with UNDECLARED (0), but no offset entry.
        if type_ != flat::TYPE_FD {
            self.buf.get(self.pos..self.pos.checked_add(4)?)?;
            self.pos += 4; // stability @24
        }
        out
    }

    /// Remote `flat_binder_object` (uapi 24 B) as a handle:
    /// type, flags, union handle @8, cookie @16, ref_count,
    /// pad. Rejects
    /// `TYPE_BINDER` (a local object the driver would have
    /// translated) - the caller would need to issue
    /// BC_ACQUIRE, out of scope for the MVP.
    pub fn read_binder(&mut self) -> Option<u32> {
        // No 8-byte align: see `read_binder_object` (container
        // `readObject` reads at the raw cursor, 0213).
        let type_ = u32::from_le_bytes(self.buf.get(self.pos..self.pos + 4)?.try_into().ok()?);
        if type_ != flat::TYPE_HANDLE {
            return None;
        }
        self.pos += 4; // type @0
        self.pos += 4; // flags @4
        let handle = u32::from_le_bytes(self.buf.get(self.pos..self.pos + 4)?.try_into().ok()?);
        self.pos += 8; // union handle @8 (low half read) + high half
        self.pos += 8; // cookie @16 (object total 24)
        self.buf.get(self.pos..self.pos.checked_add(4)?)?;
        self.pos += 4; // stability repr @24 (see read_binder_object)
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
    /// uapi offsets: `target` union @0 (u32 handle + 4 pad),
    /// `cookie` @8, `code` @16, `flags` @20 (must be 0 on
    /// outgoing - the Rust driver validates it, 0213 EINVAL),
    /// `sender_pid` @24 and `sender_euid` @28 (driver-cleared
    /// on BC_*, 0 on outgoing), `data_size` @32,
    /// `offsets_size` @40, `data.ptr.buffer` @48,
    /// `data.ptr.offsets` @56 = 64 B.
    pub fn new(target_handle: u32, cookie: u64, code: u32, _flags: u32, p: &Parcel) -> Self {
        Self {
            target_handle,
            cookie,
            code,
            // BC_TRANSACTION/BC_REPLY must carry flags 0 (the
            // 7.4-rc3 Rust driver rejects nonzero with
            // EINVAL; TF_* bits arrive only on BR_*).
            flags: 0,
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

    /// Write the 64-byte struct with this transaction's own
    /// `data_size`/`offsets_size` (used by round-trip tests).
    pub fn encode(&self, data_ptr: u64, offsets_ptr: u64) -> Vec<u8> {
        self.encode_with_sizes(self.data_size, self.offsets_size, data_ptr, offsets_ptr)
    }

    /// Like `encode`, but with explicit `data_size`/
    /// `offsets_size` (0213: a `BC_REPLY` must declare the
    /// REPLY's sizes - echoing the request's 224-8 made the
    /// driver parse 4 valid reply bytes + garbage as an
    /// offsets table, `EINVAL line thread.rs:1124`).
    pub fn encode_with_sizes(
        &self,
        data_size: usize,
        offsets_size: usize,
        data_ptr: u64,
        offsets_ptr: u64,
    ) -> Vec<u8> {
        self.encode_frame(
            self.target_handle,
            self.code,
            self.flags,
            self.cookie,
            data_size,
            offsets_size,
            data_ptr,
            offsets_ptr,
        )
    }

    /// `encode_with_sizes` with the REPLY frame's own
    /// `code = 0`/`flags = 0` declaration: the 0213 C probe
    /// (`sm13`) passed the 7.4-rc3 driver with `code=0
    /// flags=0` while echoing `code=2`+`TF_ACCEPT_FDS`
    /// correlated with the container's silent `Status(-129,
    /// EX_TRANSACTION_FAILED): 'BAD_TYPE'` (EINVAL; the
    /// kernel's `binder_debug!` lines carry a `PID:TID`
    /// prefix without a `binder:` string, so an earlier
    /// `dmesg | grep binder` filtered them out).
    pub fn encode_reply_with_sizes(
        &self,
        data_size: usize,
        offsets_size: usize,
        data_ptr: u64,
        offsets_ptr: u64,
    ) -> Vec<u8> {
        // 0213 on-device: the 7.4-rc3 Rust driver's pending
        // transaction record carries cookie = the incoming
        // BR_TRANSACTION's `tr.cookie` - which it stamps with
        // the target NODE's LOCAL handle (host-sm's accepted
        // checkService reply shows offsets[0]=4 used as the
        // record key; the provider's BR_TRANSACTION shows
        // cookie=1). Echoing 0 yields BR_FAILED_REPLY
        // (0x7211) on the node side; A13 C servers echo the
        // incoming tr->cookie (sm19: BR_REPLY size=102).
        // target/code/flags/sender stay zeroed (accepted
        // host-sm frames).
        self.encode_frame(
            0,
            0,
            0,
            self.cookie,
            data_size,
            offsets_size,
            data_ptr,
            offsets_ptr,
        )
    }

    // Private field-by-field frame encoder; every uapi
    // `binder_transaction_data` member is an argument.
    #[allow(clippy::too_many_arguments)]
    fn encode_frame(
        &self,
        target_handle: u32,
        code: u32,
        flags: u32,
        cookie: u64,
        data_size: usize,
        offsets_size: usize,
        data_ptr: u64,
        offsets_ptr: u64,
    ) -> Vec<u8> {
        let mut out = Vec::with_capacity(64);
        let mut w = Parcel::new();
        // 0213: i64 (not i32 sign-extension) for the 64-bit
        // fields - on 48-bit VA the high words are
        // 0x0000ff31/0x0000ff66, and i32 casts truncate them.
        w.write_int32(target_handle as i32);
        w.write_int32(0); // descendant pad
        w.write_int64(cookie as i64);
        w.write_int32(code as i32);
        // Outgoing flags on a BC_REPLY/BC_TRANSACTION are our
        // own declaration, never the peer's: BC_REPLY must not
        // echo the request's TF_ACCEPT_FDS (0x10) (0213).
        w.write_int32((flags & !0x10) as i32);
        // 0213: A13 `IPCThreadState::writeTransactionData`
        // zeroes `sender_pid`/`sender_euid` on outgoing
        // BC_TRANSACTION/BC_REPLY (the kernel fills its own
        // from the fd); echoing the INCOMING sender in a
        // BC_REPLY correlated with the container reading an
        // empty string16 (descriptor '', 0158 step 3).
        w.write_int32(0);
        w.write_int32(0);
        w.write_int64(data_size as i64);
        w.write_int64(offsets_size as i64);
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
        // _IOW('c', 3, 8) = 1<<30 | 8<<16 | 'c'<<8 | 3
        assert_eq!(bc::BC_FREE_BUFFER, 0x4008_6303);
        // _IOW('c', 0, 64) = 1<<30 | 64<<16 | 'c'<<8
        // (uapi 7.4-rc3: BC_* are _IOW, NOT _IOWR - the
        // 0210 lookalike 0xc0406300 EINVAL'd at the
        // driver's dir-exact match, 0213)
        assert_eq!(bc::BC_TRANSACTION, 0x4040_6300);
        // _IOWR('b', 1, 48) = 3<<30 | 48<<16 | 'b'<<8 | 1
        assert_eq!(driver::BINDER_WRITE_READ, 0xc030_6201);
        // _IOWR('b', 1, 264) = 3<<30 | 264<<16 | 'b'<<8 | 1
        // (uapi binderfs.h; the 0213 C probe confirmed this
        // exact word succeeds - strace caught fcntl's
        // size-64 `0xc0406201` lookalike failing)
        assert_eq!(driver::BINDER_CTL_ADD, 0xc108_6201);
        // uapi binder.h (7.4-rc): _IOW('b', 7, __s32) =
        // 1<<29 | 4<<16 | 'b'<<8 | 7. The pre-2019 _IO('b', 7)
        // = 0x6207 lookalike is what kept 0213's host-sm at
        // EINVAL on the new Rust driver (size-exact match).
        assert_eq!(driver::BINDER_SET_CONTEXT_MGR, 0x4004_6207);
        // _IOW('b', 13, struct flat_binder_object); 24 B on
        // 64-bit (type+flags+union u64+cookie u64)
        assert_eq!(driver::BINDER_SET_CONTEXT_MGR_EXT, 0x4018_620d);
        // _IOW('b', 8, __s32) = 1<<30 | 4<<16 | 'b'<<8 | 8
        assert_eq!(driver::BINDER_THREAD_EXIT, 0x4004_6208);
        // _IOWR('b', 9, struct binder_version) = 4 B
        assert_eq!(driver::BINDER_VERSION, 0xc004_6209);
        // _IO('r', 5) (uapi 7.4-rc3 - the 0210 draft said 9)
        assert_eq!(br::BR_DEAD_REPLY, 0x0000_7205);
        // _IO('r', 12) / _IOR('r', 3, 64)
        assert_eq!(br::BR_NOOP, 0x0000_720c);
        assert_eq!(br::BR_REPLY, 0x8040_7203);
    }

    #[test]
    fn parcel_a13_padding_and_framing() {
        let mut p = Parcel::new();
        p.write_int32(7); // 0..4
        p.write_string16(Some("ab")); // len=2: length 4..8, UTF-16+NUL 8..14
        p.write_int64(-1); // A13 does not align this to 16; the string pad puts it at 16 here
        assert_eq!(&p.data()[0..4], &7i32.to_le_bytes());
        assert_eq!(&p.data()[4..8], &2i32.to_le_bytes());
        assert_eq!(&p.data()[8..14], b"a\0b\0\0\0");
        assert_eq!(&p.data()[14..16], &[0, 0]); // writeInplace tail pad
        assert_eq!(&p.data()[16..24], &(-1i64).to_le_bytes());
        assert_eq!(p.data().len(), 24);

        let mut r = ParcelReader::new(p.data());
        assert_eq!(r.read_int32(), Some(7));
        assert_eq!(r.read_string16(), Some(Some("ab".into())));
        assert_eq!(r.read_int64(), Some(-1));
    }

    #[test]
    fn parcel_scalars_do_not_realign_after_string_pad() {
        let mut p = Parcel::new();
        p.write_string16(Some("ab")); // 4 + 8 = 12, cursor is 4 mod 8
        p.write_int64(-1); // A13 writes at 12, not at 16
        assert_eq!(p.data().len(), 20);
        assert_eq!(&p.data()[12..20], &(-1i64).to_le_bytes());
        let mut r = ParcelReader::new(p.data());
        assert_eq!(r.read_string16(), Some(Some("ab".into())));
        assert_eq!(r.read_int64(), Some(-1));
    }

    #[test]
    fn parcel_byte_array_consumes_a13_tail_pad() {
        let mut p = Parcel::new();
        p.write_byte_array(&[1, 2, 3]);
        p.write_byte_array(&[4, 5]);
        assert_eq!(p.data().len(), 16);
        assert_eq!(&p.data()[4..7], &[1, 2, 3]);
        assert_eq!(p.data()[7], 0);
        assert_eq!(&p.data()[12..14], &[4, 5]);
        assert_eq!(&p.data()[14..16], &[0, 0]);
        let mut r = ParcelReader::new(p.data());
        assert_eq!(r.read_byte_array(), Some(vec![1, 2, 3]));
        assert_eq!(r.read_byte_array(), Some(vec![4, 5]));
    }

    #[test]
    fn parcel_camera_metadata_has_generated_size_prefix() {
        let mut p = Parcel::new();
        p.write_exception(aidl::STATUS_NONE);
        p.write_camera_metadata(&[1, 2, 3]);
        p.write_int32(77);
        // EX_NONE + non-null marker + outer size (4) +
        // byte-array length (4) + three payload bytes + one pad
        // + following int32.
        assert_eq!(p.data().len(), 24);
        assert_eq!(&p.data()[4..8], &1i32.to_le_bytes());
        assert_eq!(&p.data()[8..12], &12i32.to_le_bytes());
        assert_eq!(&p.data()[12..16], &3i32.to_le_bytes());
        assert_eq!(&p.data()[16..19], &[1, 2, 3]);
        assert_eq!(p.data()[19], 0);
        assert_eq!(&p.data()[20..24], &77i32.to_le_bytes());

        let mut r = ParcelReader::new(p.data());
        assert_eq!(r.read_exception(), Some(aidl::STATUS_NONE));
        assert_eq!(r.read_camera_metadata(), Some(vec![1, 2, 3]));
        assert_eq!(r.read_int32(), Some(77));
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
        p.write_binder(5); // writeObject: no align -> @4
        assert_eq!(p.offsets(), &[4]);
        assert_eq!(&p.data()[4..8], &flat::TYPE_HANDLE.to_le_bytes());
        assert_eq!(&p.data()[12..16], &5u32.to_le_bytes());
        // 0213: A13 `readObject` advances 24 (disassembly
        // `adds x8, x4, #0x18`), so `finishUnflattenBinder`
        // reads the stability repr at obj+24 - no ref_count
        // or pad words exist in the 24-byte uapi struct.
        assert_eq!(p.data().len(), 32);
        assert_eq!(&p.data()[28..32], &flat::STABILITY_VINTF.to_le_bytes());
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
        let txn = IncomingTransaction::new(0, 0x1234, aidl::SM_ADD_SERVICE, 0, &p);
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
        assert_eq!(got.code, aidl::SM_ADD_SERVICE); // 3 (0213-verified AIDL order)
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
