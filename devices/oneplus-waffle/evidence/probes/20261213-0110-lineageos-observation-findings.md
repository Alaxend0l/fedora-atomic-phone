# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0110 (2026-12-13, OBSERVATIONAL, plan 1d071fd): the
# owner booted the already-installed LineageOS (slot a) and
# opened the front camera in Aperture; adb (USB, root)
# captured the stock QC 6.1 camera stack streaming the SAME
# front imx615. CLOSED POSITIVE differential + QC-NAMED
# constants - zero fap builds, zero fap disk writes.

== Environment ==================================================
OnePlus/CPH2573IN/OP595DL1:16/BP2A.250605.015/U.R4T3.3566ad4-
111f8ae-112b640 user/release-keys (LineageOS 23, Android 16),
kernel 6.1.173-g84220fe763ed, Enforcing, adb 1.0.41 USB root.
Techpack is one monolithic `camera` ko (14,729,216 B, 40
users; lsmod file). Slot b / fap_root / fap_home untouched.

== Differential: the front imx615 STREAMS (frame counters) ====
/proc/interrupts csid2 (GICv3 463): 26694 -> 44178 -> 76469
across three snapshots (live 30 fps preview, +17484 in ~2
min); CSIPHY4 (GIC 154) + CCI1 active. dmesg:
'cam_sensor_power_up_advance: 1386: Sensor Power up success
for imx615 sensor_id:0x615, slave_addr:0x20' +
'CAM_START_DEV Success ... num_batched_frames:1' +
'cam_sensor_handle_res_info: Sensor[imx615-3] res index: 1,
width: 0xcd0, height: 0x9a0, capability: NORMAL, fps: 30'.
=> The sensor, CSIPHY4, the 4 data lanes and the link are
healthy under community Android 16 + 6.1 QC CamX. This is
the 0086-class differential on a SECOND independent stack
(OxygenOS MTK HAL was the first): the fap fault is confined
to our 7.4 qcom-camss/imx615.ko glue or its DT, NOT the
hardware/strapping.

== QC-NAMED stream parameters (dmesg cycle diff) ==============
CAM_ACQUIRE_DEV: 4 Type: DPHY (CSIPHY4, matches 0086)
cam_csiphy_update_lane_selection: lane_reg_addr 0x1014,
  lane_assign 0x3210, lane_enable 0xd5, delay 0 (identical
  to the 0086 MTK observation - two stacks agree)
CAM_START_PHYDEV: 4, CSID:2, Type: DPHY, dev_cnt 1, slot 0,
  combo 0, cphy+dphy 0, skew_en 0, sec_mode 0,
  **Datarate: 716300000, Settletime: 5600000000** (ps-scale)
Rear contrast (lyt808): CSIPHY1 Type CPHY, assign 0x210,
  enable 0x2a, Datarate 5514966666, Settletime 7000000000.
fap comparison: our CSID4 configure-rx runs
'link_freq=840000000' while the vendor-named data rate is
716.3 Mbps/lane (link_freq 358.15 MHz at DDR) - the
host-side link-frequency cell was NEVER A/B'ed against this
named value, and CSID cfg0=0x00532103's settle field has no
grounded Settletime=5600000000 comparison. NEW named
candidate cells.

== QC-NAMED DT node (live /proc/device-tree decode) ==========
/proc/device-tree/soc/qcom,cci1@ac16000/qcom,cam-sensor2
(entries+hex in 20261213-0110-lineage-dt-cam-sensor2.txt):
- compatible qcom,cam-sensor, cell-index 2, cci-master 0,
  csiphy-sd-index 0, status ok; no reg (slave addr lives in
  CamX config: 0x20 in dmesg).
- **regulator-names: cam_vana cam_vdig cam_vio cam_vaf
  cam_v_custom1 cam_clk** - QC-named rail ORDER (avdd-analog
  first, then dig, io) with min=max voltages
  vana 2800000 uV, vdig 1100000, vio 1800000, vaf 2800000,
  custom1 2800000; loads 300000/1200000/600000/600000/
  600000 uA. Grounds the avdd/dovdd/dvdd internal-order
  permutation (0109 alt) in vendor-named sequence.
- **clock-rates 01 24 f8 00 = 0x0124f800 = 19,200,000**
  (same 19.2 MHz inclk as fap 'inclk=19200000').
- **gpio-req-tbl-label 'CAMIF_MCLK3 CAM_RESET3',
  gpio-req-tbl-num [0,1], gpio-req-tbl-flags [1,0],
  gpio-reset 1, gpio-no-mux 0; gpios phandle 0xc5 pins
  0x67 (103 MCLK3) + 0x6d (109 RESET3)** - the named MCLK-
  before-reset request table: flags[0]=1 (MCLK UP) precedes
  flags[1]=0 (RESET...); see 0107/0108 order family.
- **sensor-position pitch 0, roll 0x5a=90, yaw 0xb4=180** -
  mounting orientation for the auto-rotate goal.

