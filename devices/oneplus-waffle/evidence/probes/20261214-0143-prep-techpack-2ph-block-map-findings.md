# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0143 PREP (2026-12-14): techpack 2ph DEFAULT_PARAMS
# table FULL MAP - the ledger's "lane-1..3 siblings"
# ranking (0141 run 102 844c83a) UNDERSTATES the gap.
# The vendor csiphy_2ph_v2_3_0_reg[] names FOUR complete
# 0x400-stride blocks (0x0E00 clock + 0x0000/0x0400/
# 0x0800/0x0C00 data lanes), each 14 rows. The ledger
# reproduced ONLY the 0x0E00 block (0134/0139/0140) and
# the 0xXX90-0x00A0 sub-family (0141); the block cells at
# the three data-lane strides are UNEXECUTED verbatim
# named cells with non-default values (conclusive latch,
# 0133 lesson). 0143 = lane-1 block 0x0400 in table
# order, ko-swap only; lanes 2/3 queued 0144/0145.

== The full table map (lineage-22.2 d87faa4443, rows of
   csiphy_2ph_v2_3_0_reg[], DEFAULT_PARAMS section) ====
Clock lane block (0x0E00 stride) - REPRODUCED:
- :62-:66  0x0E94=0x00, 0x0EA0=0x00, 0x0E90=0x0F,
  0x0E98=0x08, 0x0E94=0x07 (mask 0xD1) = 0134 COMBO
- :87  0x0E30=0x00, :89 0x0E00=0x80, :90 0x0E0C=0xFF,
  :91 0x0E38=0x1F, :92 0x0E2C=0x01, :93 0x0E34=0x0F,
  :94 0x0E1C=0x0A, :95 0x0E14=0x60, :96 0x0E3C=0xB8,
  :97 0x0E04=0x0C, :98 0x0E20=0x00, :100 0x0E10=0x52 =
  0139 (:89/:90/:91/:95 verbatim, 0x0E0C=0xFF included -
  the first-draft claim "the fork 2ph define map lacks
  0x0E0C, :90 unexecuted" was checked against patch
  0139's `writel_relaxed(0xFF, csiphy->base + 0x0E0C)`
  and is CORRECTED here) + 0140 (remaining cells)
- :99 0x0E08=0x19 SETTLE_CNT = 0138
Data lane 0 block (0x0000 stride) - PARTIALLY reproduced:
- :67-:71 0x0094/0x00A0/0x0090/0x0098 = 0141 FAMILY-A
- :101 0x0030=0x00, :102 0x0000=0x8E, :103 0x0038=0xFE,
  :104 0x002C=0x01, :105 0x0034=0x0F, :106 0x001C=0x0A,
  :107 0x0014=0x60, :108 0x003C=0xB8, :109 0x0004=0x0C,
  :110 0x0020=0x00, :112 0x0010=0x52 = UNEXECUTED
- :111 0x0008=0x19 SETTLE = 0137/0138
Data lane 1 block (0x0400 stride) - 0143 TARGET:
- :72-:76 0x0494=0x00, 0x04A0=0x00, 0x0490=0x0F,
  0x0498=0x08, 0x0494=0x07 (mask D1) = UNEXECUTED
- :113 0x0430=0x00, :114 0x0400=0x8E, :115 0x0438=0xFE,
  :116 0x042C=0x01, :117 0x0434=0x0F, :118 0x041C=0x0A,
  :119 0x0414=0x60, :120 0x043C=0xB8, :121 0x0404=0x0C,
  :122 0x0420=0x00, :124 0x0410=0x52 = UNEXECUTED
- :123 0x0408=0x19 SETTLE = 0137/0138 (LATCH proven)
Data lane 2 (0x0800 stride) :77-:81/:125-:136 and lane 3
(0x0C00 stride) :82-:86/:137-:148 = same pattern, UN-
EXECUTED (0144/0145 queue). SKEW_CAL rows (:149-:152
0x0094=0xD7/0x005C/0x0060=0xBD/0x0064=0x7F and stride
siblings) are a separate later section - not in scope.

== Corrections to prior rankings ==========================
- 0141 findings "remaining 0x0400/0x0800/0x0C00-stride
  siblings (0x0494/0x0894/0x0C94 families) are the SAME
  pattern at other lanes" + HANDOFF "(2) techpack
  lane-1..3 sibling cells ... low-value completion":
  TRUE for the 0xXX90-0x00A0 sub-family, but the blocks'
  0xXX00=0x8E/0xXX38=0xFE/0xXX14=0x60/0xXX3C=0xB8 cells
  are non-default values the fork NEVER wrote at those
  offsets - latch-conclusive by the 0133 lesson, so
  these are the highest-value remaining CSIPHY named
  cells, not low-value completion. 0x00-class
  writability already PROVEN (0126 0x0C04/0x0C08,
  0137/0138 0x0008-class LATCH) - no extrapolation.
- 0139 pinned `0x0E38=0x1F` from the mainline 3ph table
  over this table's :90 `0x0E0C=0xFF` (fork 2ph define
  map lacks 0x0E0C per 0124); the 0x0E-block row-by-row
  parity above re-confirms the correction stands.

== 0143 = lane-1 block, table order =======================
12 writels + 12 readbacks in exact techpack table order
(:72-:76 then :113-:124, skipping :123 0x0408 already
0138-covered), inserted after the 0141 FAMILY-A block
(same enable visit, before RESET_EXIT); mask-0xD1 row =
plain writel(0x07) (0134 deviation precedent); write-0
cells 0x0430/0x0420/0x0494/0x04A0 inconclusive-by-
construction but complete the family (0140 precedent).
One stride-block = one variable (0140 block-completion
precedent).

== State ====================================================
Live: imx615 `7a91d59e` (0142), qcom-camss `3d82c084`
(0141), ov64b `e82325d0`; series `6e70169d` (91);
revert chain head qcom-camss-0140-live `8de77584` +
imx615-0141-live `7e9c998c`. Replay tip for generation:
0142 head. Agent auto-reboot delegation (3bae3fd) in
force; no flash needed.
