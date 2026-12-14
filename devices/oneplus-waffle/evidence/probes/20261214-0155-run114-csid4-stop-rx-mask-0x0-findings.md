# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0155 run 114 (2026-12-14, boot 68): CSID4 gen3
# STOP-path `CSID_CSI2_RX_IRQ_MASK (0xA0) = 0x0` "Disable
# rx" at stream=0 (the gap 0154 run 113 OBSERVED,
# `cam_ife_csid_hw_ver2.c:5840-5845`,
# `cam_ife_csid_lite780.h:490 irq_mask_addr = {0xA0}`,
# 0154 findings ranked-#1) - NEGATIVE with CONCLUSIVE
# 0x0-vs-0x1bfb800 readback: the cell was demonstrably
# zeroed on teardown and the next-visit signature is
# unmoved; the 0xA0 cell is now closed at BOTH
# source-named values.

== Verdict =================================================
NEGATIVE (one cell = one variable):
- EXECUTED, CONCLUSIVE READBACK: `CSID4 0155
  STOP_RX_MASK(0xA0): wrote 0x0 read 0x0` at every
  teardown (CSID0 15:21:48, CSID1 15:22:05, CSID2
  15:22:21, CSID4 15:22:47) BEFORE the 0154 `0x80=0x1`
  line (vendor order rx :5844 -> top :5861 preserved),
  and the pre-existing 0074 read site corroborates:
  `CSID4 stream=0 ... rx-mask=0x00000000` (was
  `0x01bfb800` in run 113 `3f615eac`). The cell held
  0x1bfb800 from the start path (0131), so 0x0 is
  conclusive, not the weak 0x0-vs-0 class.
- SIGNATURE UNCHANGED on the NEXT visit: `CSID4 ISR:
  top=0x00000001 rx=0x00000000 buf_done=0x00000000
  en_vc=0x1` (boot 15:22:22 + stream 15:22:32),
  `stream=1 rdi0 cfg0=0x802b2140 rx-mask=0x01bfb800
  buf-mask=0x2 rdi-ctrl=0x1 top-mask=0x2001` (0131
  re-arms), csid4 BEFORE=1 AFTER=2 DELTA=1,
  `raw 0 bytes`.
- Same-visit chain: 0150 CUTOFF -> CSID4 ISR -> stream=1
  -> 0152 FAMILY-A-D -> 0128 RESET_EXIT -> 0155
  STOP_RX_MASK -> 0154 STOP_TOP -> stream=0
  (rx-mask=0x0 top-mask=0x1).
- Dimension closure: CSID4 `0xA0` now executed at both
  source-named values (start `0x01bfb800` 0131, stop
  `0x0` 0155) with zero movement; `buf-mask=0x00000002`
  still non-zero at stop (the vendor's :5857
  `buf_done_irq_mask=0x0` gap) -> 0156 candidate.

== Controls / state ========================================
- Self-reboot (delegation 3bae3fd): boot 68 `up 0
  minute`, uptime -s 15:20:48, RTC 15:21:27 at first
  query, disk ko `e5bb8f6e` verified; recover re-scp'd.
- Cold boot clean: imx615 `id 0x0615 fab 0xb4` + ov64b
  `id 0x6442` (no `-110` this boot), no `Unable to
  handle`.
- ko gate: setfmt-exit 0 `crop:(0,608)/6560x3712` first.
- Rear gate (control): ov64b csid0 0 -> 11, raw
  201098240 B; reargate md5 `5e0be0ee` (`video2` variant
  back after run 113's `16f5b5cc` - racy selector
  confirmed both ways).
- head-30 pitfall honored (DIRECT journalctl grep).

== Cumulative LATCH map (updated) ========================
LATCH: ... (0154 list) + **CSID gen3 0xA0=0x0 stop-path
disable (0155)** = 22nd family, CONCLUSIVE class.
Remaining never-written fork value in the ver2 bank:
`CSID_BUF_DONE_IRQ_MASK (0x90) = 0x0` at stop (0156,
vendor :5857-5859, 0x0-vs-0x2 conclusive).

== Ranked next =============================================
1. 0156: CSID4 stop-path `0x90 = buf_done_irq_mask = 0x0`
   (same 0155 spot, one cell).
2. Owner-only flash batch (0106 `i2c_speed` 1000 kHz /
   0111 `IMX615_DT_LINK_FREQ_MIRROR`) - needs the
   boot-Image flash.
3. ADR 0005 pivot candidates (C6 auto-rotation via
   `qcom,qmi-sensors`, Waydroid 0081 re-test).

== Artifacts ===============================================
Raw outputs: 0155-run114-stream.out
f8b5fbb4e2a480eb632d79938603a813, 0155-run114-reargate.out
5e0be0eed2c480cbfb0c037848f1750b. Patch 0155
7b6d853d562b97cea149e440e737d086, series
dd69548c45876f99104be1a1b7832fa2 (102 entries), build
1797257974 exit 0 (`applied: 0155` 102/102). Live
qcom-camss `e5bb8f6e`, imx615 `7a91d59e` (unchanged),
ov64b `e82325d0`; revert backup `qcom-camss-0154-live.ko`
9d1af9f0206e0fcd8fb1d8b07a799c2d + chain (0152 05ae717d /
0151 13cdba8f / 0150 4c0290c4 / 0148 54e9f1a0 / 0147
bdb773de / 0146 570e1e3b / 0145 b7786c9a / 0144 657a28d1 /
0143 7e2bbb1d / 0141 3d82c084 / 0140 8de77584 / 0139
bd33850e / 0138 6bb051a6 / 0137 06f8dbaf / 0136 c6ed4d96 /
0134 d8d5f150 / 0133 75b49059 / 0132 0f34f106 / 0131
6e54adc9 / 0130 83973fa4 / 0128 a4fe9798 / 0127 2eb31de2 /
0126 5147b6e5 / 0125 067d4bed / 0124 c9ab2714 / 0123
eff1b677 / 0122 514d4bfe / 0121 8e1bec8b / 0120 54250b8e /
0119 12647141 / 0118 08c1b5c7) + imx615 chain (0141-live
7e9c998c / 0116-live 73af1bca / 0115 eceb6d44 / 0113
78b43bd3). No reboot pending.
