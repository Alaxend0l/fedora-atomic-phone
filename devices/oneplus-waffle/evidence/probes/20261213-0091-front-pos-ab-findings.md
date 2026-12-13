# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0091 (2026-12-13, run 58, boot 10): the CSID4 configure-rx
# cell now matches the vendor's EXACT shape (cphy=0 lanes=4
# assign=0x3210, 0086 ground truth) - yet the front stream is
# still +1 irq / 0 B. The host-side protocol+lane hypothesis is
# EXHAUSTED; the next named wall is the imx615 sensor's own
# 2-lane programming (0x0303=0x02).

== Staging =============================================================
Patch 0091 md5 c52c3e9e (commit d7087a2): single hunk
@@ -4771,7 +4771,16 @@ replacing
'lncfg->data[i].pos = mipi_csi2->data_lanes[i] - lane_base' with
'lncfg->data[i].pos = lane - lane_base' (the already-computed
lane: forced i for port 4, DT value for ports 0..3). Series 52
entries cfbc4ece; patch+series re-scp'd to the mini-vm repo
BEFORE build (0088 slip rule held); build 1797168703 stage
marker '(52 patches)' + 'applied: 0090' + 'applied: 0091'
verified in the log; ko ad85b9d5. Owner reboot -> boot 10
14:38:12, qcom_camss loaded (ad85b9d5 on the live path).
Backups: /home/phone/qcom-camss-0090-live.ko (079ed1c6),
/home/phone/qcom-camss-0088-live.ko (a381c766); sensor kos
imx615.ko 6c384e11, ov64b.ko e82325d0 untouched.

== Boot-10 ov64b cold-boot pitfall (re-check order pinned) ============
journalctl -b: 'ov64b 6-0010: Error reading reg 0x300b: -110' /
'failed to find sensor: -110' / 'probe with driver ov64b failed
with error -110' - the known cold-boot I2C timeout. First rear
gate then read ov64b delta 1 / 0 B (sensor absent). The recorded
recovery 'echo 6-0010 > …/ov64b/{unbind,bind}' FAILED this boot:
with the probe failed there is NO 6-0010 node under the driver
dir (only bind/module/uevent/unbind), so unbind returned
'write error: No such device' and the [0-9]+-0010 scan found
nothing. **Correct sequence verified: check
'journalctl -b | grep ov64b.*identified' first; if absent,
'echo 6-0010 > /sys/bus/i2c/drivers/ov64b/bind' directly (bind
alone re-probes; no unbind needed) -> 'OmniVision OV64B
identified (id 0x6442)' at 14:40:12.** Second rear gate: EXACT
C5 (csid0 1 -> 12, delta 11, raw 201098240 B; lyt808/imx581/
imx615 +1/0 B).

== Run 58 result: the cell is COMPLETE, frames are not ================
Output 20261213-0091-run58-front-pos-ab.out. Front imx615
3-0010 (bus numbers shift per boot; scripts resolve names
dynamically):
  CSID4 configure-rx: cfg0=0x00532103 cfg1=0x00000001
                      cphy=0 lanes=4 assign=0x3210 phy=4
Cell progression across the three A/B probes (single variable
each):
  run 55 (0087, ko dd4cc426): cphy=1 lanes=3 assign=0x210  cfg0=0x01502102
  run 56 (0088, ko a381c766): cphy=0 lanes=3 assign=0x210  cfg0=0x00502102
  run 57 (0090, ko 079ed1c6): cphy=0 lanes=4 assign=0x210  cfg0=0x00502103
  run 58 (0091, ko ad85b9d5): cphy=0 lanes=4 assign=0x3210 cfg0=0x00532103  <- all three cells vendor-shaped
0086 slot-A vendor ground truth: 'Type: DPHY', 4 data lanes,
lane_assign 0x3210, lane_enable 0xd5, 716.3 Mbps on CSIPHY4.
CSIPHY side unchanged: 'CSIPHY HW Version = 0x00' (0087 2ph
ops), timer 480 MHz (0079). CSID4 ISR during the window:
'top=0x00000001 rx=0x00000000 buf_done=0x00000000' (only the
reset bit), rdi0-status 0x00000000 -> DELTA csid4=1, raw 0 B.

== What this falsifies and what remains ===============================
The host-side premise from 0086 ('the fap stack decodes C-PHY
where the vendor streams D-PHY, and names 3 lanes where the
vendor names 4') is now TESTED TO COMPLETION: every named CSID4
cell equals the vendor's, and the signature is unchanged. The
remaining live divergence, visible in the same journal window,
is the SENSOR: 'imx615 3-0010: streamed: readback 0x0100=0x01
(ret 0) 0x0303=0x02 (ret 0)' - the fap imx615 driver programs
the Sony 0x0303 CSI-2 lane-count register as 0x02 (2 data
lanes) while CSID4 now receives with 4. A sensor emitting on 2
lanes into a 4-lane-configure host explains a silent rx=0 just
as well as the old protocol mismatch did - and it is the next
SINGLE variable. Vendor CAMX register ground truth for imx615
mode rows is saved at /tmp/opencode/0086-vendor-blobs/
(imx615_3.pb md5 4e8951fe); 0092 should diff 0x0303 (and the
lane-related regs) against the fap driver's mode table before
touching anything. CSID2 routing (vendor streams this sensor on
CSID2, fap on CSID4) stays a SEPARATE named variable.

== Vendor DT corroboration of the sensor-side 4-lane fact ======
/tmp/opencode/vendor-dt-full/fap-full.dts :2079 (slot-A live DT
rendering, 0086): camera@10 'compatible = "sony,imx615"' with
endpoint 'data-lanes = <0x00 0x01 0x02 0x03>' (4 data lanes,
positions 0,1,2,3) and 'link-frequencies = <0x1b1ebfc0>'
(722,144,320 Hz) - the vendor's own sensor node declares 4
lanes, consistent with the 0086 KMD dmesg (lane_assign 0x3210,
lane_enable 0xd5) and against the fap imx615 driver's
0x0303=0x02 readback. (The qsh_camera_imx615_3.json sidecar
carries only bus/power/GPIO/misc params - bus_instance 10,
csid_phy_sel 1, reset gpio 28, aux gpio 29 - no mode-register
rows; the register table stays in the .pb.)

== Verdict =============================================================
0091 POSITIVE as a mechanism (assign 0x210 -> 0x3210, the last
missing lane nibble) and NEGATIVE for frames (+1/0 B). The
protocol-mismatch root cause from 0086 is now narrowed: with
the CSID4 cell fully vendor-shaped, the front wall is the
imx615 sensor's 2-lane programming (0x0303=0x02) - the next
probe, grounded in the vendor blob.
