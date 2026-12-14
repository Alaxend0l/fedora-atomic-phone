# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0178 A/B - INCONCLUSIVE (WRONG FILE): the rear links are C-PHY,
# served by camss-csiphy-3ph-1-0.c, which 0178 never touched
# (2026-12-14, run 162, boot 96, series 122, ko a5f949c5/0d0d62cb11ee):
# 0178 keyed `settle_cnt` in camss-csiphy-2ph-1-0.c :131, but the
# live rear enable path logs `CSIPHY%d enable settle:` from 3ph-1-0
# :1902 with the 3ph formula (t_hs_prepare_max/period - 6, :1268):
# readouts PHY0 0x1d (link 1050 MHz), PHY1 0x1c (2412.8 MHz),
# PHY2 0x1c (1422.4 MHz) - the 2ph 0136/0138 dev_info labels NEVER
# fired this boot (journal SETTLE grep empty), proving the 2ph
# csiphy_lanes_enable blocks (0134/0136/0138 too) are DEAD CODE for
# this platform. The ov64b control +11/201098240 B (reargate
# 7b0aa69b) and rears +1/0 B are unchanged because 0178
# changed nothing live. NOT a NEG on the rear-settle hypothesis:
# the valid test is 0179 = override settle_cnt in 3ph-1-0 :1892
# keyed on csiphy->id with the 0159 rear ceil(ps/2500) words
# (PHY0 0x03, PHY1 0x06, PHY2 0x02).

== Hypothesis (0177 follow-up) =================================
The 0159 per-lens rear table logs DIFFERENT C-PHY settle times
per physical PHY (lyt808 PHY1 12600000000 ps, imx581 PHY2
4800000000 ps, ov64b PHY0 7200000000 ps); the fork's C-PHY
formula never produces those windows, so writing ceil(ps/2500)
(400 MHz timer) per PHY might move the failing RDIs off +1/0.

== Build (mini-vm, atlh waffle-build) ==========================
Series 122, log /tmp/waffle-kernel-1797280078.log: 122
`applied:` lines incl. 0178 (`applied: 0178` = 1), waffle-wait
verdict 0. ko (mtime 20:28) -> md5 `a5f949c56e9bbe02bbd84ebb4e5cd03a`,
sha256 `0d0d62cb11ee`; md5 chain identical at all 4 hops.
Boot 95 hit the known transient `ov64b failed to find sensor:
-110` i2c fluke (boots 76-77, 81, 86, 88, 91, now 95) - plain
reboot per the 0166 lesson, boot 96 clean.

== Gate results (run 162, boot 96) =============================
`20261214-0178-run162-reargate.out` (3 gates):
| sensor (bus, csid)     | irq delta | raw bytes  | verdict |
| ov64b 6-0010 csid0     | +11       | 201098240  | PASS (control intact) |
| lyt808 5-001a csid1    | +1        | 0          | INCONCLUSIVE (patch dead) |
| imx581 4-001a csid2    | +1        | 0          | INCONCLUSIVE (patch dead) |
| imx615 3-0010 csid4    | +1        | 0          | NEG (front) |
Live settle readout (`enable settle:` label, 3ph :1902):
`CSIPHY0 link_freq=1050000000 settle_cnt=0x1d cphy=1`,
`CSIPHY1 link_freq=2412800000 settle_cnt=0x1c`,
`CSIPHY2 link_freq=1422400000 settle_cnt=0x1c` - identical to
pre-0178 boots: the 2ph ternary never executed.

== Audit (root cause of the confounder) ========================
- The journal's `enable cphy-rate:` observation lines come from
  camss-csiphy-3ph-1-0.c :1807 (grep -rln 'cphy-rate' = 3ph only).
- 3ph `csiphy_settle_cnt_calc` :1251-1271: ui=1e12/freq/2,
  t_hs_settle=85000+6*ui, settle=t_hs_settle/2500-6 - the
  observed 0x1d (29) for 1050 MHz matches exactly.
- The 2ph file's 0134/0136/0138 named-cell blocks (:330-:416)
  never log on this platform -> the 0136-0138 settle closures
  were proven only on a code path SM8650 C-PHY never runs; the
  live 3ph settle words (0x1d/0x1c/0x1c) had NEVER been A/B'd.
- Lesson: before an A/B, prove the target function is LIVE via
  an existing per-boot dev_info label (here `enable settle:` vs
  the absent 0136 label); file-level guesses (2ph vs 3ph) are a
  confounder class of their own.

== Next (0179) =================================================
0179 = same rear-settle hypothesis on the LIVE 3ph file:
override `settle_cnt` at :1892 keyed on csiphy->id with the
0159 ceil(ps/2500) words PHY0 0x03 / PHY1 0x06 / PHY2 0x02
(front CSIPHY4 keeps the formula value), one logical variable;
readback via the `enable settle:` label.
