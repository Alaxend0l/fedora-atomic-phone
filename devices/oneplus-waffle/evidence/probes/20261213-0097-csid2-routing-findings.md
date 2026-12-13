# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0097 (2026-12-13, run 63, boot 14): routing CSIPHY4 to
# CSID2 - the vendor KMD's exact instance (0086 :1683) - on the
# unchanged ko produced the identical configure-rx cell and the
# same +1-interrupt/0-byte result. The CSID-instance variable is
# CLOSED NEGATIVE: the wall is instance-independent.

== Staging =============================================================
No build, no reboot: the route is a RUNTIME media-controller
variable - camss_link_entities (camss.c :5002-5016) creates every
csiphyN->csidM link with mutable flags 0, and the run script's
media-ctl -l picks the active path. Same boot-14 kos as run 62
(imx615 ae712abe 56-patch tree, qcom-camss ad85b9d5). Script
/home/phone/0097-csid2-routing-cells.sh (md5 120cfdaa): only the
three media-ctl target names (csid4 -> csid2) + raw path changed
vs 0096 (hand-written header, no sed slip).

== Run 63 result: CSID2 sees nothing either ==========================
Output 20261213-0097-run63-csid2-routing.out. Rear gate FIRST on
the same boot exact C5 (+11 / 201098240 B). Front:
  DELTA csid2 = 1, DELTA csid4 = 0, raw 0 B
  CSID2 configure-rx: cfg0=0x00532103 cfg1=0x00000001 cphy=0
  lanes=4 assign=0x3210 phy=4   [identical to the CSID4 cell]
  CSID2 stream=1 rdi0 cfg0=0x802b2140 buf-mask=0x00004000
  CSID2 ISR: top=0x00000001 rx=0x00000000 (the +1 = en_vc ack,
  zero rx events - same signature)
  0093 observers unchanged (0x0303=0x02 stale read, 0x0100=0x01)
__csid_configure_rx (camss-csid-gen3.c :127) derives cfg0's
phy_sel field from phy->csiphy_id (= DT port 4), NOT from the
CSID instance - so both instances receive the byte-identical
vendor-shaped cell; only the per-instance buf-mask bit differs
(0x4000 vs 0x2). The vendor's CSID2 choice changes nothing on
fap: CSID4 AND CSID2 both see the clock-lane/standby signature.

## Readout: named-variable list EXHAUSTED, with a RE-GROUNDING ======
**CRITICAL DISCOVERY (run-63 side finding):** every run script
streams SRGGB10_1X10/3264x**1856** (media-ctl set-format +
v4l2-ctl --set-fmt-video), and supported_modes[1] (height 1856)
binds **mode_3264x1856_regs** - the 0026-era row NEVER touched by
0092/0095/0096 (all 2448-row work). Its verbatim tail (built-tree
:498+38-47): {0x0303,0x04},{0x0303,**0x02**},{0x0305,0x04},
{0x0307,**0xf9**},{0x030b..},{0x030d,**0x13**},{0x030e,**0x04**},
{0x0310,0x01}.
=> The '0093 mode-write: 0x0303=0x02' readback of runs 51-63 was
FAITHFUL all along: the last 0x0303 write of the ACTUAL streamed
row is 0x02. Hypothesis (a) 'register-specific stale READ' is
SUPERSEDED for those runs; 0058's readback-matching premise is
REHABILITATED (the read matched because the row ends 0x02). The
0x0104 hold (0094) and read sites observed a row whose values
were never the 2448 row's.
**Sensor bit-rate divergence RE-OPENED on the streamed row:**
0x030d=0x13/0x030e=0x04/0x0307=0xf9 (1856 row) vs vendor
normal_video 0x030d=0x06/0x030e=0x01/0x0307=0x24 (audit :62/:63/
:60) - the actual MIPI lane rate may miss the host's expected
716.3 Mbps (0086): exactly the +1/0 B signature, while all
host-side cells stay vendor-shaped.
Closed axes with the vendor value on fap:
  CSIPHY protocol 2ph/D-PHY (0087/0088), timer 480 MHz (0079),
  lanes=4 assign=0x3210 (0090/0091), CSID instance CSID4+CSID2
  (0097), sensor init block (0024), 2448 row both vendor flavors
  (0095 normal_video, 0096 capture_setting - but NOT streamed),
  0x0114 lanes (mainline parity), 0x0104 hold/commit (0094),
  power rails + inclk 19.2 MHz (0066/0067/0068, pre-stream
  cells), xclr (0083).
**0098 candidate (highest value, one variable): align the
STREAMED 1856 row's PLL/bit-rate cells to the vendor values**
(0x0303 final 0x04, 0x0307=0x24, 0x030d=0x06, 0x030e=0x01) -
or switch the run scripts to the already-vendor-aligned 2448
row (3264x2448 set-format, no ko change at all, cheapest A/B).
Run-63 verdict: 0097 CLOSED NEGATIVE (CSID2 routing) - and the
last named host-side divergence exhausted, forcing the streamed-
row re-grounding above.
