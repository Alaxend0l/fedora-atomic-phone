# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0086 (2026-12-13, slot A / LineageOS, owner-performed slot
# flip): the phone's OWN vendor KMD, streaming, says the front
# imx615 runs on CSIPHY4 as **D-PHY** - while our fap SoC table
# hard-wires every SM8650 CSIPHY to the 3ph (C-PHY) ops. THE
# single largest named premise-check in the ledger; no fap-side
# change yet.

== Method ================================================================
adb root + /data/local/tmp/0086-slotA-front-capture.sh (md5
d506239b, committed c801b52). Phases run: logs, cells (during
front preview), irqs. Reads only; no Android writes; slot flip
and flip-back are the owner's actions.
Outputs: 20261213-0086-slotA-{a-logs,a-dmesg-full,b-cells-streaming,d-irqs}.out

== cells phase: VOID (named limitation) ==================================
Every devmem cell printed empty (`ctrl0=0x`, `s0=0x`...):
CONFIG_STRICT_DEVMEM blocks /dev/mem reads of 0xacec000/0xace4000
on the vendor kernel, even as root. The register-readback
comparison must come from vendor dmesg/logcat instead (below) -
which turned out to be far more valuable anyway.

== THE FINDING: vendor runtime PHY/CSID/Type mapping ====================
From 20261213-0086-slotA-a-dmesg-full.out (boot-time init
sequence, 84-87 s, verbatim):
  CAM-SENSOR: CAM_ACQUIRE_DEV Success for **lyt808**
    sensor_id:0x9186 slave_addr:0x34
  CAM-CSIPHY: CAM_ACQUIRE_DEV: **1** Type: **CPHY**
  CAM-CSIPHY: cam_csiphy_update_lane_selection: lane_reg_addr:
    0x1014, lane_assign: **0x210**, lane_enable: **0x2a**
  CAM-CSIPHY: CAM_START_PHYDEV: 1, **CSID:2**, Type: CPHY,
    Datarate: **5514966666**, Settletime: **7000000000**
  (then STOP/RELEASE lyt808)
  CAM-SENSOR: Setup for Main Camera with csiphy index: **4**
  CAM-SENSOR: CAM_ACQUIRE_DEV Success for **imx615**
    sensor_id:0x615 slave_addr:0x20
  CAM-CSIPHY: CAM_ACQUIRE_DEV: **4** Type: **DPHY**
  CAM-CSIPHY: lane_assign: **0x3210**, lane_enable: **0xd5**
  CAM-CSIPHY: CAM_START_PHYDEV: 4, **CSID:2**, Type: **DPHY**,
    Datarate: **716300000**, Settletime: **5600000000**
  CAM-SENSOR: CAM_START_DEV Success for imx615 ... num_batched_frames:1

=> The same physical phone's closed-source stack drives the
   front imx615 (sensor_id 0x615, i2c 0x20 = our 3-0010 chip) on
   CSIPHY4 as **D-PHY**, 4 lanes (assign 0x3210, enable 0xd5),
   Datarate 716.3 Mbps, routed to **CSID2** - NOT C-PHY on
   CSIPHY4/CSID4.
=> The vendor's C-PHY session visible here is **lyt808 on
   CSIPHY1** (assign 0x210/enable 0x2a - the SAME cell values
   our front prints, which is exactly why our C-PHY idiom looked
   self-consistent).
=> Cross-check vs the decompiled slot-A DT (0085): cam-sensor0
   sd-index 1 (lyt808), cam-sensor1 sd-index 2, cam-sensor2
   sd-index 0, cam-sensor3 sd-index 4 (imx615). The DT index
   agrees with the runtime; only the PHY *type* was missing
   from the DT (downstream passes Type per acquire call).

== Our side (grounded in the replayed tree) =============================
camss.c :3321 `csiphy_res_sm8650[]` lists six instances
(:3335/:3352/:3369/:3386/:3403/:3420) and **every one** carries
`.hw_ops = &csiphy_ops_3ph_1_0` (C-PHY driver). There is NO
2ph entry for SM8650 anywhere in the table (grep csiphy_ops_2ph
hits only older SoCs' tables :54/:71/:180/:199). Our DT's front
endpoint already says `data-lanes = <0 1 2 3>` (4 lanes -
D-PHY style!) yet the 3ph ops interpret them as triads
(0268..0214/0x2a/0x210, link_freq 840 MHz C-PHY).
Corroborating oddity already pinned: the 0048 site lines read
`b0=0xff` on CSIPHY4 vs `b0=0x0` on CSIPHY0/1/2 - a 3ph
status-register offset NOT IMPLEMENTED on a 2ph block reads
0xff, matching the vendor type split.

== Interpretation (bounded) =============================================
The front zero-packet wall (runs 49-54, patches 0071-0079) has
a NEW leading explanation that subsumes the closed register
axis: **protocol mismatch** - our driver pokes C-PHY (3ph)
register semantics into a D-PHY (2ph) instance; the sensor
emits D-PHY SoT/HS data the C-PHY-configured PHY never
decodes, and our 3ph status reads (0x10B0 family) are the
wrong register window on that block (0xff tell). None of the
0071-0079 A/B results are invalidated as measurements of what
OUR configuration does; they just weren't testing the right
protocol.
Second named divergence (defer, one variable at a time): the
vendor routes BOTH sessions to **CSID2**, while we use
CSID4 (front) / CSID0 (rear). Do not change both at once.

== Next A/B (named, cheap) ==============================================
Patch 0087 candidate: ko-only single variable - in
csiphy_res_sm8650[4] set `.hw_ops = &csiphy_ops_2ph_1_0`
(D-PHY driver already in the tree) and let imx615's existing
4-lane endpoint (data-lanes 0 1 2 3, link-frequencies cell
0x1b1ebfc0) drive D-PHY timing; re-read the 0075 cells
(2ph offsets) + rx/buf_done + raw. Expected signature if the
premise holds: non-zero CSID4 packet words / frames.
CSID2 routing stays CSID4 for this run (single variable).

== Verdict ==============================================================
OBSERVATIONAL (vendor side, no fap change): the D20-scope-
cleared vendor stack on this very phone CONTRADICTS the
'front imx615 is C-PHY' premise for CSIPHY4 and supplies the
exact D-PHY parameter set (assign 0x3210, enable 0xd5,
Datarate 716.3 Mbps, Settletime 5600000000 ps). Highest-value
named root-cause candidate to date; 0087 queued. cells phase
VOID under STRICT_DEVMEM; irqs table captured (csid2 active).
