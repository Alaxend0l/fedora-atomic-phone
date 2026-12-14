# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0145 run 106 (2026-12-14, boot 60): techpack 2ph
# lane-3 block A/B - NEGATIVE (latch YES on all 16
# cells, signature NO). This closes the LAST unexecuted
# verbatim DEFAULT_PARAMS stride-block from the 0143 PREP
# full map (f1744dc): csiphy_2ph_v2_3_0_reg[] :82-:86 +
# :137-:148 in table order (:147 0x0C08 skipped,
# 0137/0138-covered) - `0145 LANE3: 0x0C94=0x7
# 0x0CA0=0x0 0x0C90=0xf 0x0C98=0x8 0x0C30=0x0
# 0x0C00=0x8e 0x0C38=0xfe 0x0C2C=0x1` + `LANE3b:
# 0x0C34=0xf 0x0C1C=0xa 0x0C14=0x60 0x0C3C=0xb8
# 0x0C04=0xc 0x0C20=0x0 0x0C10=0x52` (14th LATCH
# family) - CSID4 keeps the identical starvation
# signature (one reset-done `+1`, rx=0, buf_done=0,
# raw 0 B).

== Verdict =================================================
NEGATIVE (one stride-block = one variable, 0140/0143/
0144 precedent):
- LATCH POSITIVE on every non-default cell: `0x0C00=0x8e`
  `0x0C38=0xfe` `0x0C90=0xf` `0x0C98=0x8` `0x0C34=0xf`
  `0x0C1C=0xa` `0x0C14=0x60` `0x0C3C=0xb8` `0x0C04=0xc`
  `0x0C10=0x52` `0x0C94=0x7` (second write latched; the
  0x0C30/0x0C20/0x0C94/0x0CA0 write-0 cells
  inconclusive-by-construction, 0140 precedent) - values
  exactly as in the techpack table rows. `0x0C04=0xc`
  agrees with the 0126 LATCH of the same cell.
- SIGNATURE UNCHANGED: `CSID4 ISR: top=0x00000001
  rx=0x00000000 buf_done=0x00000000 en_vc=0x1` (boot
  13:45:13 + stream 13:45:21), `stream=1 rdi0
  cfg0=0x802b2140 rx-mask=0x01bfb800 buf-mask=0x2
  rdi-ctrl=0x1 top-mask=0x2001`, `stream=0` teardown,
  csid4 BEFORE=1 AFTER=2 DELTA=1, `raw 0 bytes`.
- Same-visit chain intact (journal): 0134 COMBO -> 0136
  0x31 -> 0137 0x31x4 -> 0138 0x19x5 -> 0139 0x0EBLK ->
  0140 0x0EBLK2 -> 0141 FAMILY-A -> 0143 LANE1/LANE1b ->
  0144 LANE2/LANE2b -> **0145 LANE3/LANE3b** -> 0128
  RESET_EXIT(0x1000)=0x02.
- **LANE-3 BLOCK CLOSED - all three data-lane mirror
  blocks (0x0400 0143, 0x0800 0144, 0x0C00 0145) and the
  0x0E00 clock block (0134/0139/0140) now reproduced
  verbatim with zero signature movement.** The only
  remaining named-cell dimensions in this table are the
  0x0000 lane-0 block's :101-:110 + :112 rows
  (0x0030/0x0000/0x0038/0x002C/0x0034/0x001C/0x0014/
  0x003C/0x0004/0x0020/0x0010 - :111 0x0008 already
  0137/0138-covered, 0146 queue) and the SKEW_CAL
  section rows (0x0094=0xD7/:149-:152 + stride
  siblings).

== Controls / state ========================================
- Self-reboot (delegation 3bae3fd): `sudo reboot` 13:43
  -> boot 60 `up 0 minute`, uptime -s 13:43:38, RTC
  synced 13:44:17 at first query, disk ko `b7786c9a`
  verified.
- Cold boot clean: imx615 id 0x0615 fab 0xb4 + ov64b id
  0x6442, no `-110` (4th clean cold boot in the last 6
  runs; run 105 fired the race, recovered), no `Unable
  to handle`.
- ko gate: setfmt-exit 0, `crop:(0,608)/6560x3712`
  3280x1856 SRGGB10_1X10 first try.
