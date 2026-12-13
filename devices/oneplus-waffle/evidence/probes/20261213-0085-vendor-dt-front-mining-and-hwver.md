# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0085 (2026-12-13, boot 5) - vendor-DT front-node/clock-triplet
# mining from the existing slot-A dump, plus the live re-probe attempt
# to capture CSIPHY 3PH HW Version without a reboot.
# Observational; no new ko, no patch, no DTB touch.

== Sources ===============================================================
Vendor DT: decompiled /tmp/opencode/vendor-dt/vendor-slotA.dts (7733
lines; from ~/Develop/fap-backups/20261212-phone-dt-full/vendor-dt-full.tar,
the SAME 2026-12-12 slot-A fs dump used for 0078/C6 - the extraction
dir /tmp/opencode/vendor-dt-full/ survived, no re-extraction needed).
Our side: decompiled live tree /tmp/opencode/vendor-dt-full/fap-full.dts.

== Finding 1: vendor per-PHY compatible ASYMMETRY (named, new) ==========
vendor-slotA.dts qcom,csiphy@ nodes (line: node: compatible):
  :17  qcom,csiphy5@acee000  "qcom,csiphy-v2.2.0"
  :43  qcom,csiphy4@acec000  "qcom,csiphy-v2.2.0"        <-- FRONT
  :69  qcom,csiphy3@acea000  "qcom,csiphy-v2.2.0"
  :95  qcom,csiphy2@ace9000  "qcom,csiphy-v2.2.0-enhance"
  :121 qcom,csiphy1@ace8000  "qcom,csiphy-v2.2.0-enhance4wide"
  :147 qcom,csiphy0@ace4000  "qcom,csiphy-v2.2.0-enhance" <-- REAR
The working rear CSIPHY0 is declared -enhance while the dead front
CSIPHY4 is plain v2.2.0 - the only per-PHY string asymmetry in the
vendor DT for the two C-PHY links we A/B. Downstream CAMX uses these
to pick PHY programming variants; our upstream driver takes ONE
csiphy_3ph_csi_info for all instances (single compatible
qcom,sm8650-camss, fap-full.dts :4441).

== Finding 2: hw-revision axis CLOSED (no divergence) ==================
The live silicon's own answer, captured WITHOUT a reboot via
platform re-probe + dyndbg (see Method):
  Dec 13 12:51:20/12:51:24/12:51:41/12:51:57 kernel: qcom-camss
  acb6000.isp: CSIPHY 3PH HW Version = 0x00000000   (x4 stream-ons:
  front imx615 + rear ov64b + lyt808 + imx581 power paths, camss-csiphy-3ph-1-0.c :1032)
All four power-on paths read the SAME zero revision (CMN status
cells 12-15 all 0x00). The 0048 site lines confirm the function ran
per-PHY (CSIPHY4 sites b0=0xff at 12:20:15, CSIPHY0 b0=0x0 at
12:20:53 - pre-enable). => The compatible asymmetry (Finding 1) does
NOT reflect a readable hw-revision difference on our driver's read
path; 'front PHY is a different silicon revision' is CLOSED as an
explanation (at least as visible via CSIPHY_3PH_CMN_CSI_COMMON_STATUSn(12..15)).
The dev_dbg format carries no CSIPHY%d id - attribution to
specific PHYs relies on the interleaved 0048 site lines; four
power-ons across the rear-verify script = ov64b/lyt808/imx581/imx615.

