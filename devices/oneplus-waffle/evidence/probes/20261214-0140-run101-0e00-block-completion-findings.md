# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0140 run 101 (2026-12-14, boot 55): 0x0E00-BLOCK
# COMPLETION A/B - NEGATIVE (block fully reproduced,
# signature unchanged). All REMAINING never-written cells
# of the upstream-TESTED lane_regs_sm8650[] clock-lane
# block latch (`0140 0x0EBLK2: 0x0E04=0xc 0x0E10=0x52
# 0x0E28=0x4 0x0E2C=0x1 0x0E34=0xf 0x0E1C=0xa
# 0x0E3C=0xb8` + write-0 pair 0x0E30/0x0E20 = 0x0) - the
# 10th LATCH family - and the ENTIRE 0x0E00 block from
# mainline's hardware-tested table is now reproduced in
# the executed 2ph path, yet CSID4 keeps the identical
# starvation signature (one reset-done `+1`, rx=0,
# buf_done=0, raw 0 B). **The CSIPHY named-cell space
# from BOTH source families (mainline lane_regs_sm8650[]
# + techpack csiphy_2ph_v2_3_0_reg[]) is EXHAUSTED for
# the executed 2ph path** -> owner decision on the next
# dimension.

== Verdict =================================================
NEGATIVE (one block family = one variable, 0134/0139
precedent):
- LATCH POSITIVE on all 7 non-zero cells: `CSIPHY4 0140
  0x0EBLK2: 0x0E04=0xc 0x0E10=0x52 0x0E28=0x4 0x0E2C=0x1
  0x0E34=0xf 0x0E1C=0xa 0x0E3C=0xb8 0x0E30=0x0
  0x0E20=0x0` (values exactly as in mainline's
  hardware-tested lane_regs_sm8650[], Zapolskiy v3
  Tested-by SM8650-QRD; the two write-0 cells are
  inconclusive-by-construction for latch but complete
  the block - the 7 non-zero cells carry the proof).
- BLOCK FULLY REPRODUCED: 0x0E90/0x0E94/0x0E98/0x0EA0
  (0134) + 0x0E08 (0136/0138) + 0x0E00/0x0E0C/0x0E14/
  0x0E38 (0139) + 0x0E04/0x0E10/0x0E28/0x0E2C/0x0E34/
  0x0E1C/0x0E3C/0x0E30/0x0E20 (this run) = every cell
  of the upstream-tested clock-lane block.
- SIGNATURE UNCHANGED: `CSID4 ISR: top=0x00000001
  rx=0x00000000 buf_done=0x00000000 en_vc=0x1` (boot
  12:45:41 + stream 12:45:49), `stream=1 rdi0
  cfg0=0x802b2140 rx-mask=0x01bfb800 buf-mask=0x2
  rdi-ctrl=0x1 top-mask=0x2001`, `stream=0` teardown,
  csid4 BEFORE=1 AFTER=2 DELTA=1, `raw 0 bytes`.
- Same-visit chain intact (journal): 0134 COMBO -> 0136
  SETTLE(0x0E08)=0x31 -> 0137 SETTLE-DL 0x31x4 -> 0138
  SETTLE-0x19 0x19x5 -> 0139 0x0EBLK -> **0140
  0x0EBLK2** -> 0128 RESET_EXIT(0x1000)=0x02.
- DIMENSION CLOSED: the CSIPHY-side named-cell space
  from BOTH pinned source families is now fully written
  and verified-latching in the executed 2ph enable
  visit, cell by cell, with block-granularity A/Bs -
  and CSID4 stays silent every time. No untested
  source-named CSIPHY cell family remains on the
  executed path.

== Controls / state ========================================
- ko gate: setfmt-exit 0, `crop:(0,608)/6560x3712`
  3280x1856 SRGGB10_1X10 first try.
- Rear gate (control): ov64b 6-0010 csid0 0 -> 11, raw
  201098240 bytes; reargate md5 `5e0be0ee` BYTE-IDENTICAL
  to runs 98, 99 AND 100 - four-run known-good control
  streak; V0=/dev/video2 (known racy variant); lyt808
  csid1 +1, imx581 csid2 +1 (known).
- Boot 55: `up 0 minute`, uptime -s 2026-12-14 12:43:37,
  RTC synced `Dec 14 12:44:02` at first query; disk kos
  qcom-camss 8de77584172c8264ecd3716278a580ea (NEW),
  imx615 7e9c998c, ov64b e82325d0 (untouched).
