# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0159 OBSERVATIONAL - POSITIVE reference-stack capture
# (2026-12-14, boot_a Android stack, NO fap-kernel change,
# NO flash): the working Qualcomm techpack streamed the
# FRONT imx615 successfully on CSID[2] with named values
# that differ from our failing CSID4 session in exactly
# two RDI cfg0 bit-fields. Prime ko-swap A/B candidates.

== Environment =================================================
Owner booted slot `_a` ("I still have the lineageOS
installation on boot_a. I can boot into that now" -> "capture
on the stock boot"). Identity checks:
- `ro.boot.slot_suffix` = `_a`; `ro.build.fingerprint`
  reads STOCK-style `OnePlus/CPH2573IN/OP595DL1:16/BP2A.
  250605.015/U.R4T3...` (user build, `ro.debuggable=0`) but
  `uname -r` = **`6.1.173-g84220fe763ed`** = EXACTLY our
  offline common-kernel mirror `84220fe763ed` pin, and the
  camera app is **LineageOS Aperture**
  (`org.lineageos.aperture/.CameraLauncher`) -> owner's
  statement stands: LineageOS build carrying a stock-style
  fingerprint (vendor-base incremental). Camera stack = the
  same `camera-kernel` techpack as our `lineage-22.2
  d87faa4443` mirror (log function names/lines match the
  mirror: `cam_ife_csid_ver2_*`, `cam_csiphy_core_cfg:2224`
  etc.).
- Root via `adb root` (adbd -> `u:r:su:s0` context) even on
  the user build; no `su` binary.
- Debug gates (runtime, no reflash):
  `echo 0xC028 > /sys/module/camera/parameters/debug_mdl`
  (CAM_ISP bit3 | CAM_SENSOR bit5 | CAM_CCI bit14 |
  CAM_CSIPHY bit15) + `echo 0xF > .../debug_type`
  (ERR|WARN|INFO|DBG) -> readback 49192/15 confirmed.
- `dumpsys media.camera`: `Number of camera devices: 6`
  (`device@1.1/vendor_qti/0..5`, 2 "normal" + public
  API1=2: logical multi-cam combos on top of the physical
  set). NOTE HIDL-era `device@1.1` naming vs the AIDL
  `device@1.0/...` names the 0157/0158 host-AIDL route
  will use.

== Aperture UI mechanics (for repeats) =========================
- Lens selector `org.lineageos.aperture:id/lensSelectorLayout`
  `[476,2298][964,2420]` = FOUR REAR lenses only (button
  centers x=537/659/781/903, y=2359): lyt808 main, imx581
  ultrawide, ov64b40_tele tele, ov32c macro. `selected=
  "true"` marks the active one.
- Front is a SEPARATE `id/flipCameraButton`
  `[1118,2568][1328,2778]` -> tap (1223,2673). The
  `[1132,2275][1300,2443]` ImageButton is `id/flashButton`
  -- first attempt tapped it (wasted capture:
  20261214-0159-refstack-front-miss.logcat.gz).
- `input keyevent KEYCODE_CAMERA` triggers a still capture
  inside the phase.

== DECISIVE: front imx615 streams on CSID[2], not CSID4 =======
Raw: 20261214-0159-refstack-imx615-front.logcat.gz
md5 590def7f7c2320f514d675b6b71b22ab (376,158 lines,
24,476 CSID/CSIPHY lines).
Timeline (line numbers in raw):
- `:41430` PHASE9 marker (flip tap 08:23:21.522)
- `:44469` `CAM_STOP_DEV Success for lyt808 sensor_id:
  0x9186` (rear session released)
- `:45027` `cam_sensor_power_up_advance: 1386: Sensor Power
  up success for imx615 sensor_id:0x615, slave_addr:0x20`
- `:48389` `cam_ife_csid_ver2_enable_core: 5118: CSID[2]
  clk lvl 3 received clk_rate 95805136 ...`
- `:48532/48534` `cam_ife_csid_ver2_enable_path: 4605:
  CSID[2] start cmd: 0x1 programmed for res: IPP` + `RDI_0`
- `:48567` `CAM_START_DEV Success for imx615 ...`
- **1435 x `CSID[2] SOF/EOF event` = real frame flow.**
CSIPHY side (same window): `cam_csiphy_core_cfg: 2374:
CAM_ACQUIRE_DEV: 4 Type: DPHY acquire_count: 1 combo: 0` +
`cam_csiphy_parse_lane_info_cmd_buf: 944: lane_cnt: 0x4,
lane_assign: 0x3210, lane_enable: 0xd5, settle time:
5600000000, datarate:716300000` (+ `phy version:544,
is_3phase: 0`, AON_support on PHY idx 4).
=> The reference stack pairs **CSIPHY4 (as our DT does)
with CSID instance 2**, NOT csid4. Our fap mainline-camss
DT binds imx615->csid4 permanently (ov64b=csid0 PASS,
lyt808=csid1, imx581=csid2, imx615=csid4). The vendor's
dynamic CRM picks csid2 for everything -> the failing
instances in our tree (csid1/2/4 all `+1`/0 B while csid0
passes) may share a per-instance bring-up defect that the
vendor never exercises on csid4. **The CSID-instance
mapping itself is a first-class suspect axis** (re-open
the 0131 CSID-instance axis with this evidence in mind).

== Named-value diff: working front vs our failing front ======
Vendor (CSID[2]/imx615, SUCCESS) vs our fap journal anchor
(CSID4/imx615, `+1`/0 B, 0110-era):
| cell                       | vendor SUCCESS | our fap FAIL |
| CSID RDI_0 cfg0            | 0x002b2240     | 0x802b2140   |
| CSID RDI_0 cfg1 (res:5)    | 0x00017000     | (log n/a)    |
| configure rup_aup_mup      | 0x110011 off 0x18 | 0x110011  |
| CSID frame_cfg / epoch_cfg | 0x0 / 0x4cf    | (not logged) |
| CSID clk lvl 3 rate        | 95,805,136 Hz  | (varies)     |
| CSIPHY4 DPHY lanes         | 4, assign 0x3210, lane_enable 0xd5 | lanes=4 (0x00532103 cfg) |
| CSIPHY4 settle/datarate    | 5600000000 / 716300000 bps | DT link_freq mirror 0111 pending |
Ranked new A/B candidates (named cells, ko-swap loop):
1. `RDI_0 cfg0 = 0x002b2240` on CSID4: clears bit31
   (0x80000000) AND sets bits[11:8]=2 (ours 1) -> two
   single-bit deltas; test as 0160 (both bits) then split
   if positive.
2. `RDI_0 cfg0 = 0x802b2240` (only bits[11:8]) and
   `0x002b2140` (only bit31) as the split pair.
3. `epoch_cfg = 0x4cf` (0x2E4) at stream start.
4. CSID-instance axis: re-derive our DT's csid4 clock/IRQ
   resource cells against csid0 (the only PASS) with the
   vendor's use of csid2 in mind (instance parity diff,
   0131-style, now with a working csi2->csid2 reference).
