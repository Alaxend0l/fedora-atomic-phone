# SPDX-License-Identifier: AGPL-3.0-or-later
# 0213 Rust-binder on-device contract (0158 step 3): the 7.4-rc3
# in-tree Rust binder needs mmap + BC_ENTER_LOOPER before
# read(), delivers BR_TRANSACTION payloads OUT-OF-LINE inside
# the process mapping (MAP_LEN=1 MiB), and rejects a BC_REPLY
# that echoes the REQUEST's data_size/offsets_size
# (`EINVAL ... size 224-8 line thread.rs:1124`) - after the
# fix, `addService` closes end-to-end on
# `/dev/host_binderfs/binder` (2026-12-17, kos hot-swap, no
# flash)

## Goal

Close the 0212 pending item: run `waydroid-host-sm` +
`waydroid-camera-provider` against a real binder node on the
phone and make the `addService` round-trip work, pinning the
userspace contract of the kernel 7.4.0-rc3-fap-waffle+ Rust
binder (`drivers/android/binder/rust_binderfs.c` lineage).

## The userspace open contract (what silently failed before)

1. **`LinuxBinder::open` must `mmap` the fd** (`MAP_SHARED,
   PROT_READ`, `MAP_LEN = 1 << 20`): `buffer_alloc`
   (process.rs:1079) returns a silent `new_dead()` when
   `inner.mapping` is unset - every `BR_TRANSACTION` then
   arrives DEAD. `create_mapping` (process.rs:1172-1175)
   records `min(vma_len, SZ_4M)` as the out-of-line arena, so
   a 4 KiB mmap caps the arena at one page; `mmap()` has no
   minimum length check - 1 MiB is chosen.
2. **Every looper thread must send `BC_ENTER_LOOPER` before
   the first `read()`** - without it the driver never
   delivers transactions to the thread.
3. Words stand from earlier probes: `BINDER_CTL_ADD =
   0xc1086201`, `BINDER_SET_CONTEXT_MGR = 0x40046207`,
   `BC_TRANSACTION = 0x40406300`, `BR_NOOP = 0x0000720c`,
   `BR_TRANSACTION = 0x80407202` (64 B frame), `BR_REPLY =
   0x80407203`, `BR_TRANSACTION_COMPLETE = 0x00007206`,
   `BR_DEAD_REPLY = 0x00007205`, `BR_FAILED_REPLY =
   0x00007211`, 32 B `flat_binder_object`, `write_size` =
   BC record only (4 + 64), `READ_BUF = 65536`, truncated
   trailers end the decode loop via `pos + 4 <= buf.len()`.

## The out-of-line payload model (the real `Short`/DEAD cause)

`do_work` (transaction.rs:701-707) ALWAYS allocates the
`BR_TRANSACTION`/`BR_REPLY` payload via `buffer_alloc`
INSIDE the process mmap - `data.ptr`/`offsets.ptr` are
absolute addresses in that mapping, NOT `ptr - read_base`
as in the C driver's inline model. On-device proof
(`ATLH_BINDER_TRACE=1`, clean run on
`/dev/host_binderfs/binder`):

```
read n=72 words=["0x0000720c", "0x80407202", ...
  "0x00000002", 0, "0x0000d93c", 0, "0x000000e0", 0,
  "0x00000008", 0, "0xf2123000", "0x0000ffc1",
  "0xf21230e0", "0x0000ffc1"]
event: Transaction(IncomingTransaction { target_handle: 0,
  cookie: 0, code: 2, ..., data_size: 224, offsets_size: 8,
  data: [26, 0, 0, 0, 97, 0, 110, 0, 100, ... ] })
```

`n=72` = `BR_NOOP` (4) + padding (4) + the 64 B
`binder_transaction_data`; `code=2` (`SM_ADD_SERVICE`),
`data_size=224`, `offsets_size=8`, `data_ptr=634302464`
(`0xf2123000`, inside the 1 MiB mapping - the high word
`0x0000ffc1` repeats for `offsets_ptr=0xf21230e0`). So
`decode_br(buf, data, data_base)` now reads words + frames
from the `read()` buffer and the parcel/offset BYTES from
the mapping (`BinderDev::mapping() -> (&[u8], u64)`);
`data_ptr_hint`/`offsets_ptr_hint` keep the raw values for
cross-checks.

`BR_TRANSACTION_SEC_CTX` = `_IOR('r',2,72)` = `0x80487202`
(64 B `binder_transaction_data` + u64 secctx): the Rust
driver emits the plain `BR_TRANSACTION` for our domains
unless `txn_security_ctx_off.is_some()`.

## BC_REPLY must declare the REPLY's sizes (the `EINVAL` fix)

First on-device attempt decoded the request fully but the
manager's reply failed closed with a kernel line:

```
binder: 55602:55602 transaction reply to 55612:55612 failed
EINVAL, code 2 size 224-8 line thread.rs:1124
```

`encode_for_reply` echoed the REQUEST's
`data_size=224`/`offsets_size=8` while the reply payload was
4 bytes - `copy_transaction_data` parsed 4 valid reply
bytes + garbage as the offsets table and hit the
`offset < end_of_previous_object` check (thread.rs:1124).
Fix: `IncomingTransaction::encode_with_sizes(data_size,
offsets_size, ...)` and `encode_bc_reply_into` passes
`reply.data().len()` / `reply.offsets().len() * 8`. After
rebuild + redeploy (md5 chain below), the same run shows:

```
/dev/host_binderfs/binder: registered
android.hardware.camera.provider.ICameraProvider/internal/0
with handle 0
/dev/host_binderfs/binder: serving
ICameraProvider/internal/0 (node, no handle 0)
```

