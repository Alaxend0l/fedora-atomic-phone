# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0129 PREP (2026-12-14, OFFLINE source audit - no run):
# CSID4-side audit requested after 0125-0128 closed every
# CSIPHY re-map cell - "what are we missing" on the CSID block.
# Volume tree 9359fc74 + 0128 series, techpack lineage-22.2
# d87faa4443, plus online mainline corroboration.
# RENUMBER: 0129 = this audit; the queued INT-bank A/B becomes
# 0130.

== THE BINDING FACT (the 0121 pattern, checked this time for CSID) ==
`camss.c:3426 csid_res_sm8650[]`: CSID4 = `/* CSID4 lite */`,
`.reg = { "csid_lite1" }`, `.is_lite = true`, `.hw_ops =
&csid_ops_gen3` (camss-csid-gen3.c), clocks
`vfe_lite_ahb`/`vfe_lite_csid`/`vfe_lite_cphy_rx`, rates
400/480 MHz. All CSID4 instrumentation (0074 reset, 0110
configure-rx/stream, ISR lines) lives in the EXECUTED gen3
file - NO dead-file VOID on the CSID side.

== DT reg bases (sm8650.dtsi camss: isp@acb6000) ==
reg-names order (:5473-5489): csid_wrapper 0xacb6000, csid0
0xacb8000, csid1 0xacba000, csid2 0xacbc000, csid_lite0
0xaccb000, **csid_lite1 0xacd0000**, csiphy0..5 0xace4000..
0xacee000, vfe0..2, vfe_lite0/1. CSID4 base 0xacd0000.

== The 28-bit configure-rx word DECODED (cfg0=0x00532103) ==
gen3 defines (:66-73): NUM_ACTIVE_LANES bits0-1 = lane_cnt-1
= 3; DL0_INPUT_SEL shift 4 = lane_assign 0x3210 -> 0x32100;
PHY_NUM_SEL shift 20 = (csiphy_id +
CSI2_RX_CFG0_PHY_SEL_BASE_IDX(:130 =1)) = 5 -> 0x500000;
CPHY_MODE BIT24 = 0 (D-PHY). 0x500000|0x32100|3 =
**0x00532103 exactly** - the log is self-consistent with the
defines. cfg1=0x00000001 = CSI2_RX_CFG1_ECC_CORRECTION_EN
(:76).

== techpack cross-checks (the live 6.1 stack) ==
- cam_ife_csid780.h:1356 `.phy_sel_base_idx = 1` - IDENTICAL
  base idx to the fork's :130; hw_ver2.c:4911
  `rx_cfg->phy_sel << csi2_reg->phy_num_shift` - same
  PHY_NUM_SEL encoding. The fork's `csiphy_id + 1` matches
  the working stack.
- cam_ife_csid_lite780.h:494-495 `cfg0_addr = 0x200`,
  `cfg1_addr = 0x204` - IDENTICAL to fork gen3
  CSID_CSI2_RX_CFG0/1 (:66/:75). CSID-side offsets are NOT
  a 0124-style wrong-map problem.

== What `is_lite = true` changes in the EXECUTED file ==
- `__csid_configure_wrapper` (:164): EARLY RETURN for lite
  - `CSID_IO_PATH_CFG0` (OUTPUT_IFE_EN | INTERNAL_CSID) at
  csid_wrapper_base is NEVER written for CSID4. Full CSIDs
  (csid0 = the working rear) DO write it.
- `BUF_DONE_IRQ_STATUS_RDI_OFFSET` (:52) = 1 for lite (14
  for full) - the 0110 `buf-mask=0x00000002` matches.
- RDI_CFG0/CTRL/CFG1 (:78-:107) branch on
  `is_lite && IS_CSID_690`; SM8650 is not 690 (8775P/8300)
  -> SAME 0x500/0x504/0x510 offsets as full. rdi0
  cfg0=0x802b2140: BIT31 EN + DT=0x2b (RAW10) + ...

