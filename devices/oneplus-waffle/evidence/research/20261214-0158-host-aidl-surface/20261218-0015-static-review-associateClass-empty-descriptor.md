# 0015 static review: why `associateClass` sees `''` (2026-12-18)

Review of the reference patch
`0015-libbinder-Support-host-AIDL-services-via-dev-host-binder.patch`
(this directory) against the on-device 0213/0215 v2 captures
(`../../probes/20261217-0213-rust-binder-ondevice-findings.md`).
Goal: explain `E Parcel: Reading a NULL string` ->
`associateClass ... ''` -> `Number of camera devices: 0` WITHOUT
the missing `base-patches-33` tree, and pin the exact 0015 v2
hunks to apply when it returns.

## The flaw: `reply->SetIsHost` lands AFTER the reply is read

0015 gives every thread TWO `IPCThreadState`s (`gTLS` +
`gHostTLS`, `self(bool isHost)`, patch lines 238-256), each with
its own `mIn`/`mOut` and `mProcess = ProcessState::self(isHost)`
(lines 320-333) - so the *ioctl* domain is correct per instance.
Parcel-level object routing then hinges on `Parcel::mIsHost`,
defaulted to `false` in `initState()` (line 622) and consulted by
`unflattenBinder` (line 548: `ProcessState::self(mIsHost)`),
`acquire_object`/`release_object` (587/596/605) and `appendFrom`
(578).

`BpBinder::transact` (lines 108-120) sets the flag in the WRONG
ORDER:

```cpp
data.SetIsHost(isHostBinderHandle());
status = IPCThreadState::self(isHostBinderHandle())
                 ->transact(binderHandle(), code, data, reply, flags);
if (reply != nullptr) {
    reply->SetIsHost(isHostBinderHandle());   // <-- AFTER the read
}
```