with `call: Noop -> IncRefs -> Acquire ->
TransactionComplete` and no `FailedReply` - the 0212
`addService` half of step 3 works end-to-end on the real
node. (PINNED ASSUMPTION from 0212 that `target_handle`
follows creation order still needs the cookie-echo
cross-check `(1, 10+N, 100+N)` before step 4.)

## Host kos mismatch root cause + hot-swap (touch restored)

Side finding while on-device: the running boot `Image` comes
from the `out-waffle-slim` build (`/proc/config.gz`:
`CONFIG_I2C_QCOM_GENI=m`) but `/usr/lib/modules` held the
`out-waffle-full` build tree (`I2C_QCOM_GENI=y`, so no
`i2c-qcom-geni.ko` exists there) - zero I2C adapters,
`CONFIG_TOUCHSCREEN_*=m` never binding, `modprobe qrtr`
dying with `.gnu.linkonce.this_module section size must
match the kernel's built struct module size`, and
`fap-tqftpserv`/`fap-rmtfs` crash-looping. Owner approved
the module-kos hot-swap (no `Image`/flash change):

- `make -C linux-waffle O=out-waffle-slim INSTALL_MOD_PATH=stage-slim
   modules_install` inside the `fap-waffle-build` podman
  container, tar-over-ssh to the phone, `rsync -a --delete`
  onto `/usr/lib/modules/$(uname -r)/` + `depmod -a`.
- `modprobe i2c_qcom_geni` -> buses `i2c-0..3`
  (`3-0010` = ov64b appears); `modprobe gpi`
  (`qcom,sm8650-gpi-dma` suppliers at `800000`/`a00000` were
  the deferred-DMA blocker: `geni_spi: Failed to get tx DMA
  ch`) -> `a90000.spi` binds -> `spi0.0` ->
  `synaptics-s3910` (`compatible = "syna,s3910"`,
  `CONFIG_TOUCHSCREEN_SYNAPTICS_S3910=y` built-in, NOT
  goodix) -> `/dev/input/event3`
  `Synaptics TCM Touchscreen`, `by-path/platform-a90000.spi-cs-0-event`.
- `modprobe qrtr` loads clean (0 new `this_module` lines);
  `systemctl reset-failed` -> `fap-tqftpserv` active.

Note: touch is Synaptics S3910 over GenI **SPI**, not the
Goodix I2C driver the initial `modprobe goodix` guess
assumed; the tree-local `drivers/input/touchscreen/
synaptics-s3910.c` is built-in in the slim config.

## Waydroid container bring-up pins (host-sm gate path)

- `lxc-attach`/`lxc-info` need the waydroid lxcpath:
  `-P /var/lib/waydroid/lxc -n waydroid` (bare `-n waydroid`
  checks `/var/lib/lxc` and reports `waydroid doesn't
  exist`).
- `waydroid container start` (system unit) is only the DBus
  service (`id.waydro.Container`); the container actually
  starts when a session client calls it: `waydroid session
  start` as `phone` with `WAYLAND_DISPLAY=wayland-1` (kwin's
  socket under `/run/user/1000`, not the default
  `wayland-0`) -> `lxc-info ... RUNNING`.
- `waydroid-camera-provider.service` hits
  `start-limit-hit` when it crash-loops against an older
  host-sm; `systemctl reset-failed` before every restart
  attempt.

## Offline gate

`cargo fmt` + `cargo clippy --all-targets` clean;
`cargo test` 41 passed (14 binder-core, 22 camera-provider,
5 host-sm); `cargo build --release --target
aarch64-unknown-linux-musl` `Finished` (built INSIDE
`services/waydroid-aidl/` so the workspace
`.cargo/config.toml` linker applies).

## C-scratch side note

C `sm7.c` (union members `data.ptr.buffer`/`data.ptr.offsets`
fixed) reaches `reply_inner` and `pop_transaction_to_reply`
without the `no transaction stack` dmesg, but the closure
still fails silently (`BR_FAILED_REPLY` client-side); the
stray `/tmp/sm5` holder that produced the bogus
`EBUSY`/`BINDER_SET_CONTEXT_MGR already set` results is
gone - `/tmp/bf3/binder3` is clean. C probes stay `/tmp`
scratch, not in the repo.

## State after this probe

`/dev/host_binderfs/binder` handle 0 + node registration
work end-to-end with the Rust daemons; the container-side
`dumpsys media.camera` 0 -> 3 readout follows in the 0213
HANDOFF entry.

## 0213 part 2 - the kernel log existed all along (binderfs `stats=global`)

**Why dmesg looked silent**: the 7.4-rc3 Rust driver keeps an
in-kernel `TRANSACTION_LOG`/`FAILED_TRANSACTION_LOG` ring
(`transaction.rs:60-63`, `LOG_SIZE=32`) recording per-call
`return_error_line` + `return_error` + `return_error_param`
(`TransactionLogEntry`, `transaction.rs:73-91`). It is NOT
exported by default: `rust_binderfs.c:726` creates the
`binder_logs/` tree **only when the mount carries
`stats=global`** (`init_binder_logs`, called from
`binderfs_fill_super` under `binderfs_stats_mode_global`).
Our `/dev/host_binderfs` unit omits it, and this kernel has
no debugfs binder dir - hence "zero binder lines".

