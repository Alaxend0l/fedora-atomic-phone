# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0136 run 97 (2026-12-14, boot 51): LIVE CLOCK-LANE
# SETTLE CELL A/B - NEGATIVE (latch YES, signature NO).
# The 0135 PREP top-ranked mechanism on hardware: the
# fork's COMPUTED settle_cnt written to the live
# clock-lane settle cell 0x0E08 (upstream tested
# lane_regs_sm8650[] {0x0e08, 0x19,
# CSIPHY_SETTLE_CNT_LOWER_BYTE}). Latched `wrote 0x31
# read 0x31` - the live 0x0E block accepts the computed
# value - but CSID4 keeps the exact starvation signature:
# one reset-done `+1`, rx=0, buf_done=0, raw 0 B. The
# clock-lane 0x0E08 settle mechanism is CLOSED; 0137 =
# the four DATA-lane settle cells 0x0008/0x0408/0x0808/
# 0x0C08 (0126 proved 0x0C04/0x0C08 writable).

== Verdict =================================================
NEGATIVE (single variable):
- LATCH POSITIVE: `CSIPHY4 0136 SETTLE(0x0E08): wrote
  0x31 read 0x31` - the computed T_HS_SETTLE count
  (csiphy_settle_cnt_calc :73-94 with 0112 forced
  timer_clk_rate=400000000 and the front link_freq) is
  0x31 = 49 ticks (49 * 2.5 ns = 122.5 ns, inside the
  D-PHY T_HS_SETTLE spec window), and the LIVE cell
  0x0E08 stores it (readback identical). Mainline's
  SM8650-QRD row shows 0x19 for a different sensor/link
  freq - both plausible; the value itself is the fork's
  own, not a spot check.
- SIGNATURE UNCHANGED: `CSID4 ISR: top=0x00000001
  rx=0x00000000 buf_done=0x00000000 en_vc=0x1` (twice:
  boot 12:01:06 + stream 12:01:35), `configure-rx:
  cfg0=0x00532103 cfg1=0x00000001 cphy=0 lanes=4
  assign=0x3210 phy=4`, `stream=1 rdi0 cfg0=0x802b2140
  rx-mask=0x01bfb800 buf-mask=0x00000002 rdi-ctrl=0x1
  top-mask=0x00002001`, `stream=0` teardown rdi-ctrl=0;
  csid4 BEFORE=1 AFTER=2 DELTA=1, `raw 0 bytes`.
- Therefore: clock-lane HS-settle timing at the live
  offset was NOT the starvation cause (at least not
  alone). Mechanism half-survives: the fork's write path
  to a live settle cell works; the CSID stays silent.

== Sequence placement (as built) ===========================
csiphy_lanes_enable order: 0128 RESET_ENTER(0x1000)=0x01
(read 0x1) -> 0124 post-T_INIT(0x1EC)=0 post-
T_WAKEUP(0x1F4)=0 post-PWR_CFG(0x144) write 0x1f read 0x0
(RAZ/WI) -> 0125 LANE_ENABLE(0x1014)=0xd5 -> 0133
COMMON(0x1084)=0x00 + (0x108C)=0x01 -> 0134 COMBO
0x0E94=0x7 0x0E90=0xf 0x0E98=0x8 0x0EA0=0x0 -> **0136
SETTLE(0x0E08)=0x31** -> 0128 RESET_EXIT(0x1000)=0x02
(read 0x2). Settle cell written inside the same live 0x0E
block visit, before reset exit - matching mainline's
in-block programming order.

== Controls / state ========================================
- ko gate: setfmt-exit 0, `crop:(0,608)/6560x3712`
  3280x1856 SRGGB10_1X10 (first try).
- Rear gate (control): ov64b 6-0010 csid0 0 -> 11
  (+11), raw 201098240 bytes - known-good byte-length
  streak continues; V0=/dev/video0; lyt808 csid1 +1,
  imx581 csid2 +1 (known).
- Boot: `up 0 minute`, uptime -s 2026-11-05 00:59:55,
  RTC settled `Mon Dec 14 12:00:20 CET 2026`; disk kos
  qcom-camss c6ed4d968175f44fcb80fa19d48d2e46 (NEW),
  imx615 7e9c998c, ov64b e82325d0 (untouched); cold
  boot probes imx615 id 0x0615 fab 0xb4, ov64b id
  0x6442, no -110; no crash lines (no `Unable to
  handle`).
- Note: rear gate's front attempt showed `VIDIOC_STREAMON
  returned -1 (Broken pipe)` - the usual +1-timeout
  artifact on that path (no crash in journal).

== Pitfall pinned (new) ====================================
The 0113 script's journal grep window is head-capped
(30 lines): with 0134 + 0136 inserts the window ENDS at
`0133 COMMON(0x108C)` and the `0134 COMBO`/`0136
SETTLE`/`0128 RESET_EXIT` lines fall outside the script's
own printout even though they are in the journal. On runs
with many inserted readbacks, ALWAYS cross-check with a
direct `journalctl -b 0 | grep -E '0136|COMBO|
RESET_EXIT'` before concluding a write was skipped - the
stream .out alone looked like the enable path died at
0133.

== Ranked next (unchanged ranking) =========================
1. 0137 = DATA-lane settle cells: write the computed
   settle_cnt to 0x0008/0x0408/0x0808/0x0C08 (upstream
   lane_regs_sm8650[] CSIPHY_SETTLE_CNT_LOWER_BYTE rows;
   0126 already proved 0x0C04/0x0C08 in the 0x0C block
   LATCH - the 0x00/0x04/0x08 block siblings are the same
   live family). One run, 4 writes of the same computed
   value + inline readbacks (one cell family = one
   variable, per 0134 precedent).
2. 0138+ = remaining upstream-TESTED 0x0E00-block cells
   (0x0E00=0x80 0x0E04=0x0C 0x0E0C=0xFF 0x0E10=0x52
   0x0E14=0x60 0x0E1C=0x0A 0x0E20=0x00 0x0E28=0x04
   0x0E2C=0x01 0x0E30=0x00 0x0E34=0x0F 0x0E38=0x1F
   0x0E3C=0xB8), non-default-first per the 0133 lesson;
   family-A data-lane block 0x0094/0x00A0/0x0090/0x0098
   (:66-70) stays queued.
3. 0131b 0xA4=0xFFFFFFF CSID clear-all refinement stays
   recorded.

== Artifacts ===============================================
Raw outputs: 0136-run97-stream.out b8fa7ea68f5b8b1b2d77
74366388a5c5, 0136-run97-reargate.out 16f5b5cc2e2cce0659
701f82f6c09dc9. Patch 0136 4e3e7bc57e5dbb6a44518e59e03a
248b, series 002d297a397a3a54879116a37137eef7 (85
entries), build 1797245855 exit 0 (applied: 0136 line
85/85). Live qcom-camss c6ed4d96; revert backup
qcom-camss-0134-live.ko d8d5f150be2b0a5f82338475da9ec867
+ chain (0133 75b49059 / 0132 0f34f106 / 0131 6e54adc9 /
0130 83973fa4 / 0128 a4fe9798 / 0127 2eb31de2 / 0126
5147b6e5 / 0125 067d4bed / 0124 c9ab2714 / 0123 eff1b677
/ 0122 514d4bfe / 0121 8e1bec8b / 0120 54250b8e / 0119
12647141 / 0118 08c1b5c7) + imx615 chain (0116-live
73af1bca / 0115 eceb6d44 / 0113 78b43bd3). No reboot
pending.