== Clock topology (last unexplored gate) ==
`drivers/clk/qcom/camcc-sm8650.c`: NO `cam_cc_ife_lite_csid_
src` mux exists - only branch clocks `cam_cc_ife_lite_
cphy_rx_clk` (:2613) and `cam_cc_ife_lite_csid_clk`; the
CSID core clock has NO csiphy-N parent mux in CAMCC. So the
CSID4<->CSIPHY4 data-path binding lives ONLY in the
PHY_NUM_SEL register field - nothing in clocks/DT selects
it.

== ISR facts re-read (camss-csid-gen3.c csid_isr) ==
`CSID_TOP_IRQ_STATUS = 0x7C`, `TOP_IRQ_STATUS_RESET_DONE =
BIT(0)` (:36), `TOP_IRQ_BUF_DONE = BIT(13)` (:37). The
recurring `top=0x00000001` = **RESET_DONE** - CSID4's core
reset strobe (0074: RST_CFG=0x11, RST_CMD=0x5) COMPLETES.
`en_vc=0x1` is the SOFTWARE shadow `csid->phy.en_vc`
(camss-csid.c:1300, pad link setup) - not an HW readback.
`rx=0` (CSID_CSI2_RX_IRQ_STATUS 0x9C read even with
rx-mask=0) = the CSI2 RX block sees NO packets from the
PHY_NUM_SEL=5 input.

== Online corroboration (mainline, websearch 2026-12-14) ====
- qcom,sm8650-camss.yaml + Zapolskiy DT series: SM8650 CAMSS
  = 3 CSID + 2 CSID-Lite (IFE Lite) - DT structure as used.
- Upstream gen3 (Codebrowser) has the SAME 0x9C/0xA0/0xA4/
  0xA8 bank and never writes CSID_CSI2_RX_IRQ_MASK in the
  RDI path - our `rx-mask=0x00000000` is mainline behavior,
  not fork damage.
- Upstream IS adding what the fork lacks: sa8775p series
  `[PATCH 33/45]` names `CSI2_RX_IRQ_ERROR_MASK =
  0x01bfb800` and writes it to CSID_CSI2_RX_IRQ_MASK;
  `[PATCH 49/74]` adds the IPP path; SM8750 v8 keeps the
  identical `PHY_NUM_SEL` formula (id + base_idx 1).

== What is NOT missing (closed by this audit) ============
- CSID4 hw_ops binding (gen3, executed file instrumented).
- CSID register offsets vs techpack 780/lite780 (match).
- PHY_NUM_SEL value/encoding (5 = 4+1, matches techpack
  base_idx 1).
- CSID reset completion (top BIT(0) seen every attempt).
- rx-mask=0 as a difference from mainline (mainline also
  leaves it 0 in the RDI path).

== Remaining CSID-side hypotheses (ranked, for 0131+) ====
1. CSID4-lite rx datapath enable/hold: CSID_RESET_DONE
   arrives but CSI2 RX (0x9C) sees nothing while CSIPHY4's
   validated live cells (0x1000/0x1014/0x0C04/0x1018) all
   latch. The last never-written named cells on the CSID
   list: CSID_CSI2_RX_IRQ_MASK=0xA0 (upstream now names
   0x01bfb800) and the lite-skipped CSID_IO_PATH_CFG0
   wrapper write.
2. Ordering: __csid_configure_wrapper skip for lite is a
   mainline comment ("csid lite doesn't need to configure
   top register") - untested against SM8650 hardware; the
   rear's working csid0 path is the control.
3. Sensor-side (unchanged): imx615 lane/data at link_freq
   mirror (0111 decoupling still pending a flash).

== 0130 unchanged ==========================================
The queued INT-bank A/B on the 2ph file (techpack
csiphy_irq_reg_2_3_0[] :48-58 values ff,ff,fb,ff,7f,ff,ff,
ef,ff,ff,64 + clear 0x1058) stays candidate 5 of the PHY
list; this audit adds CSID-side cells as candidates 6+
(0x1058-equivalent on CSID: CSID_CSI2_RX_IRQ_MASK=0xA0).
