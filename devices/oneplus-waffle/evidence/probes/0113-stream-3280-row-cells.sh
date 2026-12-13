#!/bin/bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0098 (run 64): stream the ALREADY-ALIGNED 2448 row -
# 0113 ADAPTED COPY (probe-side only): set-format
# SRGGB10_1X10/3280x1856 binds supported_modes[1] - the
# row 0113 patched (0x034d 0xc0 -> 0xd0 = 0xcd0 = 3280, the
# width 0110 WATCHED the 6.1 QC stack name). The stock 0098
# hardcodes 3264x2448 (modes[0]), which NEVER writes the
# 1856 row, so the named cell would go unexercised; mode
# selection itself was 0072's axis. Everything else
# verbatim 0098 (139b87bd). ->
# mode_3264x2448_regs, which 0095 proved equals the vendor
# imx615_normal_video_setting row value-for-value (0x0303=0x04
# 0x0305=0x04 0x0307=0x24 0x030d=0x06 0x030e=0x01 0x0310=0x01).
# Runs 51-63 all streamed the NEVER-RE-AUDITED 1856 row whose
# tail ends {0x0303,0x02} 0x0307=0xf9 0x030d=0x13 0x030e=0x04
# (0097 findings) - the sensor lane bit-rate diverged from the
# hosts expected 716.3 Mbps while every host cell matched.
# NO ko change: same ae712abe (56-patch) + ad85b9d5, same boot;
# single format variable vs run 62. CSID4 default routing.
#   DELTA csid4 > 1 + raw > 0 B -> the 2448 row bit-rate is the
#     missing sensor cell (1856 row needs 0099 vendor alignment)
#   DELTA csid4 = 1 + raw 0 B   -> bit-rate ruled out on the
#     aligned row; 1856-row alignment stays queued
# SPDX-License-Identifier: AGPL-3.0-or-later


# forced lane (0090 flaw fix) - single variable vs run 57
# (qcom-camss.ko 079ed1c6 -> ad85b9d5, patch 0091 md5 c52c3e9e).
# Expect the vendor 4-lane cell FINALLY: "CSID4 configure-rx:
# cphy=0 lanes=4 assign=0x3210" (run 57: lanes=4 but assign=0x210
# because data_lanes[3] is unset); then csid4 delta > 1 and
# raw > 0 B if the protocol+lane premise holds.
# parse ALSO forced to 4 data lanes (positions 0,1,2,3) on top of
# 0088's cphy=0 flip - single variable vs run 56
# (qcom-camss.ko a381c766 -> 079ed1c6, patch 0090 md5 b180b068).
# Expect the vendor 4-lane cell: "CSID4 configure-rx: cphy=0
# lanes=4 assign=0x3210" (run 56 gave cphy=0 lanes=3 assign=0x210);
# then csid4 delta > 1 and raw > 0 B if the protocol+lane premise
# holds. 0086 vendor cells: lane_assign 0x3210, lane_enable 0xd5,
# 4 lanes, 716.3 Mbps.
# parse forced to D-PHY (is_cphy=false for csiphy_id==4) on top of
# 0087's CSIPHY4 2ph hw_ops - single variable vs run 55
# (qcom-camss.ko dd4cc426 -> new ko, patch 0088 md5 85cfad44).



