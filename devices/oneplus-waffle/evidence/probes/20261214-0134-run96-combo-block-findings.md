# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0134 (2026-12-14, boot 50, run 96): PHY
# never-written cell A/B #2 - the 0x0E combo block of
# techpack 2.3.0 csiphy_2ph_v2_3_0_reg[]
# (include/cam_csiphy_2_3_0_hwreg.h:61-65, column-1
# D-PHY). SPLIT VERDICT - POSITIVE as instrumentation
# (0x0E94=0x7 0x0E90=0xf 0x0E98=0x8 LATCH at source-named
# 0x0E-class offsets - 7th validated cell family, the
# in-array two-pass 0x00->0x07 + 0xD1-delay sequence
# reproduced exactly), NEGATIVE for the streaming
# signature (still +1/0 B, no crash) - 0x0E combo block
# CLOSED; next 0135 = family-A 0x0094/0x00A0/0x0090/
# 0x0098 (:66-70).

== Scope ==================================================
0134 = 0133 series (0132 absent) + one insert in
`csiphy_lanes_enable` between the 0130 INT_BANK and the
0128 reset_exit, writing the techpack array rows IN
ORDER: `0x0E94=0x00, 0x0EA0=0x00, 0x0E90=0x0F,
0x0E98=0x08, usleep_range(209, 214) [delay col 0xD1],
0x0E94=0x07` (column-1 D-PHY values). Write-point
evidence: `cam_csiphy_core.c:1545` selects
`ctrl_reg->csiphy_2ph_reg` (= `csiphy_2ph_v2_3_0_reg`,
bound at `cam_csiphy_2_3_0_hwreg.h:2194`) for the
front's D-PHY NON-combo case - the live `configure-rx
cphy=0` signature matches that branch - and the :1570+
`CSIPHY_DEFAULT_PARAMS` loop writes rows in array order
with per-row `usleep_range(delay)`. Patch `5c00d2f` md5
`ba05882c`, series `ce125bf7` = 84 entries, build
`1797244217` exit 0, `applied: 0134` line 84/84, no
`applied: 0132` line, volume ko `d8d5f150be2b0a5f82338475da9ec867`
(hop-verified, HANDOFF `0ba26c3`).

== Boot 50 verification ===================================
`uptime -s` 2026-12-14 11:34:56, RTC 11:38:04 - fresh
boot + fresh RTC. Disk kos: qcom-camss `d8d5f150` (NEW),
imx615 `7e9c998c`, ov64b `e82325d0` (single variable).
Cold boot clean: `imx615 3-0010: id 0x0615 fab 0xb4` +
`ov64b 6-0010: id 0x6442` (11:34:45/46), no `-110`.

== ko-authenticity gate + rear gate (CONTROL) =============
Gate: `SEN=imx615 3-0010`, `--get-format` ACTIVE `3280x1856
crop:(0,608)/6560x3712`. Rear
`20261214-0134-run96-reargate.out` md5 `0584d47a` -
byte-identical to the 0133 known-good streak (V0=video2
variant): **control HELD** - ov64b +11/201098240 B,
lyt808/imx581 +1/0 B (2ph file is front-executed only
per 0121).

== The 0134 readout (11:39:05) ============================
`20261214-0134-run96-combo-block.out` + journal grep:
- **`CSIPHY4 0134 COMBO: 0x0E94=0x7 0x0E90=0xf
  0x0E98=0x8 0x0EA0=0x0`** - the three NON-DEFAULT
  values all latch at source-named 0x0E-class offsets,
  including the final value of the in-array two-pass
  `0x0E94 0x00 -> [0xD1 delay] -> 0x07` sequence: the
  0125 PREP re-map model's `csiphy_2ph_v2_3_0_reg[]`
  rows are real, live registers on SM8650 CSIPHY4
  (7th validated cell family). `0x0EA0 read 0x0` is
  inconclusive-by-construction (written 0x00 == default,
  0133 lesson re-applied).
- Streaming signature UNCHANGED: `configure-rx
  cfg0=0x00532103 cfg1=0x00000001 cphy=0 lanes=4
  assign=0x3210 phy=4`; `ISR top=0x00000001 rx=0
  buf_done=0 en_vc=0x1`; `stream=1 rdi0
  rx-mask=0x01bfb800` (0131 stays); `HW Version = 0x00`;
  csid4 `+1`, `raw 0 bytes`, window `11:39:05..11:39:20`.
- No crash: the front stream completed normally (0132
  stays out of the series).

== Verdict =================================================
0134 named-cell A/B - SPLIT:
- POSITIVE (instrumentation): 0x0E94/0x0E90/0x0E98 latch
  at 0x0E-class offsets with the delay-interleaved row
  order reproduced - every executed-path source-named
  techpack family tried so far latches (the re-map model
  is now 7-for-7 on families: 0x1000, 0x1014,
  0x0C04-0x0C08, 0x1018-0x101C, 0x102c-0x1058, 0x108C,
  0x0E90-class).
- NEGATIVE (subject): the 0x0E combo block does not move
  the signature - csid4 `+1`/0 B. **0x0E94/0x0EA0/
  0x0E90/0x0E98 CLOSED.**
- Cumulative LATCH map now: 0x1000 enter/exit (0128),
  0x1014 (0125), 0x0C04/0x0C08 (0126), 0x1018/0x101C
  (0127), 0x102c..0x1054+0x1058 (0130), 0x108C (0133),
  **0x0E90/0x0E94/0x0E98 (0134)**; inconclusive-by-
  construction: 0x1084, 0x0EA0; RAZ/WI: 0x140/0x144/
  0x1EC/0x1F4/0x0C4/0x0C8/0x1ac+/0x1cc+; crash-class:
  0x10 wrapper-at-id4 (0132, outside reg size 0xC).
- Next 0135 (never-written list, source-named only):
  family-A block `0x0094=0x00 0x00A0=0x00 0x0090=0x0F
  0x0098=0x08 [0xD1] 0x0094=0x07` (same table :66-70,
  the 0x0000-lane-stride sibling of the 0x0E set -
  0x0090/0x0098/0x0094=0x07 are non-default = valid
  spot-checks), then the `0x0E00/0x0E0C/0x0E28/0x0E2C/
  0x0E14/0x0E1C/0x0E30/0x0E34/0x0E38` set (:86-94). The
  0131b `0xA4=0xFFFFFFF` CSID clear-all refinement stays
  recorded.

== State ==================================================
Live kos: qcom-camss `d8d5f150`, imx615 `7e9c998c`,
ov64b `e82325d0` (front stream SAFE). Revert:
`qcom-camss-0133-live.ko 75b4905991cba2b12e38fa6f9a37f5c3`
+ chain 0132 `0f34f106`/0131 `6e54adc9`/0130
`83973fa4`/0128 `a4fe9798`/0127 `2eb31de2`/0126
`5147b6e5`/0125 `067d4bed`/0124 `c9ab2714`/0123
`eff1b677`/0122 `514d4bfe`/0121 `8e1bec8b`/0120
`54250b8e`/0119 `12647141`/0118 `08c1b5c7` + imx615
chain (`imx615-0116-live 73af1bca`, `0115 eceb6d44`,
`0113 78b43bd3`, phantom `d3ae74fa`).
