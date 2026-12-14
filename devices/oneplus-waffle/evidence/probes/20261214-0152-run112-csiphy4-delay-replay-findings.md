# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0152 run 112 (2026-12-14, boot 66): CSIPHY4 2ph
# DELAY-column VERBATIM REPLAY - `usleep_range(209, 214)`
# after the `0x0094=0x07` family-A row (h30 delay 0xD1) +
# `usleep_range(1, 6)` after RESET_ENTER `0x1000=0x01`
# (delay 0x01), the techpack's per-row pacing from
# `struct csiphy_reg_t` col 3 (0149 OBS correction 1,
# ranked-#3 candidate; 0150/0151 closed #1/#2) -
# NEGATIVE: the timing dimension executed without crash
# and the signature is unmoved, closing the 0149 OBS
# table-execution dig at all three ranked dimensions.

== Verdict =================================================
NEGATIVE (one timing variable):
- EXECUTED: `CSIPHY4 0152 RESET_ENTER-D(0x1000): wrote
  0x01 read 0x1` (14:53:08 visit) and `CSIPHY4 0152
  FAMILY-A-D: 0x0094=0x7 0x00A0=0x0 0x0090=0xf 0x0098=0x8`
  - same cells/values/order as 0141/0128 with the
  vendor's own `usleep_range(delay, delay+5)` calls
  inserted after the named delay rows (209 us and 1 us).
  Readback values identical to 0141 (`0x7/0x0/0xf/0x8`)
  and 0128 (`0x1`) = the sleeps changed no latch state.
- EVIDENCE LIMIT (pinned): journal timestamps are
  SECOND-granularity, so the 209-us sleep is invisible in
  the log; the `0152 *-D` label lines themselves prove the
  instrumented code path ran, and no crash/`Unable to
  handle` proves the scheduling call was benign on this
  path. The delay dimension is closed at "executed, no
  observable change", not at a timestamp delta.
- SIGNATURE UNCHANGED: `CSID4 ISR: top=0x00000001
  rx=0x00000000 buf_done=0x00000000 en_vc=0x1` (boot
  15:03:04 + stream 15:03:08), `stream=1 rdi0
  cfg0=0x802b2140 rx-mask=0x01bfb800 buf-mask=0x2
  rdi-ctrl=0x1 top-mask=0x2001`, csid4 BEFORE=1 AFTER=2
  DELTA=1, `raw 0 bytes`. The 209-us wake window after
  the 0x0094 row did not let any settle/lane state move.
- Dimension closure: the 0149 OBS "how the OTA executes
  the tables" dig is now CLOSED at all three ranked
  dimensions - #1 CSID4 pre-reset cutoff (0150), #2
  SKEW_CAL disabled values (0151), #3 DELAY-column
  pacing (0152). The remaining host-side axes are the
  CSID4 IRQ-enable ordering (0x9C/0xA8 read/set cells),
  the owner-only DT/flash batch (0106 i2c_speed, 0111
  link-freq mirror), and the ADR 0005 pivots.

== Controls / state ========================================
- Self-reboot (delegation 3bae3fd): boot 66 `up 0
  minute`, uptime -s 15:01:28, RTC 15:02:08 at first
  query, disk ko `05ae717d` verified; recover re-scp'd.
- Cold boot clean: imx615 `id 0x0615 fab 0xb4` + ov64b
  `id 0x6442` (no `-110` this boot), no `Unable to
  handle`.
- ko gate: setfmt-exit 0 `crop:(0,608)/6560x3712` first.
- Rear gate (control): ov64b csid0 0 -> 11, raw
  201098240 B; reargate md5 `5e0be0ee` (`video2` variant,
  12th sighting).
- head-30 pitfall honored (DIRECT journalctl grep).

== Cumulative LATCH map (updated) ========================
LATCH: ... (0151 list) + **0x0094/0x00A0/0x0090/0x0098
re-latched with inter-row sleeps (0152)** - same values
as 0141 = 20th family (timing dimension, readback-
identical). CSIPHY 2ph table-execution dig (0149 OBS)
FULLY CLOSED at values (0124-0147), CSID4 reset order
(0150), SKEW values (0151) and DELAY pacing (0152).

== Ranked next =============================================
1. CSID4 ver2 bank remaining named cells: `0x9C
   irq_status` read-once / `0xA8 irq_set` (same
   OTA-binary-named `cam_ife_csid_lite_780_csi2_reg_info`
   bank, never in the LATCH map).
2. Owner-only flash batch (0106 `i2c_speed` 1000 kHz /
   0111 `IMX615_DT_LINK_FREQ_MIRROR`) - needs the
   boot-Image flash (reboot permission does not cover
   flashes).
3. ADR 0005 pivot candidates (C6 auto-rotation via
   `qcom,qmi-sensors`, Waydroid 0081 re-test on a newer
   MAINLINE OTA).

== Artifacts ===============================================
Raw outputs: 0152-run112-stream.out
311b8582a9e9e8ff33395ec3729e3fc9, 0152-run112-reargate.out
5e0be0eed2c480cbfb0c037848f1750b. Patch 0152
afbdb640be3cd457f5e0b874306d49f8, series
2eae115c44932f508fed70c56087a09d (100 entries), build
1797256812 exit 0 (`applied: 0152` 100/100). Live
qcom-camss `05ae717d`, imx615 `7a91d59e` (unchanged),
ov64b `e82325d0`; revert backup `qcom-camss-0151-live.ko`
13cdba8f28b49bd8f7c93d2ad3c36dca + chain (0150 4c0290c4 /
0148 54e9f1a0 / 0147 bdb773de / 0146 570e1e3b / 0145
b7786c9a / 0144 657a28d1 / 0143 7e2bbb1d / 0141 3d82c084 /
0140 8de77584 / 0139 bd33850e / 0138 6bb051a6 / 0137
06f8dbaf / 0136 c6ed4d96 / 0134 d8d5f150 / 0133 75b49059 /
0132 0f34f106 / 0131 6e54adc9 / 0130 83973fa4 / 0128
a4fe9798 / 0127 2eb31de2 / 0126 5147b6e5 / 0125 067d4bed /
0124 c9ab2714 / 0123 eff1b677 / 0122 514d4bfe / 0121
8e1bec8b / 0120 54250b8e / 0119 12647141 / 0118 08c1b5c7)
+ imx615 chain (0141-live 7e9c998c / 0116-live 73af1bca /
0115 eceb6d44 / 0113 78b43bd3). No reboot pending.
