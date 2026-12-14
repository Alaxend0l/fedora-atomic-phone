# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0183 A/B - CONCLUSIVE NEG, NAMED 3ph C-PHY CELL MAP NOW EXHAUSTED
# (2026-12-14, run 182, boot 101, series 127, ko 4bd005e7/2893bcc23dea):
# the cell-by-cell diff of the fork's live C-PHY tables vs the
# 0159 BW-walk vendor rows named 0214 as the ONLY cell never
# written with its vendor value on a rear across 0160-0182;
# 0183 wrote the named words at the live rate_regs loop and
# the `enable cphy-rate:` label read back 0214=0x9 (CSIPHY0
# ov64b), 0x20 (CSIPHY1 lyt808), 0x9 (CSIPHY2 imx581)
# (`7160f76f`). Result: rears +1/0 B (zero movement) and the
# control +11/201098240 B with reargate `7b0aa69b`
# byte-identical to the 0178/0180 healthy captures.
# **The named CSIPHY C-PHY register map on the live 3ph file
# is now EXHAUSTED: settle (0040 formula, 0179 guessed, 0180
# named /2e8), rate/tuning cells (fork 1200/1500/2500
# buckets, 0181 vendor drate rows) and lane word 0214
# (0183) all closed on a healthy live path.**

== Hypothesis (0182 follow-up) =================================
The 0159 vendor rows (data_rate_settings_2_3_0: lyt808 ->
datarate_230_350Msps hwreg.h :533, ov64b -> _1p2Gsps :909,
imx581 -> _1p5Gsps :956) name 0214=0x20/0x09; the fork's
2500-bucket wrote 0x00 for PHY1 and no probe ever wrote
0x20 - maybe the vendor's lane-assignment word gates the
CSID's symbol capture. NEG: zero movement with the words
proven live.

== Build (mini-vm, atlh waffle-build) ==========================
Series 127, log /tmp/waffle-kernel-1797282946.log: 127
`applied:` lines incl. 0183 (`applied: 0183` = 1), waffle-wait
verdict 0. ko (mtime 21:16, size 1040600) -> md5
`4bd005e73ddc7125b78b1333f379f418`, sha256 `2893bcc23dea`;
md5 chain identical at all 4 hops. Hunk pure-insertion
`@@ -1775,4 +1775,17 @@` (13 added lines recounted from the
file body after the first 15 miscount failed `git apply`).

== Gate results (run 182, boot 101) ============================
`20261214-0183-run182-reargate.out` md5 `7b0aa69b`
(byte-identical to the 0178/0180 healthy-stack captures):
| sensor (bus, csid)     | irq delta | raw bytes  | verdict |
| ov64b 6-0010 csid0     | +11       | 201098240  | PASS (0214=0x9 no-op-by-value) |
| lyt808 5-001a csid1    | +1        | 0          | NEG (0214=0x20 live) |
| imx581 4-001a csid2    | +1        | 0          | NEG (0214=0x9 live) |
| imx615 3-0010 csid4    | +1        | 0          | NEG (front, fork table kept) |
Readback (`perphy-0214-lane-readback.out` md5 `7160f76f`,
final per-session Ln0 state): exactly the named words.

== Closed axes + re-ranking =====================================
Named-cell exhaustion on BOTH sides of the C-PHY link, on a
healthy live path: CSID RDI_CFG0/CFG1/EPOCH/frm_drop/camif
(0160-0177) + CSIPHY settle x3 derivations (0179/0180) +
rate cells (fork buckets + vendor drate rows, 0181) + lane
word 0214 (0183). 0181's control kill under the fork's DT
link_freq mirror (1050 MHz vs the vendor's 350/1200/1400
Msps rows) is the strongest agent-side evidence that the
remaining delta is NOT a named register value but the DT
inputs themselves (link_freq/settle bindings) or a route
outside camss. Re-ranked next actions, both owner-gated:
(1) 0111 DT link-freq/settle mirror on the rear sensor
nodes (needs boot-Image flash); (2) Waydroid host-AIDL
(host_binder binderfs, needs boot-Image flash) for the
Rust ICameraProvider stub. No further agent-side named
3ph/CSID cell axis remains to A/B.
