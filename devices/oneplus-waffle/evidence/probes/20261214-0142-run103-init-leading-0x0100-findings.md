# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0142 run 103 (2026-12-14, boot 57): sensor-side
# imx615 leading-init-standby A/B - NEGATIVE. The one
# table cell the 0142 re-audit (4f01949) found never
# written by any probe - the vendor imx615_init_setting
# LEADING `0x0100,0x00` standby pair (mtk :752) prepended
# as imx615_init_regs[0] - lands with the 0057 readback
# `streamed: readback 0x0100=0x01 (ret 0)` ACK intact
# and CSID4 keeping the identical starvation signature
# (one reset-done `+1`, rx=0, buf_done=0, raw 0 B).
# The sensor-side table-parity dimension is now CLOSED
# verbatim on every cell.

== Verdict =================================================
NEGATIVE (single I2C write variable, ko-swap only):
- WRITE LANDED: ko `7a91d59e` (build 1797250514,
  `applied: 0142` line 91/91) = 0141 tree + one pair;
  the existing 0057 site prints `imx615 3-0010:
  streamed: readback 0x0100=0x01 (ret 0)
  0x0303=0x02 (ret 0)` at 13:18:22 - the sensor reaches
  stream-on exactly as before, so the leading standby
  cell was accepted in the I2C flow.
- SIGNATURE UNCHANGED: `CSID4 ISR: top=0x00000001
  rx=0x00000000 buf_done=0x00000000 en_vc=0x1` (boot
  13:18:13 + stream 13:18:21), `stream=1 rdi0
  cfg0=0x802b2140 rx-mask=0x01bfb800 buf-mask=0x2
  rdi-ctrl=0x1 top-mask=0x2001`, `stream=0` teardown,
  csid4 BEFORE=1 AFTER=2 DELTA=1, `raw 0 bytes`.
- SENSOR-SIDE TABLE DIMENSION CLOSED: with 0142 the
  fork's imx615 tables are now verbatim-equal to the
  vendor MTK source on EVERY cell (init 239/239,
  1856 = normal_video + 0070 + duplicates, 2448 =
  preview), modulo the ledger's A/B value deltas -
  no untested transcription delta remains on this side.

== Re-audit recap (0142 PREP 4f01949) ======================
Ordered-pair diffs of replay tip vs recovered vendor
copy (md5 8f020d7b, committed as
evidence/sources/imx615-mtk-mt6893-development-
8f020d7b.c): init 238-vs-239 delta = leading 0x0100=0
only (all shared pairs values+order verbatim); 1856/
2448 rows = normal_video/preview address-sets equal,
value deltas all ledger-covered (0020/0058 0x0303,
0070 0x0305/0x0310, 0113 width, 0114 0x0114, 0115
0x3246/47, 0022/0025 clock family); vendor
streaming_control (:661-670) bare 0x0100, open()
(:2034) init-once - ordering already A/B-ed (0051
30 ms, 0104 8 ms, both NEG).

== Run discipline ==========================================
- Self-reboot (delegation): `sudo reboot` 13:16 ->
  boot 57 `up 0 minute`, uptime -s 13:16:34, RTC
  synced 13:17:13 at first query, disk ko `7a91d59e`
  verified post-boot.
- Cold-boot ov64b `-110` race FIRED (pitfall 10,
  4th sighting): `Error reading reg 0x300b: -110` at
  13:16:23 -> re-scp'd + ran `/tmp/ov64b-recover.sh`
  -> `OmniVision OV64B identified (id 0x6442)` at
  13:17:24 - recovery procedure holds.
- imx615 cold id `0x0615 fab 0xb4`; no `Unable to
  handle`.
- ko gate: setfmt-exit 0, `crop:(0,608)/6560x3712`
  3280x1856 SRGGB10_1X10 first try.
- Rear gate (control): ov64b 6-0010 csid0 0 -> 11,
  raw 201098240 bytes, `V0=[/dev/video2]` - reargate
  md5 `5e0be0ee` BYTE-IDENTICAL to the runs 98-101
  streak (5th identical occurrence; run 102 was the
  known `video0` variant `16f5b5cc`).
- head-30 pitfall honored: 0057/0141/RESET_EXIT
  confirmed by DIRECT `journalctl -b 0 | grep`.

== Ranked next =============================================
Sensor-side tables CLOSED (0142) + CSIPHY named-cell
space CLOSED (0140) + settle CLOSED (0138) + wrapper
CLOSED (0132/3bae3fd). Remaining ranked dimensions:
1. Techpack lane-1..3 sibling cells 0x0494/0x04A0/
   0x0490/0x0498, 0x0894..., 0x0C94... (same rows at
   stride 0x400; lane-0 + clock-block parity proven -
   completion cells, low expected value).
2. CSID-side gen3 refinement: 0131b 0xA4=0xFFFFFFF
   clear-all recorded; a CSID4-only 0xA4 write-all-
   clear A/B remains unexecuted at the CSID block.
3. Owner-only flash batch: 0106 host i2c_speed /
   0111 link-freq DT mirror; black-console fb0.
4. Pivot track (ADR 0005): C6 auto-rotation via
   qcom,qmi-sensors; Waydroid 0081 re-test on next
   mainline OTA.

== Artifacts ===============================================
Raw outputs: 0142-run103-stream.out
97262bf6b8f05d97ce81f81fa81521eb, 0142-run103-reargate.out
5e0be0eed2c480cbfb0c037848f1750b (identical to the
98-101 streak). Patch 0142 c285173439d4f1e85af482bd9f45
0eea, series 6e70169d102806c3646acc044bc88e53 (91
entries), build 1797250514 exit 0 (applied: 0142 line
91/91). Live imx615 `7a91d59e`, qcom-camss `3d82c084`
(unchanged), ov64b `e82325d0`; revert backup
`imx615-0141-live.ko` 7e9c998ca69db64ae052a67d79a10ca0
+ imx615 chain (0116-live 73af1bca / 0115 eceb6d44 /
0113 78b43bd3); qcom-camss chain head qcom-camss-
0140-live 8de77584 unchanged. No reboot pending.