- Cold-boot ov64b `-110` RACE fired this boot (known
  pitfall 10): `Error reading reg 0x300b: -110` +
  `probe ... failed with error -110` at 12:43:44 ->
  standard `/tmp/ov64b-recover.sh` re-scped (md5
  `3064cce0`, tmpfs hygiene after reboot) and run ->
  `OmniVision OV64B identified (id 0x6442)` at 12:44:51;
  imx615 cold probe clean (id 0x0615 fab 0xb4).
- head-30 pitfall honored: 0138/0139/0140/RESET_EXIT
  confirmed by DIRECT `journalctl -b 0 | grep`.
- No `Unable to handle` crash lines.

== Cumulative LATCH map (final for CSIPHY named cells) ====
LATCH (source-named, executed 2ph path): 0x1000 enter/
exit (0128), 0x1014 (0125), 0x0C04/0x0C08 (0126),
0x1018/0x101C (0127), 0x102c..0x1054+0x1058 (0130),
0x108C (0133), 0x0E90/0x0E94/0x0E98 (0134), 0x0E08
(0136/0138), 0x0008/0x0408/0x0808/0x0C08 (0137/0138),
0x0E00/0x0E0C/0x0E14/0x0E38 (0139), **0x0E04/0x0E10/
0x0E28/0x0E2C/0x0E34/0x0E1C/0x0E3C (0140)** = 10th
family. Inconclusive-by-construction: 0x1084, 0x0EA0,
0x0E30/0x0E20. RAZ/WI: 0x140/0x144/0x1EC/0x1F4/
0x004-class/0x008-class/0x1ac+/0x1cc+. Crash-class:
wrapper 0x10 at id4 (0132, fork DT reg 0xC; upstream
names 0x1000). Settle dimension (offsets + values 0x31
AND 0x19): CLOSED (0136/0137/0138). 0x0E00 block:
FULLY reproduced (0134/0136/0138/0139/0140).

== NEXT DIMENSION - owner decision point ==================
The CSIPHY named-cell space is exhausted; remaining
ranked dimensions (0139 run 100 ranking, now current):
(a) CSID4 wrapper/CMU side: the 0132-closed wrapper
    0x10 cell needs an OWNER DT `reg` size change
    (csid_wrapper reg 0xC -> upstream's 0x1000, an
    Image-waffle flash) to retest - highest-value
    unexplored side but flash-blocked;
(b) family-A data-lane block 0x0094/0x00A0/0x0090/
    0x0098 (techpack csiphy_2ph_v2_3_0_reg[] :66-70):
    still queued, NO flash needed, 0x00-class block
    writability only proven so far at 0x0C04/0x0C08/
    0x0008-class cells - last CSIPHY-adjacent named
    batch testable by ko swap alone;
(c) sensor-side imx615 streaming-state re-audit (the
    0113-verified 3280x1856 mode rows, 0x0305-class
    gaps) as a non-CSIPHY dimension.
0131b 0xA4=0xFFFFFFF CSID clear-all refinement stays
recorded.

== Artifacts ===============================================
Raw outputs: 0140-run101-stream.out 5923d6c6b0630197cac9
534057d625ec, 0140-run101-reargate.out 5e0be0eed2c480cbfb
0c037848f1750b (identical to runs 98/99/100 - four-run
known-good control). Patch 0140 96d4a4d6f1c5a4e6637ca9895f3dfd54,
series 5cd56e9867e737dd76ad359103553ef7 (89 entries),
build 1797248473 exit 0 (applied: 0140 line 89/89).
Live qcom-camss 8de77584; revert backup
qcom-camss-0139-live.ko bd33850edab7efe2328a847b17ef65f9
+ chain (0138 6bb051a6 / 0137 06f8dbaf / 0136 c6ed4d96 /
0134 d8d5f150 / 0133 75b49059 / 0132 0f34f106 / 0131
6e54adc9 / 0130 83973fa4 / 0128 a4fe9798 / 0127
2eb31de2 / 0126 5147b6e5 / 0125 067d4bed / 0124 c9ab2714
/ 0123 eff1b677 / 0122 514d4bfe / 0121 8e1bec8b / 0120
54250b8e / 0119 12647141 / 0118 08c1b5c7) + imx615 chain
(0116-live 73af1bca / 0115 eceb6d44 / 0113 78b43bd3).
No reboot pending.
