# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0083 (2026-12-13, boot 4 = run 53 ko e0c49479) - rear ov64b
# C-PHY status on the live build: corrects the 'D-PHY is_cphy=0'
# parenthetical in 0071/0073 and names a NEW same-SoC C-PHY
# divergence (working rear rate cells = zero vs failing front
# non-zero) as the next register-axis A/B candidate. Prompted by
# the owner's question about Nura's findings + 'the OnePlus 12 has
# C-PHY for the rear cameras'.

== Question ================================================================
Owner: "I'm fairly sure that you mentioned the Oneplus 12 has C-PHY
for the rear cameras" - true, and relevant to whether Nura's
mainline-C-PHY news matters for waffle. The ledger carried BOTH:
run 40/43/65 journals print CSIPHY0/CSID0 'cphy=1', while
0071:106 ('rear (ov64b, csiphy0, D-PHY is_cphy=0) prints NO
cphy-rate lines') and 0073:43 ('rear D-PHY PHYs') say D-PHY.
Which is live today?

== Measurement (journalctl -b, boot of 2026-12-13 11:07) =================
Dec 13 11:09:47 kernel: qcom-camss acb6000.isp: CSID0 configure-rx:
  cfg0=0x01102102 cfg1=0x00000001 cphy=1 lanes=3 assign=0x210 phy=0
Dec 13 11:09:47 kernel: qcom-camss acb6000.isp: CSIPHY0 enable settle:
  link_freq=1050000000 timer_clk=400000000 settle_cnt=0x1d cphy=1
Dec 13 11:09:47 kernel: qcom-camss acb6000.isp: CSIPHY0 enable
  cphy-rate: Ln0 0268=0xf1 026c=0x0 0270=0x0 0274=0x0 0278=0x0
  0288=0x0 028c=0x0 0294=0x0 0210=0x0 0214=0x0 settle08=0x0 settle0c=0x0
  (Ln1 06xx, Ln2 0axx: all 0x0; a later Ln0 pass shows 0294=0x1,
  rest still 0x0.)

== Verdict 1: the premise is CORRECT; 0071/0073 parentheticals wrong ====
The rear ov64b link is C-PHY on the current build: CSIPHY0
'enable settle ... cphy=1' at link_freq=1050000000 (inside the
(1.0,1.5] GHz C-PHY window camss-csiphy.c :421-424 validates) and
CSID0 'configure-rx ... cphy=1 lanes=3 assign=0x210' - same print
family as the failing front CSIPHY4 (cphy=1 lanes=3 assign=0x210
phy=4 @840 MHz). The 0071:106 sentence '(ov64b, csiphy0, D-PHY
is_cphy=0)' and 0073:43 'rear D-PHY PHYs' are mislabels: the rear
DOES print 'CSIPHY0 enable cphy-rate' lines on boot 4, and the
is_cphy-guarded loop (0071 patch :141) can only print when
is_cphy=1. Treat 0071/0073's D-PHY parentheticals as superseded
by this capture; their numeric cells stand. Consequence for the
front wall: C-PHY capture is PROVEN WORKING on this exact SoC and
driver family (rear +11 irq / 201098240 B every boot), so the
front failure is front-specific (instance 4, 840 MHz, imx615),
not a general C-PHY inability of the fork.

== Verdict 2: NEW named divergence on the already-closed axis ===========
WORKING rear vs failing front, same boot, same 0071 print site,
both C-PHY, both 0268=0xf1:
  rear CSIPHY0 @1050 MHz: 026c=0 0270=0 0274=0 0278=0 0288=0
    028c=0 0294=0 0210=0 0214=0 settle0c=0 (020c cell prints 0x0;
    the 'enable settle' line still computes settle_cnt=0x1d)
  front CSIPHY4 @840 MHz (0076): 026c=5 0270=3 0274=3 0278=45
    0288=20 028c=37 0294=1 0210=0 0214=9 settle0c=35
Both match their table selections per 0076's grounding
(rate_regs_sm8650_cphy_1200 for the front) - yet the SAME SoC's
working C-PHY link runs with the per-lane rate/settle cells
ZEROED while the dead link runs them non-zero. Why 1050 MHz (also
<=1200 MHz) lands on a zero row while 840 MHz lands on the
non-zero row is NOT yet grounded (band table selection in
camss-csiphy-3ph-1-0.c is the inspection site; possible version
or bound difference between the rows). Candidate single-variable
A/B (next ko-only patch after 0079): force the front's rate row
to the rear's all-zero cells (0268=0xf1 kept) and re-read
rx/buf_done - if the zero row is what the hardware actually wants
at these frequencies, that mirrors the proven-working rear
configuration exactly.

  **RETRACTION (same day, run 54, 0079 closure evidence):** the
  zero-vs-nonzero reading was a sampling artifact. The enable
  dump runs multiple passes per stream-on and the known
  readl_relaxed posted-write transient shows early passes
  reading pre-write zeros (front's own 0a14=0x0->0x9 sequence,
  pinned in 0071/0076). Rear CSIPHY0 FINAL passes on boot 5
  (12:20:53) read 026c=5 0270=3 0274=3 0278=45 0288=20 028c=37
  0294=1 0214=9 settle0c=35 - byte-identical to CSIPHY4 (both
  take rate_regs_sm8650_cphy_1200, :1760-1762, since 1050 and
  840 MHz are both <=1200 MHz). No divergence; the zero-row
  mirror A/B (0080) is WITHDRAWN, saving a build+reboot cycle.

== Relation to Nura (D20 boundary) =======================================
Nura (rebranded postmarketOS = the ATL upstream community)
announced mainline C-PHY working in Dec 2026 (research 0082).
Their commits/issues are NOT a design knowledge source here
(D20); this note derives everything from our own journals and
our own tree. Their news corroborates the frontier framing but
changes no priority: our rear already proves C-PHY works on
SM8650 under this fork, sharpening the remaining question to
what differs between csiphy0@1050 (works) and csiphy4@840
(dead) - the zero-vs-nonzero rate cells above are the newest
named delta on our side of that gap.

== Addendum (2026-12-13, owner ruling) =====================================
Scope corrected same day: D20 covers the **ATL repository** only.
Nura's kernel-side C-PHY findings are a valid FIX source for the
fap kernel series (atl-harness docs/decisions.md D20 scope
clause). This note's measurements are unchanged - all cells come
from our own boot-4 journal regardless.
