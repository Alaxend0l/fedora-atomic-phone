# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0137 run 98 (2026-12-14, boot 52): DATA-LANE
# SETTLE CELLS A/B - NEGATIVE (latch YES, signature NO).
# Completion of the settle-cell mechanism: the fork's
# COMPUTED settle_cnt written to the four LIVE data-lane
# settle cells 0x0008/0x0408/0x0808/0x0C08 (upstream
# lane_regs_sm8650[] CSIPHY_SETTLE_CNT_LOWER_BYTE rows).
# All four read back `0x31` (the computed value), but
# CSID4 keeps the exact starvation signature (one
# reset-done `+1`, rx=0, buf_done=0, raw 0 B). The
# ENTIRE settle-cell family (clock lane 0x0E08 per 0136 +
# four data lanes per 0137) is now CLOSED with the
# computed value at live offsets - the 0135 HS-settle
# starvation hypothesis is refuted as stated. 0138 =
# remaining upstream-TESTED 0x0E00-block cells.

== Verdict =================================================
NEGATIVE (one cell family, 0134 precedent):
- LATCH POSITIVE on ALL FOUR cells: `CSIPHY4 0137
  SETTLE-DL: 0x0008=0x31 0x0408=0x31 0x0808=0x31
  0x0C08=0x31` - the same computed T_HS_SETTLE (0x31 =
  49 ticks, 122.5 ns at 0112-forced 400 MHz) stores in
  every live data-lane settle cell of the stride-0x400
  family (readbacks identical; 0x0C08 matches 0126's
  writability proof).
- SIGNATURE UNCHANGED: `CSID4 ISR: top=0x00000001
  rx=0x00000000 buf_done=0x00000000 en_vc=0x1` (boot
  12:11:39 + stream 12:11:47), `stream=1 rdi0
  cfg0=0x802b2140 rx-mask=0x01bfb800 buf-mask=0x2
  rdi-ctrl=0x1 top-mask=0x2001`, `stream=0` teardown,
  csid4 BEFORE=1 AFTER=2 DELTA=1, `raw 0 bytes`.
- MECHANISM STATUS: the 0135 PREP hypothesis "the fork
  computes settle_cnt but writes it only to RAZ/WI
  legacy offsets, so the live settle cells keep the reset
  default -> CSID4 starves" is REFUTED as stated - both
  the clock-lane (0136) and all four data-lane (0137)
  live settle cells now hold the computed value and CSID4
  is still silent. Remaining settle-adjacent unknown:
  whether the value itself (0x31) is wrong for the front
  link_freq vs the vendor techpack's programmed settle
  value (a different VALUE A/B would need techpack
  readout evidence, not another offset).

== Sequence placement (as built) ===========================
csiphy_lanes_enable order (journal-verified): 0128
RESET_ENTER(0x1000)=0x01 -> 0124 post-T_INIT(0x1EC)/
T_WAKEUP(0x1F4)/PWR_CFG(0x144) -> 0125 LANE_ENABLE
(0x1014)=0xd5 -> 0133 COMMON(0x1084)/(0x108C) -> 0134
COMBO 0x0E94=0x7 0x0E90=0xf 0x0E98=0x8 0x0EA0=0x0 ->
0136 SETTLE(0x0E08)=0x31 -> **0137 SETTLE-DL
0x0008/0x0408/0x0808/0x0C08=0x31** -> 0128 RESET_EXIT
(0x1000)=0x02.

== Controls / state ========================================
- ko gate: setfmt-exit 0, `crop:(0,608)/6560x3712`
  3280x1856 SRGGB10_1X10 first try.
- Rear gate (control): ov64b 6-0010 csid0 0 -> 11, raw
  201098240 bytes - known-good byte-length streak
  continues; V0=/dev/video2 (known racy variant); lyt808
  csid1 +1, imx581 csid2 +1 (known).
- Boot 52: `up 0 minute`, uptime -s 2026-12-14 12:10:06,
  RTC already synced `Dec 14 12:10:32` at first query;
  disk kos qcom-camss 06f8dbaf02d931bad44455dd2aa7411f
  (NEW), imx615 7e9c998c, ov64b e82325d0 (untouched);
  cold boot imx615 id 0x0615 fab 0xb4, ov64b id 0x6442,
  no -110; no `Unable to handle` lines.
- 0136 head-30 pitfall honored: the 0137/0136/0134/
  RESET_EXIT lines were confirmed by DIRECT `journalctl
  -b 0 | grep`, not the script window.

== Ranked next =============================================
1. 0138 = remaining upstream-TESTED 0x0E00-block cells
   never written (lane_regs_sm8650[] clock-lane block):
   0x0E00=0x80, 0x0E04=0x0C, 0x0E0C=0xFF, 0x0E10=0x52,
   0x0E14=0x60, 0x0E1C=0x0A, 0x0E20=0x00, 0x0E28=0x04,
   0x0E2C=0x01, 0x0E30=0x00, 0x0E34=0x0F, 0x0E38=0x1F,
   0x0E3C=0xB8 - non-default-first per the 0133 lesson
   (0x0E00/0x0E0C/0x0E14/0x0E38 spot-latches first);
   0x0E90/0x0E94/0x0E98/0x0EA0/0x0E08 already done.
2. family-A data-lane block 0x0094/0x00A0/0x0090/0x0098
   (techpack :66-70) stays queued behind the 0x0E00 set
   (same-block writability evidence favors the 0x0E
   family first).
3. 0131b 0xA4=0xFFFFFFF CSID clear-all refinement stays
   recorded.

== Artifacts ===============================================
Raw outputs: 0137-run98-stream.out 741c4746b5a4088bccb9
6fda7d79db78, 0137-run98-reargate.out 5e0be0eed2c480cbfb
0c037848f1750b. Patch 0137 0193c9a8c2430ab62ba4f7f92e39
cc7d, series 65ebebe29a5e59e240f1fd6c0d295ae8 (86
entries), build 1797246454 exit 0 (applied: 0137 line
86/86). Live qcom-camss 06f8dbaf; revert backup
qcom-camss-0136-live.ko c6ed4d968175f44fcb80fa19d48d2e46
+ chain (0134 d8d5f150 / 0133 75b49059 / 0132 0f34f106 /
0131 6e54adc9 / 0130 83973fa4 / 0128 a4fe9798 / 0127
2eb31de2 / 0126 5147b6e5 / 0125 067d4bed / 0124 c9ab2714
/ 0123 eff1b677 / 0122 514d4bfe / 0121 8e1bec8b / 0120
54250b8e / 0119 12647141 / 0118 08c1b5c7) + imx615 chain
(0116-live 73af1bca / 0115 eceb6d44 / 0113 78b43bd3).
No reboot pending.
