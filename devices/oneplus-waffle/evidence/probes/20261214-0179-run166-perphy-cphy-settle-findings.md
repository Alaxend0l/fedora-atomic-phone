# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0179 A/B - CONCLUSIVE NEG, PER-PHY C-PHY settle CLOSED ON THE LIVE 3ph PATH
# (2026-12-14, run 166, boot 97, series 123, ko c450bc6e/9b848f6e32b9):
# 0178's wrong-file confounder (20261214-0178-run162) fixed: the
# override moved to camss-csiphy-3ph-1-0.c :1892, the source of the
# LIVE `CSIPHY%d enable settle:` readouts - `settle_cnt=0x3` (PHY0,
# ov64b), `0x6` (PHY1, lyt808), `0x2` (PHY2, imx581) exactly the
# 0159 per-lens rear table ceil(ps/2500) words (`dc836831`).
# The ov64b control stayed +11/201098240 B (reargate `21a7d226` =
# byte-identical to the healthy-family capture) and lyt808/imx581
# stayed +1/0 B. C-PHY settle count (3ph live formula value AND
# the vendor per-lens-derived words) CLOSED for the rears.

== Hypothesis (0178 follow-up) =================================
The 0159 rear table logs per-PHY C-PHY settle times (lyt808
PHY1 12600000000 ps, imx581 PHY2 4800000000, ov64b PHY0
7200000000); the live 3ph formula (85000+6*ui ps / 2500 - 6)
never produces those windows, so writing ceil(ps/2500) per PHY
might move the failing RDIs off +1/0. CONFIRMED DEAD: the
words landed (readback) with zero movement.

== Build (mini-vm, atlh waffle-build) ==========================
Series 123, log /tmp/waffle-kernel-1797280786.log: 123
`applied:` lines incl. 0179 (`applied: 0179` = 1), waffle-wait
verdict 0. NOTE: the first build pass logged 122 `applied:` and
`applied: 0179` = 0 with a ko md5 BYTE-IDENTICAL to 0178 - the
PREP commit rsync'd the patch but not `series`; the `applied:
NNNN` grep gate caught it and a re-rsync + rebuild produced the
real ko (mtime 20:40) -> md5 `c450bc6e4509073ff64f43f53ff30586`,
sha256 `9b848f6e32b9`; md5 chain identical at all 4 hops.
Patch-format quirk (3rd confirmation): a hunk ending on `+`
lines with NO trailing context line fails `git apply` (fuzz 0)
with `patch failed` even when the old block is byte-perfect;
deleted-line-FIRST + one trailing context line applied
(`@@ -1892,3 +1892,12 @@`).

== Gate results (run 166, boot 97) =============================
`20261214-0179-run166-reargate.out` md5 `21a7d226` (healthy
family, byte-identical to the 0163-0171 captures; 3 gates):
| sensor (bus, csid)     | irq delta | raw bytes  | verdict |
| ov64b 6-0010 csid0     | +11       | 201098240  | PASS (control intact, PHY0 0x03 word) |
| lyt808 5-001a csid1    | +1        | 0          | NEG (PHY1 0x06 live) |
| imx581 4-001a csid2    | +1        | 0          | NEG (PHY2 0x02 live) |
| imx615 3-0010 csid4    | +1        | 0          | NEG (front) |
Readback (`perphy-cphy-settle-readback.out` md5 `dc836831`):
`CSIPHY0 link_freq=1050000000 settle_cnt=0x3 cphy=1`,
`CSIPHY1 link_freq=2412800000 settle_cnt=0x6`,
`CSIPHY2 link_freq=1422400000 settle_cnt=0x2` - the override
executed on the live enable path every session.

== Closed axes + next ===========================================
CSIPHY C-PHY settle dimension now CLOSED on the LIVE 3ph path:
formula value (0x1d/0x1c, every pre-0179 boot) AND the 0159
per-lens ceil-derived words (0x03/0x06/0x02) both give +1/0 B.
Combined with the healed-stack CSID named map (0177), the
agent-drivable named-register route is exhausted on both sides
of the C-PHY link. Remaining candidate axes: (a) 3ph rate-family
cells under the CSIPHY4-parity work (0268/0278/0288/0294 CPHY
tuning rows 0159 logs per lens - the `enable cphy-rate:`
readouts show the fork writing 0xf1/0x5/0x3/0x45/0x20/0x37
identically for every PHY, while the vendor rear table differs
per sensor); (b) owner-gated DT link-freq/settle mirror (0111)
and Waydroid host-AIDL (owner boot-Image). Next: 0180 = per-PHY
CPHY rate-tuning words from the 0159 rear log keyed on
csiphy->id at the 3ph rate_regs write (:1771-1778, live via the
`enable cphy-rate:` label).
