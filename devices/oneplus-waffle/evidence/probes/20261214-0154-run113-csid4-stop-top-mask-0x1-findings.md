# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0154 run 113 (2026-12-14, boot 67): CSID4 gen3
# STOP-path `CSID_TOP_IRQ_MASK (0x80) = 0x1` re-arm after
# the stream=0 disables - the verbatim "Disable top except
# rst_done" step of `cam_ife_csid_ver2_stop`
# (cam_ife_csid_hw_ver2.c:5861-5863,
# cam_ife_csid_lite780.h:477-479 `top_reset_irq_mask`,
# 0153 OBS re-ranked #1) - NEGATIVE with the RARE
# CONCLUSIVE 0x1-vs-0x2001 readback class: the cell was
# demonstrably re-written on teardown and the signature is
# unmoved; the CSID4 top-IRQ bank is closed at all four
# OTA-named cells in start AND stop paths.

== Verdict =================================================
NEGATIVE (one cell = one variable):
- EXECUTED, CONCLUSIVE READBACK: `CSID4 0154 STOP_TOP(
  0x80): wrote 0x1 read 0x1` at every teardown (CSID0
  15:13:23, CSID1 15:13:39, CSID2 15:13:56, CSID4 boot
  15:13:57-visit + stream 15:14:19) and the 0113
  `stream=0 ... top-mask=0x00000001` log line corroborates
  from a DIFFERENT read site (the pre-existing 0074
  read-back). 0x1-vs-0x2001 is not the weak 0x0-vs-0 class
  (0150/0151): the latch proof is self-evident.
- SIGNATURE UNCHANGED on the NEXT visit: `CSID4 ISR:
  top=0x00000001 rx=0x00000000 buf_done=0x00000000
  en_vc=0x1` (15:14:04), `stream=1 rdi0 cfg0=0x802b2140
  rx-mask=0x01bfb800 buf-mask=0x2 rdi-ctrl=0x1
  top-mask=0x00002001` (the boot csid_reset re-arms 0x2001
  as before), csid4 BEFORE=1 AFTER=2 DELTA=1,
  `raw 0 bytes`. The vendor's stop-time top-mask
  narrowing changed nothing observable.
- Secondary pin (0154 PREP prediction confirmed): the
  fork's stop path leaves `rx-mask=0x01bfb800
  buf-mask=0x00000002` non-zero at `stream=0` (the
  vendor's `irq_mask=0x0`/`buf_done_irq_mask=0x0`
  :5844/:5857 writes are NOT in the fork) - queued as a
  separate single-variable candidate.
- Same-visit chain intact: 0150 CUTOFF -> CSID4 ISR ->
  stream=1 -> 0152 FAMILY-A-D -> 0128 RESET_EXIT ->
  0154 STOP_TOP -> stream=0.

== Controls / state ========================================
- Self-reboot (delegation 3bae3fd): boot 67 `up 0
  minute`, uptime -s 15:12:18, RTC 15:12:58 at first
  query, disk ko `9d1af9f0` verified; recover re-scp'd.
- Cold-boot ov64b `-110` RACE (8th sighting: runs
  103/105/108/111/113) -> `/tmp/ov64b-recover.sh` ->
  `id 0x6442` at 15:13:10; imx615 `id 0x0615 fab 0xb4`
  clean; no `Unable to handle`.
- ko gate: setfmt-exit 0 `crop:(0,608)/6560x3712` first.
- Rear gate (control): ov64b csid0 0 -> 11, raw
  201098240 B; reargate md5 `16f5b5cc` (the `video0`
  racy variant - the `5e0be0ee` video2 streak of 12
  sightings broke this run; both variants gate equally).
- head-30 pitfall honored (DIRECT journalctl grep).

== Cumulative LATCH map (updated) ========================
LATCH: ... (0152 list) + **CSID gen3 0x80=0x1 stop-path
re-arm (0154)** = 21st family, CONCLUSIVE class. The
CSID4 top/clear/mask IRQ cells are now closed at every
OTA-named value in BOTH start (0x2001, 0131/0074) and
stop (0x1, 0154) paths; `0x9C/0xA8` demoted by 0153 OBS
(debug-path-only). Remaining never-written fork cells in
the ver2 csi2 bank: `0xA0=0x0` + `0x90=0x0` at stop
(next candidate), 0x208/0x20C (debug-gated, 0153).

== Ranked next =============================================
1. CSID4 stop-path `CSID_CSI2_RX_IRQ_MASK (0xA0) = 0x0` +
   `CSID_BUF_DONE_IRQ_MASK (0x90) = 0x0` at stream=0
   (vendor :5844-5845/:5857-5859, source-named 0x0;
   0x0-vs-0x1bfb800 readback CONCLUSIVE unlike 0150's
   first-write 0x0) - 0154-observed gap.
2. Owner-only flash batch (0106 `i2c_speed` 1000 kHz /
   0111 `IMX615_DT_LINK_FREQ_MIRROR`) - needs the
   boot-Image flash.
3. ADR 0005 pivot candidates (C6 auto-rotation via
   `qcom,qmi-sensors`, Waydroid 0081 re-test).

== Artifacts ===============================================
Raw outputs: 0154-run113-stream.out
3f615eacbb8d2e6867add0bb0f2698ed, 0154-run113-reargate.out
16f5b5cc2e2cce0659701f82f6c09dc9 (video0 variant). Patch
0154 318088db2726e15b61d1c4187aadc2e1, series
2a9dd6e7e470053a05060c5566a74f08 (101 entries), build
1797257459 exit 0 (`applied: 0154` 101/101). Live
qcom-camss `9d1af9f0`, imx615 `7a91d59e` (unchanged),
ov64b `e82325d0`; revert backup `qcom-camss-0152-live.ko`
05ae717de122347881c8c3287b2910cd + chain (0151 13cdba8f /
0150 4c0290c4 / 0148 54e9f1a0 / 0147 bdb773de / 0146
570e1e3b / 0145 b7786c9a / 0144 657a28d1 / 0143 7e2bbb1d /
0141 3d82c084 / 0140 8de77584 / 0139 bd33850e / 0138
6bb051a6 / 0137 06f8dbaf / 0136 c6ed4d96 / 0134 d8d5f150 /
0133 75b49059 / 0132 0f34f106 / 0131 6e54adc9 / 0130
83973fa4 / 0128 a4fe9798 / 0127 2eb31de2 / 0126 5147b6e5 /
0125 067d4bed / 0124 c9ab2714 / 0123 eff1b677 / 0122
514d4bfe / 0121 8e1bec8b / 0120 54250b8e / 0119 12647141 /
0118 08c1b5c7) + imx615 chain (0141-live 7e9c998c /
0116-live 73af1bca / 0115 eceb6d44 / 0113 78b43bd3). No
reboot pending.
