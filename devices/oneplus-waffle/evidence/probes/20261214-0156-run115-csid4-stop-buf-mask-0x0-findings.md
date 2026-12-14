# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0156 run 115 (2026-12-14, boot 69): CSID4 gen3
# STOP-path `CSID_BUF_DONE_IRQ_MASK (0x90) = 0x0`
# "Disable buf done" at stream=0 (0155 findings
# ranked-#1, `cam_ife_csid_hw_ver2.c:5857-5859`, the LAST
# never-written source-named value in the CSID4 ver2/cmn
# IRQ bank) - NEGATIVE with CONCLUSIVE 0x0-vs-0x2
# readback; the fork's stop sequence is now the vendor's
# verbatim rx-0x0 -> buf-0x0 -> top-0x1 triple and the
# signature is unmoved: the ENTIRE CSID4 IRQ cell set is
# closed at every source-named value in BOTH start and
# stop paths.

== Verdict =================================================
NEGATIVE (one cell = one variable):
- EXECUTED, CONCLUSIVE READBACK: `CSID4 0156
  STOP_BUF_MASK(0x90): wrote 0x0 read 0x0` at every
  teardown (CSID0 15:27:56, CSID1 15:28:13, CSID2
  15:28:29, CSID4 15:28:55) in the EXACT vendor order
  `0155 STOP_RX_MASK(0xA0)=0x0` (:5844) -> `0156
  STOP_BUF_MASK(0x90)=0x0` (:5857) -> `0154
  STOP_TOP(0x80)=0x1` (:5861), and the pre-existing 0074
  read site corroborates: `CSID4 stream=0 ...
  rx-mask=0x00000000 buf-mask=0x00000000
  top-mask=0x00000001` (all three 0x0/0x1 conclusive vs
  the start-path 0x1bfb800/0x2/0x2001).
- SIGNATURE UNCHANGED on the NEXT visit: `CSID4 ISR:
  top=0x00000001 rx=0x00000000 buf_done=0x00000000
  en_vc=0x1` (boot 15:28:31 + stream 15:28:40),
  `stream=1 rdi0 cfg0=0x802b2140 rx-mask=0x01bfb800
  buf-mask=0x00000002 rdi-ctrl=0x1 top-mask=0x00002001`
  (start re-arms), csid4 BEFORE=1 AFTER=2 DELTA=1,
  `raw 0 bytes`.
- Dimension closure: with 0131 (0xA0 start), 0148 (0xA4
  clear), 0150 (0x200/0x204 cutoff), 0154 (0x80 stop) and
  0155/0156 (0xA0/0x90 stop), EVERY source-named cell in
  the `cam_ife_csid_lite_780_csi2_reg_info` + cmn_reg
  banks the fork exposes has now been executed at both
  the start AND stop source-named values with zero
  movement (0x9C/0xA8 demoted by 0153 OBS as
  debug-path-only). The CSID4 IRQ/reset dimension is
  FULLY CLOSED at named values; the remaining live axes
  are the owner-only DT/flash batch (0106/0111) and the
  ADR 0005 pivots.
- Same-visit chain: 0150 CUTOFF -> ISR -> stream=1 ->
  0152 FAMILY-A-D -> 0128 RESET_EXIT -> 0155 -> 0156 ->
  0154 -> stream=0.

== Controls / state ========================================
- Self-reboot (delegation 3bae3fd): boot 69 `up 0
  minute`, uptime -s 15:26:58, RTC 15:27:37 at first
  query, disk ko `051e735e` verified; recover re-scp'd.
- Cold boot clean: imx615 `id 0x0615 fab 0xb4` + ov64b
  `id 0x6442` (no `-110`), no `Unable to handle`.
- ko gate: setfmt-exit 0 `crop:(0,608)/6560x3712` first.
- Rear gate (control): ov64b csid0 0 -> 11, raw
  201098240 B; reargate md5 `5e0be0ee` (`video2`
  variant).
- head-30 pitfall honored (DIRECT journalctl grep).

== Cumulative LATCH map (updated) ========================
LATCH: ... (0155 list) + **CSID gen3 0x90=0x0 stop-path
disable (0156)** = 23rd family, CONCLUSIVE class. CSID4
ver2/cmn IRQ named-value axis CLOSED (start: 0xA0
0x01bfb800 0131, 0x200/0x204 decode 0113-signature,
0x80 0x2001 0074; reset: 0x84=1/0x14=1 native, 0xA4
0xFFFFFFF 0148, 0x200/0x204=0x0 0150; stop: 0xA0=0x0
0155, 0x90=0x0 0156, 0x80=0x1 0154).

== Ranked next =============================================
1. Owner-only flash batch (0106 `i2c_speed` 1000 kHz /
   0111 `IMX615_DT_LINK_FREQ_MIRROR`) - needs the
   boot-Image flash (reboot permission 3bae3fd does not
   cover flashes).
2. ADR 0005 pivot candidates (C6 auto-rotation via
   `qcom,qmi-sensors`, Waydroid 0081 re-test on a newer
   MAINLINE OTA).
3. Any further ko-swap probe would leave the named-cell
   discipline (no source-named value left unexecuted in
   the CSIPHY 2ph + CSID4 banks) - flag before starting.

== Artifacts ===============================================
Raw outputs: 0156-run115-stream.out
e8aa9120530bfdd64868a42623857066, 0156-run115-reargate.out
5e0be0eed2c480cbfb0c037848f1750b. Patch 0156
2928b4d061090657ac2cbc79262fdf7f, series
7a1344f392e31213784ee09d826c394e (103 entries), build
1797258343 exit 0 (`applied: 0156` 103/103). Live
qcom-camss `051e735e`, imx615 `7a91d59e` (unchanged),
ov64b `e82325d0`; revert backup `qcom-camss-0155-live.ko`
e5bb8f6e933c05dc0cdcd7e1701f7372 + chain (0154 9d1af9f0 /
0152 05ae717d / 0151 13cdba8f / 0150 4c0290c4 / 0148
54e9f1a0 / 0147 bdb773de / 0146 570e1e3b / 0145 b7786c9a /
0144 657a28d1 / 0143 7e2bbb1d / 0141 3d82c084 / 0140
8de77584 / 0139 bd33850e / 0138 6bb051a6 / 0137 06f8dbaf /
0136 c6ed4d96 / 0134 d8d5f150 / 0133 75b49059 / 0132
0f34f106 / 0131 6e54adc9 / 0130 83973fa4 / 0128 a4fe9798 /
0127 2eb31de2 / 0126 5147b6e5 / 0125 067d4bed / 0124
c9ab2714 / 0123 eff1b677 / 0122 514d4bfe / 0121 8e1bec8b /
0120 54250b8e / 0119 12647141 / 0118 08c1b5c7) + imx615
chain (0141-live 7e9c998c / 0116-live 73af1bca / 0115
eceb6d44 / 0113 78b43bd3). No reboot pending.