- Rear gate (control): ov64b 6-0010 csid0 0 -> 11, raw
  201098240 bytes; reargate md5 `16f5b5cc` = the known
  `V0=/dev/video0` variant (run 102 sighting; `+11`/
  201098240 B content identical to the 5e0be0ee streak,
  only the device-node line differs - bus-number racy,
  pitfall 4).
- head-30 pitfall honored: 0145 LANE3/LANE3b confirmed
  by DIRECT `journalctl -b 0 | grep`.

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
(0144), **0x0C94/0x0CA0/0x0C90/0x0C98/0x0C30/0x0C00/
0x0C38/0x0C2C/0x0C34/0x0C1C/0x0C14/0x0C3C/0x0C04/
0x0C20/0x0C10 (0145)** = 14th family.
Inconclusive-by-construction: 0x1084, 0x0EA0, 0x0E30/
0x0E20, 0x0094/0x00A0 first writes, 0x0430/0x0420/
0x0494/0x04A0 first writes, 0x0830/0x0820/0x0894/
0x08A0 first writes, 0x0C30/0x0C20/0x0C94/0x0CA0
first writes. RAZ/WI: 0x140/0x144/0x1EC/0x1F4/
0x004-class/0x008-class/0x1ac+/0x1cc+. Crash-class:
wrapper 0x10 at id4 (0132; in-region per 3bae3fd).
Settle CLOSED (0136-0138); 0x0E00 block CLOSED (0134/
0139/0140); 0x00-block family-A CLOSED (0141); 0x0400
lane-1 CLOSED (0143); 0x0800 lane-2 CLOSED (0144);
0x0C00 lane-3 CLOSED (0145); sensor tables CLOSED
verbatim (0142).

== Ranked next =============================================
1. 0146 = 0x0000 lane-0 block rows :101-:110 + :112
   (0x0030=0x00, 0x0000=0x8E, 0x0038=0xFE, 0x002C=0x01,
   0x0034=0x0F, 0x001C=0x0A, 0x0014=0x60, 0x003C=0xB8,
   0x0004=0x0C, 0x0020=0x00, 0x0010=0x52) - the only
   remaining unexecuted DEFAULT_PARAMS rows (lane-0
   mirror of the 0143/0144/0145 blocks; :111 0x0008
   already 0137/0138-covered); ko-swap only.
2. SKEW_CAL section rows (0x0094=0xD7/:149-:152 +
   stride siblings) - separate named dimension,
   non-default values, ko-swap only.
3. CSID4-side 0xA4 clear-all refinement (0131b
   recorded).
4. Owner-only flash batch (0106 i2c_speed / 0111 DT
   mirror); ADR 0005 pivot (qcom,qmi-sensors C6,
   Waydroid 0081 re-test).

== Artifacts ===============================================
Raw outputs: 0145-run106-stream.out
ff94c19c36d4313528505e6755d87f3d, 0145-run106-reargate.out
16f5b5cc2e2cce0659701f82f6c09dc9 (video0 variant).
Patch 0145 659bea85783a06622a8b1a05051d9ddd, series
25bd88deb9cff8f9e3ad3d392f20dbd5 (94 entries), build
1797252140 exit 0 (applied: 0145 line 94/94). Live
qcom-camss `b7786c9a`, imx615 `7a91d59e` (unchanged),
ov64b `e82325d0`; revert backup `qcom-camss-0144-live.
ko` 657a28d1b461d72d5033bf6e16fc1c03 + chain (0143
7e2bbb1d / 0141 3d82c084 / 0140 8de77584 / 0139
bd33850e / 0138 6bb051a6 / 0137 06f8dbaf / 0136
c6ed4d96 / 0134 d8d5f150 / 0133 75b49059 / 0132
0f34f106 / 0131 6e54adc9 / 0130 83973fa4 / 0128
a4fe9798 / 0127 2eb31de2 / 0126 5147b6e5 / 0125
067d4bed / 0124 c9ab2714 / 0123 eff1b677 / 0122
514d4bfe / 0121 8e1bec8b / 0120 54250b8e / 0119
12647141 / 0118 08c1b5c7) + imx615 chain (0141-live
7e9c998c / 0116-live 73af1bca / 0115 eceb6d44 / 0113
78b43bd3). No reboot pending.
