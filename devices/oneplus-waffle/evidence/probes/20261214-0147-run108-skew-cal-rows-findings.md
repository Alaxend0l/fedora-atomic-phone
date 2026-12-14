# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0147 run 108 (2026-12-14, boot 62): techpack 2ph
# SKEW_CAL section rows :149-:164 A/B - NEGATIVE (latch
# YES on all 12 non-default cells, signature NO). This
# exhausts the named-cell space of
# `cam_csiphy_2_3_0_hwreg.h`'s `csiphy_2ph_v2_3_0_reg[]`
# row-by-row (0147 PREP e657221): `0147 SKEW:
# 0x0094=0xd7 0x005C=0x0 0x0060=0xbd 0x0064=0x7f
# 0x0494=0xd7 0x045C=0x0 0x0460=0xbd 0x0464=0x7f` +
# `SKEWb: 0x0894=0xd7 0x085C=0x0 0x0860=0xbd
# 0x0864=0x7f 0x0C94=0xd7 0x0C5C=0x0 0x0C60=0xbd
# 0x0C64=0x7f` (16th LATCH family) - CSID4 keeps the
# identical starvation signature (one reset-done `+1`,
# rx=0, buf_done=0, raw 0 B).

== Verdict =================================================
NEGATIVE (one section = one variable, 0140/0143-0146
precedent):
- LATCH POSITIVE on all 12 non-default cells: `0x0094/
  0x0494/0x0894/0x0C94=0xd7` (the table-faithful
  rewrite of the 0141/0143/0144/0145 final value 0x07,
  exactly as the single vendor array orders it),
  `0x0060/0x0460/0x0860/0x0C60=0xbd`, `0x0064/0x0464/
  0x0864/0x0C64=0x7f` - values exactly as in rows
  :149-:164; the four `0xXX5C=0x00` cells
  inconclusive-by-construction (0140 precedent).
- SIGNATURE UNCHANGED: `CSID4 ISR: top=0x00000001
  rx=0x00000000 buf_done=0x00000000 en_vc=0x1` (boot
  14:03:37 + stream 14:03:45), `stream=1 rdi0
  cfg0=0x802b2140 rx-mask=0x01bfb800 buf-mask=0x2
  rdi-ctrl=0x1 top-mask=0x2001`, `stream=0` teardown,
  csid4 BEFORE=1 AFTER=2 DELTA=1, `raw 0 bytes`.
- Same-visit chain intact (journal): 0134 COMBO -> 0136
  0x31 -> 0137 0x31x4 -> 0138 0x19x5 -> 0139 0x0EBLK ->
  0140 0x0EBLK2 -> 0141 FAMILY-A -> 0143 LANE1 -> 0144
  LANE2 -> 0145 LANE3 -> 0146 LANE0 -> **0147 SKEW/
  SKEWb** -> 0128 RESET_EXIT(0x1000)=0x02.
- **`csiphy_2ph_v2_3_0_reg[]` NAMED-CELL SPACE NOW
  EXHAUSTED ROW-BY-ROW**: DEFAULT_PARAMS (0134/0139/
  0140/0141/0143/0144/0145/0146) + every SETTLE row
  (0136-0138) + SKEW_CAL (0147) = 16 LATCH families,
  ZERO signature movement. The entire 0124-confirmed
  techpack 2ph table has now been reproduced verbatim
  on the fork's executed path; no unexecuted named row
  remains in it (mask column all reproduced: mask-0xD1
  as plain writel per 0134, mask-0x00 plain). The
  CSIPHY named-cell dimension of the fork's 2ph file is
  CLOSED in full; remaining CSIPHY-side dimensions are
  NON-named (unnamed gaps between table rows) or belong
  to the 3ph/C-PHY paths the SM8650 2-lane config never
  executes.

== Controls / state ========================================
- Self-reboot (delegation 3bae3fd): `sudo reboot` 14:01
  -> boot 62 `up 0 minute`, uptime -s 14:01:57, RTC
  synced 14:02:37 at first query, disk ko `bdb773de`
  verified.
