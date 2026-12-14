# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0155 PREP (2026-12-14): CSID4 gen3 STOP-path
# `CSID_CSI2_RX_IRQ_MASK (0xA0) = 0x0` at stream=0 - the
# verbatim "Disable rx" step of `cam_ife_csid_ver2_stop`
# (0154 findings ranked-#1, the gap 0154 run 113
# OBSERVED: the 0113 `stream=0` log keeps
# `rx-mask=0x01bfb800` while the vendor writes 0x0 at
# `cam_ife_csid_hw_ver2.c:5844-5845`).

== Source evidence =========================================
- Techpack `cam_ife_csid_lite780.h:490`
  `.irq_mask_addr = {0xA0}` (0148 OBS byte-parity-proven
  `cam_ife_csid_lite_780_csi2_reg_info`);
  `cam_ife_csid_hw_ver2.c:5840-5845`
  (`cam_ife_csid_ver2_stop`): `/* Disable rx */
  if (!csid_hw->flags.offline_mode)
      cam_io_w_mb(0x0, mem_base + csi2_reg->irq_mask_addr
      [CAM_IFE_CSID_RX_IRQ_STATUS_REG0]);` - executed on
  every stop (offline_mode is the slave-core flag; the
  solo CSID4 takes the write). Path (`:5852-5854`) and
  buf_done (`:5857-5859`) 0x0 writes are SEPARATE
  single-variable probes (0156 queued).
- Fork `CSID_CSI2_RX_IRQ_MASK = 0xA0` (gen3 :45) is
  written `0x01bfb800` in the start path only (0131
  `RX_IRQ_MASK(0xA0): wrote 0x01bfb800 read 0x1bfb800`);
  the 0113 `stream=0 ... rx-mask=0x01bfb800` line (run
  113, 0914a9e evidence) proves the fork NEVER zeroes it
  at stop - no 0xA0=0x0 stop entry in the LATCH map.
- Readback class: 0x0-vs-0x01bfb800 is CONCLUSIVE (the
  cell was 0x1bfb800 from the start path; a 0x0 readback
  proves the write landed) - unlike 0150's first-write
  0x0-vs-0 weak class. The existing 0074 `stream=0
  rx-mask=` read site corroborates for free.

== Insertion (fork, one cell) =============================
`csid_configure_stream()` loop (:237+, after
`__csid_ctrl_rdi(csid, enable, i)`): extend the 0154
`if (!enable)` block with `writel(0x0, csid->base +
CSID_CSI2_RX_IRQ_MASK);` + a `0155 STOP_RX_MASK(0xA0)`
read-back line, BEFORE the 0154 `0x80=0x1` write -
matching the vendor stop order (rx :5844 -> ... -> top
:5861). Every start-path write and all other cells
unchanged; the next visit's 0131 re-arms 0x01bfb800.

== Gate & verdict reading ==================================
- LATCH: `CSID4 0155 STOP_RX_MASK(0xA0): wrote 0x0 read
  0x0` + `stream=0 ... rx-mask=0x00000000` (0074 site) =
  executed, conclusive.
- SIGNATURE: next-visit CSID4 `ISR top=0x00000001 rx=0
  buf_done=0`, `stream=1 ... rx-mask=0x01bfb800`, csid4
  `+1`, raw 0 B must MOVE for POSITIVE; identical = the
  0xA0 cell is closed at BOTH source-named values
  (start 0x01bfb800 0131, stop 0x0 0155).
- Controls: ko gate `crop:(0,608)/6560x3712` first, rear
  gate `+11`/201098240 B, `-110` recover re-scp, head-30
  direct journal grep.
