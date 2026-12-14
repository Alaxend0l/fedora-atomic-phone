# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0146 run 107 (2026-12-14, boot 61): techpack 2ph
# lane-0 block rows :101-:110 + :112 A/B - NEGATIVE
# (latch YES on every cell, signature NO). This closes
# the LAST gap in the `csiphy_2ph_v2_3_0_reg[]`
# DEFAULT_PARAMS section per the 0143 PREP full map
# (f1744dc): `0146 LANE0: 0x0030=0x0 0x0000=0x8e
# 0x0038=0xfe 0x002C=0x1 0x0034=0xf 0x001C=0xa
# 0x0014=0x60 0x003C=0xb8 0x0004=0xc 0x0020=0x0
# 0x0010=0x52` (15th LATCH family) - CSID4 keeps the
# identical starvation signature (one reset-done `+1`,
# rx=0, buf_done=0, raw 0 B).

== Verdict =================================================
NEGATIVE (one stride-block = one variable, 0140/0143-
0145 precedent):
- LATCH POSITIVE on every non-default cell: `0x0000=0x8e`
  `0x0038=0xfe` `0x002C=0x1` `0x0034=0xf` `0x001C=0xa`
  `0x0014=0x60` `0x003C=0xb8` `0x0004=0xc` `0x0010=0x52`
  - values exactly as in the techpack table rows; the
  0x0030/0x0020 write-0 cells inconclusive-by-
  construction (0140 precedent).
- **REFUTATION of the 0124-pinned "0x004-class" RAZ/WI
  claim** (`LNn_CFG2/3 = 0x004 + 0x40*n` fork-legacy
  define map: 0x004/0x044/0x084/0x0C4, HANDOFF ~:4119):
  `0x0004=0xc` LATCHES at the table value in the enable
  visit - consistent with the 0126 `0x0C4/0x0C8`
  LATCHes and the 0143/0x144/0145 `0x0404/0x0804/
  0x0C04=0x0c` LATCHes. The 0135 map's
  "0x004-class/0x008-class (0x0C4/0x0C8 proven)"
  RAZ/WI entry is internally inconsistent and the
  direct `0x0004` readback now resolves it: the class
  is writable. (0x008-class re-examination stands as a
  separate queued check.)
- SIGNATURE UNCHANGED: `CSID4 ISR: top=0x00000001
  rx=0x00000000 buf_done=0x00000000 en_vc=0x1` (boot
  13:52:25 + stream 13:52:33), `stream=1 rdi0
  cfg0=0x802b2140 rx-mask=0x01bfb800 buf-mask=0x2
  rdi-ctrl=0x1 top-mask=0x2001`, `stream=0` teardown,
  csid4 BEFORE=1 AFTER=2 DELTA=1, `raw 0 bytes`.
- Same-visit chain intact (journal): 0134 COMBO -> 0136
  0x31 -> 0137 0x31x4 -> 0138 0x19x5 -> 0139 0x0EBLK ->
  0140 0x0EBLK2 -> 0141 FAMILY-A -> 0143 LANE1 -> 0144
  LANE2 -> 0145 LANE3 -> **0146 LANE0** -> 0128
  RESET_EXIT(0x1000)=0x02.
- **DEFAULT_PARAMS SECTION NOW FULLY REPRODUCED
  VERBATIM**: all four 0x400-stride blocks + the lane-0
  :101-:110/:112 rows + every SETTLE row, zero
  signature movement across 15 LATCH families. The only
  remaining named-cell dimension in this table is the
  SKEW_CAL section (0x0094=0xD7 :149-:152 + stride
  siblings 0x0494/0x0894/0x0C94=0xD7, 0xXX5C=0x00/
  0xXX60=0xBD/0xXX64=0x7F) - a separate probe context
  in the vendor flow (skew calibration, not the
  enable-path DEFAULT_PARAMS visit), so it stays a
  distinct named dimension (0147 candidate).

== Controls / state ========================================
- Self-reboot (delegation 3bae3fd): `sudo reboot` 13:50
  -> boot 61 `up 0 minute`, uptime -s 13:50:51, RTC
  synced 13:51:30 at first query, disk ko `570e1e3b`
  verified.
- Cold boot clean: imx615 id 0x0615 fab 0xb4 + ov64b id
  0x6442, no `-110`, no `Unable to handle`.
- ko gate: setfmt-exit 0, `crop:(0,608)/6560x3712`
  3280x1856 SRGGB10_1X10 first try.
- Rear gate (control): ov64b 6-0010 csid0 0 -> 11, raw
  201098240 bytes; reargate md5 `5e0be0ee` = 8th
  byte-identical occurrence (98-101 + 103-104 + 106-107;
  runs 102/105-106 = known `video0` variant `16f5b5cc`).
- head-30 pitfall honored: 0146 LANE0 confirmed by
  DIRECT `journalctl -b 0 | grep`.

