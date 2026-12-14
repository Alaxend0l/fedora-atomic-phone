# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0156 PREP (2026-12-14): CSID4 gen3 STOP-path
# `CSID_BUF_DONE_IRQ_MASK (0x90) = 0x0` at stream=0 - the
# verbatim "Disable buf done" step of
# `cam_ife_csid_ver2_stop` (0155 findings ranked-#1: the
# last remaining never-written source-named value in the
# CSID4 ver2 IRQ bank, `cam_ife_csid_hw_ver2.c:5857-5859`,
# observed as `buf-mask=0x00000002` on the 0113 `stream=0`
# log in runs 113/114).

== Source evidence =========================================
- Techpack `cam_ife_csid_lite780.h` `buf_done_irq_mask_addr`
  (gen3 twin `CSID_BUF_DONE_IRQ_MASK = 0x90`,
  `camss-csid-gen3.h:55`); `cam_ife_csid_hw_ver2.c:5820-5863`
  (`cam_ife_csid_ver2_stop`): after the rx 0x0 (:5844,
  done by 0155) and path 0x0 (:5852-5854) writes,
  `/* Disable buf done */ cam_io_w_mb(0x0, mem_base +
  csid_reg->cmn_reg->buf_done_irq_mask_addr);` (:5857-5859),
  THEN `top = top_reset_irq_mask = 0x1` (:5861-5863,
  done by 0154).
- Fork: `0x90` is written `0x00000002` in the start path
  (0113 `stream=1 ... buf-mask=0x00000002`) and NEVER
  zeroed at stop - `stream=0 ... buf-mask=0x00000002`
  (runs 113 `3f615eac` / 114 `f8b5fbb4`). No 0x90=0x0
  stop entry in the LATCH map.
- Readback class: 0x0-vs-0x2 CONCLUSIVE (the cell held
  0x2 from the start path; 0x0 readback proves landing;
  the pre-existing 0074 `stream=0 buf-mask=` site
  corroborates for free).

== Insertion (fork, one cell) =============================
`csid_configure_stream()` `if (!enable)` block (0154/0155):
add `writel(0x0, csid->base + CSID_BUF_DONE_IRQ_MASK);` +
`0156 STOP_BUF_MASK(0x90)` read-back AFTER the 0155
`0xA0=0x0` write and BEFORE the 0154 `0x80=0x1` write -
the vendor stop order rx (:5844) -> buf_done (:5857) ->
top (:5861) exactly. All start writes unchanged; the next
visit's start path re-arms `buf-mask=0x2` (0113 log).

== Gate & verdict reading ==================================
- LATCH: `CSID4 0156 STOP_BUF_MASK(0x90): wrote 0x0 read
  0x0` + `stream=0 ... buf-mask=0x00000000`.
- SIGNATURE: next-visit CSID4 `ISR top=0x00000001 rx=0
  buf_done=0`, `stream=1 ... buf-mask=0x00000002`, csid4
  `+1`, raw 0 B must MOVE for POSITIVE; identical = the
  WHOLE CSID4 ver2/cmn IRQ cell set (0x80/0x84/0x90/0xA0/
  0xA4 + 0x200/0x204) is closed at every source-named
  value in both start AND stop paths, leaving only the
  owner-only flash batch (0106/0111) and the ADR 0005
  pivots as live axes.
- Controls: ko gate `crop:(0,608)/6560x3712` first, rear
  gate `+11`/201098240 B, `-110` recover re-scp, head-30
  direct journal grep.
