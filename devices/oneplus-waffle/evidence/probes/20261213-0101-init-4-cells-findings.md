# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0101 (2026-12-13, run 66, boot 16): the 4 vendor-aligned
# init-block cells (0x3C7E=0x02 0x3C7F=0x09 0x3C17=0x00
# 0x9004=0x15, from the 0100 current-tree audit) give the
# identical +1/0 B signature - the init-block CONTENT axis is
# CLOSED and every named register-level axis on BOTH sides is
# now exhausted.

== Staging =============================================================
57-patch build 1797176591: log carries 'applied: 0101-media-
imx615-init-4-cells-A-B.patch' (57 applied: lines), imx615.ko
md5 00a816be; qcom-camss.ko ad85b9d5 byte-identical across the
whole ledger (single-variable proof). File-copy stage + owner
reboot; boot verified (uptime -s 16:57:40, disk md5 00a816be,
initstate live); rear gate FIRST exact C5 (+11/201098240 B).
Script 0098 (139b87bd), clean single attempt.
The earlier launch 1797176458 is VOID for 0101: the mini-vm
rsync mirror lagged the series commit, the replay applied 56/57
with no error line and exit 0, ko md5 stayed ae712abe. New
pitfall: always rsync kernels/qcom-sm8650/patches/ to the
mirror before waffle-build and grep the log for the new
'applied:' line.

== Result =============================================================
CSID4 configure-rx byte-identical cell (cfg0=0x00532103
cphy=0 lanes=4 assign=0x3210 phy=4), CSID4 ISR top=0x1 en_vc=0x1
rx=0x0, DELTA csid4 = 1, raw 0 B; all 0093 read sites normal
(0x0303=0x04, 0x0100=0x01, inclk=19200000). The 0x9004
group/commit-family value 0x1F->0x15 and the 0x3C7E/0x3C7F
'register version' pair and 0x3C17 signaling bit do NOT unlock
frames.

== Ledger state: named-variable space EXHAUSTED ========================
Closed register-value axes (vendor value on fap, still +1/0 B):
  host: CSIPHY protocol (0087/0088), timer 480 MHz (0079),
    lanes/assign (0090/0091), CSID instance CSID4+CSID2 (0097)
  sensor: init block CONTENT - all 4 audit-found cells (0101)
    plus the 0024 wholesale block; mode rows 1856 + BOTH 2448
    vendor flavors x both CSIDs (0092/0095/0096/0098/0099);
    0x0114 lanes, 0x0303 divider (0092), 0x0104 hold (0094),
    0x0100 xclr value (0083), rails + inclk 19.2 MHz
    (0066/0067/0068)
Remaining UN-NAMED space (only two mechanistic axes left):
1. WRITE SEQUENCING (c'): vendor iBurstWriteReg_multi
   (imx615-mtk.c :673) commits multi-register groups in ONE I2C
   transaction; fap writes each cell separately via CCI. The
   0100 audit even flagged 0x9004 (group/commit family) as a
   suspect, and 0101's value A/B says the VALUE isn't it - the
   TRANSACTION WRAPPING may be. 0102 candidate: batched bulk
   i2c_rdwr-style writes of the init/mode tables (imx615.ko
   variable).
2. POWER-ON/STANDBY TIMING: order and inter-write delays around
   rail enable, xclr, table write, 0x0100 release (0083 value,
   0094 hold - neither touched gaps/order).
Also unexplored non-register ground: the sensor's 0x0136/0x0137
external-clock cells are already vendor-matched; DT-side
clocks/rates live in qcom-camss/DT (host side) and stayed
byte-identical.
Run-66 verdict: 0101 CLOSED NEGATIVE - init-block content axis
CLOSED; 0102 (batched burst writes) is the top remaining
candidate, then power-on timing.
