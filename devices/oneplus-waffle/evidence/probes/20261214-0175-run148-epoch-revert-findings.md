# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0175 A/B - CONTROL NOT HEALED: THE STACK BREAKER IS 0172's CFG0-EN
# (2026-12-14, run 148, boot 92, series 119, ko c79f031e/151fc938435f):
# reverting the EPOCH_IRQ_CFG configure write to the 0166 constant
# EPOCH_CFG_REFSTACK read back `0166 epoch-irq-cfg(0x52C): read
# 0x02e70000` on CSID0/1/2 x2 (`db6431d9`) - but the ov64b control
# stayed +1/0 B (`8fe1d77f`, byte-identical to the 0172/0173/0174
# captures, 2 gates). Therefore the control-breaker carried by the
# stack since series 116 is NOT 0173's per-lens epoch (now reverted)
# but **0172's verbatim CFG0|EN write: the fork's healthy enable
# word 0x802b2240 (BIT31|0x2b2240) vs 0172's 0x82b2240 reading back
# 0x082b2240 - bit31, the FORK's RDI enable bit, is LOST**, so no
# RDI ever enables and all four sensors sit at +1/0.
# ATTRIBUTION CORRECTION: 0173 (5a9c3f2) and 0174 (2d481c0) rode the
# same 0172-broken stack - their "+1/0 regressions" were INHERITED,
# so the per-lens epoch rows (0x6bf/0x5db) were NEVER tested on a
# healthy control: EPOCH per-lens is RE-OPENED for a clean retest.

== Hypothesis (0174 follow-up) =================================
0174's gate rode the 0173 stack (epoch 0x6bf0000 on every CSID,
proven control-breaker per 0173). Hypothesis: reverting the epoch
cell to 0x2e70000 heals the control with 0174's frm_drop live.
REFUTED: the epoch reverted exactly (readback 0x02e70000) yet the
control stayed +1/0 - the real stack breaker is upstream in the
ladder at 0172.

== Build (mini-vm, atlh waffle-build) ==========================
Series 119, log /tmp/waffle-kernel-1797277079.log: 119 `applied:`
lines incl. 0175 (`applied: 0175` = 1), waffle-wait verdict 0.
ko (mtime 19:38) -> md5 `c79f031e1b2629904272c811a148f4dd`; md5
chain identical at all 4 hops. Single-hunk revert `@@ -377,2 +387,2`
(1 deleted + 1 context; new-start = old-start because 0174's +10
lines at 174 shift BOTH sides equally). Boot 91 hit the known
transient `ov64b reg -110` all-sensor fluke; plain reboot (boot
92) fixed it, ko not condemned (0166 lesson).

== Gate results (run 148, boot 92) =============================
`20261214-0175-run148-reargate.out` md5 `8fe1d77f` (2 gates):
| sensor (bus, csid)     | irq delta | raw bytes  | verdict |
| ov64b 6-0010 csid0     | +1        | 0          | NOT HEALED (0172 CFG0 still broken) |
| lyt808 5-001a csid1    | +1        | 0          | unchanged |
| imx581 4-001a csid2    | +1        | 0          | unchanged |
| imx615 3-0010 csid4    | +1        | 0          | unchanged (front) |
Readback (`epoch-revert-readback.out` md5 `db6431d9`):
`CSID0/1/2 0166 epoch-irq-cfg(0x52C): read 0x02e70000` x2 (the
revert latched) AND `CSID0/1/2 0174 frm-drop(0x540/0x544): read
0x00000000/0x00000000` x2 (0174 live). ISR `CSID0 ISR:
top=0x00000001 rx=0x00000000 buf_done=0x00000000 en_vc=0x1` =
the no-enable signature (0 rx events), identical across all
CSIDs.

== Closed axes + next (0176) ====================================
0175's own hypothesis (epoch = the stack breaker) REFUTED; the
breakers are now cleanly separated: 0169's CFG1 0x17000 lost
PACKING BIT15 (regression proven on a then-healthy stack, fixed
by 0170's 0x9000), and 0172's CFG0|EN verbatim lost the FORK's
BIT31 enable (0x802b2240 -> 0x082b2240). 0176 = REVERT 0172 at
csid_enable_rdi (`val |= RDI_CFG0_EN` restoring the 0161
0x802b2240) keeping every other probe live - the one-variable
control re-heal; expect ov64b +11/201098240 B (reargate back to
`21a7d226`). THEN re-rank: the per-lens epoch rows (0173) were
never tested on a healed control (0x6bf0000 rode the 0172-broken
stack) - 0177 retests the per-lens epoch on the healthy stack
before declaring EPOCH per-lens CLOSED.
