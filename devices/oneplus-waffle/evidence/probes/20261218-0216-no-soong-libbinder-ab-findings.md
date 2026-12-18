# 0216 - no-soong libbinder A/B: 0015/0016 patches exonerated; two distinct blockers pinned

Date: 2026-12-18. Runner use: **phone** (`atl-oneplus12`), Waydroid overlay
`/var/lib/waydroid/overlay_rw/system/system/lib64/libbinder.so` (doubled
`system/`), kernel = 0215 v2 `ctx`-trace image (`7e8184ff...`,
`20261218-0215v2-ctx-trace/fap-boot_b.img`), `debug_mask=0x3ff` set this
session. All host-pid dmesg numbers are HOST namespace pids (container
namespace pids differ; resolve with `pgrep -P $(lxc-info -pH) NAME`).

## Artifacts (rebuild-reproducible after a /tmp/opencode wipe)

* `no-soong-build/build-libbinder.sh` + `shims/` now committed; a fresh
  workspace re-fetched the same tarballs (libbase/liblog `android13-release`
  archives, fmt 8.1.1) and reproduced byte-identical outputs:
  * 0015+0016: `c9deacd1747dc7d095cbaa4faa6bbffcaafdf3b7c8f7f2e5d60457e22d61960f`
    (1369456 B, phone `/tmp/keep.so`)
  * vanilla A13 (`~/Develop/a13-fn-vanilla`, no 0015/0016):
    `62ea3d824382565a24872087589760df5e8a510382ea8a97433dc2acf839541b`
    (1355264 B, phone `/tmp/lbv.so`)
  * +150 ms `__attribute__((constructor)) usleep` timing shim:
    `fcf30a37b983f8849f4c9efccd4b16311bcf6a436f272bbcb892b8af9054a41d`
    (`/tmp/timing.so`)
  * temporary `Parcel::unflattenBinder` ALOGD probe build:
    `ddd05a6da9b5ba393b7e27115b3451cc70f76c7b836b9ae8561948edbac0f323`
    (`/tmp/dbg.so`; the one-line edit was reverted in the a13 tree afterwards)
* Workspace gotchas re-pinned: SDK-35 `aidl` needs `--header_out gen -o gen`
  (not `-o gen` alone: `ERROR: Header output directory is not set`), the
  `binder/Delegate.h` shim must be on `-I $C/shim-include` (missing from the
  first committed script revision - fixed), `sp<Delegator>::cast(delegate(cb))`
  rewritten to `::make(cb)`, and `utils/CallStack.h` for A13 lives in
  `system/core/libutils/include` (NOT `system/libbacktrace`, which has no
  `android13-release` branch; only `backtrace/backtrace_constants.h` needs the
  shim). `liblog`/`libbase` tarballs must be fetched serially (parallel
  `curl & wait` raced and lost an output file twice).
* Base image `libbinder.so` sha (lowerdir `/var/lib/waydroid/rootfs`, and
  loop-mounted `system.img`): `035d4c30908787f31fe1b721999bb44a4e8000ced63f187e8cadf3a49f9f0aa4`.
* `readelf -d` base vs ours: base `NEEDED` = libbase,liblog,libcutils,libutils,
  libc++,libc,libm,libdl; ours = libstdc++,libutils,libcutils,liblog,libm,
  libdl,libc (no libbase - statically linked in; extra libstdc++ - bionic
  shim). Both benign; no missing libbinder-class exports.

## `/dev/block` environment fix - verified 3/3

`config_nodes` entry `lxc.mount.entry = none dev/block tmpfs
nosuid,mode=0755,create=dir 0 0` (backup `config_nodes.0216.bak`) closes the
A13 first-stage gap (`first_stage_init.cpp:236-239` never creates
`/dev/block`, so `vold main.cpp:89 mkdir("/dev/block/vold")` failed ->
`reboot,vold-failed`). Base-whiteout boots reached
`[16:19:34] / [16:22:51] / [16:29:52] Android with user 0 is ready` (3/3).

## A/B verdict: the 0015/0016 patch set is NOT the early-boot regression

Session journal (host boot, one `journalctl -b` window):

| time (local) | overlay lib | result |
|---|---|---|
| 15:47 | base (whiteout) | ready 15:47:49 |
| 15:52 | 0016 `c9deacd1` | reboot,vold-failed |
| 16:00 | vanilla `62ea3d82` | reboot,vold-failed |
| 16:14 | vanilla (strace boot) | reboot,vold-failed; `BINDER_SET_CONTEXT_MGR_EXT = 0` x3 (pids 30981-3) |
| 16:26 | timing `fcf30a37` | reboot,vold-failed |
| 16:19/16:22/16:29 | base (whiteout) | ready x3 |

