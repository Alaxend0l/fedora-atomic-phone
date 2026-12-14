# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0164 A/B - CONCLUSIVE NEG (2026-12-14, run 120, boot 74,
# series 108, ko 85f57190/72b1f08bd48e): the last NAMED CSID-side
# cell with a logged vendor delta - RUP_AUP_CMD (0x18) adding the
# missing AUP BIT(rdi), (BIT(4)|BIT(20))<<rdi -> (BIT(0)|BIT(4)|
# BIT(20))<<rdi - commits exactly the vendor 0x110011 form
# (readback `CSID0 0164 rup-aup(0x18): wrote 0x00100011`) and the
# rear +1/0 B signature does NOT move; reargate md5 21a7d226
# byte-identical to the 0163 gate. RUP_AUP_CMD axis CLOSED.

== Hypothesis (from 0163 + 0159) ===============================
0163 (run 119) localized the +1/0 B stall to the RDI frame-end
commit stage: failing CSID1/2 reach the PASS RX status
09C=0x400077 (wire + C-PHY decode work) yet 0x094 BUF_DONE,
0x07C BIT13 and 0xEC RDIN_IRQ_STATUS (RUP_DONE BIT23) stay 0.
The 0159 vendor logs every working session committing
`rup_aup_mup = 0x110011` (RDI0 = AUP BIT(0) | RUP BIT(4) |
MUP BIT(20)) where the fork's macro wrote 0x10010 (AUP cell
missing). 0164 = add that ONE named cell.

== Build (mini-vm, atlh waffle-build) ==========================
Series 108, log /tmp/waffle-kernel-1797268597.log: 108
`applied:` lines incl. 0164 (`applied: 0164` = 1), waffle-wait
verdict 0. ko from the module-install tree (mtime 17:17,
`strings | grep -c 0164` = 1) -> md5 `85f5719077230025c64289b6db3b5c67`,
sha256 `72b1f08bd48e`; md5 chain mini-vm -> /tmp/opencode ->
/home/phone -> /usr/lib/modules identical at all 4 hops.
Patch-format gate: hunk budgets `@@ -30,6 +30,15 @@` +
`@@ -386,8 +386,17 @@` - the -/+ macro swap ADDS an old line
vs the context-only mis-draft (first drafts -30,16, then
-30,5 read `patch fragment without header :46`); recount BOTH
budgets after every structural edit, `git apply --check` on
the post-0163 container tree before committing.

== Gate results (run 120, boot 74) =============================
`reargate.out` md5 `21a7d226` - BYTE-IDENTICAL to the 0163
gate (third consecutive zero-movement capture):
| sensor (bus, csid)     | irq delta | raw bytes  | verdict |
| ov64b 6-0010 csid0     | +11       | 201098240  | PASS (control) |
| lyt808 5-001a csid1    | +1        | 0          | NEG (unchanged) |
| imx581 4-001a csid2    | +1        | 0          | NEG (unchanged) |
| imx615 3-0010 csid4    | +1        | 0          | NEG (front) |
Readback proof (`rup-aup-readback.out` md5 cf26dd0a):
`CSID0 0164 rup-aup(0x18): wrote 0x00100011` = BIT(0)|BIT(4)|
BIT(20) = the EXACT 0159 vendor rup_aup_mup form.

== Closed axes + next (ranked) =================================
Named CSID cells now ALL A/B'd on the same base:
- RDI_CFG0 bit8 (0160) / bit9 (0161) / DT_ID (0162) - closed
- top bank 0x07C-0x0B0 static (0163 readout) - identical,
  dynamic 094/07C-BIT13/0xEC = the only delta
- RUP_AUP_CMD 0x18 AUP BIT(0) (0164) - closed
Next (0165, research-grounded 20261214-0165-research-upstream-
rdi-cfg1-crop-findings.md): upstream "Fix RDI streaming for
CSID GEN3" (Bryan O'Donoghue, 2026-04-07, Fixes: d96fe1808dcc,
Cc stable) proves the fork ALREADY matches the post-fix
port/VC lineage AND that upstream commits RDI_CFG1 =
PACKING_MIPI|PIX_STORE|DROP_H|DROP_V|CROP_H|CROP_V (0x8560)
with NO crop-window registers written - the fork omits
CROP_H_EN|CROP_V_EN (BIT7|BIT8). 0165 = add those two bits
as one RDI_CFG1(0x510) cell (readback 0x0580 pre-EN) on the
0160..0164 base; hypothesis: an explicit crop bound lets the
RDI frame engine latch frame-end -> 094/07C BIT13/0xEC move.
Vendor 0x17000 bits 12/13/14 remain downstream-only unnamed
cells (candidate #2 if 0165 is NEG).
