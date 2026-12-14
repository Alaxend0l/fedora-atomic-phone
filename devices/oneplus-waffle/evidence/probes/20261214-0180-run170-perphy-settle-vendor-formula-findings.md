# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0180 A/B - CONCLUSIVE NEG, PER-PHY settle CLOSED WITH THE NAMED VENDOR FORMULA
# (2026-12-14, run 170, boot 98, series 124, ko e8455d70/8650d62ab040):
# 0179's GUESSED derivation base (ceil(ps/2500)) replaced by the
# offline 0159-stack techpack's NAMED formula cam_csiphy_core.c
# :1261-1263 `settle_cnt = settle_time / 200000000` (do_div) applied
# to the 0159 per-lens settle_time values: readback `settle_cnt=
# 0x24` (CSID0/PHY0 ov64b, 7200000000/2e8=36), `0x3f` (PHY1 lyt808,
# 12600000000/2e8=63), `0x18` (PHY2 imx581, 4800000000/2e8=24)
# (`1829b5f6`) - all three on the live `enable settle:` path.
# ov64b control +11/201098240 B (reargate `7b0aa69b` byte-identical
# to the 0178 capture), rears still +1/0 B.
# **CSIPHY C-PHY settle dimension now CLOSED on the live 3ph path
# with THREE derivations: fork formula (0x1d/0x1c), guessed base
# (0x03/0x06/0x02, 0179), and the named vendor /2e8 formula
# (0x24/0x3f/0x18, 0180).**

== Hypothesis (0179 follow-up) =================================
0179's words came from a guessed timer base; the vendor's real
settle_cnt derivation (/200000000, cam_csiphy_core.c :1261-1263,
same 0159 stack) on the same per-lens settle_times gives much
larger words (63/36/24 vs 6/3/2) - maybe the wider settle window
is what the failing RDIs wait on. NEG: zero movement.

== Build (mini-vm, atlh waffle-build) ==========================
Series 124, log /tmp/waffle-kernel-1797281406.log: 124
`applied:` lines incl. 0180 (`applied: 0180` = 1), waffle-wait
verdict 0. ko (mtime 20:50) -> md5 `e8455d7064f38ac46a7436909111fcb0`,
sha256 `8650d62ab040`; md5 chain identical at all 4 hops.
Series file sanity: 124 numbered entries, `uniq -d` empty (the
126-line wc counts 2 legacy comment lines).

== Gate results (run 170, boot 98) =============================
`20261214-0180-run170-reargate.out` md5 `7b0aa69b`:
| sensor (bus, csid)     | irq delta | raw bytes  | verdict |
| ov64b 6-0010 csid0     | +11       | 201098240  | PASS (PHY0 0x24 word) |
| lyt808 5-001a csid1    | +1        | 0          | NEG (PHY1 0x3f live) |
| imx581 4-001a csid2    | +1        | 0          | NEG (PHY2 0x18 live) |
| imx615 3-0010 csid4    | +1        | 0          | NEG (front, formula value) |
Readback (`perphy-settle-vendor-formula-readback.out` md5
`1829b5f6`): exactly the /2e8-derived words per session.

== Closed axes + next ===========================================
Settle dimension CLOSED on the live C-PHY path (three value
families). Remaining live-file named axes in 3ph: the RATE
tables `rate_regs_sm8650_cphy_{1200,1500,2500}` (fork picks the
bucket from the DT-derived link_freq at :1760-1769: PHY0
1050 MHz -> 1200 table, PHY1 2412.8 MHz -> 2500 table
(`>1800000000`), PHY2 1422.4 MHz -> 1500 table) vs the
vendor's `drate_reg_array[datarate_variant_idx]` selection (cam_csiphy_core.c :1267-1292, BW-threshold walk over
settings_table->data_rate_settings). 0181 = write the vendor
techpack's own C-PHY rate cells (verbatim named from the 0159
mirror's sm8650 settings_table) to the live rate_regs write,
keyed per PHY from the 0159 datarate columns (685700000 /
2942860000 / 2400000000 -> the BW-walk selects the vendor's
table+variant).
