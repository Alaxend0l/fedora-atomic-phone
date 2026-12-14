# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0176 A/B - CONCLUSIVE NEG + CONTROL HEALED (0172 CFG0-EN reverted)
# (2026-12-14, run 152, boot 93, series 120, ko 075615f5/2446b6c31f80):
# reverting 0172's enable write at csid_enable_rdi from
# `val = RDI_CFG0_REFSTACK_EN` (0x82b2240) back to `val |= RDI_CFG0_EN`
# RESTORED the ov64b control to +11/201098240 B on THREE gates
# (`3002ee92` captures; irq-base 0/11/22 - md5 differs from the
# 21a7d226 family only because this boot's irq counter started at
# 0, the delta+bytes signature is identical) - confirming 0175's
# re-attribution: 0172's verbatim CSID780-bit-numbered word lost
# the fork's enable (readback 0x082b2240) and starved every RDI.
# Readbacks show the healthy enable word reads 0x882b2240 on the
# FIRST configure pass and 0x082b2240 on the SECOND (readl-modify
# read back 0x002b2240 between passes - the enable bit is
# self-clearing in hardware between stream states); the +11/0
# split across CSIDs matches the healthy pre-0172 stack exactly.
# The stack is HEALED with 0169-0175 all live; 0173's per-lens
# epoch rows were never validly tested (they rode the 0172-broken
# stack) and must be re-tested on this healed base (0177).

== Hypothesis (0175 follow-up) =================================
0175 proved the persistent stack breaker was 0172's verbatim
CFG0|EN (0x82b2240 -> readback 0x082b2240, fork BIT31 enable
lost, CSID0 ISR rx=0). Hypothesis: reverting the enable site to
`val |= RDI_CFG0_EN` (0161's 0x802b2240 family) heals the
control with every other probe live. CONFIRMED: ov64b
+11/201098240 B on all gates.

== Build (mini-vm, atlh waffle-build) ==========================
Series 120, log /tmp/waffle-kernel-1797278123.log: 120 `applied:`
lines incl. 0176 (`applied: 0176` = 1), waffle-wait verdict 0.
ko (mtime 19:55) -> md5 `075615f5006cc6d05563da68fd4938d6`, sha256
`2446b6c31f80`; md5 chain identical at all 4 hops. Patch-format
quirk pinned: an identical 2-line hunk with ONLY leading context
(`if (enable)` + deleted line) failed `git apply` while the same
lines with the deleted line FIRST and one trailing context line
(`@@ -454,2 +454,2`) applied - prefer deleted-line-first minimal
revert hunks.

== Gate results (run 152, boot 93) =============================
`20261214-0176-run152-reargate.out` md5 `3002ee92` (3 gates):
| sensor (bus, csid)     | irq delta | raw bytes  | verdict |
| ov64b 6-0010 csid0     | +11       | 201098240  | CONTROL HEALED |
| lyt808 5-001a csid1    | +1        | 0          | NEG (unchanged) |
| imx581 4-001a csid2    | +1        | 0          | NEG (unchanged) |
| imx615 3-0010 csid4    | +1        | 0          | NEG (front) |
Readback (`cfg0-en-revert-readback.out` md5 `50179a0e`):
`CSID0/1 0172 CFG0-EN(0x504): read 0x882b2240` then
`0x082b2240` per instance (two configure passes; the fork's
enable bit self-clears in hardware between stream states, and
the readl-modify write reads 0x002b2240 before re-OR) plus
`CSID0/1 0166 epoch-irq-cfg(0x52C): read 0x02e70000` (0175
revert live) - the healthy signature.

== Closed axes + next (0177) ====================================
0172's CFG0-EN axis CLOSED with the REVERT as the closing
evidence (verbatim word = control-breaker, fork bit layout).
With the stack healed, the 0173 per-lens epoch rows
(0x6bf/0x5db at 0x52C+0x100*rdi keyed on csid->id NOT port)
were never validly tested and 0169's verbatim CFG1 0x17000
regression rode a then-healthy stack but deserves no retest
(PACKING BIT15 lesson stands). 0177 = re-run the per-lens
epoch on the healed stack keyed on `csid->id` (CSID0 0x6bf0000,
CSID1 0x2e70000, CSID2 0x5db0000), gate ov64b +11/201098240 B
must survive on its OWN reference row; if NEG, EPOCH per-lens
CLOSED for real and the CSID named map stays exhausted -
re-rank to the owner-gated DT link-freq/settle mirror (0111,
boot-Image flash) and the Waydroid host-AIDL route (owner
host_binder Image).