Rear phases (20261214-0159-refstack-rear-phases.logcat.gz
md5 d84b3ce8..., 1,017,064 lines, 64,574 CSID/CSIPHY):
lyt808 (0x9186) CPHY PHY1 `lane_cnt:0x3 lane_assign:0x210
lane_enable:0x2a settle:12600000000 datarate:685700000`;
imx581 (0x581), ov64b40_tele (0x6442), ov32c each
CAM_START_DEV Success; all sessions also ran on CSID[2]
(`RDI_0 cfg0_addr 0x2b2240` shared value, `cfg1 0x17000`,
`rup_aup_mup 0x110011`, `frame_cfg 0x0 epoch_cfg 0x2e7`
for the lyt808 session) - the vendor's single-instance
pattern (always csid2) is uniform across sensors.

== PER-LENS rear table (follow-up capture) ============
Raw: 20261214-0159-refstack-rear-persensor.logcat.gz
md5 20467a3465f6c684348d1d54ebf26481 (915,927 lines).
Method: `am force-stop org.lineageos.aperture` + relaunch
per lens button (a lens tap inside one live session does
NOT restart the sensor - the first capture's PHASE1-4 all
showed only lyt808 dev events; the lens bar switches
physical sub-IDs INSIDE one logical session).
Phase markers: 537 @:42539, 903 @:241448, 781 @:541470,
659 @:730415, end @:915926. Every session on **CSID[2]**
(1508 SOF / 1499 EOF total; NO other CSID instance active
in ANY capture this boot):
| sensor (start order)      | CSIPHY | settle/ns   | datarate bps | CSID2 RDI_0 cfg0 | RDI_1 cfg0 (res:6) | cfg1 | epoch_cfg | rup_aup_mup | SOF in phase |
| lyt808 0x9186 (main)      | 1 CPHY | 12600000000 | 685700000    | 0x2b2240         | -                  | 0x17000 | 0x2e7   | 0x110011    | 373-405 |
| imx581 0x581 (ultrawide)  | 2 CPHY | 4800000000  | 2942860000   | 0x2b2240 (with lyt808) | 0x8342240    | 0x17000 | 0x5db   | +0x350035   | (shared) |
| ov64b40_tele 0x6442 (tele)| 0 CPHY | 7200000000  | 2400000000   | 0x2b2240 (with lyt808) | 0x9ab2240    | 0x17000 | 0x6bf   | +0x350035   | (shared) |
| button 781/659            | 1 CPHY | 12600000000 | 685700000    | 0x2b2240         | -                  | -      | 0x2e7   | 0x110011    | 365/373 |
- **CSIPHY indices match our fap DT exactly** (ov64b=0,
  lyt808=1, imx581=2, imx615=4) -> ONLY the CSID instance
  differs (vendor always 2; ours 0/1/2/4 fixed). All three
  rear sensors CPHY `lane_cnt:0x3 lane_assign:0x210
  lane_enable:0x2a` - identical lane cells to lyt808.
