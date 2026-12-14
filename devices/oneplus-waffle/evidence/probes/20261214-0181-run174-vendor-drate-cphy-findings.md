# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0181 A/B - NEG + CONTROL REGRESSION: vendor drate C-PHY cells break the
# ov64b link under the fork's DT link_freq mirror
# (2026-12-14, run 174, boot 99, series 125, ko 1b8deeaf/1a7d5bf543a0):
# 0159-implied vendor tables (data_rate_settings_2_3_0 BW-walk:
# lyt808 -> datarate_230_350Msps, ov64b -> _1p2Gsps, imx581 ->
# _1p5Gsps) written to the live 3ph rate_regs cells: readback
# `026c=0x1c 0270=0x0 0274=0x0 0278=0x3c 0288=0x0 028c=0x42
# 0294=0x4` on PHY0/PHY2 and the 350Msps words (026c=0x08
# 028c=0x01 0274=0x0a) on PHY1 (`92ccd01f`). Result: rears
# unchanged +1/0 B, but the ov64b CONTROL REGRESSED to an
# irq FLOOD with ZERO payload (`+257`/`+243` deltas, raw 0 B,
# reargate `2168ce95`) - the 1p2Gsps tuning words are
# INCOMPATIBLE with the fork's DT link_freq mirror (PHY0
# 1050 MHz vs the vendor's 2400 Mbps session): CDR/trig
# words tuned for a higher symbol rate starve the low-rate
# link of capturable symbols. The control MUST be re-healed
# by reverting 0181 (0182) before further rear probes.

== Hypothesis (0180 follow-up) =================================
The vendor selects C-PHY rate cells by session datarate
(BW-walk), not by DT link_freq buckets; the fork's 1200/1500/
2500 buckets (2412.8 MHz mirror for a 685.7 Mbps lyt808 link)
are the wrong table -> writing the named vendor cells moves
the rears off +1/0. NEG for the rears; the hypothesis also
predicted nothing about the control, which broke - the fork's
DT mirror (0111 axis, owner-gated) is the confounder binding
control and cells together.

== Build (mini-vm, atlh waffle-build) ==========================
Series 125, log /tmp/waffle-kernel-1797281925.log: 125
`applied:` lines incl. 0181 (`applied: 0181` = 1), waffle-wait
verdict 0. ko (mtime 20:59, size 1040784) -> md5
`1b8deeafa56d3f2978c6c41284ce73e9`, sha256 `1a7d5bf543a0`;
md5 chain identical at all 4 hops.

== Gate results (run 174, boot 99) =============================
`20261214-0181-run174-reargate.out` md5 `2168ce95`:
| sensor (bus, csid)     | irq delta | raw bytes  | verdict |
| ov64b 6-0010 csid0     | +257/+243 | 0          | CONTROL REGRESSED (irq flood, no payload) |
| lyt808 5-001a csid1    | +1        | 0          | NEG (350Msps words live) |
| imx581 4-001a csid2    | +1        | 0          | NEG (1p5Gsps words live) |
| imx615 3-0010 csid4    | +1        | 0          | NEG (front, fork table kept) |
Readback (`vendor-drate-cphy-readback.out` md5 `92ccd01f`,
Ln0 bank): final per-PHY state exactly the named vendor words
for the 0159-BW-walk-selected rows.

== Closed axes + next (0182 heal) ==============================
Vendor drate C-PHY DEFAULT cells CLOSED for the rears (+1/0
under 350Msps/1p5Gsps) AND informative: they CONFIRM the
fork's DT link_freq mirror and the vendor's per-session rate
code cannot both be right - the same words that are correct
for the vendor kill our control at 1050 MHz. This is the
strongest agent-side evidence yet for the 0111 owner-gated DT
link-freq mirror: the fork's rear link_freq cells (1050/
2412.8/1422.4 MHz) do not match the vendor session rates
(300/685.7->350 Msps, 1052->1200, 1290->1400 MSpS implied).
0182 = REVERT 0181 (delete the keyed overwrite block) to
re-heal the control, then the named 3ph map is exhausted:
re-rank to owner-gated DT link-freq mirror (0111) / Waydroid
host-AIDL (owner Image).
