# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0141 PREP (2026-12-14): 0132 MISPIN CORRECTION +
# OWNER DELEGATION. Two pinned statements retracted on
# re-reading the volume tree: (1) the fork's OWN
# sm8650.dtsi names `csid_wrapper` `0xacb6000` size
# **0x1000**, NOT 0xC - so the 0132 write at wrapper
# +0x10 was INSIDE the DT-named mapping and its bus
# abort was a PHYSICAL interconnect decode failure, not
# an ioremap-size artifact; the "retest needs an owner
# DT reg-size change (Image flash)" framing (0135 :55-59/
# :96-101, 0139/0140 rankings) is WITHDRAWN - no flash
# is needed or would help, and IO_PATH_CFG0-for-lite
# stays CLOSED, now backed by the crash itself at an
# in-region address; (2) **new owner delegation
# 2026-12-14: the agent may reboot the phone autonomously
# and keep the A/B loop running until the front camera
# streams** (fastboot flash/erase/set-back/slot flips
# remain owner-only - not delegated). Consequence for
# the 0140 decision point: option (a) collapses to this
# correction (no flash-blocked retest exists), so
# **0141 = option (b), family-A data-lane block
# 0x0094/0x00A0/0x0090/0x0098** (techpack
# csiphy_2ph_v2_3_0_reg[] :66-70, verbatim values incl.
# the second 0x0094=0x07 write), ko-swap only.

== The mispin (volume tree 9359fc74, re-read 2026-12-14) ==
`arch/arm64/boot/dts/qcom/sm8650.dtsi` (fork linux-waffle
volume tree, git reset --hard 9359fc74):
- :5450 `reg = <0 0x0acb6000 0 0x1000>,` - the FIRST reg
  entry of `camss: isp@acb6000`, whose reg-names :5467
  begins `"csid_wrapper"` -> the fork's OWN DT names the
  wrapper window 0xacb6000..0xacb6fff.
- `grep -rn csid_wrapper arch/arm64/boot/dts/qcom/
  sm8650*.dts*` -> single hit at :5467 (no overriding
  oneplus dts entry).
- 0132 findings :61-65 claimed "`sm8650.dtsi:5453`
  (volume tree): ... size **0xC** = offsets 0x0..0xB
  mapped only" - the number 0xC matches the 6.1
  DOWNSTREAM mirror's vendor DT and the techpack
  `io_path_cfg0_addr = {0x0, 0x4, 0x8}` (max 0x8+4 =
  0xC, 3 named slots), NOT the fork tree; the line
  number 5453 also misses (actual :5450).
- 0135 findings :55-59 + :96-101 propagated the error
  ("the fork's DT reg size `0xC` (sm8650.dtsi:5453) is
  the 0132 crash boundary ... changing the fork DT reg
  is an Image flash (owner-blocked)").

== Consequence: 0132 closure STRENGTHENS, flash framing
   WITHDRAWN ================================================
- `devm_platform_ioremap_resource_byname("csid_wrapper")`
  (camss.c :4878-4886) maps the DT-named 0x1000 region;
  the 0132 writel at `csid_wrapper_base + CSID_IO_PATH_
  CFG0(4)` = 0xacb6010 was inside the mapping -> the
  synchronous external abort (silent reset, no panic
  line, RTC-at-epoch) was the SoC interconnect refusing
  to DECODE 0xacb6010 physically.
- So the empirical run-94 answer is: SM8650 silicon has
  no wrapper slot at 0x4*4 - consistent with the
  techpack's 3-address table and the downstream 0xC -
  and mainline's `is_lite` return is corroborated once
  more, now by an in-region crash rather than by
  mapping arithmetic.
- WITHDRAWN: "the 0132-closed wrapper 0x10 needs an
  owner DT reg-size change to retest" (0139 run 100,
  0140 run 101 rankings) - the reg size is already
  0x1000; a flash would change nothing. Dimension (a)
  = CLOSED by evidence, not flash-blocked.
- IO_PATH_CFG0-for-lite remains CLOSED - status
  upgraded from "untestable-with-sources" to
  "refuted at the only extrapolatable address" (0x10
  crashes in-region; 0x0/0x4/0x8 are the only
  source-named slots and belong to ids 0-2).

== Owner delegation (new, 2026-12-14) =====================
"you have permission to auto-restart the phone and just
keep working until you get the front camera working":
- AGENT MAY NOW: `reboot` the phone between A/B runs
  (no more per-run owner reboot wait), and continue the
  build->install->reboot->gate loop unattended.
- NOT delegated (unchanged fedora-atomic-phone rules):
  `fastboot flash`/`erase`/`set_back`(slot)/reboot-to-
  bootloader/slot flips stay owner-only; ko hot-swap
  file copies remain allowed; every change stays
  reversible via the revert chain.
- Crash class de-risked: a 0132-style silent hard reset
  is now recoverable by the agent itself (self-reboot ->
  verify `up 0 min`/RTC/disk ko -> resume), lowering the
  cost of higher-risk writes.

== 0141 = option (b): family-A data-lane block ==========
Techpack `csiphy_2ph_v2_3_0_reg[]` rows (lineage-22.2
d87faa4443, verbatim, table order):
- :66 {0x0094, 0x00, mask 0x00, CSIPHY_DEFAULT_PARAMS}
- :67 {0x00A0, 0x00, 0x00, DEFAULT}
- :68 {0x0090, 0x0F, 0x00, DEFAULT}
- :69 {0x0098, 0x08, 0x00, DEFAULT}
- :70 {0x0094, 0x07, mask 0xD1, DEFAULT} (second write)
Mirror of the 0x0E00-class pattern 0134 already
reproduced (0x0E94=0x00 -> 0x0E90=0x0F -> 0x0E98=0x08
-> 0x0E94=0x07) one stride-block down at 0x0000
(data lane 0's `0x00`-class cells; the 0x0494/0x0894/
0x0C94 siblings follow the same row pattern). 0x00-class
writability already PROVEN at 0x0008/0x0408/0x0808/
0x0C08 (0137/0138 LATCH) and 0x0C04/0x0C08 (0126) -
no extrapolation. 0x0090=0x0F/0x0098=0x08 are non-
default => latch conclusive (0133 lesson); 0x0094/0x00A0
write-0 cells inconclusive-by-construction but
complete the family (0140 precedent).
Fork simplified-mask deviation (0134 precedent): the
techpack's mask 0xD1 row is a plain writel(0x07) in the
fork (no masked-read-modify-write helper); same
deviation already pinned for 0x0E94 in 0134.
One family = one variable (0134/0139/0140 precedent):
5 writels + readbacks, inserted after the 0140
0x0EBLK2 block, same enable visit before RESET_EXIT.

== State ==================================================
No ko/series change yet: live qcom-camss `8de77584`
(0140), imx615 `7e9c998c`, ov64b `e82325d0`, series
`5cd56e98` = 89 entries, revert chain head
`qcom-camss-0139-live bd33850e`. Sources: fork volume
tree 9359fc74 (DT line pinned above), techpack
cam_csiphy_2_3_0_hwreg.h :61-:70 (offline).
