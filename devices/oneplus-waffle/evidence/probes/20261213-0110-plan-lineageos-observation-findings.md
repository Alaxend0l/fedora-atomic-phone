# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0110-plan (2026-12-13): the owner reports LineageOS
# is ALREADY INSTALLED on the phone - booting it yields the
# missing 0086-class differential WITHOUT any flash.

== Why this is the strongest pending evidence ===============
fap runs fap_root + our 7.4.0-rc3 kernel on slot b
(docs/devices.md:130: 'installed dual boot: fap_root logical
partition in super, our kernel in boot_b, active slot b');
LineageOS waffle (wiki-confirmed same board, 6.1 QC kernel +
stock CamX HAL, official 22/23/24) therefore lives on slot
a. Two questions it answers by OBSERVATION (zero builds,
zero fap disk writes):
1. Does the SAME front imx615 stream frames under the
   stock QC camera stack? (health differential: sensor +
   CSIPHY4 + lanes + 716.3 Mbps link proven good outside
   fap - narrowing the fault to our qcom-camss/imx615.ko
   combination or the DT glue.)
2. What does QC's power sequence actually look like? The
   6.1 techpack executes data-driven cam_sensor_power_info
   steps; dyndbg on cam_sensor_util/cam_cci logs
   REGULATOR/CLOCK/GPIO steps WITH DELAYS and the CCI
   speed - the named constants the closed MTK HAL hides
   (0109 research (a)), observed live instead of
   disassembled.

== Procedure (owner performs slot selection) ===============
1. OWNER: reboot the phone and choose the LineageOS slot at
   the boot menu (fap menu 3 covers slot choice; no flash,
   no erase, fully reversible - fap_root/boot_b untouched,
   fap_home not mounted by LineageOS).
2. AGENT (adb over Wi-Fi, adb 1.0.41 present on the
   workstation): adb connect; verify front camera in the
   LineageOS camera app (photo/video, capture logcat CamX
   'imx615' sensor-up + 'CSID/CSIPHY' stream-on lines +
   frame counts).
3. AGENT: adb root; echo 'module cam_sensor -p' / 'file
   cam_sensor_util.c +p' > /sys/kernel/debug/dynamic_debug/
   control (debugfs writes = RAM, no disk); re-open camera;
   capture the power_up_sequence step log (regulator order,
   gpio delays in ms, cam_clock rates) + CCI frequency.
4. OWNER: reboot back to slot b; agent re-verifies the fap
   boot (disk ko md5 87f9dfed + initstate live + rear gate)
   and pins both sides' evidence.

== What it feeds back ======================================
- If LineageOS streams front imx615: the fap-side remaining
  suspects are the qcom-camss host glue (DT clocks/regulator
  names, CSIPHY dphy timing) and the imx615.ko MTK-style
  init - the observed QC power_up/down delay numbers ground
  0109 (release-vs-inclk) and the avdd/dovdd/dvdd internal
  order as NAMED A/Bs, replacing guesses.
- If LineageOS also shows 0 frames front (same signature):
  a hardware/DT-strapping differential pointing away from
  fap code entirely (0086 vendor-stream observation was on
  the stock OxygenOS image; this re-tests on 6.1 community
  Android).
Recorded as probe 0110 (OBSERVATIONAL class, like 0086/
0093), scheduled on an owner slot flip.
