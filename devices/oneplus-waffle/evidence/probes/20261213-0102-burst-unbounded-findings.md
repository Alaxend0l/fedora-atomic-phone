# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0102 (2026-12-13, run 67, boot 17): ONE unbounded I2C
# burst per table (714 B for init) gives +1/0 B AND breaks
# readback fidelity - the vendor's 255 B chunk cap is a SENSOR
# hardware limit; the transaction-atomicity axis stays OPEN
# until the vendor-faithful chunked form is A/B'ed (0103).

== Staging =============================================================
58-patch build 1797177833 ('applied: 0102' at log line 58, ko
87676a38, qcom-camss ad85b9d5 byte-identical); file-copy stage,
prior live kept as imx615-0101-live.ko (00a816be). Owner
reboot; boot 17 verified (uptime -s 17:05:30, disk md5
87676a38, initstate live).
Cold-boot ov64b -110 recurred (first gate +1/0 B): pinned
bind-only recovery 'echo 6-0010 > /sys/bus/i2c/drivers/ov64b/bind'
re-probed 'OmniVision OV64B identified (id 0x6442)', then the
second gate pass was exact C5 (+11/201098240 B) BEFORE the
front run - recovery rule re-confirmed, no reboot/flash.

== Result: +1/0 B plus a NEW readback-fidelity anomaly ==========
Frames: CSID4 configure-rx identical cell, top=0x1 en_vc=0x1
rx=0x0, DELTA csid4 = 1, raw 0 B.
Readbacks (first disagreement in the ledger):
  0093 mode-write: 0x0303=0x06   [row writes single {0x0303,0x04}]
  0093 ctrls:      0x0303=0x06
  streamed: 0x0100=0x02          [imx615_write_reg sent 0x01, untouched path]
  streamed: 0x0303=0x02          [differs from the two earlier sites!]
i2c_master_send returned len*3 (no -EIO), so the sensor ACKed
the 714 B single-START/single-STOP stream, yet values landed
shifted/partial and drifted between read sites (0x06 -> 0x02).
The I2C core issued no error because every byte was clocked
into the sensor's input FIFO; the imx615 front-end evidently
has a finite FIFO and mis-parses triples beyond it.

== Readout: the vendor 255 B cap is HARDWARE, not style =========
imx615-mtk.c :675 '#define I2C_BUFFER_LEN 255 /* trans# max is
255, each 3 bytes */' with the chunk loop :697-701
('(I2C_BUFFER_LEN - tosend) < 3 || IDX == len ->
iBurstWriteReg_multi(...)') now reads as a SENSOR constraint:
at most 85 triples per transaction. 0102's unbounded form is
NOT the vendor behavior, so its +1/0 B does NOT close the
write-transaction axis - it refines it:
0103 = vendor-faithful chunking (same triples, split at 255 B:
init 238 cells -> 255+255+204 B, 3 transactions; mode row 72
pairs -> one 216 B burst, itself atomic). If 0103 keeps
faithful readbacks (0x0303=0x04 at all sites) and still gives
+1/0 B, the transaction-atomicity axis closes and only
power-on/standby TIMING remains.
Side evidence FOR 0098's model: the read sites faithfully
reflect the sensor's REAL post-burst state (0x06/0x02 garbage)
rather than the driver's intent - reads were never stale.
Run-67 verdict: 0102 CLOSED NEGATIVE-INFORMATIVE (unbounded
burst mis-applies cells; axis stays open pending 0103's
chunked form).