Vanilla A13 (no 0015/0016 hunks, same NDK-r27 toolchain + SDK-35 AIDL
codegen + shims) fails exactly like the 0016 build -> the 0016 `SetIsHost`
ordering and hunk 2 are exonerated for this symptom; the difference lives in
the build artifacts vs the soong-built base lib.

## Boot-path kernel signature: `Failed to get security ctx for id 0: EOPNOTSUPP`

Failing sessions (0016 and vanilla alike) log a burst, e.g. 15708.935-15709:

```
binder: Failed to get security ctx for id 0: EOPNOTSUPP
binder: 30469:30469 transaction call to 30456:0 failed EOPNOTSUPP, code 1599098439 size 0-0 line thread.rs:1048
binder: 30469:30469 transaction call to 30456:0 failed EOPNOTSUPP, code 2 size 88-0 line thread.rs:1048   <- addService
```

30456 = container `servicemanager` (context manager), code 2 =
`IServiceManager::addService`, so `VoldNativeService::start()` ->
`BinderService::publish()` gets a non-OK `addService` -> `Unable to start
VoldNativeService` -> `reboot,vold-failed`. The fresh base session's journal
(`journalctl -b -k | grep -c 'Failed to get security ctx'` for the boot
window) = **0** lines; our builds = 9+ per session, deterministic (4/4).
The +150 ms constructor shim fails identically -> a registration-timing race
at `BINDER_SET_CONTEXT_MGR_EXT` time is ruled out. `id 0` = the node id of
the context-manager target, i.e. the fap rust binder's node-0 `security_secid`
path returns a secid the SELinux server rejects with EOPNOTSUPP for OUR
`BINDER_SET_CONTEXT_MGR_EXT` registration but not for the base lib's.
**Follow-up (kernel task): diff fap rust `thread.rs` node-0 secid storage vs
the base lib's registration parameters; A13-side reproduction via
`host_probe`-style static binaries would localize it without booting.**

## Live bind-mount: `associateClass` now gets a real host-sm reply - and a NEW step-3 sub-blocker

Base session ready at 16:29:52, then (host pids; `kill -9` on the *host*
pid, since `setprop ctl.restart cameraserver` sticks in `stopping` - A13
cameraserver's graceful SIGTERM never completes while `surfaceflinger` holds
a client connection, and init waits forever):

```
install -m 644 /tmp/keep.so /home/phone/.local/share/waydroid/data/local/keep.so
lxc-attach -n waydroid -- mount --bind /data/local/keep.so /system/lib64/libbinder.so  # sha reads c9deacd1
kill -9 $(pgrep -P $(lxc-info -n waydroid -pH) cameraserver)   # init respawns -> running
```

Result: `Number of camera devices: 0`, but the failure MOVED - the 0015
empty-descriptor symptom is gone and the Waydroid host path now logs:

```
W/ServiceManager: Waydroid: host checkService(android.hardware.camera.provider.ICameraProvider/internal/0)
                  failed: Status(-129, EX_TRANSACTION_FAILED): 'BAD_TYPE: '   x5
W/ServiceManager: Service .../internal/0 didn't start. Returning NULL
```

Kernel 0215 v2 trace for the host `ctx "binder"` reply (sm pid 3890):
`write ... data_size 0 offsets_size 0` then `data_size 196 offsets_size 0` -
a real exception parcel (no flat objects). The `unflattenBinder` ALOGD probe
build printed NO `unexpected flat type` line, so `readObject` returned null
(offsets exhausted) -> `BAD_TYPE` from `unflattenBinder`'s null path
(A13 `Parcel.cpp` line 306 in the patched tree).

Host side (`systemctl status waydroid-camera-provider` = active running,
`/dev/host_binderfs/binder: serving ICameraProvider/internal/0 (node, no
handle 0)`): the daemon logged `serve cookie=1 code=1598968902 -> ok` for
every BASE-lib session (15:47:38, 16:19:23, 16:22:40, 16:29:41) but NOT for
our-lib attempts (16:38-16:39). The host servicemanager answers our
request with a 196 B `NAME_NOT_FOUND`(-129)/`BAD_TYPE` exception without
forwarding to the registered node - i.e. the host sm cannot resolve handle 0
(or the name) for OUR request encoding. Next step for this sub-blocker:
decode the host sm's request-parcel parse of our `checkService` `mOut`
(hunk 2 marks `mOut` `isHost=true`; compare the on-the-wire bytes vs base
via a `binder_trace`-style capture or a C probe using the fork's exact
host-write path).

## Not touched

Untracked stray files `20261214-0151-run111-...`, `qsh_camera_imx615_3.json.txt`
belong to another workstream.
