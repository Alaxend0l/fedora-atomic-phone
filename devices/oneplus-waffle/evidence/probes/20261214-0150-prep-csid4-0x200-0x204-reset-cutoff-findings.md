# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0150 PREP (2026-12-14): CSID4-side gen3 pre-reset
# INPUT CUTOFF `CSID_CSI2_RX_CFG0 (0x200) = 0x00` +
# `CSID_CSI2_RX_CFG1 (0x204) = 0x00` immediately BEFORE the
# RST_CFG/RST_CMD writes inside csid_reset - the verbatim
# 0149 OBS ranked-#1 candidate (the techpack's "Input cut
# off prior to SW reset" step), the strongest OTA-named
# never-executed cell pair inside the ranked-#1 CSID4
# reset/IRQ dimension after 0148 closed the CLEAR bank.

== Source evidence (ranked #1 in 0149 OBS 72c9cea) ========
- Techpack `cam_ife_csid_hw_ver2.c:2716-2719`
  (`cam_ife_csid_ver2_internal_reset`, the SAME-commit
  d87faa4443 source the 0148 OBS binary proved
  byte-parity for):
  `/* Input cut off prior to SW reset */
   if (rst_cmd == CAM_IFE_CSID_RESET_CMD_SW_RST) {
       cam_io_w_mb(0x0, mem_base + csi2_reg->cfg0_addr);
       cam_io_w_mb(0x0, mem_base + csi2_reg->cfg1_addr);
   }`
  executed BEFORE `reset_cfg_addr` (location+mode) and
  `reset_cmd_addr` writes and `wait_for_reset`
  (V:2755-2776). OPLUS_FEATURE_CAMERA_COMMON variant
  present but the cutoff block is OUTSIDE the ifdef
  (upstream hunk, always compiled).
- OTA binary naming (0148 OBS e2ff614, symbol dump of the
  shipping `camera.ko 83f36d51`):
  `cam_ife_csid_lite_780_csi2_reg_info.cfg0_addr = 0x200`,
  `.cfg1_addr = 0x204` - the CSID4 ver2 csi2 bank (0129
  `is_lite` `csid_lite1` `0xacd0000` `csid_ops_gen3`
  match). Values `0x0` are source-named.
- Fork `camss-csid-gen3.c` defines `CSID_CSI2_RX_CFG0
  = 0x200` (:65) and `CSID_CSI2_RX_CFG1 = 0x204` (:74) -
  the same named cells, written ONLY with the decode
  config (`cfg0=0x802b2140`, 0113 signature :243 and
  configure-rx :141) and NEVER with 0x0; the cumulative
  LATCH map (0124-0148) has NO 0x200/0x204 entry.
- Hypothesis (stated as ranking rationale, single
  variable): a mid-reset blanking of the RX decode config
  changes which latched RX/PHY-side state survives the
  SW reset; the `+1` reset-done-only signature would move
  if the cutoff gates a re-arm the fork currently skips.

== Insertion point (fork, same visit, one variable) =======
`csid_reset()` (:345): after the 0148 `0xA4` readback tail
and the buf_done-clear loop, IMMEDIATELY BEFORE
`writel(RST_LOCATION|RST_MODE, CSID_RST_CFG)` +
`writel(SELECT_HW_RST|SELECT_IRQ_RST, CSID_RST_CMD)`
(:407-411) - the fork's analogue of the techpack order
(cutoff -> reset_cfg -> reset_cmd -> wait). The 0074
read-back log after the writes stays (will show
rst-cfg/rst-cmd unchanged; the cutoff cells themselves get
their own `0150 CUTOFF(0x200)/CUTOFF(0x204)` read-back
line, 0131/0148 convention). Rear gate (0074/0131 spot
proven regression-free) + ko gate unchanged.

== Gate & verdict reading ==================================
- LATCH read-back `0150 CUTOFF(0x200): wrote 0x0 read 0x0`
  (0x0-vs-0 readback is WEAK evidence by construction,
  like first-write-zero cells; the signal is the
  signature, pin the caveat).
- SIGNATURE: `CSID4 ISR top=0x00000001 rx=0 buf_done=0`,
  `stream=1 rdi0 cfg0=0x802b2140 ... top-mask=0x2001`,
  csid4 delta `+1`, raw 0 B must MOVE (top rx bits,
  delta > 1, or bytes > 0) for POSITIVE; identical = 18th
  LATCH family / CSID4 reset-sequence-order dimension
  keeps narrowing.
- Controls: ko gate `crop:(0,608)/6560x3712` first each
  boot, rear gate `+11`/201098240 B, cold-boot `-110`
  recover script re-scp'd after reboot.
