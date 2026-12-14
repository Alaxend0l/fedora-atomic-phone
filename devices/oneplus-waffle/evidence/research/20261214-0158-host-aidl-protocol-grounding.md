# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0158 PREP - POSITIVE grounding (2026-12-14, boot 69,
# no phone change, no run): the host-AIDL ICameraProvider
# route is verified end-to-end against the INSTALLED image,
# the AIDL surface is decoded, and the Rust from-scratch
# daemon (owner's Asahi-style ask) is confirmed tractable.

== Question =================================================
Owner (2026-12-14): "Do that [0158 PREP]. Feel free to take
inspiration from daemons of other phones too, from pOS/Nura
or UBPorts... I would absolutely start making our own
drivers in rust similar to what Asahi Linux did with their
GPU drivers, unless that's not a true option."
Answer: it IS a true option - the container half already
runs in our image, the host half is 2 small daemons, and no
AOSP framework code needs rebuilding.

== Container half: patch 0015 is LIVE in our image =========
The installed MAINLINE lineage-20 image (vendor 2026-10-22)
ships `waydroid-patches/base-patches-33/frameworks/native/
0015-libbinder-Support-host-AIDL-services-via-dev-host-
binder.patch` (TheKit, 2026-05-16, co-author Steffen Deusch;
"Port of hwbinder dual-driver support to AIDL. Adds
/dev/host_binder alongside /dev/binder for routing selected
AIDL service calls to the Halium host's servicemanager.
Controlled by /system/etc/hostaidls.conf").
Reference copy saved: 0015-...-dev-host-binder.patch
md5 5b1d0048492b8d1b6398e45e3b983954 (1074 lines, 13 files:
Binder.cpp BpBinder.cpp IInterface.cpp IPCThreadState.cpp
IServiceManager.cpp Parcel.cpp ProcessState.cpp + headers).
Mechanism, hunk by hunk:
- `loadHostAidlsLocked()` parses /system/etc/hostaidls.conf
  (# comments, trim); `isHostAidlService(name)` = exact OR
  prefix-match-then-'/' (so the conf line
  `android.hardware.camera.provider.ICameraProvider` covers
  `/internal/0` instances).
- `queryHostService(name)`: `ProcessState::self(isHost=
  true)` opens **/dev/host_binder**, `getContextObject(
  nullptr)` = handle 0 = the HOST's AIDL servicemanager,
  `interface_cast<android.os.IServiceManager>`, then
  `checkService(name)` -> binder handle. **It already calls
  `host->startThreadPool()`** ("Ensure a thread pool exists
  for /dev/host_binder so async callbacks can be received")
  = the 0024/felix callback fix is IN our lineage-20 patch
  set; no extra patch needed for ICameraProviderCallback.
- `ServiceManagerShim::checkService`: if the CONTAINER's
  local SM returns null for a whitelisted name, retry host.
- `waitForService`: short-circuits to checkService for
  whitelisted names (host services never register
  notifications locally).
- `isDeclared`: FORCED true for whitelisted names even when
  absent from the container VINTF manifest -> no image
  manifest edit needed.
- `BpBinder::create(handle, isHost)` + `Parcel::SetIsHost`
  route every transaction through the host driver's
  IPCThreadState.
Live proof on the phone (session RUNNING, 2026-12-14):
`waydroid shell logcat | grep 'Waydroid: host-AIDL'` ->
`I ServiceManager: Waydroid: host-AIDL whitelisted:
android.hardware.camera.provider.ICameraProvider` (+
IAllocator) in container PIDs 70/94/105 (init-era SM,
surfaceflinger, system_server). The patch is executing in
the installed image TODAY.

== The ONLY container-side gap: the /dev/host_binder mount =
`waydroid shell ls /dev/host_binder` -> "No such file or
directory". Upstream waydroid's `tools/helpers/lxc.py` does
NOT bind-mount the host's /dev/binder into the container;
UBPorts' fork does (giuliac-ut: "Its lxc.py already mounts
the host's /dev/binder as /dev/host_binder, /dev/hwbinder
as /dev/host_hwbinder"). Host side is READY on the phone:
`ls -l /dev/binder` -> `lrwxrwxrwx root root ... /dev/binder
-> /dev/binderfs/binder` (binderfs mounted at
/dev/binderfs at boot; CONFIG_ANDROID_BINDERFS is on the
fap kernel since waydroid already uses anbox-binder).
-> 0159 step 1: add
`lxc.mount.entry = /dev/binder dev/host_binder none
bind,rw,create=file 0 0` to /var/lib/waydroid/lxc/waydroid/
config (agent-side, reversible; or patch the helper).

== Host half to BUILD in Rust (the Asahi-style part) =======
Nothing on the Fedora host speaks AIDL-binder today:
/dev/binder exists but no servicemanager owns handle 0.
Two small daemons, from scratch (own code, AGPL, like
Asahi's from-scratch drivers):
1. `waydroid-host-sm`: minimal `android.os.IServiceManager`
   AIDL service on /dev/binder handle 0 (descriptor
   "android.os.IServiceManager"; Android-13 aidl3 codes:
   addService/getService/checkService/registerFor
   Notifications/isDeclared...). Only `addService` (from
   our daemon) + `checkService` (from the container) are
   strictly needed for the MVP.
2. `waydroid-camera-provider`: implements
   `android.hardware.camera.provider.ICameraProvider`
   (`/internal/0`), enumerating the 3 rear sensors.
Rust toolchain options (both true):
- AOSP publishes the `binder` Rust crate (binder_sys
  ioctls + safe wrapper) - build for Fedora target against
  binderfs; AIDL codegen `aidl --lang rust` generates
  Bn* stubs from the .aidl files archived here.
- Or fully hand-rolled Parcel/BC_/BR_ codec (smallest
  surface, truest Asahi parallel): BINDER_WRITE_READ
  ioctl + flat_binder_object + UTF-16 string framing -
  feasible given the small method counts below.
AIDL surface (decoded from android13-release, saved here:
ICameraProvider.aidl 9132c906 (307 lines), ICameraDevice
23f75ca2 (347), ICameraDeviceSession e200da0b (579),
ICameraDeviceCallback da094b00 (202), ICameraProvider-
Callback 0fbc7065 (85), CameraIdAndStreamCombination
0b032f2e, ConcurrentCameraIdCombination be3d86e1):
- ICameraProvider: setCallback, getCameraIdList,
  getCameraDeviceInterface(String), getVendorTags,
  notifyDeviceStateChange(long), getConcurrentCameraIds,
  close (+IBase/IBaseHidl defaults).
- ICameraDevice: getCameraCharacteristics -> Camera-
  Metadata blob, getPhysicalCameraCharacteristics,
  getResourceCost, open(ICameraDeviceCallback) ->
  ICameraDeviceSession, setTorchMode, torch strength
  getters, dumpState, close.
- Naming (AIDL doc header, verbatim): service =
  `android.hardware.camera.provider.ICameraProvider/
  <type>/<instance>`; device ids = `device@<major>.<minor>/
  <type>/<id>` - for internal, "0 being the main back-
  facing camera and 1 being the main front-facing"; the
  framework reads LensFacing from static characteristics,
  so id order is ours to pick (0=lyt808, 1=imx581 or
  ov64b..., 2/3 rest - pin in the implementation probe).
- MVP ordering: enumeration first (`getCameraIdList` +
  `getCameraCharacteristics` metadata blob -> `dumpsys
  media.camera` `Number of camera devices: 3`), session/
  streaming (ICameraDeviceSession 579-line surface:
  configureStreams/processCaptureRequest/
  processCaptureResult + buffers via IAllocator or the
  container's own gralloc) second.
- CameraMetadata = `camera_metadata_table_t` (tag/type/
  count/offset table, stable documented ABI) - hand-
  serializable in Rust.

== Prior art (owner-permitted, ADR 0006 inbound) ==========
- giuliac-ut stage8-waydroid.md (2026-12-09/10, UBPorts
  port on a different phone; full read this session):
  PROVES the route end-to-end - Pixel Fold "felix" runs
  Waydroid Android 16 where "the camera works ... since a
  libbinder fix", camera = "the host's camera provider
  over /dev/host_binder; upstream's 0024 reads its
  callbacks", with felix's `0003-libbinder-start-host-
  thread-pool-for-host-callbacks.patch` as the HIDL-era
  equivalent. Our lineage-20 0015 already embeds
  startThreadPool (above), so we skip that fix.
  Also documents the switching-service precedent (felix:
  "a small service that hands the provider to Ubuntu
  Touch or Waydroid, one at a time") - relevant if the
  native camera app and Waydroid contend for CSID
  devices, and the `hostaidls.conf` + VINTF-fragment
  overlay workflow (no rebuild: /var/lib/waydroid/
  overlay/ files).
- pOS/Nura + UBPorts Halium: the HIDL-era host halves
  (`hosthals.xml`, waydroid-hal-* services registered on
  the host's servicemanager) are the same architecture
  with hwbinder; our case needs AIDL (aidl3) instead.
- WayDroid-ATV branches carry the same hostaidls.conf.

== Pitfalls pinned ========================================
- `waydroid shell` argparse rejects ANY leading-dash arg
  (0157) - `ls -l`, `logcat -d`, `grep -c` all die; use
  flag-free calls + host-side grep, and bound streaming
  calls (`logcat`) with `timeout N ... | grep -m K`.
- Two binderfs mounts show in `mount` (binder on
  /dev/binderfs twice) - the phone's init + waydroid-
  container each mount one; /dev/binder symlink wins at
  boot 69 (Dec 14 15:39 for anbox-binder vs Nov 5 for
  binder/hwbinder - devices coexist).
- `zcat /proc/config.gz` printed nothing for BINDER on
  this kernel (config not in /proc/config.gz) - binderfs
  presence proven by the mount + symlinks instead.

== Ranked next (0159+) ====================================
1. 0159 PREP: add the `/dev/binder -> /dev/host_binder`
   lxc.mount.entry to /var/lib/waydroid/lxc/waydroid/
   config (back up config first; agent-side, reversible,
   NO image change), restart container, confirm
   `queryHostService` reaches handle 0 (expect logcat
   "no host servicemanager context" until the SM daemon
   exists - proves the mount half works).
2. 0160: Rust `waydroid-host-sm` on /dev/binder (minimal
   IServiceManager; AIDL wire format from the archived
   0015 patch + android13 aidl3 codes), register a stub
   ICameraProvider returning `getCameraIdList=[]` ->
   watch `dumpsys media.camera` pick up the provider
   (Number of camera devices transitions 0 -> present).
3. 0161: real enumeration: static CameraMetadata blob for
   lyt808/ov64b/imx581 (ANDROID_LENS_FACING_BACK,
   sensor array sizes from the DT/media-controller),
   `Number of camera devices: 3`.
4. 0162+: ICameraDeviceSession streaming against the
   camss /dev/videoN capture nodes (reuse the C5-proven
   ov64b path first), then gralloc buffers for results.
5. Parallel cheap check: does the container resolve
   `isDeclared` + `getService` without a VINTF fragment
   (0015 forces isDeclared=true - expected yes, verify).

== Artifacts ===============================================
This dir: 8 upstream Apache-2.0 reference files (md5s
above) + this record. Phone live state unchanged: kos
qcom-camss 051e735e, imx615 7a91d59e, ov64b e82325d0;
no reboot, no ko swap, no image swap; Waydroid session
left RUNNING (container FROZEN across ssh teardown).
Prior probe: 20261214-0157-waydroid-hostaidls-grounding.md
(image names the route; OTA axis capped).