== Cumulative LATCH map (updated) ========================
LATCH (source-named, executed 2ph path): 0x1000 enter/
exit (0128), 0x1014 (0125), 0x0C04/0x0C08 (0126),
0x1018/0x101C (0127), 0x102c..0x1054+0x1058 (0130),
0x108C (0133), 0x0E90/0x0E94/0x0E98 (0134), 0x0E08
(0136/0138), 0x0008/0x0408/0x0808/0x0C08 (0137/0138),
0x0E00/0x0E0C/0x0E14/0x0E38 (0139), 0x0E04/0x0E10/
0x0E28/0x0E2C/0x0E34/0x0E1C/0x0E3C (0140), 0x0094/
0x00A0/0x0090/0x0098 (0141), 0x0494/0x04A0/0x0490/
0x0498/0x0430/0x0400/0x0438/0x042C/0x0434/0x041C/
0x0414/0x043C/0x0404/0x0420/0x0410 (0143), 0x0894/
0x08A0/0x0890/0x0898/0x0830/0x0800/0x0838/0x082C/
0x0834/0x081C/0x0814/0x083C/0x0804/0x0820/0x0810
(0144), 0x0C94/0x0CA0/0x0C90/0x0C98/0x0C30/0x0C00/
0x0C38/0x0C2C/0x0C34/0x0C1C/0x0C14/0x0C3C/0x0C04/
0x0C20/0x0C10 (0145), **0x0030/0x0000/0x0038/0x002C/
0x0034/0x001C/0x0014/0x003C/0x0004/0x0020/0x0010
(0146)** = 15th family.
Inconclusive-by-construction: 0x1084, 0x0EA0, 0x0E30/
0x0E20, 0x0094/0x00A0 first writes, 0x0430/0x0420/
0x0494/0x04A0 first writes, 0x0830/0x0820/0x0894/
0x08A0 first writes, 0x0C30/0x0C20/0x0C94/0x0CA0
first writes, 0x0030/0x0020 first writes. RAZ/WI:
0x140/0x144/0x1EC/0x1F4/0x008-class note/0x1ac+/
0x1cc+ - the 0124-pinned "0x004-class" entry
(LNn_CFG2 = 0x004+0x40*n) now REFUTED at 0x0004
(0146 LATCH 0xc; 0126 0x0C4 already contradicted it). Crash-class: wrapper 0x10 at
id4 (0132; in-region per 3bae3fd).
Settle CLOSED (0136-0138); 0x0E00 block CLOSED (0134/
0139/0140); 0x00-block CLOSED (0141 + 0146); 0x0400
lane-1 CLOSED (0143); 0x0800 lane-2 CLOSED (0144);
0x0C00 lane-3 CLOSED (0145); DEFAULT_PARAMS section
FULLY CLOSED verbatim (0146); sensor tables CLOSED
verbatim (0142).

== Ranked next =============================================
1. 0147 = SKEW_CAL section rows (`0x0094=0xD7` +
   `0x005C=0x00/0x0060=0xBD/0x0064=0x7F` :149-:152 +
   stride siblings) - the LAST named-cell dimension in
   cam_csiphy_2_3_0_hwreg.h's 2ph table; NOTE the vendor
   applies SKEW_CAL rows in a distinct context (calib
   params, not the DEFAULT_PARAMS enable visit), so the
   fork-side insertion point is a judgment call - pin
   the placement in 0147 PREP before generating;
   ko-swap only.
2. CSID4-side 0xA4 clear-all refinement (0131b
   recorded).
3. Owner-only flash batch (0106 i2c_speed / 0111 DT
   mirror); ADR 0005 pivot (qcom,qmi-sensors C6,
   Waydroid 0081 re-test).

== Artifacts ===============================================
Raw outputs: 0146-run107-stream.out
9443f10b158960041c139264cb6b3f99, 0146-run107-reargate.out
5e0be0eed2c480cbfb0c037848f1750b. Patch 0146
802033cb0c74638c3c2504f294078d8a, series
7200aeeebc0441a363706ffc73071ba1 (95 entries), build
1797252574 exit 0 (applied: 0146 line 95/95). Live
qcom-camss `570e1e3b`, imx615 `7a91d59e` (unchanged),
ov64b `e82325d0`; revert backup `qcom-camss-0145-live.
ko` b7786c9accecd2643e46b3ded1b2f84c + chain (0144
657a28d1 / 0143 7e2bbb1d / 0141 3d82c084 / 0140
8de77584 / 0139 bd33850e / 0138 6bb051a6 / 0137
06f8dbaf / 0136 c6ed4d96 / 0134 d8d5f150 / 0133
75b49059 / 0132 0f34f106 / 0131 6e54adc9 / 0130
83973fa4 / 0128 a4fe9798 / 0127 2eb31de2 / 0126
5147b6e5 / 0125 067d4bed / 0124 c9ab2714 / 0123
eff1b677 / 0122 514d4bfe / 0121 8e1bec8b / 0120
54250b8e / 0119 12647141 / 0118 08c1b5c7) + imx615
chain (0141-live 7e9c998c / 0116-live 73af1bca /
0115 eceb6d44 / 0113 78b43bd3). No reboot pending.