- Cold-boot ov64b `-110` RACE FIRED (6th sighting:
  `Error reading reg 0x300b: -110` 14:01:47) ->
  re-scp'd /tmp/ov64b-recover.sh -> `OmniVision OV64B
  identified (id 0x6442)` at 14:02:47 (pitfall 10;
  imx615 cold id 0x0615 fab 0xb4 clean).
- ko gate: setfmt-exit 0, `crop:(0,608)/6560x3712`
  3280x1856 SRGGB10_1X10 first try.
- Rear gate (control): ov64b 6-0010 csid0 0 -> 11, raw
  201098240 bytes; reargate md5 `5e0be0ee` = 9th
  byte-identical occurrence (98-101 + 103-104 +
  106-108; runs 102/105-106 = `video0` variant
  `16f5b5cc`).
- head-30 pitfall honored: 0147 SKEW/SKEWb confirmed by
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
0x0C20/0x0C10 (0145), 0x0030/0x0000/0x0038/0x002C/
0x0034/0x001C/0x0014/0x003C/0x0004/0x0020/0x0010
(0146), **0x0094/0x005C/0x0060/0x0064/0x0494/0x045C/
0x0460/0x0464/0x0894/0x085C/0x0860/0x0864/0x0C94/
0x0C5C/0x0C60/0x0C64 (0147)** = 16th family (0xXX94
final value 0xd7 = table-faithful last write).
Inconclusive-by-construction: 0x1084, 0x0EA0, 0x0E30/
0x0E20, 0x0094/0x00A0 first writes, 0x0430/0x0420/
0x0494/0x04A0 first writes, 0x0830/0x0820/0x0894/
0x08A0 first writes, 0x0C30/0x0C20/0x0C94/0x0CA0
first writes, 0x0030/0x0020 first writes, 0x005C/
0x045C/0x085C/0x0C5C. RAZ/WI: 0x140/0x144/0x1EC/
0x1F4/0x008-class note/0x1ac+/0x1cc+ (the 0124 "0x004-
class" entry refuted at 0x0004 by 0146). Crash-class:
wrapper 0x10 at id4 (0132; in-region per 3bae3fd).
Settle CLOSED (0136-0138); DEFAULT_PARAMS FULLY CLOSED
(0146); SKEW_CAL CLOSED (0147); the WHOLE 2ph table
CLOSED row-by-row; sensor tables CLOSED verbatim
(0142).

== Ranked next =============================================
With `cam_csiphy_2_3_0_hwreg.h`'s 2ph table exhausted
(16 LATCH families, zero movement), the CSIPHY named-
cell axis is CLOSED. Next dimensions per ledger:
1. CSID4-side named cells: the gen3 0xA4 clear-all
   refinement A/B at the CSID block (0131b recorded) -
   the CSID register space is now the LEAST-exhausted
   host-side block (only 0129/0131-era cells touched).
2. CSID4 interrupt/IRQ-model dimension: the `+1` reset-
   done-only ISR with top-mask=0x2001 - compare against
   mainline gen3 CSID interrupt naming (CSID-980
   patches pinned offline) for a missed lane-data
   enable bit beyond rdi rx-mask=0x01bfb800.
3. Owner-only flash batch (0106 i2c_speed / 0111 DT
   mirror); ADR 0005 pivot (qcom,qmi-sensors C6,
   Waydroid 0081 re-test).

== Artifacts ===============================================
Raw outputs: 0147-run108-stream.out
18a254bdf902d6caaf96c709b1acd05e, 0147-run108-reargate.out
5e0be0eed2c480cbfb0c037848f1750b. Patch 0147
26a9296dee94114c5f17727491aebc32, series
5910de28471644f85d7141ec53344af2 (96 entries), build
1797253240 exit 0 (applied: 0147 line 96/96). Live
qcom-camss `bdb773de`, imx615 `7a91d59e` (unchanged),
ov64b `e82325d0`; revert backup `qcom-camss-0146-live.
ko` 570e1e3b019e604518e3612cd49ddf42 + chain (0145
b7786c9a / 0144 657a28d1 / 0143 7e2bbb1d / 0141
3d82c084 / 0140 8de77584 / 0139 bd33850e / 0138
6bb051a6 / 0137 06f8dbaf / 0136 c6ed4d96 / 0134
d8d5f150 / 0133 75b49059 / 0132 0f34f106 / 0131
6e54adc9 / 0130 83973fa4 / 0128 a4fe9798 / 0127
2eb31de2 / 0126 5147b6e5 / 0125 067d4bed / 0124
c9ab2714 / 0123 eff1b677 / 0122 514d4bfe / 0121
8e1bec8b / 0120 54250b8e / 0119 12647141 / 0118
08c1b5c7) + imx615 chain (0141-live 7e9c998c /
0116-live 73af1bca / 0115 eceb6d44 / 0113 78b43bd3).
No reboot pending.
