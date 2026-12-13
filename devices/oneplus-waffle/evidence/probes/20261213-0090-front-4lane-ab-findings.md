# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0090 (2026-12-13, run 57, boot 9): the 4-lane forcing grew
# the CSID lane_cnt cell but NOT assign - the exact one-line reason
# is NAMED from the patched source and fixed by 0091. ko 079ed1c6
# (patch b180b068, 51-patch replay, build 1797168137).

== Staging =============================================================
Patch 0090 md5 b180b068 (commit 7fa14a8): 2 hunks diff-generated
against a deterministic 0087+0088-replayed base (see 0090 commit
for the diff-generation pitfall: the _data/linux-waffle artifact's
' M' state resets to HEAD on 'git checkout -- file' and a plain
git diff re-folds earlier patches; git diff --no-index a/x b/x
prefixes a/a/ b/b/ - normalize headers). Series 51 entries
89553da2; patch+series re-scp'd to the mini-vm repo BEFORE build
(0088 slip rule held); build 1797168137 marker '(51 patches)',
applied: 0090; ko 079ed1c6; owner reboot -> boot 9 14:26:46 with
qcom_camss loaded and sensors identified - NOTE i2c buses shifted
this boot (imx615 7-0010, ov64b 5-0010): both scripts resolve
entity names dynamically, no impact; the rear script's
'Unable to parse link: Invalid argument (22)' lines are known
link-clear noise on shifted numbers.
Backups: /home/phone/qcom-camss-0088-live.ko (a381c766); sensor
kos 6c384e11/e82325d0 untouched.

== Run 57 result: mechanism PARTIAL, cause NAMED =======================
Output 20261213-0090-run57-front-4lane-ab.out. Rear gate FIRST:
EXACT C5 (+11/201098240 B). Front: DELTA csid4=1, raw 0 B (old
signature), but the configure-rx cell moved exactly halfway:
  run 55: cphy=1 lanes=3 assign=0x210 cfg0=0x01502102
  run 56: cphy=0 lanes=3 assign=0x210 cfg0=0x00502102
  run 57: cphy=0 lanes=4 assign=0x210 cfg0=0x00502103  <- lanes+1
The cfg0 lane-count field incremented (0x...02 -> 0x...03),
proving num_data=4 propagated through csiphy->cfg.csi2->lane_cfg
into csid->phy.lane_cnt (camss-csid.c csid_link_setup :1288).
But assign nibble 3 stayed 0.

== Root cause of the miss (named from the patched source) ==============
camss.c fill loop (as patched by 0088+0090):
  for (i = 0; i < lncfg->num_data; i++) {
          u8 lane = csd->interface.csiphy_id == 4 ? (u8)i :
                  mipi_csi2->data_lanes[i];
          ... validity check on lane ...
          lncfg->data[i].pos = mipi_csi2->data_lanes[i] - lane_base;
  }
The upstream line RE-READS the DT array instead of using the
already-computed 'lane' (upstream redundancy). For i=3 the DT
array slot data_lanes[3] is unset (v4l2_fwnode zero-fills), and
legacy_phy gives lane_base=0, so pos[3]=0 and
csid_get_lane_assign() (camss-csid.c :1219, pos << i*4) yields
nibble3=0 -> 0x0210, not the vendor 0x3210.
0091 (patch c52c3e9e, commit d7087a2, single hunk
@@ -4771,7 +4771,16 @@): 'lncfg->data[i].pos = lane - lane_base' -
byte-identical for ports 0..3 (there lane == data_lanes[i]), uses
the forced i for port 4.

== 0091 staged (ko ad85b9d5, AWAITING OWNER REBOOT) ====================
Build 1797168703: marker '(52 patches)', applied: 0090 + 0091;
live path ad85b9d5 (mtime 14:32), 0090 ko backed up
/home/phone/qcom-camss-0090-live.ko (079ed1c6), 0088 ko still at
qcom-camss-0088-live.ko (a381c766); sensor kos untouched. Run
script 0091-front-dphy-pos-cells.sh md5 18ac71a9 at
/home/phone/0091-front-stream-cells.sh.
Run 58 expectation: 'CSID4 configure-rx: cphy=0 lanes=4
assign=0x3210' (the vendor's exact 0086 cell) - and then the
frame question: csid4 delta > 1 + raw > 0 B, or the next named
variable (imx615 0x0303=0x02 sensor lane count, or CSID2 routing).

== Verdict ==============================================================
0090 NEGATIVE for frames (+1/0 B) but mechanism PARTIAL-POSITIVE:
lane_cnt=4 landed; assign missed for a fully-named one-line
reason (upstream re-read of data_lanes[i] beside the forced
lane). 0091 (ad85b9d5) closes that line; run 58 tests the
complete vendor-shaped CSID4 cell (cphy=0 lanes=4 assign=0x3210).
