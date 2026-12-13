# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0099 (2026-12-13, run 65, boot 15): the LAST untested
# sensor mode-row flavor - the vendor-normal_video-aligned 2448
# row (0094 ko 8ec4b2cd, 0095: value-for-value == vendor
# imx615_normal_video_setting) streamed at 3264x2448 over CSID4 -
# also gives DELTA csid4 = 1 / raw 0 B. The sensor MODE-ROW axis
# is now CLOSED across all three vendor row flavors x both CSIDs.

== Staging =============================================================
Zero new build: file-copy swap of the backed-up
/home/phone/imx615-0094-live.ko (8ec4b2cd, 55-patch) onto the
live path; prior live saved as imx615-0098-live.ko (ae712abe).
Boot verification per the run-61 pitfall: uptime -s 16:28:53 >
~16:25 staging; disk md5 8ec4b2cd; initstate live.
qcom-camss.ko ad85b9d5 + ov64b.ko e82325d0 byte-identical.
Rear gate FIRST this boot: exact C5 (+11 / 201098240 B).
Script /home/phone/0098-stream-2448-row-cells.sh (139b87bd),
single attempt (clean boot -> no csiphy4 cross-link EBUSY).

== The complete row-coverage matrix (all +1/0 B) ======================
  1856 row, 0026-era tail (0x0303 final 0x02, 0x0307=0xf9,
    0x030d=0x13, 0x030e=0x04) x CSID4: runs 51-61
  1856 row x CSID2: run 63
  2448 capture_setting family (0x0307=0xf1 0x030d=0x0d
    0x030e=0x02, frame 0x0340/41=0x09FE, 0x0303=0x04) x CSID4:
    run 64 (first real stream of the 0096 row)
  2448 normal_video (0x0303=0x04 0x0305=0x04 0x0307=0x24
    0x030d=0x06 0x030e=0x01 0x0310=0x01, 0095-proven
    vendor-identical) x CSID4: run 65 <- this probe
Readback consistency across the matrix proves 0098's conclusion:
0x0303 reads match the STREAMED row's last write every time -
no stale-read anomaly anywhere.

== Readout: what the sensor side can still be ==========================
Mode-table axis CLOSED (both 2448 vendor rows + the 1856 row on
both CSIDs). Closed named variables now include: CSIPHY protocol
2ph/D-PHY (0087/0088), timer 480 MHz (0079), lanes=4
assign=0x3210 (0090/0091), CSID instance CSID4+CSID2 (0097),
sensor init block (0024), ALL mode-row flavors (0099), 0x0114
lanes (mainline parity), 0x0104 hold/commit (0094), power rails
+ inclk 19.2 MHz (0066/0067/0068), xclr value (0083).
Remaining un-named space, in estimated value order:
1. (c') WRITE SEQUENCING: the vendor's iBurstWriteReg_multi
   (imx615-mtk.c :673) commits register groups in single I2C
   transactions; fap's imx615_write_regs issues per-register CCI
   writes. A PLL family written one-by-one may latch intermediate
   states (0x0305/0x0307/0x030d/0x030e re-locking between
   writes). 0100 candidate: batched bulk i2c writes of the mode
   table tail (single imx615.ko variable).
2. Power-on / standby SEQUENCE TIMING: order and delays of
   xclr (0x0100 toggle), rail enable, 0x0100 standby release
   around table writes (0083 tested the VALUE, not the ordering;
   0094 the hold, not the gaps).
3. Init-block cell-level re-grounding vs the vendor init list
   (0024 covered the block wholesale; a cell-by-cell diff of the
   CURRENT tree's init array vs imx615-mtk.c :999-:1171 has
   never been re-audited post-0096, per the 0095 patch-generation
   pitfall).
Run-65 verdict: 0099 CLOSED NEGATIVE - normal_video-2448 x CSID4
= +1/0 B completes the mode-row coverage matrix; the mode-table
axis is CLOSED and the next probes must move to write-sequencing
(0100) or timing.
