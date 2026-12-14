# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0148 PREP (2026-12-14): the CSID4-side gen3
# `0xA4 = 0xFFFFFFF` RX-irq CLEAR-ALL refinement - the
# ranked #1 dimension in the 0147 run 108 findings
# (fe3bd7c) now that `cam_csiphy_2_3_0_hwreg.h`'s 2ph
# table is EXHAUSTED row-by-row (16 LATCH families, zero
# signature movement).

== The named cell + value (source-verified today) ========
Offline 6.1 techpack (lineage-22.2 d87faa4443, path
pinned: drivers/cam_isp/isp_hw_mgr/isp_hw/ife_csid_hw/):
- `cam_ife_csid_lite780.h:491` `.irq_clear_addr = {0xA4,}`
  (CSID_CSI2_RX_IRQ_STATUS_REG0 bank)
- `cam_ife_csid_lite780.h:523` `.irq_mask_all = 0xFFFFFFF`
- `cam_ife_csid_hw_ver2.c:5207-5208` at ENABLE:
  `cam_io_w_mb(csid_reg->csi2_reg->irq_mask_all,
  mem_base + csid_reg->csi2_reg->irq_clear_addr[
  CAM_IFE_CSID_RX_IRQ_STATUS_REG0]);` = the verbatim
  `0xA4 = 0xFFFFFFF` clear-all.
Fork gen3 (`camss-csid-gen3.c`) defines the SAME cell
`:46 CSID_CSI2_RX_IRQ_CLEAR = 0xA4` but only ever writes
the ISR-derived `rx_val` (`:272`) - NEVER the named
clear-all `0xFFFFFFF` at reset/enable. 0131 wrote
`0xA0 = 0x01bfb800` (MASK bank, source-named non-zero);
this probe executes the recorded "0131b" refinement on
the CLEAR bank (0131 findings `:98` "as a 0131b value
variant", carried in 0132-0147 ranked lists).

== Stakes ===================================================
The signature is `top=1` (reset-done only) with
`rx=0 buf_done=0` and rdi `rx-mask=0x01bfb800` armed: if
a latched RX error bit (from a prior probe visit or the
boot reset) is blocking SOT/EOT detection, the vendor's
blanket `0xA4=0xFFFFFFF` at reset flushes it where the
fork's narrow ISR `rx_val` never does. If the signature
is unchanged, the CSID4 CLEAR-bank named dimension is
CLOSED at the source-named value and the next ranked
dimension is the CSID4 IRQ-MODEL comparison (0147
findings #2).

== Conclusive-by-construction note ========================
0xA4 is W1C: the post-write readback returns 0x0
regardless (0x0030/0x0E30-class precedent), so LATCH is
inconclusive BY CONSTRUCTION on this cell - the probe's
signal is the SIGNATURE (does `+1` become `+N`, does
`rx` gain bits), not the readback. The write itself is
verbatim source-named.

== Insertion point =========================================
Inside `csid_reset()` right AFTER the 0131
`0131 RX_IRQ_MASK(0xA0)` readback tail (unique anchor),
i.e. at the same enable/reset point where techpack
touches the RX bank (0131 precedent), before the RDI
loop. CSID4 (0129: `csid_lite1` `0xacd0000` `is_lite`
`csid_ops_gen3`) + csid0 rear control both execute it;
0131 proved the shared-gen3 reset write is rear-gate
regression-free. One cell = one variable.

== State ===================================================
Live: qcom-camss `bdb773de` (0147), imx615 `7a91d59e`
(0142, unchanged), ov64b `e82325d0`; series `5910de28`
(96); replay tip = 0147 head; revert chain head
`qcom-camss-0146-live 570e1e3b`. Auto-reboot delegation
(3bae3fd) in force; ko-swap only, no flash.