**Trick (no live-domain disruption)**: the logs are
kernel-global `static`s, so a second scratch mount
`mount -t binder -o stats=global binder /tmp/bl` exposes
`/tmp/bl/binder_logs/{transaction_log,failed_transaction_log,
state,transactions,stats}` for ALL domains (ids interleaved
with the C `anbox-binder` stack's entries).

### `failed_transaction_log` verdicts

Format: `<debug_id>: {call|async|reply} from PID:TID to
PID:TID context NAME node N handle H size D:O ret <BR_CODE>/
<-errno> l=<file:line>` (`return_error_line`).

* Earlier broken frames (old sm pids 87927/88137/89578/90147):
  `reply ... ret 29201/-22 l=thread.rs:1434` - `29201` =
  `BR_FAILED_REPLY` (0x7211), and `thread.rs:1434` is the
  `Err` arm of `pop_transaction_to_reply` ("got reply
  transaction with no transaction stack") in `reply_inner`:
  those BC_REPLYs never found a stacked transaction.
* The fixed frame (sm 94555, after `code=0/flags=0` +
  `TYPE_HANDLE` echo): `55792: call ... size 196:0 ret 0/0`
  and `55793: reply ... size 40:8 ret 0/0 l=0` - **the
  kernel-side BC_REPLY path now fully succeeds** (pop,
  `new_reply`, `copy_transaction_data`, `translate_object`,
  `deliver_reply` all clean).

### `BAD_TYPE` is `-ENOTUNIQ = -129`, not `EINVAL`

Correction to the part-1 reading: A14 `errors.h` defines
`BAD_TYPE = _AU(-ENOTUNIQ)` and glibc `ENOTUNIQ = 129`, so
the container's `Status(-129, EX_TRANSACTION_FAILED):
'BAD_TYPE: '` is **libbinder's own status**, produced in
`IPCThreadState::waitForResponse` (A14 `IPCThreadState.cpp`
~1066): `case BR_REPLY: err = mIn.read(&tr, sizeof(tr))` -
`Parcel::read` returns `BAD_TYPE` (-129) when the read
buffer holds the `BR_REPLY` word but **fewer than 64 more
bytes**, then `transact()` wraps it as
`EX_TRANSACTION_FAILED`. (The earlier "statusToString
(EINVAL=22) = BAD_TYPE" derivation was wrong; the kernel
`-22`/`EINVAL` param belonged to the now-fixed
`pop_transaction_to_reply` failure, a different incident.)

### Delivered reply bytes are correct (C probe `sm15`)

`/tmp/opencode/0213-sm15.c` (phone `/tmp/sm15`, run under
sudo) sends the container's exact `checkService` frame and
dereferences the driver's `BR_REPLY` frame:

```
BR_REPLY target=0 cookie=0 code=0 flags=0 size 40:8
data=280566385475584 offsets=280566385475624
data(abs=1): 00000000 00000000 73682a85 00000000
             00000001 00000000 00000000 00000000
             00000000 00000000
offsets: 8
```

i.e. `[EX_NONE, pad, TYPE_HANDLE, flags 0, handle 1,
pad, cookie 0]` + offsets `[8]` - byte-exact AIDL. The
delivered `data.ptr.buffer`/`offsets` are **absolute VAs
inside the receiver's own 1 MB binder mmap** (Rust driver:
`tr.data.ptr.buffer = self.data_address` =
`mapping.address + offset`, `transaction.rs:686`; the C
driver reaches the same contract via `user_buffer_offset`
bookkeeping). A14 libbinder casts the value directly
(`reinterpret_cast<const uint8_t*>(tr.data.ptr.buffer)`,
`IPCThreadState.cpp:1069`) - compatible, do NOT add the
mmap base again in our own clients.

### `reply_inner` anatomy (7.4-rc3, `thread.rs:1429-1479`)

`pop_transaction_to_reply` (stack-based, ignores
`target`/`cookie`) -> `orig.from.is_current_transaction`
-> `push_work(BR_TRANSACTION_COMPLETE)` **before**
`new_reply(...)`; if `new_reply` fails, the sm still gets
`BR_TRANSACTION_COMPLETE` while the container gets
`BR_FAILED_REPLY` + extended error (`deliver_reply(Err
(BR_FAILED_REPLY), &orig, ee)`). Receiver-side
`pop_transaction_replied` matches by `Arc::ptr_eq`, not by
debug_id, so debug-id numbering between request and reply
is irrelevant.

Also re-confirmed: `BC_TRANSACTION`/`BC_REPLY` frames set
`buffers_size = 0` implicitly (`read_transaction_info`,
`thread.rs:1293` `with_buffers_size(0)`; `binder_
transaction_data_sg` carries it at +64 only for
`BC_*_SG`).

# Part 3 (2026-12-18): raw `IBinder` codes, VINTF schema pins, and the 0->3 enumeration root cause

## Raw (non-AIDL) `IBinder` codes on the serve loop

- A14 `BpBinder::pingBinder()` sends `PING_TRANSACTION`
  (`'_PNG'` = `0x5F50_4E47` = `1599098439`, seen on the
  wire against our sm node), and
  `BpBinder::getInterfaceDescriptor()` sends
  `INTERFACE_TRANSACTION` (`'_INT'` = `0x5F49_4E54`) and
  reads a **bare string16** reply - NO `EX_NONE` header
  (`BpBinder.cpp:267-289`).
- Our `dispatch()` ran the AIDL interface-token check
  first, so these codes got `BadToken` ->
  `BR_FAILED_REPLY`. Fixed in `host-sm/src/registry.rs`
  and `camera-provider/src/provider.rs`: handle
  `PING_TRANSACTION`/`SYSPROPS_TRANSACTION` (empty
  success), `INTERFACE_TRANSACTION` (bare descriptor
  string16) and `DUMP_TRANSACTION`/
  `SHELL_COMMAND_TRANSACTION` (`int32 -1` = "no fd
  stream") BEFORE the token check.

## sm16 cross-domain handle proof (kernel level)

- Container C client on `/dev/host_binder`: `checkService`
  returns `BR_REPLY size=32:8` with
  `obj@4 type=73682a85 flags=0 handle=1
  stability=0000003f`; a following `_PNG` on the returned
  handle 1 gets a real `BR_REPLY size=0:0` - the Rust
  kernel's `TYPE_HANDLE` -> ref translation across binder
  domains works from userspace.

## VINTF declaration schema - the 0->3 ROOT CAUSE

- A13 framework SM `getVintfInstances` (frameworks/native
  `cmds/servicemanager/ServiceManager.cpp:173`) splits the
  queried interface at the LAST DOT into `package` +
  `iface`, then calls `getAidlInstances(package, iface)`
  on every manifest (`forEachManifest`).
- Therefore in `<hal format="aidl">`, `<name>` must be the
  PACKAGE (`android.hardware.camera.provider`), NOT the
  fully-qualified interface. The full-interface form
  parses fine (boot OK; `service check` still "found"
  because 0015's `checkService` whitelist forces
  `isDeclared`), but `getAidlInstances` never matches ->
  `CameraProviderManager::tryToAddAidlProvidersLocked`
  (frameworks/av A13
  `services/camera/libcameraservice/common/
  CameraProviderManager.cpp:137`; A13 has `common/`, not
  `common2/`) gets an EMPTY instance list -> no
  `registerForNotifications`/`checkService`/
  `setCallback`/`getCameraIdList` from cameraserver ->
  `dumpsys media.camera` stays `Number of camera devices:
  0` forever.
- Full schema that boots and enumerates on this A13 GSI:
  `format="aidl"`, `<name>android.hardware.camera.
  provider</name>`, `<version>1</version>`,
  `<fqname>ICameraProvider/internal/0</fqname>`, NO
  `<transport>` (A13 rejects it in an AIDL `<hal>`),
  block placed before `<sepolicy>`, mode 644.
- An AIDL `<hal>` added to the FRAMEWORK `/system/etc/
  vintf/manifest.xml` is FATAL on this A13 GSI
  (`first_api_level=28`): `init: critical process 'lmkd'
  exited 4 times before boot completed` ->
  `InitFatalReboot: signal 6` (also seen: netd `exited
  with status 1` -> onrestart zygote SIGKILL, `logd
  received signal 6`, spurious `Service::Reap+1728`
  `signal 11`). Declaration belongs in the vendor overlay
  layer ONLY.
- Overlay traps hit while bisecting: `mv` of an
  `overlay_rw` upper file leaves a **whiteout** that
  hides the lower `/system/etc/vintf/manifest.xml` ->
  ENOENT -> the same fatal reboot; `rm -rf
  /var/lib/waydroid/overlay_rw/system` restores the
  known-good state (boot `t3`, `found`, devices 0).
- `fap-waydroid-omx-fix` (`/usr/libexec/fap-waydroid-
  omx-fix`, `ExecStartPre` of `waydroid-container`)
  regenerates `/var/lib/waydroid/overlay/vendor/etc/vintf/
  manifest.xml` from `images/vendor.img` at EVERY unit
  start and silently dropped the hand-edited AIDL block
  (verified 0 `format="aidl"` hits after a restart). The
  script now injects the AIDL entry inside its own
  rewrite (idempotent: skipped when a `format="aidl"`
  hal already exists).
- The A13 container's `/system/etc/selinux/
  plat_service_contexts:14` already labels
  `android.hardware.camera.provider.ICameraProvider/
  internal/0 u:object_r:hal_camera_service:s0`, so the
  SM's per-instance `canFind` filter
  (`ServiceManager.cpp:460`) does not gate the host
  service.

## kos / reboot / session pins

- Host `/dev/video0` must exist BEFORE `lxc-start` (the
  lxc config bind-mounts it): missing -> `safe_mount:
  1332 No such file or directory` -> post-stop `status
  126`.
- A post-boot `modprobe qcom-camss` hits `deferred probe
  timeout ... Failed to configure power domains: -110`
  (`camcc-sm8650` supplier ordering); rebind does NOT
  recover - a self-reboot does (kos hot-swap + reboot
  restored `qcom-camss`/`camcc-sm8650`/`lyt808`/`ov64b`/
  `imx581` kos, `/dev/video0..18`, `dev-host_binderfs`
  mount and both daemons).
- `lxc.mount.auto = cgroup:ro sys:ro proc` + seccomp
  profile unchanged.
- Container auto-FREEZES when idle: `lxc-attach` hangs
  180+ s -> `lxc-unfreeze -P /var/lib/waydroid/lxc -n
  waydroid` under sudo before/while probing.
- A stopped `waydroid-container.service` only restarts
  the daemon (`waydroid container start`, `Started` in
  the journal) - LXC stays `STOPPED` until a session
  client connects: `loginctl enable-linger phone` +
  `sudo -u phone XDG_RUNTIME_DIR=/run/user/1000
  WAYLAND_DISPLAY=wayland-1 setsid nohup waydroid
  session start` (0213 cold-boot re-test, 04:29).

## A13 `associateClass` failure-signature pin (0213)

- The log line `associateClass: Expecting binder to have
  class '<X>' but descriptor is actually ''` comes from
  the NDK C++ `AIBinder::associateClass`
  (`libs/binder/ndk/ibinder.cpp:118`, A13): it calls
  `getBinder()->getInterfaceDescriptor()` on the inner
  framework `BpBinder` and compares.
- `BpBinder::getInterfaceDescriptor`
  (`libs/binder/BpBinder.cpp:220`, A13): sends
  `INTERFACE_TRANSACTION` with `data.markForBinder(thiz)`
  (a 24 B `BINDER_TYPE_BINDER` + stability int32,
  offsets `[0]`, `data_size=28`), and ONLY on
  `err == NO_ERROR` caches `String16(res(
  reply.readString16()))`; otherwise it returns the
  still-empty `mDescriptorCache` (`''`).
- `Parcel::readString16` logs `Reading a NULL string
  not supported here.` when `readString16Inplace`
  returns nullptr, i.e. when the reply's first int32 is
  `0xFFFFFFFF` (a NULL string). That is exactly what
  `Parcel::setError(UNKNOWN_TRANSACTION)` - written by
  `BpBinder::transact` when `getReply` consumed a
  `BR_FAILED_REPLY` (`res = UNKNOWN_TRANSACTION`, -1) -
  leaves in the reply Parcel. So the container-side
  symptom means the kernel did NOT match our `BC_REPLY`
  to cameraserver's pending `_NTF` transaction, even
  though the same node answers the sm18/sm19 C probes
  with `BR_REPLY size=102`.
- Frame diff of the working vs failing `BC_REPLY`s
  (host-sm `checkService` reply works; provider `_NTF`
  reply fails): the ONLY field difference left after
  code/flags/cookie/sender zeroing is
  `target_handle` - 0 on every accepted reply vs the
  incoming `BR_TRANSACTION`'s local handle (1) on the
  failing one; the sm18/sm19 C probes also send
  `target_handle = 0`. A13's C kernel ignores
  `target_handle` on `BC_REPLY`, so the 7.4-rc3 Rust
  driver apparently consults it when resolving the
  pending transaction - `encode_reply_with_sizes` now
  hardcodes 0 (single-variable test in flight).

## 0213 FINAL VERDICT: `BC_FREE_BUFFER` is the 0→3 blocker (0158 step 3)

The `target_handle` theory above was wrong - the last
field matrix (`cookie=1/0`, `sender_*=0`,
`target_handle=0`, gate66-68) still yielded `0`, and
the reply frame proved byte-clean. The actual defect
is a **7.4-rc3 fap Rust-binder kernel bug** around
`BC_FREE_BUFFER`, found with `binder-core`
`examples/host_probe.rs` (this crate, static musl, run
INSIDE the container against `/dev/host_binder`):

- **A13 `Parcel::markForBinder` pin**: for a non-Rpc
  `BpBinder` it is a **no-op** (`if (binder &&
  remoteBinder() && isRpcBinder()) markForRpc(...)` -
  A13 `Parcel.cpp`), so `getInterfaceDescriptor`'s
  `_NTF` request is a totally EMPTY parcel
  (`data_size=0`, `data.ptr.buffer=nullptr`), not the
  28 B `markForBinder` object the A14 implementation
  writes. `host_probe` sending the empty shape still
  succeeded - request shape is not the trigger.
- **Clean-stream proof (container namespace)**: an
  A13-shaped client that never frees gets
  `Noop, TransactionComplete, BR_REPLY(handle 32 B)`
  then `Noop, IncRefs, Acquire, TransactionComplete,
  BR_REPLY(data_size=102, flags=0, cookie=0,
  target=0)` and prints
  `_NTF -> descriptor=Some("...ICameraProvider")` -
  identical on the host (`/dev/host_binderfs/binder`).
  Kernel + both daemons are innocent for such a
  client.
- **Trigger minimization** (`PROBE_NO_FREE` /
  `PROBE_NO_REFS` / `PROBE_FREE_LATE` env switches):

  | sequence                              | next `_NTF`        |
  |---------------------------------------|--------------------|
  | checkService, free, refs, _NTF        | BR_FAILED_REPLY    |
  | checkService, refs, _NTF (no free)    | BR_REPLY 102 B OK  |
  | checkService, free, _NTF (no refs)    | BR_FAILED_REPLY    |
  | checkService, _NTF, free, _NTF2       | BR_REPLY OK        |

  `BC_FREE_BUFFER` alone is the poison, and only
  while the driver's **deferred** `BR_INCREFS`/
  `BR_ACQUIRE` words for the just-delivered reply's
  handle are still queued on the requester thread
  (they appear at the HEAD of the NEXT read - see the
  clean trace above). Freeing after that read drains
  them and the proc state survives.
- **Code path** (`/tmp/waffle-base/drivers/android/
  binder/thread.rs`, kernel 7.4.0-rc3-fap-waffle+):
  `BC_FREE_BUFFER` (1532-1542) calls
  `buffer.looper_need_return_on_free()` ->
  `looper_need_return = true`; the read wait
  (644) returns early leaving the deferred words on
  `work_list`; the per-thread `return_work` ListArc
  singleton (`push_return_work` 348-357:
  `pr_warn_ratelimited!("Thread return work is
  already in use.")` -> `PushWorkRes::Ok` drop) and
  `pop_transaction_to_reply`
  (`current_transaction.take().ok_or(EINVAL)`, 373)
  then fail the server's `BC_REPLY` match; the error
  path (1337) pushes `BR_FAILED_REPLY` to the
  requester. A13 `waitForResponse` maps it to
  `FAILED_TRANSACTION` -> `reply->setError(-129)` ->
  `readInt32` returns the negative error as the
  string length -> `E Parcel: Reading a NULL string
  not supported here.` -> `descriptor ''` ->
  `Number of camera devices: 0`. (The earlier
  `UNKNOWN_TRANSACTION(-1)` attribution refines to
  `FAILED_TRANSACTION(-129)` - any negative `mError`
  produces the same NULL-string signature.)
- **Why our daemons/C probes never saw it**: they
  never send `BC_FREE_BUFFER` (the Rust `call()` keeps
  reply buffers; sm18/sm19 C probes never free).
  Every real A13 libbinder client frees after every
  reply (`IPCThreadState::freeBuffer`), so this bug
  blocks ALL container-side host-AIDL use.
- **Fix**: kernel patch in
  `kernels/qcom-sm8650/patches/` (interaction of
  `looper_need_return` with deferred `return_work`
  items — **superseded**: see "0213 KERNEL FIX" below
  for the pinned `update_ref` handle-retirement
  mechanism and the landed patch); binder is `=y`
  (not hot-swappable) so the 0→3 gate waits for the
  owner-side Image flash. The 0015 libbinder patch is
  exonerated - no `SetIsHost`/`freeBuffer`/`mIn`
  change is needed.

## sm20 request-fd artifact pin (0213)

`sm20/23/24` (`BC_REPLY` written on the REQUESTER's
own fd, which never received that `BR_TRANSACTION`)
always answer `BR_NOOP + BR_FAILED_REPLY` - the
kernel has no pending record for that fd to reply
to. Do NOT read cookie/flags semantics from sm20
runs; `sm18/sm19` (pure requester, prints
`size=102`) and `host_probe` are the valid C/Rust
requester references. A13 `markForBinder`
`flags=0x80000100` (`PRIORITY_5|ACCEPTS_FDS`) was
also tested (sm24) - request-side `flags` is not
the trigger either.

## 0213 KERNEL FIX: exact mechanism + patch (2026-12-18)

The dmesg triple per failing run closes the loop (timestamps
align with gate81/82/84 runs):

```
binder: PID:PID no such ref 1            <- BC_INCREFS, entry gone
binder: PID:PID no such ref 1            <- BC_ACQUIRE,  entry gone
binder: PID:PID got transaction to invalid handle 1  <- _NTF ENOENT
```

Sequence (`Process::update_ref`, process.rs:968, 7.4-rc3
fap-waffle+ `9359fc74`):

1. `checkService` reply contains the provider's binder object;
   the requester-side translation
   (`transfer_binder_object` -> `insert_or_update_handle`)
   creates `by_handle[1]` with `NodeRef.strong_count=1`
   (`new_node_ref_with_thread` -> `(1, 0)`).
2. A13 `IPCThreadState` frees the reply buffer BEFORE its
   `BC_INCREFS/BC_ACQUIRE`: `cleanup_object` ->
   `update_ref(inc=false)` -> `NodeRef::update` 1->0,
   `other_count == 0` -> true -> `update_ref` retires
   `by_handle[1]`/`by_node[1]` + `handle_is_present.release_id`.
3. The queued `BC_INCREFS/BC_ACQUIRE` hit the `else` branch ->
   `no such ref 1` x2; the next `BC_TRANSACTION(handle=1)`
   -> `get_transaction_node` -> ENOENT (`got transaction to
   invalid handle 1`) -> EINVAL -> `transaction()` error path
   `push_return_work(BR_FAILED_REPLY)` -> requester sees
   `Noop + BR_FAILED_REPLY` (no `TransactionComplete` in the
   `host_probe` trace) -> A13 `setError(-129)` -> `Reading a
   NULL string` -> `descriptor ''` -> `Number of camera
   devices: 0`.

This also explains the `free-late` pass: `BC_INCREFS/BC_ACQUIRE`
arrive first (1->2), the later free's 2->1 keeps the entry; and
the `no-free` pass trivially. The earlier `got reply
transaction with no transaction stack` entries are the sm20
`BC_REPLY`-on-requester-fd artifact, not this bug.

**Patch** `kernels/qcom-sm8650/patches/
0213-android-binder-keep-handle-on-zero-decref.patch`
(generated by `0213-edit.py` + `0213-replay.sh` on `9359fc74` +
the 148-patch series, 32-line diff): `update_ref` keeps the
`by_handle`/`by_node` mapping when a decrement reaches zero —
the node's internal refcount drop inside `NodeRef::update()` is
preserved, the entry lives until process exit
(`deferred_release`), a later `BC_INCREFS` revives the count
0->1 and `get_transaction_node` keeps resolving. This matches
the driver's own node.rs invariant ("if `active_inc_refs` is
non-zero, postpone any `BR_RELEASE`/`BR_DECREFS` notifications
until the pending operations complete") — a zeroing decref from
`BC_FREE_BUFFER` must not retire a handle whose deferred
`BR_INCREFS`/`BR_ACQUIRE` words are still queued. `fap.config`
binder block re-enabled (revert of a579c66) so the next
owner-side Image carries binder `=y` + this patch; the 0->3
sub-gate re-runs after the flash.

## 0213 POST-V2-FLASH: associateClass '' residual - kernel BR_REPLY exonerated (2026-12-18)

With `#4` (v2 patch) flashed, the cold-boot flow reaches
`checkService -> handle=1` + daemon `serve _NTF -> ok`, but the
container still logs `associateClass ... descriptor is actually
''`. `host_probe` `PROBE_RAW` now hex-dumps the exact bytes A13's
`mIn.read(&tr, 64)` parses - the kernel reply framing is
exonerated on-device across every client-side delta:

```
BR bytes[76]: 0c720000 06720000 03724080 <tr:64B>
  BR_NOOP(4) + BR_NOOP(4) + BR_REPLY(_IOR('r',3,64)=0x80407203)
  + 4 B pad (8-aligns the tr) - read_consumed=76 exactly.
_NTF tr words: target=0 cookie=0 code=0 flags=0 sender=0/0
  data_size=102 offsets_size=0 data_ptr=vm+0 offsets_ptr=0
checkService tr:  data_size=32 offsets_size=8
  data_ptr=vm+0 offsets_ptr=vm+32
readString16Inplace emulation on the real body:
  size=48 avail=98 need=98 str[48]==0 -> OK
```

Single-variable probes, all IDENTICAL frames (container, `/dev/host_binder`):

| variant | why A13-relevant | result |
| --- | --- | --- |
| `PROBE_READ_BUF=256` | A13 `mIn.setDataCapacity(256)` | same 76 B frame, `rel=0` |
| `PROBE_ACCEPT_FDS=1` | A13 `transact` ORs `TF_ACCEPT_FDS` (0x10) | same 76 B frame |
| default 64 KiB | earlier runs | same 76 B frame |

Millisecond correlation (host journal is UTC via `-o short-precise --utc`,
logcat epoch UTC - the +0100 offset trap no longer applies):

```
1797584761.872  ServiceManager: queryHostService(...) found host binder
1797584761.873  E Parcel: Reading a NULL string not supported here.
1797584761.873  E cameraserver: associateClass: ... descriptor is actually ''
09:06:01.872948 waydroid-host-sm: checkService ... -> TYPE_HANDLE 1
09:06:01.873428 waydroid-camera-provider: serve cookie=1 code=1598968902 -> ok
```

A13 consumed the reply the daemon logged `ok` for - the same
`data_size=102` the probe reads fine microseconds later.

**Narrowed contradiction.** A13 `BpBinder::getInterfaceDescriptor`
disassembly: `cbnz w0` skips `setTo` on nonzero transact status and
returns the cached empty `String16` WITHOUT any `E Parcel` log; the
observed log therefore proves `transact -> OK` AND
`readString16Inplace -> nullptr`. Against A13 `Parcel.cpp` guards
(`size<0||>=INT32_MAX` / `readInplace((size+1)*2)` / `str[size]==0`)
the only way to get `OK`+nullptr with a valid body is
`mDataSize < 4` (readInt32 fails, `size` stays 0, `readInplace(2)`
-> NO_MEMORY): A13's Parcel saw `tr.data_size < 4`, while the probe's
`read()` on the same driver/daemon/call reports 102. The 0015 patch
was re-audited hunk-by-hunk (`self(isHost)`, `SetIsHost`,
`isHostMappedAddress` freeBuffer routing, `queryHostService`) - no
`mIn`/`ipcSetDataReference` modification. Driver `UserError` bit is
ON by default (`rust_binderfs.c:56` `debug_mask` 0644, `debug.rs:38`)
and post-flash dmesg is clean, so no `got reply transaction with no
transaction stack`-class user error fired on A13's fd.

**Next discriminators** (both need a build, userspace is exhausted):
(1) kernel `debug_mask=0x3FF` (`ReadWrite|Transaction|FreeBuffer`)
in the next kos/Image to print every `BR_REPLY` size written to A13's
thread; (2) A13 libbinder `getInterfaceDescriptor` logging of
`transact` status + `reply->dataSize()` (`base-patches-33` tree +
image flash). Until then the `0 -> 3` sub-gate stays open with the
kernel and daemon sides each proven correct in isolation.

**Discriminator (1) built (2026-12-18):** patch
`0215-android-binder-readonly-br-reply-size-trace.patch`
(series 150) adds `binder_debug!(ReadWrite, "write to pid {}
code {:#x} data_size {} offsets_size {} cookie {:#x} flags
{:#x}")` at the single `do_work` write site
(`transaction.rs`, before `write_code(code)` +
`write_payload(&*tr)`) - it prints exactly what the kernel
puts into the read buffer for BR_REPLY/BR_TRANSACTION.
Read-only, silent until `echo 0x3ff >
/sys/module/binder/parameters/debug_mask`. Slim Image
`20261218-0215-br-reply-trace` (BUILDINFO `9359fc74 + 150
patches`) staged on both hosts, awaiting the owner flash.

## 0215 LIVE ON #5: BR_REPLY(0) shadow on A13's thread + auto-freeze root cause (2026-12-18)

Owner flashed the 0215 Image (`#5`); with `debug_mask=0x3ff`
(live 0644 knob) the kernel printed the write-site headers.
Host pid of the container `cameraserver` (`pgrep -f
^/system/bin/cameraserver` ON THE HOST - dmesg logs HOST pids,
not the container-namespace `108/1844` from `lxc-attach`):

```
[1912.174432] binder: 4801:4801 write BR_REPLY data_size 0  offsets 0
[1912.175159] binder: 4801:4801 write BR_REPLY data_size 32 offsets 8
[1912.175414] binder: 4801:4801 write BR_REPLY data_size 4  offsets 0
[1912.175828] binder: 4801:4801 write BR_REPLY data_size 4  offsets 0
[1912.176602] binder: 4801:4801 write BR_REPLY data_size 8  offsets 0
```

**An empty `BR_REPLY(data_size=0)` precedes the real
`checkService` `32/8` on the SAME thread by 0.7 ms** - exactly
the `mDataSize < 4` condition deduced from A13 `Parcel.cpp`. No
`Thread return work is already in use` pr_warn anywhere (the
single-slot `return_work` collision hypothesis is ruled out);
the daemon journal shows ONE `checkService -> TYPE_HANDLE 1` +
ONE `serve _NTF -> ok` per attempt (no daemon-side double
BC_REPLY). `call()`/`serve_loop` guard `write_consumed !=
write_size` (serve.rs:446), so a split BC_REPLY is excluded
too.

**Residual ambiguity (fixed in 0215 v2):** the task opens BOTH
`/dev/binder` (container domain - its own servicemanager answers
`checkService` null with an EMPTY parcel, `data_size 0`) and
`/dev/host_binder` (host domain - sm answers `32/8`), and the
module tags every write only with `pid:tid`. Cross-domain
interleaving on one task vs a true same-fd shadow cannot be
told apart from v1's line. 0215 v2 appends `ctx {:?}` printing
`to.ctx.name` (`Context::name`, context.rs:50 = the binderfs
device name `binder`/`host_binder`; `CString` has no `Display`,
hence `{:?}`) - one capture then pins kernel-double-reply
(same ctx) vs 0015-client-state (different ctx), before chasing
the layer. Build gotchas pinned: v1's `to.debug_id` failed
(E0609 - `debug_id` lives on `NodeRefInfo`, process.rs:351, not
`Process`; `Process::ctx`, process.rs:447, is the domain), and
`ctx {}` on a `CString` failed (E0277). `Number of camera
devices: 0` persists meanwhile.

**Auto-freeze root cause (recurring `lxc-attach` hangs):**
Android's `system_suspend` service inside the container is
broken on this image - init logs `createProcessGroup(1000, 39)
failed for service 'system_suspend': Read-only file system` -
and when Android sleeps it calls the host D-Bus
`id.waydro.ContainerManager.Freeze` (container_manager.py:47
-> lxc.py `lxc-freeze`); nothing wakes a headless container.
Footgun: the `waydroid shell/logcat` helpers UNFREEZE a FROZEN
container to run, then RE-FREEZE on exit (`lxc.py:453` ->
`:507`), which is why the helper-based flows kept re-freezing
while raw `lxc-attach` calls just stalled. **Fix applied:
`lxc-attach ... svc power stayon true`** (screen stays on ->
Android never suspends -> no Freeze; verified RUNNING for
>90 s). `waydroid autofreeze` does not exist in 1.6.3.
Protocol for stuck batches: check `lxc-info` `State: FROZEN`
-> `lxc-unfreeze` -> the pending ssh completes (no re-run).

## 0215 v2 post-flash `ctx` census + `PROBE_STALE` (2026-12-18, image `7e8184ff…`)

**Host-domain `ctx` resolved:** `/dev/host_binderfs` is mounted by
`systemd/dev-host_binderfs.mount` and its node created by
`host-binderfs-node.service` ExecStart
`/usr/local/bin/binderfs-ctl-add /dev/host_binderfs/binder-control binder`
- the `Context::name` is the literal string `binder`. So the 0215 v2
`ctx "binder"` lines ARE the host-AIDL domain (there is no separate
`host_binder` name to grep); the container instances are
`anbox-binder`/`anbox-hwbinder`. The earlier "host-domain ctx never
observed" reading was a naming assumption, not a driver gap: every
`3890:3890 write ... ctx "binder"` line is host-sm on
`/dev/host_binderfs/binder`.

**`PROBE_STALE` reproduction (userspace, no flash):**
`host_probe PROBE_STALE=1` (aarch64-musl, pushed to container
`/tmp/host_probe`) sends `checkService ICameraProvider/internal/0`
(drained, `BR_REPLY 32/8 -> handle=1`), then a SECOND sync
`checkService stale.probe/0` via `bc_write_read` whose 64 B read
buffer returns only `BR_NOOP` (`ATLH_BINDER_TRACE=1` line
`bc_write_read: n=4 words=["0x0000720c"]`), leaving the daemon's
`BR_REPLY(0)` queued (host-sm journal: `checkService stale.probe/0
-> null` - an EMPTY parcel, AOSP null semantics), then calls
`_NTF` (`code 1598968902`) on handle 1. Full unfiltered dmesg
(`debug_mask=0x3ff`, 7.4-rc3 Rust driver):

```
binder: 3890:3890 write to pid 3890 code 0x80407202 data_size 196 ... ctx "binder"
binder: 5465:5465 write to pid 5465 code 0x80407203 data_size 32 offsets_size 8 ... ctx "binder"
binder: got new transaction with bad transaction stack
binder: 5465:5465 transaction call to 3891:0 failed EINVAL, code 1598968902 size 0-0 line thread.rs:1394
binder: 3890:3890 write to pid 3890 code 0x80407202 data_size 104 ... ctx "binder"
binder: 3890:3890 error while translating object: ENOENT
binder: 3890:3890 transaction reply to 5465:5465 failed ENOENT, code 0 size 32-8 line thread.rs:756
```

Mechanism pinned on-device:
- `Thread::read()` (thread.rs:1589 `read_len = read_size -
  read_consumed`) never dequeues while the remaining buffer is
  below the `binder_transaction_data_secctx`+4 = 68 B gate, so a
  64 B `read_size` returns just the `BR_NOOP` placeholder (4 B)
  and the sync transaction's `BR_REPLY` stays on the thread's
  work list with `inner.current_transaction` still set
  (`transaction_inner` only clears it when `BR_REPLY` is
  delivered to userspace).
- The next `BC_TRANSACTION` from the same thread then fails
  `top_of_transaction_stack`/`is_stacked_on` ->
  `UserError "got new transaction with bad transaction stack"` +
  `EINVAL` at thread.rs:1394 (the `_NTF` never reaches the
  provider: no 4th `BR_TRANSACTION` to 3890, no provider
  `serve` journal line), the target's `BC_REPLY` for the FIRST
  call fails `ENOENT` at thread.rs:756 (`pop_transaction_to_reply`
  stack mismatch), and the caller hangs in `rust_binder_wait`
  until `timeout` kills it (`exit=124`, then
  `flushing process`/`releasing process`).
- `PROBE_STALE_READ=8` and `PROBE_READ_BUF=256` variants hang
  identically (the gate is about the *stale* call's own 64 B
  read, and `call_raw`'s `max(68, ...)` floor cannot retroactively
  drain it). `bc_write_read` needed its own `enter_looper()` (a
  non-looper thread's deliveries route through
  `should_use_process_work_queue()`).

**Consequence for the A13 `associateClass ''` chase:** on THIS
7.4-rc3 Rust driver a left-queued `BR_REPLY(0)` turns the NEXT
sync call into `EINVAL` + hang - it does NOT reproduce A13's
`Reading a NULL string`/`''`, which requires the empty
`BR_REPLY(0)` to be *delivered* into a later read (A13's
`mIn.setDataCapacity(256)` always clears the 68 B gate). Combined
with the #5/#6 capture (`write to pid 3954 code 0x80407203
data_size 0` at dmesg 128.336640, `ctx "anbox-binder"` = the
CONTAINER servicemanager's null `checkService` reply, 0.53 s
before `associateClass ... ''`), the leading explanation narrows
to the 0015 dual-domain client state: cameraserver's own
container-fd null reply lands in the thread's shared `mIn`, and
the following `getInterfaceDescriptor` read consumes that empty
parcel instead of a fresh host-fd `_NTF` reply. Next discriminator
is therefore A13-side `mIn` ordering per domain (0015), not the
kernel reply framing - the 0215 v2 kernel trace has exonerated
the write site.