A13 `IPCThreadState::transact` fills the CALLER's `reply` Parcel
via `setReplyData` (moving `mIn`'s data/objects references)
BEFORE the AIDL stub consumes it. The AIDL-generated
`_reply` Parcel is a plain `Parcel _reply;` -> `mIsHost=false`,
and `Parcel::setReplyData` does not propagate `mIn`'s flag.
`reply->SetIsHost(...)` runs only after `transact()` returns -
too late for every `readStrongBinder` on that reply.

## The failing call chain (`queryHostService`)

`ServiceManagerShim::checkService` (lines 477-491): container SM
returns null for the whitelisted
`android.hardware.camera.provider.ICameraProvider/internal/0`
-> `queryHostService(name)` (lines 441-472) ->
`hostSm->checkService(name, &out)` - an AIDL call on the host
context object, so `BpBinder::transact` uses
`IPCThreadState::self(true)` (correct host fd, correct
`mOut`/ioctl) but consumes the reply from the stub's
`mIsHost=false` `_reply`:

- `_reply.readException()` -> EX_NONE (kernel `BR_REPLY 32/8`,
  host-sm journal `checkService ... -> TYPE_HANDLE 1` - the
  host call itself SUCCEEDS, as every capture shows).
- `_reply.readStrongBinder(&out)` -> `unflattenBinder`
  `BINDER_TYPE_HANDLE` -> `ProcessState::self(false)` = the
  CONTAINER ProcessState -> `getStrongProxyForHandle(1)` ->
  `out` is a **container-domain BpBinder carrying the host
  handle number 1**.

`interface_cast<ICameraProvider>(out)` then builds
`BpCameraProvider` on that misclassified proxy, and the AIDL
class association calls `getInterfaceDescriptor()` ->
`_NTF` on **container-fd handle 1**, not the host fd.

## Match against every on-device capture

- 0215 v2 `#6` clean window (`setprop ctl.restart cameraserver`,
  40 s, `debug_mask=0x3ff`): host-domain (`ctx "binder"`, the
  literal name `binder` from `binderfs-ctl-add ... binder`)
  writes to cameraserver in the `associateClass` millisecond:
  ZERO - the `_NTF` never reached the host fd at all.
- `write to pid 3954 code 0x80407203 BR_REPLY data_size 0` at
  dmesg 128.336640 with `ctx "anbox-binder"` = a CONTAINER-domain
  empty reply to cameraserver, 0.53 s before
  `associateClass ... ''` at 128.870: the misclassified proxy's
  first container-fd transaction answered with an empty parcel.
- `E Parcel: Reading a NULL string not supported here.`:
  `getInterfaceDescriptor`'s `readString16` on that empty
  `BR_REPLY(0)` -> `mDataSize < 4` -> nullptr -> BpBinder caches
  `mDescriptor=''` (fast path: later attempts return the cache
  with NO transaction - explaining the absent fresh `_NTF`).
- Host daemons log `checkService -> TYPE_HANDLE 1` +
  `serve cookie=1 code=1598968902 (_NTF) -> ok`: the host-sm
  query works and the provider answers `_NTF` for attempts that
  DO use a host-domain proxy (e.g. `host_probe`, which builds
  its own handle path) - neither proves cameraserver's proxy is
  host-classified.
- 0215 v2 kernel trace + `PROBE_STALE` exonerated the driver's
  reply framing (BR_REPLY(102) byte-stable; stale-queue
  behavior differs on A13 by design), leaving the A13 client as
  the only layer that can produce a container-domain `_NTF` -
  exactly this hunk.

## Proposed 0015 v2 hunks (uncompiled - apply when `base-patches-33` returns)

**Lineage verified 2026-12-18:** the upstream stack lives at
`waydroid/android_vendor_waydroid` ->
`waydroid-patches/base-patches-33/frameworks/native/` (the old
standalone `waydroid/waydroid-patches` repo path 404s). The
reference copy in this directory is byte-identical to
`raw.githubusercontent.com/.../0015-libbinder-Support-host-AIDL-services-via-dev-host-binder.patch`
(diff: only our `# SPDX-License-Identifier:` header line). The
follow-up is pinned as an apply-ready file:
`0016-libbinder-set-reply-SetIsHost-before-transact-for-host-AIDL.patch`
(this directory; hunks computed from 0015's post-patch
`+317,13`/`+905,9` line numbering, counts verified, and
`git apply --check` validated against synthetic post-0015 line
regions - `bfbf8d0`).

**Validated against the real tree 2026-12-18:** the A13 stack is
LineageOS 20-based, so the base is
`github.com/LineageOS/android_frameworks_native` branch
`lineage-20.0` (shallow-cloned `366f0d22`). `git apply` of 0015
succeeds on the live files (hunks land with -1/-6 line offsets -
the reference copy's offsets lag current `lineage-20.0`
slightly; `patch(1)`/`git apply` tolerate the drift), then
0016 `git apply --check` + `git apply` both succeed on the
resulting real post-0015 files (0016 hunk 2 lands at 906,
offset -6). The apply step is fully de-risked; only the
libbinder rebuild into the Waydroid image remains.

1. `libs/binder/BpBinder.cpp` - set the flag BEFORE the call
   consumes the reply:

```cpp
-            data.SetIsHost(isHostBinderHandle());
-            status = IPCThreadState::self(isHostBinderHandle())
-                             ->transact(binderHandle(), code, data, reply, flags);
-            if (reply != nullptr) {
-                reply->SetIsHost(isHostBinderHandle());
-            }
+            data.SetIsHost(isHostBinderHandle());
+            // 0015 v2: setReplyData() moves the BR_REPLY's
+            // data+objects into `reply` INSIDE transact(), and
+            // the AIDL stub reads strong binders from it there;
+            // SetIsHost after the call is too late ->
+            // unflattenBinder used the container ProcessState
+            // and handed cameraserver a container-fd proxy for
+            // a host handle (associateClass '' -> 0 devices).
+            if (reply != nullptr) {
+                reply->SetIsHost(isHostBinderHandle());
+            }
+            status = IPCThreadState::self(isHostBinderHandle())
+                             ->transact(binderHandle(), code, data, reply, flags);
```

2. `libs/binder/IPCThreadState.cpp` - belt and braces: stamp the
   instance's own parcels in the constructor (covers direct
   `mIn` consumers and `flushCommands` paths):

```cpp
      mIn.setDataCapacity(256);
      mOut.setDataCapacity(256);
+     mIn.SetIsHost(mIsHost);
+     mOut.SetIsHost(mIsHost);
```

(If `setReplyData` re-primes `reply` from `mIn` without copying
`mIsHost`, hunk 1 alone suffices for the stub path; land both -
hunk 2 also fixes `executeCommand`-adjacent uses of `mOut` on
the host instance.)

## Verification plan (once the tree is back)

- Rebuild libbinder with 0015 + v2 hunks into the Waydroid
  system image (no kernel flash needed).
- `logcat -s Parcel:V ServiceManager:V` +
  `dumpsys media.camera | grep 'Number of camera devices'`:
  expect `3` and no `Reading a NULL string`.
- 0215 v2 kernel trace still on the image: expect fresh
  `write to pid <cameraserver> ... ctx "binder"`
  `BR_REPLY data_size 102` lines inside the `associateClass`
  window (host-domain `_NTF` now actually sent).
- Then proceed to 0158 step 4 (`ICameraDevice::open`/
  `getCameraCharacteristics` - `device.rs`/`session.rs`
  already scaffolded) and resume the C A/B loop per ADR 0007.
