# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0177 A/B - CONCLUSIVE NEG, PER-LENS epoch_cfg CLOSED ON HEALED STACK
# (2026-12-14, run 157, boot 94, series 121, ko 887e3d2c/a0c6aa274e3e):
0173's per-lens EPOCH_IRQ_CFG test was INVALID (keyed on `port`,
always 0, and rode 0172's broken CFG0 enable per 0175 aef7813).
0177 re-ran the 0159 table :134-:136 keyed on `csid->id` (the
physical unit) on the 0176-healed stack (3dce873): readback
`CSID0 0x06bf0000` (ov64b row) `CSID1 0x02e70000` (lyt808 row)
`CSID2 0x05db0000` (imx581 row) x2 each (`f1453e86`) - the
ov64b control SURVIVED +11/201098240 B on its own reference
row (reargate `3002ee92` BYTE-IDENTICAL to the 0176 healthy
capture, 3 gates) and lyt808/imx581 stayed +1/0 B.
EPOCH per-lens axis CLOSED for real; the named CSID+CSIPHY
map stays exhausted on a healthy stack.

== Hypothesis (0176 follow-up) =================================
The 0159 per-lens epoch_cfg rows (lyt808 0x2e7, imx581 0x5db,
ov64b-tele 0x6bf) might drive the frame-end latch spacing the
failing rear RDIs wait on - 0173's test was confounded twice
(port-keyed ternary + 0172-broken stack), so re-test cleanly.

== Build (mini-vm, atlh waffle-build) ==========================
Series 121, log /tmp/waffle-kernel-1797279075.log: 121
`applied:` lines incl. 0177 (`applied: 0177` = 1), waffle-wait
verdict 0. ko (mtime 20:11) -> md5 `887e3d2c59abbfbb6c3278a6baff6969`,
sha256 `a0c6aa274e3e`; md5 chain identical at all 4 hops.
Patch-format quirk re-pinned HARD: git apply (fuzz 0) rejected
a BYTE-IDENTICAL old block three times when the hunk had ONLY
leading context (GNU patch accepted it with fuzz 1) - the fix
is deleted-line-FIRST + a trailing context line at the end
(`@@ -387,3 +387,3 @@`), which applied first try. Also re-anchor
after every series bump: 0174's +10 define lines moved the 0175
writel from 377 to 387 (`patch failed :377`).

== Gate results (run 157, boot 94) =============================
`20261214-0177-run157-reargate.out` md5 `3002ee92` =
byte-identical to the 0176 healthy capture (3 gates):
| sensor (bus, csid)     | irq delta | raw bytes  | verdict |
| ov64b 6-0010 csid0     | +11       | 201098240  | PASS (own 0x6bf0000 row, control intact) |
| lyt808 5-001a csid1    | +1        | 0          | NEG (0x2e70000 row) |
| imx581 4-001a csid2    | +1        | 0          | NEG (0x5db0000 row) |
| imx615 3-0010 csid4    | +1        | 0          | NEG (front) |
Readback (`perlens-epoch-retest-readback.out` md5 `f1453e86`):
per-CSID words exactly as the 0159 per-lens table predicts.

== Closed axes + next ===========================================
Fully CLOSED on a HEALTHY stack: RDI_CFG0 pre-EN (0160-0162) +
CFG0-EN (0172, revert-confirmed 0176), top-bank static (0163),
RUP_AUP_CMD (0164), RDI_CFG1 x3 (0165/0169/0170), EPOCH_IRQ_CFG
constant AND per-lens (0166/0173/0175/0177), halt-status (0167),
byte-cntr (0168), camif_frame_cfg (0171), frm_drop0/1 (0174),
CSIPHY 0x0E00 block + named globals (0119-0152). The CSID+CSIPHY
NAMED register route is EXHAUSTED with zero movement on
lyt808/imx581. Re-ranked remaining axes: (a) sensor-side DT
link-freq/settle mirror (0111) and host i2c_speed - OWNER-gated
boot-Image flash; (b) Waydroid host-AIDL route - OWNER-gated
host_binder binderfs Image; (c) sensor-driver-side mode registers
(lyt808/imx581 probe already identifies; streaming waits on CSID
rx events with correct link clocks). Next agent-drivable probe:
0178 = CSIPHY settle/DATA_LANES window for PHY1/PHY2 re-derived
from the 0159 rear CPHY timings (settle 12600000000/4800000000
datarates - 0119-0152 wrote the FRONT-derived words to every
PHY instance, so the rear-specific VALUES are the untested
axis, not the PHY indices).
