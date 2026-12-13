# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0105-research (2026-12-13, zero build, zero run): re-mine
# of imx615-mtk.c + fap tree for vendor-NAMED cells still
# un-A/B'ed after 0104 (2ffc697/9ffc697 exhaustion map). Two
# missed cells found; the 0104 "fully exhausted" claim needs
# this correction.

== Cell 1: sensor I2C write address 0x20 (vendor) vs 0x10 (fap) ==
imx615-mtk.c :224 '.i2c_addr_table = {0x20, 0xff}' with the
get_imgsensor_id comment :1976-1977 'sensor have two i2c
address 0x34 & 0x20, we should detect the module used i2c
address' and :246 '.i2c_write_id = 0x20'. Every vendor
read/write (iWriteRegI2C :337, iReadRegI2C :319/:328,
iBurstWriteReg_multi :702/:743) uses i2c_write_id = 0x20.
fap binds the DT reg address: the phone enumerates
'imx615 3-0010' (0x10) - same 0x10 the probe uses to read
IMX615_REG_ID 0x0016 (:34, :1160, len 2) successfully, so
the sensor ACKs at 0x10 too. The module answers on BOTH
addresses (0x34 default + 0x20 module id per the comment);
whether the 0x0303-landing and PLL-family writes behave
identically at the vendor's chosen 0x20 has NEVER been
A/B'ed - the 0093 readback anomalies (0092 run 59 '0x0303
sticks at 0x02', 0102/0103 burst mis-parses) all happened
behind the 0x10 alias. Single ko variable: override
client->addr to 0x20 at probe (or create the i2c client at
0x20); probe ID read at 0x20 is itself the gate (if it
fails, the module's second alias is absent - a named
negative). Top 0105 candidate: it re-opens the 'writes ACK
but do not land' family from the address dimension, which
no register-value/transaction/timing probe touched.

== Cell 2: vendor i2c_speed = 1000 vs host CCI clock ==
imx615-mtk.c :228 '.i2c_speed = 1000 /* i2c read/write speed
*/', passed to iWriteRegI2C/iBurstWriteReg_multi (:704/:744)
- MTK units are kHz, i.e. ~1 MHz I2C. The fap host CCI
(i2c-qcom-genius/CCI busses 3/6) runs at the firmware/DT-
fixed 400 kHz (or 100 kHz) - never A/B'ed. Changing bus
speed is a HOST-side (qcom-camss/DT) variable, not imx615.ko
- second-priority candidate, and it would be the first
qcom-camss.ko/DT delta of the ledger (ad85b9d5 has stayed
byte-identical throughout).

== Rejected as non-transferable ==============================
:219 mipi_settle_delay_mode = 0, :2479 SensorInterruptDelayLines
= 4 'not use', :2481 SensorResetDelayCount = 5 'not use',
:2535-2621 MIPIDataLowPwr2HighSpeedSettleDelayCount = 85 for
every scenario - MTK HAL sensor-side CSI timing knobs with no
Qualcomm CSIPHY equivalent (the acb6000.isp CSIPHY/CSID
registers were proven byte-identical to vendor intent across
0087/0088/0090/0091/0097 and the configure-rx cell).
:675 I2C_BUFFER_LEN 255 = MTK host transfer-count cap (0103).

== Correction to 0104 findings =====================================
The 0104 exhaustion map enumerated register VALUES, burst
TRANSACTIONS and timing GAPS - but missed the bus ADDRESS
(0x10 vs 0x20) and bus SPEED (400k vs 1000k) dimensions,
both explicitly named in the vendor file. 'The space NAMED
in the vendor source is fully exhausted' stands only for
values/transactions/timings; address/speed were overlooked.

== Next ==========================================================
0105 = imx615 client->addr 0x10 -> 0x20 (single imx615.ko
variable, probe ID-read gate + full 0093 read-site suite +
rear gate + 0098 script as run 70). If +1/0 B at 0x20 with
faithful readbacks, the address dimension closes too; if the
0x0303 cell finally lands differently or frames flow, this
was the missing alias. i2c_speed stays a deferred host-side
candidate (needs qcom-camss/DT variable).