#
# Expectations if the premise holds (0087 findings "0088 candidate"):
#   CSID4 configure-rx: cphy=0 lanes=4 assign=0x3210 (the vendor's
#     exact cell; csid_get_lane_assign over data-lanes <0 1 2 3>);
#   csiphy :162 takes the D-PHY link_freq/4 clock math;
#   CSID4 irq delta > 1 and raw > 0 B;
#   2ph driver's own 'CSIPHY HW Version' dev_dbg stays (0087 ops).
# Rear gate on the SAME boot must stay exact C5: ov64b csid0 +11 /
# 201098240 B (ports 0..3 keep bus_type as parsed).
#
# Mechanics copied from 0075/0087 verbatim (run-55 pitfalls pinned):
#   irq() sums cols 2..9 (col 1 is the IRQ NUMBER);
#   V0 via /sys/class/video4linux/*/name == msm_vfe0_video0 scan;
#   links cleared [0] then re-enabled [1]; sensor entity name from
#   the graph; set-format on sensor + csid4 AND rdi0;
#   no devmem on the fap image - ko-side prints only;
#   journalctl --since uses the recorded START before streaming.
set -u
irq() { grep -m1 "msm_csid$1" /proc/interrupts | awk '{s=0;for(i=2;i<=9;i++)s+=$i}END{print s}'; }
declare -a B A
echo 'file camss-csiphy-2ph-1-0.c +p' > /sys/kernel/debug/dynamic_debug/control 2>/dev/null
pgrep -x kamoso >/dev/null && pkill -x kamoso
sleep 2
V0=""
for n in /dev/video*; do
  s=/sys/class/video4linux/$(basename $n)
  if [ "$(cat $s/name 2>/dev/null)" = msm_vfe0_video0 ]; then V0=$n; fi
done
for c in 0 1 2 4; do
  media-ctl -l "\"msm_csid$c\":1->\"msm_vfe0_rdi0\":0[0]" 2>/dev/null
  media-ctl -l "\"msm_csiphy$c\":1->\"msm_csid$c\":0[0]" 2>/dev/null
done
# 0098 pitfall (run 64a EBUSY): 0097 left csiphy4->csid2 ENABLED;
# the per-c loop never clears cross-links, and csiphy_link_setup
# (camss-csiphy.c :1183-1186) returns -EBUSY on [1] while ANY
other csiphy4 source link is enabled. Clear every csiphy4->csidX.
for c in 0 1 2 3 4; do
  media-ctl -l "\"msm_csiphy4\":1->\"msm_csid$c\":0[0]" 2>/dev/null
done
sleep 1
SEN=$(media-ctl -p 2>/dev/null | grep -oE 'imx615 [0-9]+-0010' | head -1)
media-ctl --set-format "\"${SEN}\":0 [SRGGB10_1X10/3280x1856 field:none]" 2>/dev/null
media-ctl -l '"msm_csiphy4":1->"msm_csid4":0[1]'
media-ctl -l '"msm_csid4":1->"msm_vfe0_rdi0":0[1]'
media-ctl --set-format '"msm_csid4":0 [SRGGB10_1X10/3280x1856 field:none]' 2>/dev/null
media-ctl --set-format '"msm_vfe0_rdi0":0 [SRGGB10_1X10/3280x1856 field:none]' 2>/dev/null
v4l2-ctl -d "$V0" --set-fmt-video=width=3280,height=1856,pixelformat=pRAA 2>&1 | tail -1
for c in 0 1 2 3 4; do B[$c]=$(irq $c); done
echo "V0=$V0 SEN=$SEN kernel=$(uname -r)"
echo "BEFORE: csid0=${B[0]} csid1=${B[1]} csid2=${B[2]} csid3=${B[3]} csid4=${B[4]}"
START=$(date '+%Y-%m-%d %H:%M:%S')
timeout 15 v4l2-ctl -d "$V0" --stream-mmap --stream-count=10 \
    --stream-to=/home/phone/0098-raw.bin 2>&1 | tail -1
A0=$(date '+%Y-%m-%d %H:%M:%S')
for c in 0 1 2 3 4; do A[$c]=$(irq $c); done
echo "AFTER:  csid0=${A[0]} csid1=${A[1]} csid2=${A[2]} csid3=${A[3]} csid4=${A[4]}"
for c in 0 1 2 3 4; do
  printf "DELTA csid%s = %d\n" $c $(( ${A[$c]} - ${B[$c]} ))
done
echo "STREAM window $START..$A0"
echo "raw $(stat -c %s /home/phone/0098-raw.bin 2>/dev/null) bytes"
echo "== journal (CSID4 configure-rx cphy/assign + 2ph hw_version + imx615 streamed) =="
journalctl --since "$START" --until "$A0" -b 2>/dev/null | grep -aiE '2PH|csiphy|imx615|csid4|configure-rx|cci' | grep -av sudo | head -30
