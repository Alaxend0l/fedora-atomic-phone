# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0133 (2026-12-14, boot 49, run 95): PHY
# never-written cell A/B #1 (top of the re-ranked list
# after 0130 EXHAUSTED the executed-path source-named
# cells and 0132 CRASHED the CSID-wrapper extrapolation) -
# techpack 2.3.0 csiphy_common_reg_2_3_0[] column-1
# 0x1084 = 0x00 + 0x108C = 0x01. SPLIT VERDICT - POSITIVE
# as instrumentation (0x108C LATCHES 0x1 at a
# source-named common offset; 0x1084 read 0x0 =
# written-value == default, indistinguishable), NEGATIVE
# for the streaming signature (still +1/0 B, no crash -
# 0132's regression resolved by the series removal) -
# 0x1084/0x108C CLOSED; next 0134 = 0x0E94/0x0EA0/0x0E90/
# 0x0E98 2ph combo block.

== Scope ==================================================
0133 = 0131 series (0132 REMOVED as a crash defect,
series eee1906c = 83 entries) + two writes in
`csiphy_lanes_enable` AFTER the 0125 LANE_ENABLE block:
`0x1084 = 0x00`, `0x108C = 0x01`
(`cam_csiphy_2_3_0_hwreg.h:29-30`, column-1 D-PHY; the
col-2 0x00/0x01 values are the cphy/combo columns).
Placement mirrors techpack `cam_csiphy_core.c:2812-2833`
(`cam_csiphy_program_common_registers(..., false, ...)`
right after `cam_csiphy_enable_hw` +
`cam_csiphy_update_lane_selection` and before
`cam_csiphy_config_dev`; `__csiphy_prgm_common_data`
:394-435 CSIPHY_DEFAULT_PARAMS case :415 writes
`reg_data` as-is on enable - the reset=true 0x00 path is
shutdown-only and not modeled). Patch `ee8cdf6` md5
`401af27a`, build `1797243709` exit 0, `applied: 0133`
line 83/83, NO `applied: 0132` line (removal confirmed),
volume `qcom-camss.ko 75b4905991cba2b12e38fa6f9a37f5c3`
(hop-verified, HANDOFF `8098f5e`).

== Series hygiene (0132 dropped) =========================
0132's CSID4 `IO_PATH_CFG0`-at-`0x10` bus-abort (1aece38)
would hard-crash every front stream of every future
build, so it is removed from `series`; the patch FILE
stays tracked as pinned evidence (0119 convention). Run
95 proves the fix: the front 0113 stream completed
normally (no hard reset), returning the live ko to a
safe state.

== Boot 49 verification ===================================
`uptime -s` 2026-12-14 11:23:48, `up 0 minute`, RTC
11:24:10 - fresh boot + fresh RTC. Disk kos: qcom-camss
`75b49059` (NEW), imx615 `7e9c998c`, ov64b `e82325d0`
(single variable). Cold boot clean: `ov64b 6-0010: id
0x6442` + `imx615 3-0010: id 0x0615 fab 0xb4` (11:23:54),
no `-110`.

== ko-authenticity gate + rear gate (CONTROL) =============
Gate: `SEN=imx615 3-0010`, `--get-format` ACTIVE `3280x1856
crop:(0,608)/6560x3712`. Rear
`20261214-0133-run95-reargate.out` md5 `0584d47a` - back
ON the known-good streak (V0=/dev/video2 variant),
**control HELD**: ov64b +11/201098240 B, lyt808/imx581
+1/0 B (2ph file is front-executed only per 0121).

== The 0133 readout (11:25:28) ============================
`20261214-0133-run95-common-cells.out` + journal grep:
- **`CSIPHY4 0133 COMMON(0x1084): wrote 0x00 read 0x0`** -
  written value == HW default, so the readback CANNOT
  distinguish latch from RAZ/WI (unlike the 0xd5/0xfb-
  class non-default spot-checks); pinned as an
  inconclusive-by-construction readback for this cell.
- **`CSIPHY4 0133 COMMON(0x108C): wrote 0x01 read 0x1`** -
  0x108C LATCHES its non-default value at a
  source-named common offset (6th validated cell family;
  the 0125 PREP re-map table's `csiphy_common_reg` rows
  are real registers on SM8650 CSIPHY4).
- Streaming signature UNCHANGED: `configure-rx
  cfg0=0x00532103 cfg1=0x00000001 cphy=0 lanes=4
  assign=0x3210 phy=4`; `ISR top=0x00000001 rx=0
  buf_done=0 en_vc=0x1`; `stream=1 rdi0
  rx-mask=0x01bfb800` (0131 stays); `HW Version = 0x00`;
  csid4 `+1`, `raw 0 bytes`, window `11:25:28..11:25:43`.

== Verdict =================================================
0133 named-cell A/B - SPLIT:
- POSITIVE (instrumentation): `0x108C` latches 0x1 - the
  techpack `csiphy_common_reg_2_3_0[]` offsets are real,
  live registers on the executed 2ph path (the re-map
  model keeps predicting correctly).
- NEGATIVE (subject): the two common cells do not move
  the signature - csid4 `+1`/0 B. **0x1084/0x108C
  CLOSED.**
- Cumulative LATCH map now: 0x1000 enter/exit (0128),
  0x1014 (0125), 0x0C04/0x0C08 (0126), 0x1018/0x101C
  (0127), 0x102c..0x1054+0x1058 (0130), **0x108C (0133)**;
  inconclusive-by-construction: 0x1084 (write 0x00 ==
  default); RAZ/WI: 0x140/0x144/0x1EC/0x1F4/0x0C4/0x0C8/
  0x1ac+/0x1cc+; crash-class: 0x10 wrapper-at-id4 (0132,
  outside reg size 0xC).
- Next 0134 (never-written list continues, source-named
  offsets only): `csiphy_2ph_v2_3_0_reg[]` :60+ combo
  block `0x0E94=0x00, 0x0EA0=0x00, 0x0E90=0x0F,
  0x0E98=0x08` (+ the second `0x0E94=0x07` row with
  delay 0xD1 - timing may matter; decide at PREP whether
  to model the usleep), then family-A `0x0094/0x00A0/
  0x0090/0x0098` (:65-68). The 0131b `0xA4=0xFFFFFFF`
  CSID clear-all refinement stays recorded.

== State ==================================================
Live kos: qcom-camss `75b49059`, imx615 `7e9c998c`,
ov64b `e82325d0` (front stream SAFE again - 0132 out of
the series). Revert: `qcom-camss-0132-live.ko
0f34f1065ef48fddf5991cfda9cc3955` + chain 0131
`6e54adc9`/0130 `83973fa4`/0128 `a4fe9798`/0127
`2eb31de2`/0126 `5147b6e5`/0125 `067d4bed`/0124
`c9ab2714`/0123 `eff1b677`/0122 `514d4bfe`/0121
`8e1bec8b`/0120 `54250b8e`/0119 `12647141`/0118
`08c1b5c7` + imx615 chain (`imx615-0116-live 73af1bca`,
`0115 eceb6d44`, `0113 78b43bd3`, phantom `d3ae74fa`).
