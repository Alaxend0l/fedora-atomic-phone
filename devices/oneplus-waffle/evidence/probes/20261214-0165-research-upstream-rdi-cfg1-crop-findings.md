# SPDX-License-Identifier: AGPL-3.0-or-later
# Research 0165-PREP (2026-12-14, zero phone time): upstream
# camss list - "Fix RDI streaming for CSID GEN3" (Bryan
# O'Donoghue, 2026-04-07, stable-bound Fixes: d96fe1808dcc)
# CONFIRMS our fork's port-vs-VC split lineage AND exposes a
# named RDI_CFG1 delta: upstream commits
# PACKING_MIPI|PIX_STORE|DROP_H|DROP_V|CROP_H|CROP_V = 0x1FE0
# with NO window registers written, while the fork writes
# 0x0C00 (no CROP_EN) and the 0159 vendor logs 0x17000
# (bits 12/13 only). 0165 = add CROP_H_EN|CROP_V_EN (BIT7|
# BIT8) as ONE cell on the 0160..0164 base.

== Source =======================================================
https://lkml.iu.edu/2604.0/09518.html - "[PATCH v2 4/5]
media: qcom: camss: Fix RDI streaming for CSID GEN3",
Bryan O'Donoghue <bryan.odonoghue@linux.intel.com>,
Tue 07 Apr 2026, Cc stable, Fixes: d96fe1808dcc ("media:
qcom: camss: Add CSID 780 support").

== What it proves about our fork ===============================
1. Our tree ALREADY carries the port/vc separation:
   `__csid_configure_rdi_stream(csid, enable, i, 0)` +
   `u8 dt_id = port & 0x03` (0162 patched :196) = the
   upstream fix shape verbatim -> VC/port routing is NOT a
   divergence axis; DT_ID=port (0162 forced 1, NEG) and
   VC=0 match upstream's "Fix to VC zero as a bugfix".
2. The upstream RDI_CFG1 commit sequence (post-fix tree):
   val  = RDI_CFG1_PACKING_FORMAT_MIPI;  (BIT15 = 0x8000)
   val |= RDI_CFG1_PIX_STORE;           (BIT10 = 0x0400)
   val |= RDI_CFG1_DROP_H_EN;           (BIT5  = 0x0020)
   val |= RDI_CFG1_DROP_V_EN;           (BIT6  = 0x0040)
   val |= RDI_CFG1_CROP_H_EN;           (BIT7  = 0x0080)
   val |= RDI_CFG1_CROP_V_EN;           (BIT8  = 0x0100)
   -> 0x8560 with NO CSID_RDI_FRAME_BASE/CFG writes at all.
   Our fork writes the same minus CROP_H_EN|CROP_V_EN:
   0x8400 (:266-270 "Pass the complete frame; no crop/drop
   windows are programmed").
3. The 0159 vendor table logs RDI `cfg1 = 0x17000` for EVERY
   working session (bits 12+13+14) - neither upstream
   (0x8560) nor the fork (0x8400) sets 12/13/14; those are
   downstream-techpack-only fields. The ONE NAMED cell the
   upstream fix sets that the fork omits = CROP_H_EN+
   CROP_V_EN (BIT7|BIT8 = 0x180).

== Ranked A/B (0165) ============================================
Single cell on the 0160+0161+0162+0163+0164 base:
`val |= RDI_CFG1_CROP_H_EN | RDI_CFG1_CROP_V_EN;` after the
0150-verified :267 PIX_STORE line -> configure readback
must show RDI_CFG1(0x510) = 0x0580; all crop window
registers stay 0 (upstream does the same, "no window
written" is a proven-working combination upstream).
Hypothesis fit: with CROP_EN set and window=full, the RDI
frame engine gets an explicit row/frame bound and latches
frame-end -> 0x094 BUF_DONE + 0x07C BIT13 + 0xEC RUP_DONE
(0163-localized stall stage); ov64b/RDI0 passing without
it stays as the control to detect regressions.

== Not the blocker (closed by this lookup) ======================
- VC/port split: fork == upstream post-fix shape verbatim.
- DT_ID=port: upstream `dt_id = port & 0x03` = the fork's
  base (0162 forced 1 = NEG already).
- EN bit31 order (read-modify-write after CFG1): same in
  both trees.
