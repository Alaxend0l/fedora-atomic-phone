#!/bin/bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0097 (run 63): host-side CSID2 routing - media-ctl link
# msm_csiphy4 -> msm_csid2 -> msm_vfe0_rdi0 (vendor KMD ground
# truth: 0086 fap-full dmesg :1683 CAM_START_PHYDEV: 4, CSID:2)
# instead of the fap default CSID4. NO ko change: same 0096 ko
# ae712abe (56-patch tree) + qcom-camss ad85b9d5 - the route is a
# RUNTIME media-controller variable (camss_link_entities creates
# every csiphyN->csidM link with mutable flags 0; __csid_configure_rx
# camss-csid-gen3.c :127 writes cfg0 phy_sel=csiphy_id+1 on whichever
# CSID instance is linked). Keep the 0096 capture-row table + 0092
# 0x0303=0x04 + 0093 observers + 0094 hold as-is: ONE routing cell.
#   DELTA csid2 > 1 + raw > 0 B -> CSID2 receives the packets the
#     CSID4 route misses (vendor routing confirmed as the fix)
#   DELTA csid2 = 1 + raw 0 B   -> CSID2 sees nothing either: the
#     named host-side routing variable is closed NEGATIVE
# SPDX-License-Identifier: AGPL-3.0-or-later


# Mechanics copied from 0075/0087/0096 verbatim (pitfalls pinned):
#   irq() sums cols 2..9 (col 1 is the IRQ NUMBER);
#   V0 via /sys/class/video4linux/*/name == msm_vfe0_video0 scan;
#   links cleared [0] then re-enabled [1]; sensor entity name from
#   the graph; set-format on sensor + csid2 AND rdi0;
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
sleep 1
SEN=$(media-ctl -p 2>/dev/null | grep -oE 'imx615 [0-9]+-0010' | head -1)
media-ctl --set-format "\"${SEN}\":0 [SRGGB10_1X10/3264x1856 field:none]" 2>/dev/null
media-ctl -l '"msm_csiphy4":1->"msm_csid2":0[1]'
media-ctl -l '"msm_csid2":1->"msm_vfe0_rdi0":0[1]'
media-ctl --set-format '"msm_csid2":0 [SRGGB10_1X10/3264x1856 field:none]' 2>/dev/null
media-ctl --set-format '"msm_vfe0_rdi0":0 [SRGGB10_1X10/3264x1856 field:none]' 2>/dev/null
v4l2-ctl -d "$V0" --set-fmt-video=width=3264,height=1856,pixelformat=pRAA 2>&1 | tail -1
for c in 0 1 2 3 4; do B[$c]=$(irq $c); done
echo "V0=$V0 SEN=$SEN kernel=$(uname -r)"
echo "BEFORE: csid0=${B[0]} csid1=${B[1]} csid2=${B[2]} csid3=${B[3]} csid4=${B[4]}"
START=$(date '+%Y-%m-%d %H:%M:%S')
timeout 15 v4l2-ctl -d "$V0" --stream-mmap --stream-count=10 \
    --stream-to=/home/phone/0097-raw.bin 2>&1 | tail -1
A0=$(date '+%Y-%m-%d %H:%M:%S')
for c in 0 1 2 3 4; do A[$c]=$(irq $c); done
echo "AFTER:  csid0=${A[0]} csid1=${A[1]} csid2=${A[2]} csid3=${A[3]} csid4=${A[4]}"
for c in 0 1 2 3 4; do
  printf "DELTA csid%s = %d\n" $c $(( ${A[$c]} - ${B[$c]} ))
done
echo "STREAM window $START..$A0"
echo "raw $(stat -c %s /home/phone/0097-raw.bin 2>/dev/null) bytes"
echo "== journal (CSID4 configure-rx cphy/assign + 2ph hw_version + imx615 streamed) =="
journalctl --since "$START" --until "$A0" -b 2>/dev/null | grep -aiE '2PH|csiphy|imx615|csid2|csid4|configure-rx|cci' | grep -av sudo | head -30
