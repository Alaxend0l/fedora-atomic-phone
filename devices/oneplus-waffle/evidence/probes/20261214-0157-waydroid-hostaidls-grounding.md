# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0157 OBSERVATIONAL - POSITIVE grounding (2026-12-14,
# boot 69, no run/no ko change): the MAINLINE image's OWN
# whitelist names the host-AIDL camera route, and the
# upstream OTA axis is proven capped today. Re-scopes the
# goal per owner ruling.

== Owner ruling (2026-12-14, re-scope) ======================
"Fine, just make the rear cameras work with waydroid." +
"I would like all three rear cameras to work with waydroid,
the standard, telephoto, and ultrawide" -> active goal =
host `lyt808` (standard, CSID1), `ov64b` (telephoto, CSID0,
native C5 PASS), `imx581` (ultrawide, CSID2) enumerated and
streaming INSIDE the Waydroid container. The front `imx615`
ko-swap named-cell loop stands where 0156 left it (CSID4
IRQ/reset axis FULLY CLOSED; ADR 0005 set closed).

== Upstream OTA axis: capped today ==========================
Both MAINLINE channels' newest builds (fetched 2026-12-14):
- ota.waydro.id/vendor/waydroid_arm64_only/MAINLINE.json
  top entry `lineage-20.0-20261022-...-vendor.zip`
  datetime 1792665099;
- ota.waydro.id/vendor/waydroid_arm64/MAINLINE.json
  top entry `lineage-20.0-20261022-...-vendor.zip`
  datetime 1792664309;
== the installed build (waydroid.cfg vendor_datetime
1792665099, `ro.vendor.build.date Thu Oct 22 12:31:39 CEST
2026`). The 0081 "re-test when a newer MAINLINE OTA ships
the provider" wait remains blocked by upstream's own
release cadence - NOT a fork lag.

== Image grounding (raw: 20261214-0157-waydroid-hostaidls-grounding.out
   md5 2f2947cace13b52febf40db51d2cc76e) ====================
1. DECISIVE - `/system/etc/hostaidls.conf` (verbatim):
   '# Host AIDL services to pass through from the Halium
   host into the Waydroid container (analogous to
   hosthals.xml for HIDL). One service name per line; ...
   Consumed by frameworks/native libbinder (host-AIDL
   passthrough patch), loaded from /system/etc/
   hostaidls.conf.'
   android.hardware.camera.provider.ICameraProvider
   android.hardware.graphics.allocator.IAllocator
   -> the 0077/0080 "host-AIDL ICameraProvider" route is
   NOT speculative: this exact image carries the
   container-side plumbing and NAMES the camera provider
   as a host-provided AIDL service. The missing piece is
   a Fedora-host daemon registering it (0077: Fedora
   ships only waydroid-helper). Ranked #1 implementation
   target (0158 PREP).
2. Image gap re-pinned (0077 boot 4 -> boot 69): the
   vendor VINTF manifest DECLARES HIDL
   `@2.7::ICameraProvider/external/0` (transport
   hwbinder) but `/vendor/bin/hw | grep camera` = EMPTY
   and no camera-provider rc in /vendor/etc/init -> the
   declared service has no backing binary in this OTA
   (the USE_CAMERA_V4L2_HAL product-package gap of 0080
   gap #1). Framework VINTF camera mentions = 0.
3. Baseline unchanged: `ro.hardware.camera=v4l2`,
   `persist.vendor.camera.external.enabled` empty,
   `dumpsys media.camera` `Number of camera devices: 0`
   (+ normal 0, public-API1 0); Android 13, system build
   Sun Sep 27 2026, vendor Thu Oct 22 2026.
4. Session lifecycle: `loginctl enable-linger phone` +
   `setsid nohup waydroid session start`
   (XDG_RUNTIME_DIR=/run/user/1000
   WAYLAND_DISPLAY=wayland-1) -> Session RUNNING,
   Container FROZEN (suspend_action=freeze) across ssh
   teardown; `waydroid shell` still executes inside.

== Pitfalls pinned (attach mechanics) =======================
- Non-interactive `sudo lxc-attach -P /var/lib/waydroid/
  lxc -n waydroid <cmd>` HANGS from a piped ssh session:
  every section empty, per-call `timeout 40` ineffective
  (TERM unhandled inside the attach), outer ssh hit
  `timeout 900` exit 124 - even with `</dev/null`.
  Use `sudo waydroid shell <cmd> </dev/null` instead.
- `waydroid shell`'s argparse REJECTS any leading-dash
  argument: `sh -c '...'`, `grep -B1 -A3`, `grep -c`,
  `grep -rln` all die with "unrecognized arguments"
  (even quoted). Only flag-free invocations pass
  (`cat /path`, `ls /dir`, `getprop x`, `dumpsys y`) ->
  do flag-greps HOST-SIDE by piping `A cat file` output
  through the host's grep.

== postmarketOS/Nura comparison (same-day owner question,
   ADR 0006 inbound now permitted) ==========================
pmOS mainline enablement: FP4 all 3 rear sensors on host
via linux-postmarketos-qcom-sm6350 6.17.6 (pmaports MR
!7281, "This enables cameras (all 3!)"); FP3 Oct 2025;
v24.12 "Androids & Cameras ... But It's Mainline Linux"
(FP5/Pixel 3A) - CamSS drivers + libcamera/Megapixels,
no vendor blobs. Container piping = the SAME upstream
MAINLINE external-HAL model as 0080 (host /dev/videoN
bind-mounted, provider reads them as webcams), with
CAMSS-specific tuning precedent in waydroid #519:
`<Provider><ignore><id>0..13</id> <!-- CAMSS nodes, else
the HAL probes the Bayer ones --> </ignore></Provider>` +
`<Device><Orientation degree="90"/>` - an ignore-list of
ISP-internal node IDs and a static per-camera rotation:
both directly informative for our 3-rear-sensor node
mapping (`/dev/video0-17`: csid/vfe mux vs sensor nodes)
and the C6 rotation goal. Upstream caveats unchanged:
#2365 OPEN (provider running, 0 devices on a healthy
webcam), #2339 gralloc.gbm YUV wall after enumeration.

== Ranked next (replaces 0156's list for the new goal) ======
1. 0158 PREP: host-side AIDL `ICameraProvider` daemon for
   the Fedora host - ground the AIDL interface surface
   (android.hardware.camera.provider.ICameraProvider +
   ICameraDevice + static info types) and the registration
   path into the container-visible servicemanager
   (anbox-binder namespace; how does the frameworks/native
   passthrough patch resolve host registrations?), then
   design the enumeration mapping the 3 rear sensors
   (lyt808/ov64b/imx581 -> their /dev/videoN capture
   nodes, skipping csid/vfe mux nodes per the #519
   ignore-list model).
2. Keep watching upstream #2365/#2339 + the OTA channels
   (re-test 0081 if a >2026-10-22 MAINLINE build lands).
3. v4l2loopback (0080 route 2) stays out-of-scope until a
   provider exists in-container: with no binary and the
   AIDL whitelist present, loopback alone changes nothing.

== Artifacts ================================================
Raw grounding: 20261214-0157-waydroid-hostaidls-grounding.out
2f2947cace13b52febf40db51d2cc76e (script /tmp/0157-final.sh,
md5 of pre-header host copy 349d480f...). Live kos
unchanged: qcom-camss 051e735e (0156), imx615 7a91d59e,
ov64b e82325d0. No reboot, no ko swap.
