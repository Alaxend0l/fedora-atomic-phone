# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0139 run 100 (2026-12-14, boot 54): 0x0E00-BLOCK
# NON-DEFAULT CELLS A/B - NEGATIVE (latch YES, signature
# NO). The four never-written NON-DEFAULT cells of the
# upstream-TESTED lane_regs_sm8650[] clock-lane block
# (0x0E00=0x80, 0x0E0C=0xFF, 0x0E14=0x60, 0x0E38=0x1F)
# all latch (`0139 0x0EBLK: 0x0E00=0x80 0x0E0C=0xff
# 0x0E14=0x60 0x0E38=0x1f`) - the 9th LATCH family - yet
# CSID4 keeps the identical starvation signature (one
# reset-done `+1`, rx=0, buf_done=0, raw 0 B). The
# non-default 0x0E00 batch is CLOSED; 0140 = the
# remaining small-value/write-0 cells of the same block.

== Verdict =================================================
NEGATIVE (one block family = one variable, 0134
precedent):
- LATCH POSITIVE on all four: `CSIPHY4 0139 0x0EBLK:
  0x0E00=0x80 0x0E0C=0xff 0x0E14=0x60 0x0E38=0x1f`
  (values != reset 0, so the latch readback is
  conclusive per the 0133 lesson; values exactly as in
  mainline's hardware-tested lane_regs_sm8650[],
  Zapolskiy v3 Tested-by SM8650-QRD).
- SIGNATURE UNCHANGED: `CSID4 ISR: top=0x00000001
  rx=0x00000000 buf_done=0x00000000 en_vc=0x1` (boot
  12:37:11 + stream 12:37:19), `stream=1 rdi0
  cfg0=0x802b2140 rx-mask=0x01bfb800 buf-mask=0x2
  rdi-ctrl=0x1 top-mask=0x2001`, `stream=0` teardown,
  csid4 BEFORE=1 AFTER=2 DELTA=1, `raw 0 bytes`.
- Same-visit chain intact (journal): 0134 COMBO -> 0136
  SETTLE(0x0E08)=0x31 -> 0137 SETTLE-DL 0x31x4 -> 0138
  SETTLE-0x19 0x19x5 -> **0139 0x0EBLK** -> 0128
  RESET_EXIT(0x1000)=0x02.

== Controls / state ========================================
- ko gate: setfmt-exit 0, `crop:(0,608)/6560x3712`
  3280x1856 SRGGB10_1X10 first try.
- Rear gate (control): ov64b 6-0010 csid0 0 -> 11, raw
  201098240 bytes; reargate md5 `5e0be0ee` BYTE-IDENTICAL
  to runs 98 AND 99 - known-good control streak;
  V0=/dev/video2 (known racy variant); lyt808 csid1 +1,
  imx581 csid2 +1 (known).
- Boot 54: `up 2 minutes` (uptime -s 2026-12-14 12:34:09
  - a couple of minutes before the first query, normal),
  RTC synced `Dec 14 12:36:19`; disk kos qcom-camss
  bd33850edab7efe2328a847b17ef65f9 (NEW), imx615
  7e9c998c, ov64b e82325d0 (untouched); cold boot imx615
  id 0x0615 fab 0xb4, ov64b id 0x6442, no -110; no
  `Unable to handle` lines.
- head-30 pitfall honored: 0138/0139/RESET_EXIT confirmed
  by DIRECT `journalctl -b 0 | grep`.

== Cumulative LATCH map (updated) =========================
LATCH (source-named, executed 2ph path): 0x1000 enter/
exit (0128), 0x1014 (0125), 0x0C04/0x0C08 (0126),
0x1018/0x101C (0127), 0x102c..0x1054+0x1058 (0130),
0x108C (0133), 0x0E90/0x0E94/0x0E98 (0134), 0x0E08
(0136/0138), 0x0008/0x0408/0x0808/0x0C08 (0137/0138),
**0x0E00/0x0E0C/0x0E14/0x0E38 (0139)** = 9th family.
Inconclusive-by-construction: 0x1084, 0x0EA0. RAZ/WI:
0x140/0x144/0x1EC/0x1F4/0x004-class/0x008-class/0x1ac+/
0x1cc+. Crash-class: wrapper 0x10 at id4 (0132, fork DT
reg 0xC; upstream names 0x1000). Settle dimension
(0x0E08 + 4 data lanes, values 0x31 AND 0x19): CLOSED
(0136/0137/0138).

== Ranked next (0140) ======================================
1. 0140 = REMAINING 0x0E00-block cells (upstream-tested
   lane_regs_sm8650[], same validated block):
   0x0E04=0x0C, 0x0E10=0x52, 0x0E28=0x04, 0x0E2C=0x01,
   0x0E34=0x0F, 0x0E1C=0x0A, 0x0E3C=0xB8 (+ write-0
   pair 0x0E30=0x00/0x0E20=0x00, inconclusive-by-
   construction for latch but completes the block) -
   prefer the non-zero subset as the A/B subject, one
   block visit; after this the upstream 0x0E00 block is
   FULLY reproduced.
2. Then the CSIPHY named-cell space from BOTH source
   families (mainline lane_regs_sm8650[] + techpack
   csiphy_2ph_v2_3_0_reg[]) is EXHAUSTED for the 2ph
   executed path -> the next dimensions are: (a) CSID4
   wrapper/CMU side (0132-closed wrapper 0x10 needs an
   owner DT reg-size change to retest), (b) family-A
   data-lane block 0x0094/0x00A0/0x0090/0x0098 (techpack
   :66-70 - still queued, 0x00-class block writability
   only proven at 0x0C04/0x0C08/0x0008-class), or (c)
   sensor-side streaming-state re-audit.
3. 0131b 0xA4=0xFFFFFFF CSID clear-all refinement stays
   recorded.

== Artifacts ===============================================
Raw outputs: 0139-run100-stream.out 82bbcffd235e61cd948a
5514aa509274, 0139-run100-reargate.out 5e0be0eed2c480cbfb
0c037848f1750b (identical to runs 98/99 - known-good
control). Patch 0139 8f3978cb2f49701d75c9436d974ddc8b,
series 2a431b5f964b450aa83c837ce7d45f52 (88 entries),
build 1797247897 exit 0 (applied: 0139 line 88/88).
Live qcom-camss bd33850e; revert backup
qcom-camss-0138-live.ko 6bb051a642f3bc6e997c27a60bb9897b
+ chain (0137 06f8dbaf / 0136 c6ed4d96 / 0134 d8d5f150 /
0133 75b49059 / 0132 0f34f106 / 0131 6e54adc9 / 0130
83973fa4 / 0128 a4fe9798 / 0127 2eb31de2 / 0126 5147b6e5
/ 0125 067d4bed / 0124 c9ab2714 / 0123 eff1b677 / 0122
514d4bfe / 0121 8e1bec8b / 0120 54250b8e / 0119 12647141
/ 0118 08c1b5c7) + imx615 chain (0116-live 73af1bca /
0115 eceb6d44 / 0113 78b43bd3). No reboot pending.
