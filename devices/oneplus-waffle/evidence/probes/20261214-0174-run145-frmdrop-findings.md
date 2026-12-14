# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0174 A/B - INCONCLUSIVE (STACK-INHERITED CONTROL), NAMED MAP COMPLETE
# (2026-12-14, run 145, boot 90, series 118, ko ee30c4e9/88ca0fa236db):
# explicit `writel(0x0)` to the last never-written NAMED per-RDI cells
# frm_drop0/frm_drop1 (0x540/0x544 + 0x100*rdi, cam_ife_csid780.h
# :673-:674) reproduced readback `0174 frm-drop(0x540/0x544): read
# 0x00000000/0x00000000` x2 on CSID0/1/2 (`5125f519`) - but the ov64b
# control shows +1/0 B (`b9919239`, 3 gates) because series 118 STILL
# CARRIES 0173's `EPOCH_CFG_REFSTACK_PERLENS(port)` = 0x6bf0000 on
# every CSID, the proven control-breaker (5a9c3f2). The regression is
# INHERITED from the stack, not caused by 0174's zero-write (a reset
# value). 0174's own verdict needs the control re-healed: 0175 =
# revert the epoch cell to the 0166 constant 0x2e70000 with the
# frm_drop writes live, expect ov64b +11/201098240 B restored.
# With 0174's readback the NAMED CSID+CSIPHY write map is now
# COMPLETE (non-zero AND zero-valued cells all A/B'd).

== Hypothesis (0173 follow-up) =================================
Every named CSID+CSIPHY cell with a non-zero reference value was
A/B'd by 0173; the only never-written NAMED per-RDI cells left in
the cam_ife_csid780.h :651-:683 table were the discard-frame pair
frm_drop0/frm_drop1 (0x540/0x544), touched by ver2 only in
discard-frame error recovery (:705-:714), with 0159 showing no
non-zero value. Hypothesis: explicitly writing the reference 0 at
configure completes the named map (weak, reset-value expectation).

== Build (mini-vm, atlh waffle-build) ==========================
Series 118, log /tmp/waffle-kernel-1797276600.log: 118 `applied:`
lines incl. 0174 (`applied: 0174` = 1), waffle-wait verdict 0.
ko (mtime 19:30) -> md5 `ee30c4e9bbd989202846fe20a818b8c1`, sha256
`88ca0fa236db`; md5 chain identical at all 4 hops; ko string gate
`strings | grep -c 0174` = 1. Patch-format pitfalls pinned this
draft (5 fixes): new-side budget must count the closing `*/` +
blank (4+10=14, `corrupt :43`); the hunk-2 old side must be
CONTIGUOUS - the 0171 block sits between the 0166 epoch readl and
the 0167 comment, so the insert re-anchored AFTER the 0171 block
(`@@ -383,10 +393,17`, first context = the `/* 0171:` comment line,
NOT the 0173 writel at 377 - off-by-one `patch failed :377`);
0173's PREP-commit-count lesson re-confirmed: PREP f9fa4f8 records
the final verified hunks.

== Gate results (run 145, boot 90) =============================
`20261214-0174-run145-reargate.out` md5 `b9919239` (3 gates):
| sensor (bus, csid)     | irq delta | raw bytes  | verdict |
| ov64b 6-0010 csid0     | +1        | 0          | INHERITED regression (0173 stack) |
| lyt808 5-001a csid1    | +1        | 0          | INHERITED |
| imx581 4-001a csid2    | +1        | 0          | INHERITED |
| imx615 3-0010 csid4    | +1        | 0          | INHERITED |
Readback (`frmdrop-readback.out` md5 `5125f519`):
`CSID0/1/2 0174 frm-drop(0x540/0x544): read 0x00000000/0x00000000`
x2 per instance = the write latched exactly. Bus-number drift this
boot (probe logs 3-/4-/5- vs 4-/5-/6-) is the known non-deterministic
i2c adapter numbering; the gate script resolves nodes live and all
four sensors `identified` with no -110 fluke.

== Closed axes + next (0175) ====================================
NAMED CSID+CSIPHY WRITE MAP NOW COMPLETE: RDI_CFG0 pre-EN (0160-
0162) + CFG0-EN verbatim (0172), top-bank static (0163), RUP_AUP_CMD
(0164), RDI_CFG1 x3 (0165/0169/0170), EPOCH_IRQ_CFG incl per-lens
(0166/0173), halt-status (0167), byte-cntr (0168), camif_frame_cfg
(0171), frm_drop0/1 (0174), plus CSIPHY 0x0E00 block + 0x1084/
0x108C/0x1014/0x1018/0x101C/0x1000/int-bank/lane blocks (0119-
0152). Every A/B since 0173 rides a STACK whose control is broken
by 0x6bf0000 - 0175 = revert the epoch cell to EPOCH_CFG_REFSTACK
(0x2e7u << 16) keeping 0174's writes, the one-variable control
re-heal; expect ov64b +11/201098240 B restored and lyt808/imx581
still +1/0 B (the 0174 zero-write confirmed inert on a healthy
control). After 0175 re-rank to the owner-gated DT link-freq/
settle mirror (0111, boot-Image flash) and the Waydroid host-AIDL
route (needs an owner host_binder binderfs Image).