== Finding 3: vendor front-node cell comparison (qcom,cam-sensor3) ====
vendor-slotA.dts :7651 qcom,cam-sensor3 (cell-index 3,
csiphy-sd-index=0x04): reg=0x20 (CAMX 8-bit addr = our 7-bit 0x10);
clocks=<0x3b 0x68> (phandle 0x3b = clock-controller@ade0000
qcom,pineapple-camcc-v2; id 0x68=104 = MCLK4 per gpio-req-tbl-label
CAMIF_MCLK4); clock-rates=<0x124f800>=19,200,000; gpios=<0xc5 0x68
0x00 0xc5 0x07 0x00> + gpio-reset=<0x01> => reset = 2nd entry
GPIO 7; eeprom-src=<0x79b> (qcom,eeprom3 at reg 0x54);
sensor-position-roll=0x10e(270) yaw=0xb4(180) pitch=0.
Our live node (fap-full.dts :2079 camera@10 i2c@884000):
reg=<0x10> match; clocks=<0x58 0x68> SAME camcc id 104;
reset-gpios=<0x59 0x07 0x01> GPIO 7 ACTIVE_LOW match;
avdd/dvdd/dovdd supplies present; eeprom@54 atmel 24c32 match;
orientation=<0x00> rotation=<0x5a>(90) - NOTE our rotation=90 vs
vendor roll=270/yaw=180: different encoding, relevant to the
auto-rotate goal, not to streaming (0051 orientation closed).
Ours: assigned-clock-rates=<0x16e3600>=23,999,488 (~24 MHz) while
the vendor asks 19.2 MHz - but the 0075 pre-stream cell measured
inclk=19200000 at the sensor (driver clk_set overrides assigned),
so the effective MCLK matches. Named cell delta only.
Ours: endpoint data-lanes=<0 1 2 3>, link-frequencies=<0x00
0x1b1ebfc0>; the vendor CAMX DT carries NO lane cells at all (lane
mapping lives in closed CAMX sensor XML, not DT) - so 'vendor-DT
front triad triplet' does not exist as a DT property: the triad
wiring question stays with the register/status axis (0084) and the
CSID assign cell (0073).
CSIPHY clock triplets (vendor): front clocks=<0x3b 0x1e 0x3b 0x39
0x3b 0x2b 0x3b 0x2a> vs rear <0x3b 0x1e 0x3b 0x35 0x3b 0x23 0x3b
0x22> (cphy_rx/csiphy/phytimer/src ids per instance - expected
per-PHY ids); clock-rates pairs identical for ALL six PHYs
(0x17d78400=400M, 0, 0x1c9c3800=480M, 0x17d78400) - re-confirms the
0078 480 MHz timer reading (closed NEGATIVE by 0079).
CSIPHY4 interrupt = <0x00 0x7a 0x01> (SPI 122) vs CSIPHY0
<0x00 0x1dd 0x01> (477): different GIC alloc, both type 0x01.

== Method: live re-probe attempt (no reboot) + PITFALLS ================
Goal: dev_dbg 'CSIPHY 3PH HW Version' needs the call site
(camss-csiphy.c :400, inside csiphy_set_power_legacy on=1 AFTER
csiphy_reset - NOT probe) enabled via dyndbg + one stream window.
Steps actually taken (scripts /tmp/0085-hwver.sh f326f424,
0085b 88b10ec2, 0085c 53fc720c):
1. echo 'file camss-csiphy-3ph-1-0.c +p' > /sys/kernel/debug/dynamic_debug/control
   (control line verified '=p' at :1032).
2. Platform re-probe: driver dir is qcom-camss (DASH) -
   /sys/bus/platform/drivers/qcom_camss/unbind gave 'No such file'
   (underscore attempt, f326f424). Correct:
   echo acb6000.isp > /sys/bus/platform/drivers/qcom-camss/{unbind,bind}.
3. PITFALL (named fork defect): double unbind/bind (attempts at
   1709 s and 1733 s) DUPLICATED media entities (imx615->csiphy4
   link listed twice, csid4 entities repeated) and left
   csiphy->csid links created-but-un-enabled ([] instead of
   [ENABLED,IMMUTABLE]) => front STREAMON returned -1 (Broken
   pipe, 12:50:05 audit). i2c re-bind of imx615+ov64b
   (0085c: echo 3-0010/6-0010 > .../i2c/drivers/$d/{unbind,bind})
   restored the graph: rear gate back to EXACT C5 values
   (ov64b csid0 +11, raw 201098240 B; lyt808/imx581 +1/0 B;
   front +1/0 B; csid counters carried over: csid0 11->22,
   csid4 4->5).
4. With dyndbg on, the post-recovery stream windows printed
   HW Version = 0x00000000 x4 (Finding 2). No reboot was needed.
Residual state on boot 5: duplicate media entities persist (cosmetic
entity-table bloat); counters are cumulative. A clean boot-6
baseline (owner) removes them.

== Verdict ==============================================================
OBSERVATIONAL: (a) the vendor DT's v2.2.0 vs v2.2.0-enhance
per-PHY compatible asymmetry is a NEW named vendor-side difference
between the working rear and dead front, but (b) the silicon
reports the SAME hw_version 0x00000000 on every power path - the
'revision difference' branch of that asymmetry is CLOSED; what
remains of the enhance question is which EXTRA register writes the
downstream -enhance variant performs (a register-coverage question
on the already-closed axis, answerable only from the vendor's own
streaming session - the proposed slot-A LineageOS capture). (c) The
re-probe recipe (platform qcom-camss unbind/bind + i2c sensor
re-bind) is a validated no-reboot recovery path, with the
duplicate-entity/EPIPE pitfall pinned. No ko change; live ko
stays fccb8c3e; rear gate intact.
