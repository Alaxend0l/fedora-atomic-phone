# SPDX-License-Identifier: AGPL-3.0-or-later
================================================================================
0066 (DT candidate, run 44): isp@acb6000 csiphyN clock NAMES-vs-CELLS
audit - mainline and the live vendor AGREE; no re-pairing delta found
================================================================================

Context: after 0064/0065 CLOSED the CSID-instance axis
(probes/20261212-0064-five-csid-snapshot-negative.out,
20261212-0065-front-full-csid0-negative.out), the next ranked
candidate was the CSIPHY clock cell pairing behind the run-40
signature (settle_cnt=0x1d cphy=1 ctrl5=0x2a @1050 MHz but ZERO
CSID packet words).

Static audit of the three sources, decoded via include/dt-bindings/
clock/qcom,sm8650-camcc.h (CAM_CC_CSI0PHYTIMER=34 ... CSI5PHYTIMER=44,
CSID_CLK=50, CSIPHY0_CLK=53 ... CSIPHY5_CLK=58):

- mainline sm8650.dtsi isp@acb6000 (camss label, 34 names / 34 cells):
    csiphy0=0x35(53) csiphy0_timer=0x22(34) csiphy1=0x24(36)
    csiphy1_timer=0x36(54) ... csiphy4=0x2a(42) csiphy4_timer=0x39(57)
    csiphy5=0x2c(44) csiphy5_timer=0x3a(58) csiphy_rx=0x34(52)
- live vendor isp@acb6000 (fap-full.dts from the full DT dump,
  evidence/dt/20261212-vendor-dt-full-slotA.md): IDENTICAL cells at
  the identical name indices (csiphy4=0x2a, csiphy4_timer=0x39,
  csiphy_rx=0x34).
- vendor standalone qcom,csiphy4@acec000 (vendor-full-slotA.dts):
    clock-names "cphy_rx_clk_src","csiphy4_clk","csi4phytimer_clk_src",
    "csi4phytimer_clk"; clocks <0x3b 0x1e 0x3b 0x39 0x3b 0x2b 0x3b 0x2a>
    -> csiphy4_clk=0x39=57, csi4phytimer_clk=0x2a=42: the vendor's
    OWN *_clk ids match the camcc header, so its isp node's
    csiphy4=42/csiphy4_timer=57 name order is the vendor's own
    convention, not a mainline mis-pairing.

Interim reading during the audit ("34 names vs 33 &camcc cells = a
shift") was a PARSING ARTIFACT: the regex only counted `&camcc`
cells and missed `<&gcc GCC_CAMERA_HF_AXI_CLK>` (index 21). With
all phandles parsed both lists are 34 and aligned. Pinned so nobody
re-chases it.

0066 override as written (dtsi &camss block): re-pairs idx10-19 the
header-name way (csiphy1=CSIPHY1_CLK 54 ... csiphy5_timer=
CSI5PHYTIMER 44). The rebuilt fap-install DTB verifies the merge
landed (dtc -I dtb: csiphy1=0x36 csiphy1_timer=0x24 ... csiphy4=
0x39 csiphy4_timer=0x2a) - but the grounding above shows mainline
== vendor, so this override is a HYPOTHESIZED fix with NO grounded
divergence behind it. It has NOT been flashed: keeping the run-37
DTB on the phone, no flash, no reboot so far.

Build/verify gotcha pinned (cost an hour): `sm8650-oneplus-waffle-
fap-cameras.dtsi` is included ONLY by sm8650-oneplus-waffle-fap-
install.dts (:20) - the flashed boot_b dtb is
sm8650-oneplus-waffle-fap-install.dtb. Dumping stage/
sm8650-oneplus-waffle-fap.dtb shows the UNOVERRIDDEN mainline
cells and looks like the &camss override silently failed. It did
not; check the -install variant. (Mini-vm dtc prints clock-names as
one `"a\0b\0..."` blob: split on the literal backslash-0 text.)

A/B decision left open (owner flash required either way):
- 0066 ON (this rebuilt fap-install dtb): tests whether cam_cc_csiphy4_clk
  (57) receiving clk_set_rate(1050 MHz) instead of the phytimer
  branch changes the CSID4/CSID0 packet counters.
- 0066 OFF (run-37 dtb, current flash): control, already measured.
One flash, one reboot (owner), same kos (qcom-camss 4899826b,
imx615 fc08601e, ov64b ec5b799b) + the 0063 v2 journal ladder and
the 0064/0065 counters as observables.
