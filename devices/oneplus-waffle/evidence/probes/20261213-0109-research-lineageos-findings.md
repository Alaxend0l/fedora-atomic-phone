# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0109-research (2026-12-13, zero fap build, zero run):
# what could LineageOS add to the imx615 search after 0108
# (f67ae21) collapsed the pre-release order family?

== Confirmed facts (free websearch + GitHub metadata) =====
1. LineageOS officially supports THIS EXACT DEVICE: wiki
   lineageos.org/devices/waffle - 'waffle' = OnePlus 12,
   Qualcomm SM8650 (same codename as our devices/
   oneplus-waffle directory), released Dec 2023; official
   LineageOS 22/23/24 weeklies exist (9to5google 2025-09-09).
2. Kernel repo LineageOS/android_kernel_oneplus_sm8650
   (branch lineage-23.0, enumerated via blob-none clone:
   76143 paths) contains NO imx615.c, NO ov64b.c, NO
   drivers/media/platform/qcom/camss, NO techpack/camera or
   camera-kernel dirs, NO waffle/sm8650 DTS files: it is
   the GKI/pineapple-era CORE tree only. The QC camera
   techpack (cam_sensor_util.c cam_sensor_power_up/
   power_down, cam_cci) and the device DTs live in separate
   CAF/vendor repos not mirrored under that name.
3. drivers/media/i2c in that tree carries upstream-style
   Sony/Samsung sensors (imx219/258/334/412, ov*) - their
   power_on convention (assert reset -> rails -> inclk ->
   t0 -> release -> t4) matches fap's existing imx615.c
   shape; no new named cells.

== What LineageOS could still contribute (ranked) =========
(a) CamX sensor config ON THE PHONE (most concrete new
    information): the real per-sensor power_up_sequence /
    power_down_sequence STEPS AND DELAYS for imx615 are
    data in the proprietary CamX stack on the vendor
    partition (vendor/etc/camera/, sensor configs compiled
    into vendor camera libs). The MTK-style imx615-mtk.c
    hides them in the closed HAL; QC CamX keeps them as
    named per-step arrays (REGULATOR avdd/dovdd/dvdd order,
    GPIO reset + delay_ms, CLOCK inclk rate). A READ-ONLY
    extraction (grep/strings over the already-mounted
    /vendor - no disk write, no flash) could ground the
    remaining 0109 release-vs-inclk slot and rail-internal
    order with QC-NAMED constants instead of guesses. The
    0105 hot-reload -5 (min power-down time) would also get
    a named power_down_sequence delay to compare against.
(b) Differential baseline: LineageOS booting Android 12-16
    on the same waffle with the stock QC CamX stack
    streaming front imx615 proves sensor+host can stream
    outside the fap kernel - same evidential class as 0086
    (vendor streams observed). But installing it = owner
    flash of another slot/image: heavy, and out of the
    agent-only staging rule.
(c) Nothing else named: no imx615 constants exist in the
    public LineageOS GitHub tree (fact 2), so no source
    re-grounding of imx615.ko values/gaps is possible from
    LineageOS.

== Verdict ==================================================
LineageOS adds NO new vendor-named register/timing cell by
itself. The useful move is (a): a read-only vendor-partition
extraction of the CamX imx615 power sequence on the already
running phone (owner-authorized disk READS only, no writes),
which would convert the 0109 guess into a grounded A/B.
Otherwise proceed with 0109 (release-before-inclk, the last
non-degenerate stageable permutation) or pivot.
