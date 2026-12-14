# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0150 run 110 (2026-12-14, boot 64): CSID4-side gen3
# pre-reset INPUT CUTOFF `0x200=0x00` + `0x204=0x00`
# immediately before RST_CFG/RST_CMD (the 0149 OBS
# ranked-#1 candidate, the techpack's "Input cut off prior
# to SW reset", cells OTA-binary-named by the 0148 OBS
`cam_ife_csid_lite_780_csi2_reg_info` ** NEGATIVE - the
CSID4 csi2 CFG0/CFG1 pair joins the LATCH map with the
WEAKEST readback class (0x0-vs-0, inconclusive-by-construction
flag honored) and the signature is unmoved (18th LATCH
family).

== Verdict =================================================
NEGATIVE (one cell pair = one variable):
- EXECUTED as ordered: `CSID4 0150 CUTOFF(0x200/0x204):
  wrote 0x0/0x0 read 0x0/0x0` immediately before
  `CSID_RST_CFG/RST_CMD` on every instance (CSID0
  14:50:00, CSID1 14:50:05, CSID2 14:50:22, CSID4
  14:50:38 boot + 14:50:48 stream), mirroring
  `cam_ife_csid_hw_ver2.c:2716-2719` order
  (cutoff -> reset_cfg -> reset_cmd -> wait).
- READBACK CLASS: 0x0-vs-0 is WEAK evidence by
  construction (like the first-write-zero cells); no
  crash/`Unable to handle` proves the writes physically
  landed in-region (0x200/0x204 inside the 0xacb6000
  `0x1000`-sized wrapper reg per 0141 PREP `3bae3fd`).
- SIGNATURE UNCHANGED: `CSID4 ISR: top=0x00000001
  rx=0x00000000 buf_done=0x00000000 en_vc=0x1` (boot
  14:50:38 + stream 14:50:48), `stream=1 rdi0
  cfg0=0x802b2140 rx-mask=0x01bfb800 buf-mask=0x2
  rdi-ctrl=0x1 top-mask=0x2001`, `stream=0` teardown
  (cfg0 high bit cleared as always), csid4 BEFORE=1
  AFTER=2 DELTA=1, `raw 0 bytes`. The mid-reset RX-decode
  blanking did NOT change which latched state survives
  the SW reset.
- Same-visit chain intact: 0131 0xA0 -> 0148 0xA4 ->
  0150 0x200/0x204 -> ISR -> stream -> 0128
  RESET_EXIT(0x1000)=0x02 -> stream=0.

== Controls / state ========================================
- Self-reboot (delegation 3bae3fd): boot 64 `up 0
  minute`, uptime -s 14:49:04, RTC synced 14:49:42 at
  first query, disk ko `4c0290c4` verified;
  recover script re-scp'd.
- Cold boot clean: imx615 id 0x0615 fab 0xb4 + ov64b id
  0x6442 (no `-110` this boot), no `Unable to handle`.
- ko gate: setfmt-exit 0 `crop:(0,608)/6560x3712` first.
- Rear gate (control): ov64b csid0 0 -> 11, raw
  201098240 B; reargate md5 `5e0be0ee` = the `video2`
  variant streak (10th sighting: 98-101, 103-104,
  106-108, 110).
- head-30 pitfall honored (DIRECT journalctl grep).

== Cumulative LATCH map (updated) ========================
LATCH: ... (0148 list) + **CSID gen3 0x200=0x00 +
0x204=0x00 pre-reset (0150)** = 18th family, at the
WEAKEST readback class (0x0-vs-0: cannot distinguish
"latched 0" from "default 0"; no-bus-abort is the
positive proof of landing). CSID4 csi2 CFG-bank
pre-reset named dimension CLOSED at the OTA-binary-named
cells + source-named 0x0 values.

== Ranked next (0149 OBS list, #1 now closed) =============
1. SKEW_CAL DISABLED-path named VALUES `0x0060=0x00` +
   `0x0064=0x00` (+ lane twins 0x0460/0x0860/0x0C60,
   0x0464/0x0864/0x0C64): C:1585-1591
   `skew_cal_enable ? reg_data : 0x00` (mipi_flags gate)
   - never-written values on 0147-named cells.
2. DELAY-column verbatim replay: 0141/0146 blocks with
   `usleep_range(delay, delay+5)` after the `0x0094=0x07`
   row (209 us) and ENTER `0x1000=0x01` (1 us) - the
   never-reproduced timing dimension.
3. CSID4 0xA8 irq_set / 0x9C irq_status read-once cells
   (same ver2 bank, OTA-binary-named).
4. Owner-only flash batch (0106 i2c_speed / 0111 DT
   mirror); ADR 0005 pivot candidates.

== Artifacts ===============================================
Raw outputs: 0150-run110-stream.out
f0329c54237b09268b0e19752e5733fb, 0150-run110-reargate.out
5e0be0eed2c480cbfb0c037848f1750b. Patch 0150
bce863ab77696635a2877f1287f434f1, series
b3fdfc93a6d1fdf6379c6b542f893a48 (98 entries), build
1797256059 exit 0 (`applied: 0150` line 98/98). Live
qcom-camss `4c0290c4`, imx615 `7a91d59e` (unchanged),
ov64b `e82325d0`; revert backup `qcom-camss-0148-live.ko`
54e9f1a009c9055f17425972b2c0feb9 + chain (0147 bdb773de /
0146 570e1e3b / 0145 b7786c9a / 0144 657a28d1 / 0143
7e2bbb1d / 0141 3d82c084 / 0140 8de77584 / 0139 bd33850e /
0138 6bb051a6 / 0137 06f8dbaf / 0136 c6ed4d96 / 0134
d8d5f150 / 0133 75b49059 / 0132 0f34f106 / 0131 6e54adc9 /
0130 83973fa4 / 0128 a4fe9798 / 0127 2eb31de2 / 0126
5147b6e5 / 0125 067d4bed / 0124 c9ab2714 / 0123 eff1b677 /
0122 514d4bfe / 0121 8e1bec8b / 0120 54250b8e / 0119
12647141 / 0118 08c1b5c7) + imx615 chain (0141-live
7e9c998c / 0116-live 73af1bca / 0115 eceb6d44 / 0113
78b43bd3). No reboot pending.
