# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0100 (2026-12-13, no build/no run): re-grounding audit of
# the CURRENT 56-patch tree's imx615_init_regs[] against the
# vendor imx615_init_setting - 4 never-A/B'ed value divergences
# found; 0101 aligns them as one init-block variable.

== Why this audit (0095 pitfall) ======================================
Every prior init statement traces to the 0024-era block work; the
0095 lesson is that audits describe the patch generation they
were made on. The post-0096 working tree (md5 cd5cf6b5, series
6b33c19b) had never been diffed cell-by-cell against the vendor
init list. Audit script /tmp/opencode/0100-init-audit.py (same
0095 methodology); raw output pinned in
20261213-0100-init-audit.out.

== Findings ============================================================
Pair counts: tree 238, vendor 239 - the delta is exactly the
vendor's leading `0x0100,0x00` (standby during init), which fap
drives in code (IMX615_REG_MODE_SELECT, standby enter/release
around table writes; 0083 A/B'ed the xclr/0x0100 value, 0094 the
0x0104 hold). So 0x0100 'MISSING' is a design difference, not a
cell divergence.
4 genuine value divergences, each isolated against identical
neighbor cells:
  0x3C7E tree 0x01 vs vendor 0x02  [tree :142, mtk :757 -
    vendor comment '//register version']
  0x3C7F tree 0x01 vs vendor 0x09  [tree :143, mtk :758]
  0x3C17 tree 0x01 vs vendor 0x00  [tree :166, mtk :783 - inside
    the 0x3C11/15/16/18/19 signaling block, all neighbors equal]
  0x9004 tree 0x1F vs vendor 0x15  [tree :247, mtk :864 - Sony
    group/commit-family register, neighbors 0x896B/0x9200 equal]
None of these 4 registers appears anywhere in the closed axes
(0024 init block predates the current tree; 0058-0099 touched
mode rows, clocks, CSID routing, 0x0104, 0x0114, 0x0303, power
cells). 0x9004 is of extra interest for the (c') write-
transaction residual: in the mainline Sony family 0x9004 sits in
the group/commit register family (D20-allowed kernel knowledge
source, 20261213-sony-imx-mainline-regmap-research.md).

== 0101 plan ==========================================================
Single imx615.ko variable: align the 4 cells in
imx615_init_regs[] (0x3C7E=0x02 0x3C7F=0x09 0x3C17=0x00
0x9004=0x15), rebuild (57-patch series), stage, owner reboot,
rerun /home/phone/0098-stream-2448-row-cells.sh (139b87bd) with
rear gate first. If +1/0 B persists, the init-block content axis
closes too and only write sequencing (iBurstWriteReg_multi) and
power-on timing remain un-named.
Run: 0100 CLOSED OBSERVATIONAL - 4 named candidate cells;
0101 queued.
