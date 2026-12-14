# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0153 OBSERVATIONAL (2026-12-14): source recon of the
# 0150/0151/0152 findings' "ranked next" item - CSID4 ver2
# bank `0xA8 irq_set` / `0x9C irq_status` - after 0152
# closed the 0149 OBS table-execution dig at all three
# ranked dimensions. Result: BOTH cells are DEBUG-PATH-only
# (or already executed) in the same-commit d87faa4443
# source, so a named-value A/B would be
# unfalsifiable-by-construction; the item is DEMOTED with
# `file:line` evidence and the ranked list re-anchored on
# the CSID4 STOP-path `top_reset_irq_mask` cell.

== Evidence (techpack, offline 6.1 copy d87faa4443) ========
- `0xA8 irq_set` (`cam_ife_csid_lite780.h:491`
  `.irq_set_addr = {0xA8}`): the ONLY writer in
  `cam_ife_csid_hw_ver2.c` is `cam_ife_csid_ver2_irq_inject`
  (:7004-7080, `cam_io_w_mb(inject_params->irq_mask,
  mem_base + irq_set_addr)` + `cam_io_w_mb(0x10,
  irq_cmd_addr)`), a debug IRQ-INJECTION entry point
  reached only from userspace camera framework inject
  calls - no normal power-on/reset/enable/start/stop flow
  writes 0xA8, and there is NO source-named value for a
  streaming A/B (the value is the caller's argument).
- `0x9C irq_status` (`:489 .irq_status_addr = {0x9C}`):
  read-only status; the fork's gen3 ISR ALREADY reads it
  every visit and logs it (`CSID4 ISR: ...
  rx=0x00000000`, 0113 signature) - the same read-once
  semantics as the techpack's `irq_util` - so there is no
  unexecuted access to instrument.
- Same-bank bonus recon: `rst_strobes_addr = 0x20C`
  (`:495`) is written ONLY inside
  `cam_ife_csid_ver2_handle_rx_debug_event`
  (`:1259-1264`, gated by `csid_hw->debug_info
  .rst_capture_strobes`), and `capture_ctrl_addr = 0x208`
  (`:494`) only by the packet-capture config path
  (`:4756`) - both debug/feature-gated, no normal-flow
  named value.
- Consequence (self-correction of the 0150/0151/0152
  "ranked next" line): a 0153-style `0xA8=<value>` A/B
  would invent the value (no source name), violating the
  named-cell/named-value discipline that made 0124-0152
  falsifiable. Demote the item; NO run 113.

== Re-ranked next (single variable, source-named) =========
1. **0154 candidate: CSID4 STOP-path `CSID_TOP_IRQ_MASK
   (0x80) = top_reset_irq_mask = 0x1`** -
   `cam_ife_csid_lite780.h:477-479 .top_reset_irq_mask =
   {0x1}` written by `cam_ife_csid_ver2_stop`'s
   "Disable top except rst_done" step
   (`cam_ife_csid_hw_ver2.c:5861-5863`) AFTER
   `irq_mask=0x0` (:5844-5845), `path irq_mask=0x0`
   (:5852-5854) and `buf_done_irq_mask=0x0`
   (:5857-5859). The fork's `csid_configure_stream
   (csid, 0)` (gen3 :232-259, `stream=0` 0113 log)
   disables rdi-ctrl/rx/buf/path masks but NEVER
   re-writes 0x80 on stop - no 0x80=0x1 stop entry in
   the LATCH map; cell + value both OTA-named, and
   0x1-vs-0x2001 readback is CONCLUSIVE (not the weak
   0x0-vs-0 class).
2. Owner-only flash batch (0106 `i2c_speed` 1000 kHz /
   0111 `IMX615_DT_LINK_FREQ_MIRROR`) - needs the
   boot-Image flash (reboot permission 3bae3fd does not
   cover flashes).
3. ADR 0005 pivot candidates (C6 auto-rotation via
   `qcom,qmi-sensors`, Waydroid 0081 re-test on a newer
   MAINLINE OTA).

== State ==================================================
Live qcom-camss `05ae717d` (0152), imx615 `7a91d59e`,
ov64b `e82325d0`; series 100 entries `2eae115c`; no
reboot pending. No build/run for 0153 (pure source
recon, offline copies only).