== Vendor-named POWER-DOWN gap (0105 pitfall re-grounded) ====
HAL-boot probe retry (logcat extract, 10:02:22):
power_up_advance .247 -> 'cam_sensor_driver_cmd: 1270: Probe
failed for imx615 slot:3, slave_addr:0x20' .249 ->
power_down_advance .264 -> **power_up_advance .274 (10 ms
after power-down) -> 'Probe success' .283**. Cold boot:
power_up 37.273 -> advance success 37.283 (10 ms). Release:
STOP_PHYDEV 431.930204 -> power_down_advance 431.946541
(**16 ms**). So the vendor stack itself FAILS detect at
0x20 on the first try and SUCCEEDS at 0x20 after a ~10 ms
power-down gap - exactly matching the fap 0105 hot-reload
-5 pitfall (1-2 ms XCLR-low violates min power-down). The
0x20 address is NOT wrong on this board; it NAKs unless the
power-down gap is >= ~10 ms. NEW grounded A/B candidate:
fap detect at 0x20 with a named >=10 ms power_off gap.

== Mode rows (second stack's named resolutions) ==============
CamX res index 1 = 0xcd0 x 0x9a0 = **3280x2464 @30**; HAL
availableStreamConfigurations (dumpsys extract) list
3280x2464 and **3280x1856** - fap's mode table row is
mode_3264x1856 (width 3264, runs 51-72). A second vendor
stack names 3280, not 3264, as the active width; the
mode-row family (0092-0099, all MTK-dump-grounded) has a
new named candidate row.

== Limits =====================================================
Per-step CAM_GPIO/CAM_CLOCK dyndbg is compiled out (CAM_DBG
no-op; dynamic_debug control has no camera entries even with
debugfs mounted) - only *_advance milestones are logged, so
exact inter-step delays inside power_up remain unnamed; the
DT gpio-req-tbl and regulator-names order are the named
sequence evidence. LineageOS GitHub kernel repo carries no
techpack source (7afba66), so these runtime logs + the live
DT are the only QC-named surface.

== Raw evidence ===============================================
20261213-0110-lineage-dmesg.txt (full 6.1 dmesg),
-dmesg-cycle.diff (Aperture force-stop + restart power
cycle), -cam-logcat-extract.txt (246 CAM_* lines incl. the
probe-retry timing), -dt-cam-sensor2.txt (entries + hex
cells), -interrupts.txt (3 snapshots + deltas),
-dumpsys-extract.txt (device 1 open, org.lineageos.aperture,
3280 stream configs), -props.txt, -lsmod.txt.

== Next (feeds fap side) ======================================
Priority named-cell candidates from this observation, in
order of directness: (1) power-down gap >=10 ms + detect at
slave_addr 0x20 (re-grounds 0105); (2) host link_freq/
Datarate 716300000 + Settletime 5600000000 vs fap
840000000/cfg0; (3) DT rail order cam_vana->cam_vdig->
cam_vio; (4) MCLK-before-reset gpio-req-tbl order; (5) mode
row 3280x1856/3280x2464 width. Owner still needs to flip
back to slot b; then re-verify fap baseline (ko 87f9dfed +
rear gate C5) before running these as A/Bs.

== ADDENDUM (same boot, pre-reboot pulls) ===================
Additional artifacts captured while Android was up:
- **QSH sensor-hub JSON** /vendor/etc/sensors/config/
  qsh_camera_imx615_3.json (md5 9ccd3e1e..., full copy as
  20261213-0110-lineage-qsh-camera-json.txt): a THIRD
  vendor-named path (SMEC/QSH, not MTK, not CamX) names
  **slave_config 16 = 0x10** and **min/max_bus_speed_khz
  1000** - independently grounding BOTH contested fap
  cells: the 0x10 address (0105: fap's only working
  address) AND the 1000 kHz i2c_speed (0106's flash-gated
  host cell, matching MTK imx615-mtk.c :228). Also names
  rails by the SAME labels fap uses - vana->aoc_avdd_enzo,
  vio->aoc_dovdd, vdig->aoc_dvdd_enzo, custom1->aoc_avdd2 -
  plus GPIOs: reset_pin 28, aux_pin 29, **dri_pin 153
  (chip pin; the data-ready-interrupt line fap's driver
  never touches)**, bus_instance 10, csid_phy_sel 1,
  csid_fit_scheme 1, motion_detect delay_ms 1,
  min_als_settle_time_ms 66.
- **CSIPHY4 timer clock = 400 MHz** (clk_summary:
  cam_cc_csi4phytimer_clk_src 400000000 on acec000) -
  contradicts fap probe 0079's forced 480000000 'vendor
  csi4phytimer_clk_src 480 MHz': the 6.1 QC stack streams
  with the PHY timer at **400 MHz**. New host-side named
  A/B candidate (0079 re-grounding).
- CCI1 DT clock-rates 0x023c3460 = 37.5 MHz (clk_src cell;
  20261213-0110-lineage-dt-cci1-hex.txt) while the runtime
  cam_cc_cci_1_clk = 19200000 during streaming;
  qcom,i2c_*_mode cells present but empty (speeds come
  from driver, not DT).
- Binaries pulled to the workstation (NOT committed,
  /tmp/opencode/lineage-0110/): `com.qti.sensor.imx615.so`
  md5 72d32176fc5c432d8410563b500bedb2 (15 KB CamX
  per-sensor driver: power-up sequence + mode register
  tables, disassemblable offline), `camera.ko` md5
  83f36d51e21b02d87b97280663c25328 (17,340,608 B techpack:
  imx615_power_up_settings/cam_power_settings arrays),
  `imx615_3.pb` md5 4e8951feabddc4d1af2ba1f97590cc0c
  (CamX param blob). /proc/config.gz absent on this build.
- Additional on-device paths inventoried:
  /odm/lib64/camera/com.qti.sensormodule.qtech_imx615.bin
  (+ _Fab2 variant - module EEPROM calibration blobs),
  /odm/lib64/camera/awb_parameter_qtech_imx615_front.bin,
  /vendor/lib64/camera/imx615_2.pb + imx615_3.pb (two
  module instances: sensor 2 AND 3 - same dual-fab pattern
  as the MTK driver's fab 0xb4 readout).

== ADDENDUM 2026-12-13: imx615_3.pb DECODED OFFLINE - new named
   0101-axis cells (this is the 'NEW evidence naming a changed
   condition' that docs/decisions/0005 requires; the closed cells
   link_freq/timer_clk/mode-width stay closed) ==
- Decoded `imx615_3.pb` (md5 4e8951fe) with `protoc 33.5
  --decode_raw` + an indentation-tree parser (schema cracked:
  field 11 power-up, 12 power-down, 6 stream-on `0x0100=1`,
  7 stream-off `0x0100=0`, 8/9 group-hold `0x0104=1/0`,
  3 semantic->reg map, 4->2 mode table). Full dump:
  `20261213-0110-lineage-imx615-pb-decoded-writes.txt`.
- Provenance DOUBLE-CONFIRMED WITHOUT THE PHONE: M9 `super.img`
  (sha256 ec05dcc9..., pinned in `evidence/gpt/SHA256SUMS`) ->
  `lpunpack` -> `vendor_a.img` (EROFS) -> `fsck.erofs --extract`
  (erofs-utils 1.9.4, run from a locally unpacked RPM, no root)
  -> the SAME `imx615_3.pb` md5 4e8951fe byte-for-byte as the
  0110 network pull. `imx615_2.pb` md5 5e9c87c1 differs ONLY in
  the slot-index field (2 vs 3) + one double (3.2 vs 4.2, lens
  metadata): ONE shared register table - correcting 0110's
  'two module instances' guess (it is the same front sensor
  under two CamX slot ids, not a second fab variant).
- Vendor mode 0 = `0x034C=0x0668, 0x034E=0x04D0` =
  **3280x2464 = the exact 0110-QSH `0xcd0x09a0` row**, and
  power-up names type=1 arg=19200000 delay=1ms + type=9 arg=1
  delay=3ms (MCLK 19.2 MHz + reset 3 ms) - both corroborate
  closed cells, nothing contradicts them.
- Value diff vs mainline `imx615.c` (mode_3264x1856_regs,
  extracted from the mini-vm podman volume `/work/linux-waffle`,
  66-patch tree): geometry registers (0x034x/0x040x/0x0202/
  0x0305/0x030D/0x0900/0x3C12/0x3FFC) differ legitimately
  between 3280x2464 and 3264x1856; `0x0301=05`, `0x0303=04`,
  `0x030B=02`, `0x020E`, `0x0401/0404`, `0x3620`, `0x3F0C`,
  `0x3F8C` are IDENTICAL (0x0303 is NOT a cell - the 0x02
  readback was only the 0103 artifact). The genuinely
  mode-independent DIFFERENCES, new named A/B candidates for
  the 0101 init-content axis:
  | reg | vendor | mainline | class |
  |-----|--------|----------|-------|
  | 0x0112-0x0114 | 0A,0A,01 | 0A,0A,03 | Sony clock-lane timing |
  | 0x3246-0x3247 | 89,89    | 81,81    | vendor pad/PLL block |
  | 0x3F14        | 00       | 01       | vendor block |
  | 0x3F80-0x3F81 | 03,84    | 00,A0    | vendor timing block |
  A silent MIPI pad/timing bit matches the en_vc=0x1/rx=0
  signature class exactly.
- REAR camera asked about mid-session: there is NO
  `ov64b*.pb` in the vendor partition (full M9 extract
  inventoried: only imx480/imx615/imx709/imx809/s5k3p9 .pb
  exist) - the rear `ov64b40` init table is compiled into
  `com.qti.sensor.ov64b40.so` (md5 in the 0086-era inventory).
  Since rear ov64b already streams (C5 PASS), no action;
  .so rodata mining stays a candidate if a rear gap appears.
