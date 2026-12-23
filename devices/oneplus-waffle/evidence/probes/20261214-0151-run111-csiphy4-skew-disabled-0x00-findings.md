# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0151 run 111 (2026-12-14, boot 65): CSIPHY4 2ph
# SKEW_CAL DISABLED-PATH value set `0x00` to ALL SIXTEEN
# cells (0xXX94/0xXX5C/0xXX60/0xXX64 x4 lanes - the
# verbatim else-branch of `cam_csiphy_core.c:1585-1591`
# `skew_cal_enable ? reg_data : 0x00`, 0149 OBS ranked-#2)
# - NEGATIVE: both source-named SKEW value sets (0147
# enabled 0xD7/0x00/0xBD/0x7F and 0151 disabled all-0x00)
# now executed with the signature unmoved; the SKEW_CAL
# value dimension is CLOSED.

== Verdict =================================================
NEGATIVE (one value set = one variable):
- EXECUTED: `CSIPHY4 0151 SKEW0: 0x0094=0x0 0x005C=0x0
  0x0060=0x0 0x0064=0x0 0x0494=0x0 0x045C=0x0 0x0460=0x0
  0x0464=0x0` + `SKEW0b: 0x0894=0x0 ... 0x0C64=0x0`
  (14:57:25, same 0147 spot, before
  `0128 RESET_EXIT(0x1000)=0x02`). All 16 readbacks 0x0 =
  the weakest class (0x0-vs-0, 0150 lesson:
  inconclusive-by-construction; no crash/`Unable to
  handle` proves landing); the 8 never-written
  0xXX60/0xXX64 values are executed.
- SIGNATURE UNCHANGED: `CSID4 ISR: top=0x00000001
  rx=0x00000000 buf_done=0x00000000 en_vc=0x1` (boot
  14:57:17 + stream 14:57:25), `stream=1 rdi0
  cfg0=0x802b2140 rx-mask=0x01bfb800 buf-mask=0x2
  rdi-ctrl=0x1 top-mask=0x2001`, `stream=0`, csid4
  DELTA=1, `raw 0 bytes`.
- Dimension closure: the 2ph table's SKEW_CAL section has
  exactly TWO source-named value sets (the static
  enabled values and the gate's 0x00 else-branch); both
  executed, zero movement => SKEW_CAL value dimension
  CLOSED (the only untested SKEW aspect is the session
  `mipi_flags` provenance itself, an DT/session-side
  fact not writable from the fork).
- Same-visit chain: 0150 CUTOFF -> CSID4 ISR -> stream=1
  -> 0151 SKEW0/SKEW0b -> 0128 RESET_EXIT -> stream=0.

== Controls / state ========================================
- Self-reboot (delegation 3bae3fd): boot 65 `up 0
  minute`, uptime -s 14:55:37, RTC 14:56:16 at first
  query, disk ko `13cdba8f` verified, recover re-scp'd.
- Cold-boot ov64b `-110` RACE (7th sighting: runs
  103/105/108/111) -> `/tmp/ov64b-recover.sh` ->
  `id 0x6442` at 14:56:27; imx615 `id 0x0615 fab 0xb4`
  clean; no `Unable to handle`.
- ko gate: setfmt-exit 0 `crop:(0,608)/6560x3712`.
- Rear gate (control): csid0 0 -> 11, raw 201098240 B;
  reargate md5 `5e0be0ee` (`video2` variant, 11th
  sighting).
- head-30 pitfall honored (DIRECT journalctl grep).

== Cumulative LATCH map (updated) ========================
LATCH: ... (0150 list) + **CSIPHY4 2ph SKEW_CAL
disabled-path all-0x00 set (0151)** = 19th family (all 16
cells at the weakest 0x0-vs-0 class). SKEW_CAL value
dimension CLOSED at both named sets.

== Ranked next =============================================
1. DELAY-column verbatim replay (0149 OBS #3): 0141/0146
   DEFAULT blocks re-run with `usleep_range(delay,
   delay+5)` after the `0x0094=0x07` row (209 us) +
   ENTER `0x1000=0x01` (1 us) - the last never-reproduced
   table-execution dimension from the 0149 OBS dig.
2. CSID4 0xA8 irq_set / 0x9C irq_status read-once cells
   (ver2 bank, OTA-binary-named).
3. Owner-only flash batch (0106 i2c_speed / 0111 DT
   mirror); ADR 0005 pivot candidates.

== Artifacts ===============================================
Raw outputs: 0151-run111-stream.out
3704dfc71875d978cef6bff664de123e, 0151-run111-reargate.out
5e0be0eed2c480cbfb0c037848f1750b. Patch 0151
2f414d0a93b80c484d3870d1161a2a25, series
754627e1b792e23a37fdd12db8f92792 (99 entries), build
1797256461 exit 0 (`applied: 0151` 99/99). Live
qcom-camss `13cdba8f`, imx615 `7a91d59e` (unchanged),
ov64b `e82325d0`; revert backup `qcom-camss-0150-live.ko`
4c0290c46bd33fef684d57988e010339 + chain (0148 54e9f1a0 /
0147 bdb773de / 0146 570e1e3b / 0145 b7786c9a / 0144
657a28d1 / 0143 7e2bbb1d / 0141 3d82c084 / 0140 8de77584 /
0139 bd33850e / 0138 6bb051a6 / 0137 06f8dbaf / 0136
c6ed4d96 / 0134 d8d5f150 / 0133 75b49059 / 0132 0f34f106 /
0131 6e54adc9 / 0130 83973fa4 / 0128 a4fe9798 / 0127
2eb31de2 / 0126 5147b6e5 / 0125 067d4bed / 0124 c9ab2714 /
0123 eff1b677 / 0122 514d4bfe / 0121 8e1bec8b / 0120
54250b8e / 0119 12647141 / 0118 08c1b5c7) + imx615 chain
(0141-live 7e9c998c / 0116-live 73af1bca / 0115 eceb6d44 /
0113 78b43bd3). No reboot pending.
