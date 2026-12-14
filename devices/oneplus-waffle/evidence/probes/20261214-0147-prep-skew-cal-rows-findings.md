# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0147 PREP (2026-12-14): the SKEW_CAL section of
# `csiphy_2ph_v2_3_0_reg[]` - the LAST remaining
# named-cell dimension in `cam_csiphy_2_3_0_hwreg.h`'s
# 2ph table after 0146 run 107 (060dde3) closed the
# DEFAULT_PARAMS section verbatim (15 LATCH families,
# zero signature movement).

== The exact rows (lineage-22.2 d87faa4443) ==============
`csiphy_2ph_v2_3_0_reg[]` SKEW_CAL rows :149-:164, all
mask column 0x00 (plain writel, no 0134 mask deviation
needed), in table order:
- :149 0x0094=0xD7, :150 0x005C=0x00, :151 0x0060=0xBD,
  :152 0x0064=0x7F   (lane-0 stride)
- :153 0x0494=0xD7, :154 0x045C=0x00, :155 0x0460=0xBD,
  :156 0x0464=0x7F   (lane-1)
- :157 0x0894=0xD7, :158 0x085C=0x00, :159 0x0860=0xBD,
  :160 0x0864=0x7F   (lane-2)
- :161 0x0C94=0xD7, :162 0x0C5C=0x00, :163 0x0C60=0xBD,
  :164 0x0C64=0x7F   (lane-3)
Non-default values 0xD7/0xBD/0x7F on 12 of 16 cells =>
latch-conclusive (0133 lesson); the four 0xXX5C=0x00
cells inconclusive-by-construction (0140 precedent).
The `0xXX94` cells are REWRITTEN from the 0141/0143/
0144/0145 final value 0x07 to 0xD7 - the vendor's own
single-array order does exactly this (SKEW_CAL rows
:149-:164 follow the DEFAULT_PARAMS rows :137-:148 in
the SAME `csiphy_2ph_v2_3_0_reg[]`), so a last-write
readback of 0xd7 is the expected table-faithful result.

== Placement decision (0146 findings flagged it) ========
The `param_type` column (CSIPHY_DEFAULT_PARAMS vs
CSIPHY_SKEW_CAL) is a VENDOR-GROUPING tag inside ONE
array; the vendor applies the array in row order during
the csiphy power-on parameter pass. The fork's 2ph file
has no separate calib pass - the ledger's entire 2ph
named-cell program writes inside the ONE enable visit
(0134 -> ... -> 0146 LANE0 -> 0128 RESET_EXIT).
Therefore the table-faithful insertion point is right
AFTER the 0146 LANE0 block and BEFORE RESET_EXIT,
preserving the array's row order (DEFAULT_PARAMS then
SKEW_CAL then the fork's reset-exit). No new visit, no
new context: one section = one variable (0140/0143-
0146 precedent).

== State ====================================================
Live: qcom-camss `570e1e3b` (0146), imx615 `7a91d59e`
(0142), ov64b `e82325d0`; series `7200aeee` (95);
revert chain heads qcom-camss-0145-live `b7786c9a` +
imx615-0141-live `7e9c998c`. Replay tip for generation:
0146 head. Auto-reboot delegation (3bae3fd) in force;
ko-swap only, no flash.
