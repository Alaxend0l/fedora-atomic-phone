# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0173 A/B - CONTROL REGRESSION, PER-LENS epoch_cfg REJECTED
# (2026-12-14, run 141, boot 89, series 117, ko f1e5198f/8f09ce9fc57d):
# writing the 0159 per-lens reference `epoch_cfg` per CSID
# instance (CSID0 0x6bf0000 = ov64b-tele row, CSID1 0x2e70000 =
# lyt808 row, CSID2 0x5db0000 = imx581 row at 0x52C+0x100*rdi)
# reproduced readback `0166 epoch-irq-cfg(0x52C): read
# 0x06bf0000` - but on ALL THREE CSIDs (`4e5a2e2a`): the
# `EPOCH_CFG_REFSTACK_PERLENS(port)` ternary keyed on `port`
# (the RDI loop variable, always 0 in the single-RDI configure
# loop) selected the CSID0 row for every instance, so CSID0 got
# the tele row 0x6bf0000 and the ov64b control REGRESSED
# +11/201098240 B -> +1/0 B, all four +1/0 (`8fe1d77f`, 2
# gates - readbacks present, not the -110 fluke; boot 88 hit
# the known -110 fluke, plain reboot per 0166 lesson). THIRD
# control regression (0169, 0172, 0173): the EPOCH_IRQ_CFG
# cell tolerates ONLY the 0x2e70000 spacing on this fork's
# CSID0 - the 0159 0x5db/0x6bf rows belong to the vendor's
logical multi-cam sub-sessions, not physical per-CSID units.
# The cell is CLOSED; re-run with csid->id (not port) would
# only retest 0x2e7 (CSID1) and 0x5db (CSID2), and the CSID0
# evidence already names the failing direction.

== Hypothesis (0172 follow-up) =================================
0166 wrote the lyt808 row 0x2e7<<16 to every CSID - NEG; the
0159 per-lens table :134-:136 logs DIFFERENT epoch_cfg per
physical lens (lyt808 0x2e7, imx581 0x5db, ov64b tele 0x6bf),
the only remaining NON-ZERO per-lens named-cell constant.
Hypothesis: the frame-end latch waits on epoch spacing that
differs per lens.

== Build (mini-vm, atlh waffle-build) ==========================
Series 117, log /tmp/waffle-kernel-1797275547.log: 117
`applied:` lines incl. 0173 (`applied: 0173` = 1), waffle-wait
verdict 0 (first attempt exit 1: the fixed patch had not been
rsynced after a bash parse error aborted the chain - re-rsync,
re-check, re-build). ko (mtime 19:12) -> md5
`f1e5198f3d78a0a248fee9edc119631d`, sha256 `8f09ce9fc57d`; md5
chain identical at all 4 hops. Patch-format pitfalls pinned
this draft (4 errors): old budget must count the trailing
context (3+1=4, `fragment without header :46`), the new budget
must count EVERY added line incl. the closing `*/` and blank
(4+10=14, `corrupt :46`), and the trailing anchor drifted when
0172's define block landed BEFORE the 0171 block (`patch
failed :155` - re-read nl -ba after every series change).
Final hunks `@@ -164,4 +164,14 @@` + `@@ -367,4 +377,5 @@`
(the PREP commit `ee8f791` recorded an earlier draft's
`@@ -155,4 +155,13 @@` - this file supersedes it).

== Gate results (run 141, boot 89) =============================
`20261214-0173-run141-reargate.out` md5 `8fe1d77f` - IDENTICAL
to the 0172 gate capture:
| sensor (bus, csid)     | irq delta | raw bytes  | verdict |
| ov64b 6-0010 csid0     | +1        | 0          | REGRESSED (was +11/201098240) |
| lyt808 5-001a csid1    | +1        | 0          | NEG (unchanged) |
| imx581 4-001a csid2    | +1        | 0          | NEG (unchanged) |
| imx615 3-0010 csid4    | +1        | 0          | NEG (front) |
Readback (`perlens-epoch-readback.out` md5 `4e5a2e2a`):
`CSID0/1/2 0166 epoch-irq-cfg(0x52C): read 0x06bf0000` - the
ternary keyed on `port` (RDI index, 0 in every configure
iteration) applied the CSID0 row everywhere, so this run is
really "0x6bf0000 on all instances": the ov64b control's
regression isolates the epoch SPACING as load-bearing at
0x2e7 - 0x6bf lengthens the epoch interval and starves the
frame-end latch.

== Closed axes + next (0174) ====================================
Closed now: RDI_CFG0 pre-EN bits (0160-0162) + CFG0-EN
verbatim (0172), top-bank static (0163), RUP_AUP_CMD (0164),
RDI_CFG1 x3 (0165/0169/0170), EPOCH_IRQ_CFG including
per-lens rows (0166+0173), halt-status (0167), byte-cntr
(0168), camif_frame_cfg (0171), CSIPHY 0x0E00 block +
0x1084/0x108C/0x1014/0x1018/0x101C/0x1000/int-bank/lane
blocks (0119-0152). EVERY named CSID+CSIPHY cell with a
non-zero reference value is now A/B'd. 0174 = the last two
never-written zero-valued named cells as one family
(`frm_drop 0x540/0x544`, reset 0, ver2 discard-frame
recovery domain per :673-:674): completeness, low prior -
if still NEG, the CSID register route is exhausted and the
loop re-ranks toward the owner-gated DT link-freq/settle
mirror (0111, boot-Image flash) and the Waydroid host-AIDL
route (needs a host_binder binderfs node = owner Image).
