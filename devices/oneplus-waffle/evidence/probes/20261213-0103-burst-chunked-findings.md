# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0103 (2026-12-13, run 68, boot 18): the vendor-faithful
# <=255 B chunked burst (mode row = ONE 216 B transaction) also
# fails to commit the mode row's 0x0303 cell - it reads the
# init-block value 0x02 at all three 0093 sites - so the
# write-TRANSACTION / burst-atomicity axis is CLOSED NEGATIVE:
# the imx615 I2C front-end tolerates far fewer consecutive
# triples than the vendor's 255 B cap, and per-cell
# transactions (fap's baseline) are the only faithful form.

== Staging =============================================================
59-patch build 1797178416 ('applied: 0103' at log line 59, ko
a6e412c8, qcom-camss ad85b9d5 byte-identical); file-copy stage,
prior live kept as imx615-0102-live.ko (87676a38). Owner
reboot; the RTC was not yet re-synced at check time
(uptime -s 2026-11-05 00:59:55), so boot freshness was proven
by the disk ko md5 a6e412c8 on the loaded path + initstate
live (a reboot cannot restore an unstaged md5). Rear gate
FIRST pass exact C5 (+11/201098240 B) - no cold-boot -110
this boot. Script 0098 (139b87bd), single attempt.
Build lineage note: launch 1797178304 VOID (comment-embedded
*/ pitfall, 851fbb9).

== Result: +1/0 B with self-consistent UNFAITHFUL readbacks ====
Frames: CSID4 configure-rx identical cell (cfg0=0x00532103
cphy=0 lanes=4 assign=0x3210 phy=4), top=0x1 en_vc=0x1
rx=0x0, DELTA csid4 = 1, raw 0 B.
Readbacks: 0093 mode-write 0x0303=0x02, ctrls 0x0303=0x02,
streamed 0x0303=0x02 - all three sites agree with EACH OTHER
(no run-67 0x06->0x02 drift) but NOT with the written 2448
row, which lands a single {0x0303,0x04} (runs 64c/65/66 all
read 0x04 on per-cell builds). 0x0100=0x01 stays faithful on
the untouched single-write path; pre-stream cells normal
(inclk=19200000 rails=1 xclr=0).

== Readout: 255 is the MTK HOST cap; the sensor FIFO is smaller ==
imx615-mtk.c :675 '#define I2C_BUFFER_LEN 255 /* trans# max is
255, each 3 bytes */' describes the MTK I2C controller's
8-bit transfer-count field - a HOST-side limit - not a
measured sensor FIFO depth. The two observed sensor-side
behaviors bracket the true tolerance well below 216 B:
  run 67 (714 B): bytes clocked, values mis-parsed and
    drifting (0x06 then 0x02) - FIFO overflow mid-burst
  run 68 (255/216 B): front-end stays coherent (no drift)
    but the 0x0303 cell inside the burst never commits
    (0x02 = the value the earlier init burst left)
Either the 0x0303 triple (and everything after some smaller
internal depth) is dropped within a single START..STOP, or
multi-triple burst parsing needs an 0x0101/0x0104-style hold
(0094 A/B'ed the hold VALUES around per-cell writes, not
around burst triples). Since the vendor's effective on-bus
behavior for THIS module under THIS host cap cannot be more
atomic than 85 triples - and 85 already fails - there is no
remaining burst form that is both vendor-shaped and faithful:
the write-TRANSACTION axis is CLOSED NEGATIVE, and fap's
per-cell CCI transactions are the maximally-faithful form
this sensor parses.
Side support for 0098 again: reads tracked the sensor's real
state (0x02 = init value survived the dropped cell) - never
stale.

== Ledger state =======================================================
Closed axes now include BOTH write-transaction forms
(unbounded 0102, vendor-chunked 0103). The only un-named
mechanistic axis left: power-on/standby sequence TIMING -
order/gaps between rails, xclr, table writes and the 0x0100
release (0052 t0, 0062 t4, 0051 post-0x0100 30 ms tested
individual minima/margins, never the vendor-revealed
table->streaming gap: preview() = preview_setting();
mdelay(8) at imx615-mtk.c :2170-2172).
0104 = insert usleep_range(8000, 8500) right after the mode
table lands in imx615_start_streaming (single timing
variable).
Run-68 verdict: 0103 CLOSED NEGATIVE - burst-atomicity
mechanism refuted for both forms; 0104 (timing gap) is the
final queued axis.
