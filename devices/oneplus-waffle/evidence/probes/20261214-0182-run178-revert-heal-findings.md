# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0182 heal - CONTROL RE-HEALED, VERBATIM-REVERT PROVEN BY ko md5 IDENTITY
# (2026-12-14, run 178, boot 100, series 126, ko e8455d70/8650d62ab040):
# 0182 deletes 0181's keyed rate_regs overwrite block verbatim (29
# deleted lines); the rebuilt qcom-camss.ko md5 came back
# byte-identical to 0180's `e8455d7064f38ac46a7436909111fcb0`
# (sha256 boot layer `8650d62ab040`) - proof the revert restored
# the source tree bit-for-bit (strongest revert gate: md5
# identity, not just behavior). reargate `0584d47a`: ov64b
# control +11/201098240 B (start irq 0, healthy family),
# rears back to the +1/0 B baseline. The 0181 regression
# (irq flood +257/+243 with 0 B, `2168ce95`) is fully undone;
# the reference gate is valid for all future probes.

== Purpose (0181 follow-up) ====================================
0181's vendor drate C-PHY cells regressed the ov64b control
(the +11/201098240 B gate every later probe is measured
against). 0182 = `Revert "media: camss: csiphy-3ph vendor
drate C-PHY cells per PHY"` to re-heal the stack before any
further rear probe.

== Build (mini-vm, atlh waffle-build) ==========================
Series 126, log /tmp/waffle-kernel-1797282530.log: 126
`applied:` lines incl. 0182 (`applied: 0182` = 1), waffle-wait
verdict 0. ko (mtime 21:09, size 1040568 = 0180's size) ->
md5 `e8455d7064f38ac46a7436909111fcb0` - IDENTICAL to 0180's
ko (`e8455d70`, run 170), confirming the revert restored the
exact 0180 source tree. md5 chain identical at all 4 hops;
boot-layer sha256 `8650d62ab040` also matches 0180's.
Patch hunk discipline: pure-deletion hunk needed deleted
lines sandwiched by leading+trailing context with exact
counts `@@ -1776,32 +1776,3 @@` (2 context + 29 deleted +
1 context); first attempt's off-by-one old-count (31) failed
`git apply` even with a byte-perfect block.

== Gate results (run 178, boot 100) ============================
`20261214-0182-run178-revert-heal-reargate.out` md5 `0584d47a`:
| sensor (bus, csid)     | irq delta | raw bytes  | verdict |
| ov64b 6-0010 csid0     | +11       | 201098240  | PASS (control healed) |
| lyt808 5-001a csid1    | +1        | 0          | baseline |
| imx581 4-001a csid2    | +1        | 0          | baseline |
| imx615 3-0010 csid4    | +1        | 0          | baseline (front) |
Start irqs all 0 (fresh boot), matching the healthy-stack
first-run captures (0163-0171, 0178-0180).

== Closed axes + next ===========================================
Named 3ph CSIPHY axes now exhausted on the live path: settle
(3 derivations, 0179/0180) and rate cells (fork buckets +
vendor drate rows, 0181). With the control re-healed, the
evidence ranking stands: 0181's control kill under the fork's
DT link_freq mirror (1050 MHz vs vendor 350/1200/1400 Msps
rows) is the strongest agent-side pointer to the 0111
owner-gated DT link-freq/settle mirror (needs boot-Image
flash) and the Waydroid host-AIDL route (owner host_binder
Image). Next agent-side candidate if looping continues: the
3ph `0210/0214` lane-assignment cells (0159 logs rear
`lane_assign 0x210`; fork readouts show `0210=0x0 0214=0x0`)
as the last untested named cell family on the live path.
