# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0107 (2026-12-13, run 71, boot 22): the first
# power-ORDER permutation tested - inclk enabled BEFORE
# XCLR assert - yields the byte-identical CSID4 signature:
# NEGATIVE. The window of reset asserted across an MCLK
# enable is not the missing cell.

== Staging =============================================================
62-patch build 1797181054 ('applied: 0107' at log line 62,
ko d7b1b600, qcom-camss ad85b9d5 byte-identical); series
0001-0104+0106+0107 (0105 stays dropped, so everything
except the one order hunk equals the 0104 baseline 3357502b;
0x0303=0x02 readbacks are the inherited 0103 chunked-burst
artifact, identical to run 69). Owner reboot; boot 22
verified (disk md5 d7b1b600, initstate live, ID 0x0615 fab
0xb4; RTC 2026-11-05 pre-sync per known pitfall).

== Gate ================================================================
Rear ov64b exact C5 first (+11 / 201098240 B, no cold-boot
-110 this boot), then 0098 script (139b87bd).

== Result =============================================================
DELTA csid4 = 1 (ISR 'en_vc=0x1', rx=0x00000000,
rdi0-status 0x00000000), raw 0 bytes; configure-rx cell
'cfg0=0x00532103 cphy=0 lanes=4 assign=0x3210 phy=4' and
CSIPHY4 enable sites identical to runs 49-69. 'pre-stream
cells: inclk=19200000 dovdd=1 avdd=1 dvdd=1 xclr=0' shows
the swapped sequence reached stream-on with all rails and
the MCLK up before reset release (as intended).

Readout: fap's original order (rails -> XCLR ASSERT ->
inclk -> t0 -> release -> t4) and the swapped order
(rails -> inclk -> XCLR ASSERT -> t0 -> release -> t4) are
indistinguishable to the sensor: by stream time both leave
XCLR low with rails and MCLK stable, and the t4=100 ms boot
gap swallows any difference in the assert-vs-clock ordering.
The specific hypothesis ruled out: 'reset asserted across
the MCLK enable edge confuses the sensor's boot latching'.

== Order-space accounting =============================================
Order permutations probed: 0107 (inclk before XCLR-assert)
NEGATIVE. Still unprobed in the unnamed order family:
- XCLR ASSERT before regulator_bulk_enable (reset low
  during rail ramp - tests brownout/latch behavior),
- XCLR release BEFORE inclk enable (clock after boot),
- rail ORDER within the bulk set (avdd/dovdd/dvdd sequence;
  regulator_bulk keeps DT-list order - MTK HAL enables
  main then backup power id separately, an order hint from
  the closed HAL's two-id signature).
Each is one stageable imx615.ko variable, but none is
anchored in a vendor constant - the MTK cam_custom_power_on
sequence lives in closed HAL code, so all are educated
guesses. The 0105 hot-reload -5 pitfall (fast
power_off->power_on violating a minimum power-down time)
remains the only positive evidence that ORDER/GAP at the
power interface matters to this module.

== Ledger state =======================================================
Closed axes now: values (0101), mode rows (0092-0099),
transactions (0102/0103), vendor-anchored gaps
(0051/0052/0062/0104), bus address (0105 named negative),
host i2c_speed (0106 BUILT/BLOCKED-STAGING: CONFIG=y, needs
owner Image flash), first order permutation (0107).
Remaining stageable sensor-side space: the two other order
permutations above; remaining host-side space: flash-gated
(0106). Next decision: continue permutations (0108 = XCLR
assert before rails, or rail-internal order) or declare the
sensor-side search closed and pivot (Waydroid 0081,
qcom,qmi-sensors, C6).
