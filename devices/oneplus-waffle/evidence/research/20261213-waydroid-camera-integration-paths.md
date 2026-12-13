# SPDX-License-Identifier: AGPL-3.0-or-later
# Research note 0080 (2026-12-13, web grounding for 0077) - how
# people actually hook cameras up to Waydroid, and which of those
# paths our MAINLINE image can take. Owner asked whether existing
# examples make the goal simpler; answer: yes for the model
# (external v4l2 HAL), but the flagship example has our exact
# unresolved bug.

== The documented recipe ==================================================
Upstream Waydroid MAINLINE = "External Camera HAL":
  image-level flag (WayDroid-ATV fork device.mk, commit
  bebc2281): USE_CAMERA_V4L2_HAL := true ->
  PRODUCT_PACKAGES += android.hardware.camera.provider@2.7-
                      external-service camera.v4l2
  runtime: ro.hardware.camera=v4l2 +
  persist.vendor.camera.external.enabled=1 ->
  init.svc.vendor.camera-provider-2-7-ext=running ->
  the HAL reads host /dev/videoN passed into the container.
This matches what 0077 measured on our image (v4l2 camera type,
/dev/video0-17 present) EXCEPT our specific build
(lineage_waydroid_arm64_only 13 TQ3A.230901.001
eng.aleast.20260927.082710, vendor built 2026-10-22) ships no
provider binary (0077: ls /vendor/bin/hw | grep camera empty).

== The flagship example has OUR bug, unresolved ===========================
waydroid/waydroid issue #2365 (opened 2026-07-21, waydroid 1.6.2,
Ubuntu, MAINLINE): a working uvcvideo USB webcam (verified in
Chrome/Meet/ffplay) with
  ro.hardware.camera=v4l2
  persist.vendor.camera.external.enabled=1
  init.svc.vendor.camera-provider-2-7-ext=running
still yields
  dumpsys media.camera:
    Number of camera devices: 0
    Camera Provider HAL external/0-0 (v2.7, remote) static info: 0 devices
Issue OPEN, no assignment, no linked fix; reporter notes the
webcam advertises YUYV only (no MJPEG) as the only observed
anomaly. Our 0077 '0 devices' is therefore NOT fork-specific
breakage: it reproduces the current upstream MAINLINE state even
on a plain desktop with a healthy V4L2 node. Comparison value:
the ATL/Andrun camera work must clear a bar that upstream itself
has not cleared as of 2026-07.

== Other worked examples ==================================================
1. v4l2loopback virtual camera (waydroid issue #519 'libcamera
   support' + kntjspr/waydroid-hardening Phase 3 'Camera via
   OBS/v4l2loopback'): modprobe v4l2loopback on the host, feed a
   synthetic/libcamera/OBS source into /dev/videoN, the external
   HAL treats it like a webcam; hardening repo auto-installs the
   module in its script. Practical A/B tool: prove enumeration +
   frame flow with a KNOWN-GOOD source, isolating 'HAL plumbing'
   from 'our camss graph'.
   Kernel grounding (mini-vm 7.4.0-rc3-fap-waffle tree):
   grep V4L2_LOOPBACK drivers/media/Kconfig drivers/media/common/
   Kconfig = EMPTY - upstream never merged loopback; it is the
   out-of-tree v4l2loopback DKMS module, so our waffle build
   needs it vendored as an extra module to offer /dev/video18.
2. waydroid issue #2339: 'External Camera HAL fails on
   gralloc.gbm: unsupported flexible yuv layout' (patch attached,
   untested) - next wall after enumeration on gbm gralloc, which
   our image uses (gbm_mesa manifests, 0077). Relevant named
   risk for any real frame test.
3. giuliac-ut stage8 notes: a host Qualcomm camera provider
   aborts when the Waydroid session stops on some platforms -
   different architecture (host provides real ICameraProvider),
   but flags session-lifecycle robustness to re-check after our
   own enable-linger fix (0077).

== Measured gaps for our stack (candidates, ranked) ========================
1. Image gap: our build lacks
   /vendor/bin/hw/android.hardware.camera.provider@2.7-
   external-service entirely (0077); check newer MAINLINE HAL
   releases (waydroid_hal_version - grep of /var/lib/waydroid/
   waydroid.cfg showed only 'vendor_type = MAINLINE', no
   hal_version line -> image predates or omits that key) or the
   WayDroid-ATV-style USE_CAMERA_V4L2_HAL build.
2. Prop gap: getprop persist.vendor.camera.external.enabled
   inside the container returns EMPTY (property unset; the
   documented recipe sets it to 1 in waydroid.prop). Cheap to
   set: append to /var/lib/waydroid/waydroid.prop + restart.
3. Module gap: v4l2loopback not in 7.4.0-rc3 Kconfigs - would
   need an out-of-tree module added to the fap build to run the
   #519/hardening recipe against a synthetic source.

== Comparison takeaway =====================================================
The simplest documented path (v4l2 external HAL reading
/dev/videoN) is EXACTLY what our 0077 baseline set up to fail on,
matching upstream #2365's open '0 devices' bug. Two named next
actions, both cheap: (a) set
persist.vendor.camera.external.enabled=1 in waydroid.prop and
re-check dumpsys on the next session start (tests whether the
prop alone changes anything on this image), (b) poll upstream
for a MAINLINE HAL carrying the provider binary (and track
#2365/#2339). The deeper value stands: whatever enumeration fix
lands upstream is the same media-architecture prerequisite the
ATL/Andrun camera apps will need.
