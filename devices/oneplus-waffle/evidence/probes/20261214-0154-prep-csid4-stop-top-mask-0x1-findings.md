# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0154 PREP (2026-12-14): CSID4 gen3 STOP-path
# `CSID_TOP_IRQ_MASK (0x80) = 0x1` re-arm after the
# stream=0 mask disables - the verbatim "Disable top
# except rst_done" step of `cam_ife_csid_ver2_stop`
# (0153 OBS re-ranked #1), the last OTA-binary-named
# cell+value pair in the CSID4 IRQ bank never written by
# the fork (no 0x80=0x1 entry in the LATCH map).

== Source evidence =========================================
- Techpack `cam_ife_csid_lite780.h:477-479`
  `.top_reset_irq_mask = {0x1}` (same `cam_ife_csid_ver2
  _top_reg_info` the 0148 OBS binary dump proved
  byte-parity for); `cam_ife_csid_hw_ver2.c:5820-5863`
  (`cam_ife_csid_ver2_stop`): disables
  `csi2 irq_mask=0x0` (:5844-5845), each `path
  irq_mask=0x0` (:5852-5854), `buf_done_irq_mask=0x0`
  (:5857-5859), THEN writes
  `top_irq_mask = top_reset_irq_mask = 0x1`
  (:5861-5863, comment "Disable top except rst_done").
- Fork `camss-csid-gen3.c` `CSID_TOP_IRQ_MASK = 0x80`
  (:40) is written `0x2001` only in `csid_reset` (:356,
  0113 `top-mask=0x00002001` at stream=1) and NEVER on
  the stop path: `csid_configure_stream(csid, 0)`
  (:232-259, the `stream=0` log) leaves 0x80 at 0x2001
  across teardown. No 0x80 stop entry exists in the
  0124-0152 LATCH map.
- Readback class: 0x1-vs-0x2001 is CONCLUSIVE (unlike the
  0x0-vs-0 weak class of 0150/0151) - a `0154
  STOP_TOP(0x80): wrote 0x1 read 0x1` line is
  self-proving.
- Secondary finding (pinned, NOT this variable): the
  fork's stop path also never zeroes `CSID_CSI2_RX_IRQ_MASK
  (0xA0)`/`CSID_BUF_DONE_IRQ_MASK (0x90)` (the vendor's
  :5844/:5857 writes) - the 0113 `stream=0` log still
  shows `rx-mask=0x01bfb800 buf-mask=0x2`. Queued as a
  separate single-variable candidate.

== Insertion (fork, one variable) =========================
`csid_configure_stream()` loop (:237-259): after
`__csid_ctrl_rdi(csid, enable, i)` and BEFORE the 0113
`stream=%u` dev_info, add `if (!enable) writel(0x1,
csid->base + CSID_TOP_IRQ_MASK);` + `0154 STOP_TOP(0x80)`
read-back - the vendor's stop ordering (mask disables
first, top-mask last; the loop's rdi_ctrl=0 write is the
fork's path-disable analogue). All start-path writes and
every other cell unchanged; the next boot/stream visit's
`csid_reset` re-arms 0x80=0x2001 as usual (0113 log at
stream=1 proves it).

== Gate & verdict reading ==================================
- LATCH: `CSID4 0154 STOP_TOP(0x80): wrote 0x1 read 0x1`
  at `stream=0` (14:xx teardown) = executed + conclusive
  readback.
- SIGNATURE: CSID4 `ISR top=0x00000001 rx=0 buf_done=0`,
  `stream=1 ... top-mask=0x2001`, csid4 `+1`, raw 0 B
  must MOVE on the NEXT stream visit (e.g. a cleaner
  re-arm after teardown) for POSITIVE; identical = the
  CSID4 IRQ bank is closed at ALL four OTA-named cells
  (0x7C/0x80/0x84/0x88/0x9C/0xA0/0xA4/0xA8/0x90/0x94/
  0x98 across 0131/0148/0154) and the remaining axes are
  the owner flash batch + ADR 0005 pivots.
- Controls: ko gate `crop:(0,608)/6560x3712` first, rear
  gate `+11`/201098240 B, `-110` recover re-scp, head-30
  direct journal grep.