- **`RDI_1 cfg0 = 0x8342240 / 0x9ab2240` share the low
  bits `...2240` with RDI_0 `0x2b2240`** -> bits[11:8]=2
  recurs across RDI streams and sensors; strengthens
  candidate #2 (`0x802b2240` on our CSID4, bits[11:8]
  1->2) over the bit31 split.
- **NEW named value `rup_aup_mup = 0x350035`** (413 lines)
  appears only in two-sensor logical sessions (lens537/
  903); single-sensor sessions log only 0x110011 - our
  fork never programs 0x350035. Not required for a single
  stream, but a new cell-value data point.
- `epoch_cfg` is per-sensor: 0x2e7 (lyt808) / 0x5db
  (imx581) / 0x6bf (ov64b tele) / 0x4cf (imx615 front);
  `frame_cfg 0x0` always.
- ov32c macro never START_DEV in any lens pass (buttons
  781/659 are lyt808-crop zoom, no new sensor).
- `Number of camera devices: 6` = 2 physical-ish normal +
  logical combos; the 4 rear lens buttons map to
  0.6x(imx581)/1x(lyt808)/2x-crop(lyt808)/tele(ov64b)
  inside logical sessions.

== Pitfalls pinned ============================================
- Aperture lens bar = 4 REAR lenses only; front needs
  `flipCameraButton` (1223,2673); the neighbouring
  ImageButton at (1216,2359) = flash (one wasted 348k-line
  capture archived as front-miss).
- A lens tap inside a LIVE session does not restart the
  sensor (first rear capture: PHASE1-4 show only lyt808
  dev events; the bar switches sub-IDs of one logical
  session). Per-sensor starts need `am force-stop
  org.lineageos.aperture` + relaunch.
- `monkey -p com.google.android.apps.googlecamera.fishfood`
  finds no LAUNCHER activity (APK present but no launcher
  entry) -> use `am start -n org.lineageos.aperture/
  .CameraLauncher`.
- `CAM_DBG` flood: `REG_UPDATE`/`SOF`/`EOF` per-frame lines
  dominate (40-70 ms cadence) -> grep with -v on event
  words for start-sequence extraction; phase markers via
  `log -p i -t atl-harness` segment the stream.
- The techpack only calls `dump_imp_regs` on reset-TIMEOUT
  (OPLUS block, `cam_ife_csid_hw_ver2.c:2658/2663`) -> a
  clean run logs NO `top status/mask/clr/set` lines; the
  success-path values come from `enable_core/init_hw/
  enable_path/parse_lane_info` CAM_DBG lines instead.
- `debug_mdl`/`debug_type` reset on reboot (module params,
  mode 0644); device left as-is on boot_a (no cleanup
  needed - it's not the fap environment).

== Next (feeds BOTH workstreams) ==============================
1. 0160 ko-swap A/B on fap CSID4: `RDI_0 cfg0=0x002b2240`
   (bit31 cleared + bits[11:8]=2) at `stream=1`, then the
   split pair - the first NEG-closed named-cell axis re-
   opened with a WORKING reference value behind it.
2. CSID-instance parity dig: diff our DT's csid4 vs
   csid0/csid2 resource cells (clocks/interconnect/reg
   maps) given the vendor never uses csid4.
3. For the Waydroid route (0158): the reference stack's
   `device@1.1/vendor_qti/*` naming vs AIDL
   `device@1.0/internal/*` we must emit is now documented
   with real examples.
