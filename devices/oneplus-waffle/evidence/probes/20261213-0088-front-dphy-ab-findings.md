# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0088 (2026-12-13, run 56, boot 8): the CSID-side D-PHY
# override worked MECHANICALLY (cphy cell flipped) but the front
# stayed +1/0 B - the remaining gap is the DT's 3-lane count, now
# the NAMED next variable. ko a381c766 (patch 0088 85cfad44,
# 50-patch replay, build 1797166862).

== Staging =============================================================
Patch md5 85cfad44 (commit 9010b37): hunk @@ -4709,6 +4709,26 @@
diff-generated on the 0001-0087-replayed mini-vm tree, forward
git apply --check APPLY-OK, md5 identical both sides; series
f15ac420 (50 entries).
BUILD SLIP pinned (0037/0040 class, first time under the harness):
the FIRST waffle-build --detach (epoch 1797165648) exited 0 but
stage marker read '(49 patches)' and ko stayed dd4cc426 - the
mini-vm repo mirror (not a git repo; branch unpushed to origin)
had not received the new patch+series. Rule pinned: after every
waffle-wait, verify the '(N patches)' stage marker + ko md5, never
the exit code alone; re-scp patch+series to the mini-vm repo
BEFORE waffle-build. Rebuild epoch 1797166862: marker '(50
patches)', log 'applied: 0088', ko a381c766 (997520 B, mtime
08:01 EST = 14:01 CET).
Phone: live path file-copied a381c766 (mtime 14:02), prior ko
backed up /home/phone/qcom-camss-0087-live.ko (dd4cc426),
/home/phone/qcom-camss-0088.ko md5-verified both hops; owner
reboot (boot 8 14:11) loaded it (qcom_camss in /proc/modules,
imx615 id 0x0615 + ov64b id 0x6442 probes clean). Single variable:
live imx615.ko 6c384e11, ov64b.ko e82325d0 untouched (built
copies f70ba3fd/d4d39664 differ only by build nondeterminism).

== Boot-8 fap-home check ===============================================
The 0089 repair HELD: boot 8 fsck unit inactive (not failed),
/dev/sda15 mounted rw,noatime,stripe=128 on /home, all probe
paths back at /home/phone (no /tmp fallback needed this run).

== Run 56 result: NEGATIVE for frames, POSITIVE for the mechanism =====
Output 20261213-0088-run56-front-dphy-ab.out. Rear gate FIRST same
boot: EXACT C5 - ov64b csid0 +11/201098240 B, lyt808/imx581/
imx615 +1/0 B.
Front: DELTA csid4 = 1, raw 0 B (old signature) - BUT the named
protocol cell FLIPPED exactly as designed:
  run 55 (cphy): CSID4 configure-rx: cfg0=0x01502102 cphy=1 lanes=3 assign=0x210
  run 56 (dphy): CSID4 configure-rx: cfg0=0x00502102 cphy=0 lanes=3 assign=0x210
  cfg0 bit 24 (0x01000000) = the C-PHY select field - cleared.
  'CSIPHY HW Version = 0x00' (2ph ops from 0087, still in series)
  and the b0=0xff 3ph-window reads persist unchanged.
The remaining gap, NAMED: lanes=3 assign=0x210, not the vendor's
4-lane assign=0x3210 (lane_enable 0xd5). Cause: our fap DT front
endpoint declares 3 data lanes - it was authored for C-PHY, where
camss.c's own check (is_cphy && num_data != 3 -> -EINVAL, :4716)
mandates exactly 3. 0088 bypassed the check but could not add a
lane the DT never named. mipi_csi2->num_data_lanes/data_lanes come
from the same endpoint parse; the vendor drives imx615 with 4 data
lanes at 716.3 Mbps (0086 CAM_START_PHYDEV line).

== Next named variables (keep separate) ================================
1. Lane count for port 4: ko-only candidate 0090 - in the same
   parse, for csiphy_id == 4 also force num_data = 4 and data
   lane positions 0,1,2,3 (mipi_csi2->data_lanes) so
   csid_get_lane_assign() yields 0x3210; alternative is an OWNER
   DTB reflash with data-lanes = <0 1 2 3> on the front endpoint
   (ko path preferred, no flash).
2. imx615 sensor-side 0x0303=0x02 (2-lane readback) vs DT 3 vs
   vendor 4: lane-count coherence across ko+DT+sensor stays a
   SEPARATE variable, re-check after (1).
3. Vendor CSID2 routing (we use CSID4): still deferred.

== Verdict ==============================================================
0088 NEGATIVE for frames (+1/0 B) but the 0087-named gap is CLOSED
mechanically: CSID4 now decodes D-PHY (cphy=0, cfg0 bit24 cleared)
with 0087's 2ph hw_ops in play. The front wall moved to the DT's
3-lane endpoint: 0x210 != vendor 0x3210. 0090 queued (ko-only
lane-count override for port 4). Rear gate exact C5; boot-8
fap-home fsck-clean confirms the 0089 repair.
