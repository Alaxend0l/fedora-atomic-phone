# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0167 read-only A/B - DIAGNOSTIC RESULT (2026-12-14, run 125,
# boot 80, series 111, ko b5fca6bf/51c964a5e505): first sample of the
# offline vendor techpack's READ-ONLY per-RDI debug cells (CSID780
# cam_ife_csid780.h :651-:683: debug_byte_cntr_ping/pong 0x520/0x524,
# debug_camif_1/0 0x538/0x53C, debug_halt_status 0x568) at configure
# (per port) and inside every csid_isr (RDI0). VERDICT: the
# "halt-status names the stuck sub-stage" hypothesis is FALSE -
# 0x568 = 0x000000 on PASS and FAIL alike; byte counters read 0 even
# on the PASSing CSID0 (they need arming via debug_clr_cmd 0x508
# BIT2, `debug_byte_cntr_rst_shift_val = 2` at cam_ife_csid780.h
# :736). debug_camif_1 0x538 shows a raw-word delta (CSID0
# mid-stream 0x40000a48 / final 0x000059 vs CSID1/2 0x48000a08) the
# vendor driver never bit-decodes. reargate md5 21a7d226
# BYTE-IDENTICAL again (6th consecutive zero-movement capture).

== Hypothesis (0166 follow-up) =================================
Every NAMED per-RDI WRITE cell in the vendor table is now A/B'd
(0160-0166) while 094 BUF_DONE / 07C BIT13 / 0xEC RDIN stay 0 on
CSID1/2 with identical RX packet status 09C=0x400077 (0163). The
same table names READ-ONLY debug cells; `debug_halt_status_addr
0x568` should NAME a stuck CAMIF/RDI sub-stage if the block is
halted. Read-only dump at configure + per-ISR, zero behavior
change (0163-style).

== Build (mini-vm, atlh waffle-build) ==========================
Series 111, log /tmp/waffle-kernel-1797270717.log: 111 `applied:`
lines incl. 0167 (`applied: 0167` = 1), waffle-wait verdict 0. ko
from the module-install tree (mtime 17:52, `strings | grep -c
0167` = 2 - both format strings) -> md5
`b5fca6bf34be830c78b28dc64524720d`, sha256 `51c964a5e505`; md5
chain mini-vm -> /tmp/opencode -> /home/phone -> /usr/lib/modules
identical at all 4 hops. Patch-format: `@@ -313,9 +313,26 @@` +
`@@ -487,9 +487,22 @@` git apply --check OK first try (budgets
recounted after every edit per the 0166 lesson).

== Readout results (run 125, boot 80) ==========================
`20261214-0167-run125-debug-cells-readout.out` md5 `0c25edbf`:

| instance (verdict)   | sample          | 520 | 524 | 538        | 53C | 568 |
| CSID0 (PASS)         | cfg rdi0 18:54:57 | 0 | 0 | 0x48000008 | 0 | 0 |
| CSID0 (PASS)         | isr 18:54:57      | 0 | 0 | 0x48000008 | 0 | 0 |
| CSID0 (PASS)         | isr 18:55:00-01   | 0 | 0 | 0x40000a48 | 0 | 0 |
| CSID0 (PASS)         | cfg rdi0 18:55:01 | 0 | 0 | 0x00000059 | 0 | 0 |
| CSID1 (FAIL)         | isr+cfg 18:55:03  | 0 | 0 | 0x48000008 | 0 | 0 |
| CSID1 (FAIL)         | cfg rdi0 18:55:18 | 0 | 0 | 0x48000a08 | 0 | 0 |
| CSID2 (FAIL)         | isr+cfg 18:55:19  | 0 | 0 | 0x48000008 | 0 | 0 |
| CSID2 (FAIL)         | cfg rdi0 18:55:34 | 0 | 0 | 0x48000a08 | 0 | 0 |
| CSID4 (front lite)   | isr 18:55:35      | 0 | 0 | 0x48000008 | 0 | 0 |

Findings:
1. `debug_halt_status 0x568 = 0x000000` on EVERY instance, at
   configure AND inside every ISR: the CAMIF/RDI block is NOT in a
   named halt state on the failing CSID1/2 - the 0167 hypothesis is
   REFUTED, the stall is not a halt condition.
2. `debug_byte_cntr_ping/pong 0x520/0x524 = 0` even on the
   PASSing CSID0 streaming for 200 MB: the counters are inert until
   armed - the same table's `debug_byte_cntr_rst_shift_val = 2`
   (:736) points at debug_clr_cmd `0x508` (:655) BIT2 as the arm
   bit. An ARMED counter dump would directly answer whether CSI
   payload bytes reach CAMIF on CSID1/2 (0163 proved the wire
   decode works: 09C=0x400077 on FAIL == PASS).
3. `debug_camif_1 0x538` raw word: CSID0 mid-stream `0x40000a48`,
   post-stop `0x00000059`; CSID1/2 second-configure `0x48000a08`.
   Delta = BIT27 (set on FAIL samples) vs BIT6 (set on PASS
   mid-stream); the vendor driver (cam_ife_csid_hw_ver2.c :1806-
   :1826 debugfs dump) never bit-decodes this word, so it is an
   observation, not a decoded signal. CSID1/2 never reach a
   mid-stream ISR sample (single +1 IRQ), so the cleanest PASS vs
   FAIL isr-vs-isr comparison stays 0x48000008 == 0x48000008 at
   stream start: identical up to the first frame boundary.
4. `debug_camif_0 0x53C = 0` everywhere.

== Gate =========================================================
`20261214-0167-run125-reargate.out` md5 `21a7d226` - BYTE-IDENTICAL
to the 0163/0164/0166 gates (6th consecutive zero-movement):
ov64b +11/201098240 B PASS control; lyt808/imx581 +1/0 B;
imx615 +1/0 B (front). Read-only probe: no writel, gate unchanged
by construction.

== Closed axes + ranked next (0168) =============================
Closed: RDI_CFG0 bit8/bit9/DT_ID (0160-0162), top-bank static
(0163), RUP_AUP_CMD (0164), RDI_CFG1 crop (0165), EPOCH_IRQ_CFG
0x52C (0166), halt-status hypothesis (0167).
0168 candidates from the same cam_ife_csid780.h :651-:683 table:
1. ARM the byte counters: writel(BIT(2), 0x508 + 0x100*rdi)
   (debug_clr_cmd + debug_byte_cntr_rst_shift_val 2) at configure,
   then dump 0x520/0x524 at configure + per-ISR - the PASS-baseline
   (CSID0 must count bytes) makes the CSID1/2 reading meaningful.
   Ranked #1: it discriminates "no bytes reach CAMIF" from "bytes
   flow but frame-end never latches", the last un-resolved fork in
   the 0163 evidence.
2. camif_frame_cfg 0x528 = 0x0 (0159 frame_cfg 0x0): the last
   untouched named per-RDI WRITE cell (weak - 0 is the reset
   value).
3. hcrop/vcrop 0x550/0x554 window values paired with the 0165
   CROP_H_EN|CROP_V_EN, and multi_vcdt_cfg0 0x50C.
4. CSIPHY-side vendor cells 0x1084/0x0EA0/0x0E30/0xE20 if the
   armed counters prove bytes DO flow on CSID1/2.
