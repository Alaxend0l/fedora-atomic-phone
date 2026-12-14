# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0169 A/B - CONTROL REGRESSION (2026-12-14, run 129, boot 83,
# series 113, ko 11ba609f/3012af531870): writing the EXACT 0159
# vendor reference RDI_CFG1 value 0x17000 (0x510 + 0x100*rdi)
# reproduced `wrote crop read 0x00017000` on CSID0/1/2
# (`ab1da39e`) - and the ov64b PASS CONTROL broke: +11/201098240 B
# -> +1/0 B, the FIRST probe to regress the working sensor
# (`c1ae1d96`: ALL FOUR sensors +1/0 B). Lesson: the 0159 logged
# `cfg1 0x17000` cannot be transplanted verbatim - the fork's
# RDI_CFG1 requires RDI_CFG1_PACKING_FORMAT_MIPI (BIT15) for the
# RAW re-pack path, which the vendor word does not contain. But
# the re-decode survives: cam_ife_csid780.h :625-:626 name CSID780
# crop_h_en_shift_val = 12 / crop_v_en_shift_val = 13, so the
# reference crop-enables are BIT12|BIT13, NOT the upstream GEN3
# BIT7|BIT8 the 0165 A/B used (fork RDI_CFG1 macros). 0170 =
# PACKING (BIT15) | BIT12 | BIT13 = 0x9000 keeps the control
# alive and tests the vendor shift numbering.

== Hypothesis (0159 re-decode) =================================
0165 set CFG1 = 0x8580 (fork upstream bit numbering:
PACKING15|PIX_STORE12|DROP_H10|DROP_V8|CROP_H7|CROP_V6) - NEG.
The 0159 reference logs `cfg1 0x17000` for EVERY working lens
(lyt808/imx581/ov64b-tele table :134-:136); against the
techpack's CSID780 shift values (:625-:626 crop_v 13/crop_h 12)
0x17000 = BIT12|BIT13 = crop_h_en|crop_v_en exactly, with no
PACKING/PIX_STORE/DROP bits and no hcrop/vcrop window ever
written (ver2 :6759-:6760 read-only). Hypothesis: the exact
reference composition is what the frame-end latch needs.

== Build (mini-vm, atlh waffle-build) ==========================
Series 113, log /tmp/waffle-kernel-1797272161.log: 113
`applied:` lines incl. 0169 (`applied: 0169` = 1), waffle-wait
verdict 0. ko (mtime 18:16) -> md5
`11ba609f792675d54346c765798e95c1`, sha256 `3012af531870`; md5
chain identical at all 4 hops. NOTE: `strings | grep -c 0169` =
0 is EXPECTED here - 0169 adds no new dev_info literal (it
reuses the 0165 `0165 RDI_CFG1(0x510): wrote crop read` label),
so the ko string gate does not apply; the 0x00017000 readback
is the code-path proof. Patch-format pitfall re-pinned: the
OLD-side budget also counts trailing context (hunk1 declared 4
for 3+3 read `patch fragment without header :47`).

== Gate results (run 129, boot 83) =============================
`20261214-0169-run129-reargate.out` md5 `c1ae1d96`:
| sensor (bus, csid)     | irq delta | raw bytes  | verdict |
| ov64b 6-0010 csid0     | +1        | 0          | REGRESSED (was +11/201098240) |
| lyt808 5-001a csid1    | +1        | 0          | NEG (unchanged) |
| imx581 4-001a csid2    | +1        | 0          | NEG (unchanged) |
| imx615 3-0010 csid4    | +1        | 0          | NEG (front) |
Readback (`cfg1-refstack-readback.out` md5 `ab1da39e`):
`CSID0/1/2 0165 RDI_CFG1(0x510): wrote crop read 0x00017000` x2
per instance = the exact reference value on every configure.
Re-run gate confirms (2 gates, same signature): the control
regression is real, not an ov64b -110 boot fluke (those show
zero configure readbacks; here readbacks are present and the
write landed).

== Interpretation + next (0170) =================================
1. The fork's csid-gen3 requires RDI_CFG1_PACKING_FORMAT_MIPI
   (BIT15, set at :298 upstream) for the MIPI RAW re-pack path;
   the verbatim vendor word lacks it -> CSID0 streaming dies.
   The 0159 log's `cfg1 0x17000` is the CAMIF-domain crop-enable
   pair on CSID780 shifts (12/13), not a complete fork-side
   CFG1 composition.
2. Surviving synthesis for 0170 (ONE cell): CFG1 =
   RDI_CFG1_PACKING_FORMAT_MIPI (BIT15) | BIT(12) | BIT(13) =
   0x9000 - keeps the control's PACKING bit and applies the
   vendor-NAMED crop-enable shift numbering (0165's BIT7|BIT8
   upstream numbering was the wrong axis). If CSID0 stays +11
   and CSID1/2 move, the CSID780 shift table was the missing
   piece; if 0x9000 also regresses CSID0, BIT12 collides with
   the fork's PIX_STORE numbering and the named CFG1 axis is
   closed for this fork lineage.
3. Remaining named cells after 0170: camif_frame_cfg 0x528
   (reset 0, weak), multi_vcdt_cfg0 0x50C, CSIPHY 0x1084/0x0EA0/
   0x0E30/0xE20.
