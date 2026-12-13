# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0084 (2026-12-13, boot 5 / run 54 ko fccb8c3e, NO new
# build or reboot) - C-PHY physical-layer activity differential
# between the WORKING rear CSIPHY0 and the DEAD front CSIPHY4,
# using the 0035-series cmn-status/cphy-lane-status prints that
# were already in the journal from the 0075 probe runs.
# Result: the front PHY's common status records NO triad
# activity of any kind - the most downstream-narrowed
# zero-packet evidence in the ledger.

== Method ================================================================
No A/B: pure re-reading of boot-5 journal lines emitted by the
existing 0035 diagnostic patches (in the 0001-0079 series)
during run 54's own front (12:20:15, 12:21:30) and rear
(12:20:53) stream windows. Same ko, same boot, same script
family - the cleanest differential available without a reboot.

== Front CSIPHY4 (imx615, dead: csid4 +1 / raw 0 B) =====================
enable  (12:20:15 / 12:21:30, both windows identical):
  cmn-status0:  s0=0x0 s1=0x0 s2=0x0 s3=0x0 s4=0x0 s5=0x0
  cphy-lane-status: Ln0=0x0 Ln1=0x0 Ln2=0x0
  cmn-status6-15:  s6=0x0 s7=0x0 s8=0x0 s9=0x0 s10=0x0
  cmn-status11-15: s11=0x2a s12..s15=0x0
disable (12:20:30 / 12:21:45):
  cmn-status0:  s0=0x0 s1=0x40 s2=0x0 s3=0x0 s4=0x0 s5=0x0
  cphy-lane-status: Ln0=0x0 Ln1=0x0 Ln2=0x0
  cmn-status6-15:  all 0
  cmn-status11-15: s11=0x2a

== Rear CSIPHY0 (ov64b, working: csid0 +11 / raw 201098240 B) ==========
enable  (12:20:53): IDENTICAL baseline to the front
  (s0-s5=0, Ln0-2=0, s6-10=0, s11=0x2a) - all-zero at the
  instant lanes enable, before the sensor starts SoT.
disable (12:20:56, after a full streaming window):
  cmn-status0:  s0=0x0 s1=0x0 s2=0x19 s3=0x0 s4=0x20 s5=0x3
  cphy-lane-status: Ln0=0x0 Ln1=0x0 Ln2=0x0   (also zero!)
  cmn-status6-15:  s6=0x0 s7=0x64 s8=0x0 s9=0x0 s10=0x0
  cmn-status11-15: s11=0x2a

== Differential =========================================================
              enable      disable (stream window)
status cell   front|rear  front          rear
s1            0x0 |0x0    0x40           0x0
s2            0x0 |0x0    0x0            0x19
s3            0x0 |0x0    0x0            0x0
s4            0x0 |0x0    0x0            0x20
s5            0x0 |0x0    0x0            0x3
s7            0x0 |0x0    0x0            0x64
s11           0x2a|0x2a   0x2a           0x2a  (static idiom)
cphy Ln0-2    0x0 |0x0    0x0            0x0   (static both)

The ONLY status words that ever change across a streaming
window are cmn-status0 bits (s2/s4/s5 + s3/s5 low nibbles) and
s7 - and the dead front records NONE of them. The front's lone
delta is s1=0x40 at disable.

Semantics grounded from our own tree only (no upstream
browse): the 3ph driver defines NO named bit macros for
CMN_CSI_COMMON_STATUSn(0)=0x10B0 (grep STATUS0 in
camss-csiphy-3ph-1-0.c: only the address macro :49 and the
0042/0048 diagnostic comments exist). The s1 field's bit
patterns map to the fork's OWN print family: 0x4 = 'bring-up
begun' (0041: b0=0x4 already before the hw_op call),
0x19/0x20/0x3 = per-stage progression on the rear, and the
front's 0x40 = a stage reached ONLY between the enable pass
(0x0) and the disable pass - the natural reading being the
PHY's lane-enable settling completed. That reading is a
MAPPING INFERENCE, not a named macro: 0074/0075 proved the
settle COUNTER cells (0x020c=0x35) are written, never that
hardware acknowledged settle. The meanings of individual
s2/s3/s4/s5/s7 bits are NOT defined anywhere in our tree -
named open item: decode against the vendor DT register dump /
downstream register names before drawing SoT/frame
conclusions from individual bits.

== Interpretation =======================================================
Downstream-narrowed: even with every named CSIPHY4 register
proven programmed (0071/0074/0076) and the timer tick varied
(0079), the C-PHY PHY reports zero evidence of triad activity
across two stream windows while the rear's status words light
up 3 s later on the same boot. Consistent with 'sensor never
starts SoT' (imx615 side or its triad wiring/clocks), though
'activity too brief for a sampled status word' is not yet
excluded.
Named follow-ups (ranked):
1. imx615 CCI traffic audit after STREAM_ON on this live ko:
   confirm the final mode/bridge registers were ACKed as the
   last CCI transactions (dyndbg=+p is already on imx615's
   cmdline) - rules the sensor-ACK axis in/out without a
   rebuild. **DONE same boot (see CCI audit block below):
   ACKed.**
2. Decode s2/s3/s4/s5/s7 semantics from our own register-name
   sources; re-dump at finer sample spacing if a brief-activity
   hypothesis survives. (hw_version half of this item CLOSED
   by 0085: identical 0x00000000 on every power path.)
3. Vendor-DT front triad/clock triplet mining (C6 items).

== CCI ACK audit (follow-up 1, same boot 5, live ko) =====================
Script /tmp/0084-audit.sh md5 29af4f2982eede5830c1de24877bed23
(V0 resolved msm_vfe0_video0 -> /dev/video2, SEN=imx615 3-0010;
stream wrapped in `timeout 20` - the first attempt md5
153930fb WITHOUT the timeout blocked forever, the dead link
never fills a buffer, and the outer ssh timeout truncated the
run before the journal tail printed):
Dec 13 12:39:12 kernel: imx615 3-0010: pre-stream cells:
  inclk=19200000 dovdd=1 avdd=1 dvdd=1 xclr=0
Dec 13 12:39:12 kernel: imx615 3-0010: streamed: readback
  0x0100=0x01 (ret 0) 0x0303=0x02 (ret 0)
No i2c_qcom_geni/CCI error lines in the window; raw 0 B as
usual (stream_rc via pipeline, csid counters unchanged).
=> The sensor ACKed every CCI transaction AND its own register
readback confirms STREAM_ON (0x0100=0x01) with the mode cell
(0x0303=0x02) latched, inclk measured at 19.2 MHz, all rails
reporting 1 before start. Closes the 'sensor never accepted
STREAM_ON' axis: from the I2C side the imx615 believes it is
streaming right now, while CSIPHY4's status words (above) see
no triad activity. The fault domain narrows to between the
sensor's MIPI pads and the PHY input: triad wiring/OTP lane
mapping, analog rail sequencing TIMING (presence proven,
ordering/delay not), or a register the vendor driver writes
that ours does not (vendor-DT/driver mining, C6).

== Verdict ==============================================================
OBSERVATIONAL (no A/B): closes 'CSIPHY4 enable never
completed' as an explanation (the front's only status delta,
s1=0x40 between the enable and disable passes, maps to the
lane-enable settling stage per the 0041-family reading -
inference, not a named macro) and leaves 'CSIPHY sees data,
CSID drops it' unsupported (no activity words at all). The
next axis is the sensor side: CCI ACK audit (cheap, live)
then status-bit decoding.
