#!/bin/bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0087 (run 55, boot 7): front imx615 stream A/B with CSIPHY4
# driven by the 2ph (D-PHY) ops - single variable vs run 54
# (qcom-camss.ko fccb8c3e -> dd4cc426, patch 0087 md5 a385c970).
# Premise from 0086: the vendor KMD streams this exact chip on
# CSIPHY4 as Type: DPHY (0x3210/0xd5, 716.3 Mbps, CSID2).
#
# Mechanics copied from 0075-front-stream-cells.sh verbatim:
#   irq() sums columns 2..9 of the msm_csidN /proc/interrupts row
#   (column 1 is the IRQ NUMBER - grabbing it was a fresh bug);
#   V0 resolved by scanning /sys/class/video4linux/*/name ==
#   msm_vfe0_video0; links cleared [0] then re-enabled [1];
#   sensor entity name resolved from the graph (bus number shifts);
#   formats set on sensor, csid4 AND rdi0 (missing rdi0 set-format
#   was the second fresh bug behind an EPIPE on this run).
# No devmem on the fap image (no busybox either): 2ph cells come
# from ko-side prints only. The in-tree 2ph driver has its own
# hw_version read (camss-csiphy-2ph-1-0.c :46, CAMSS_CSI_PHY_HW_VERSION
# = 0x188) behind dyndbg - enabled here; named 2ph offsets
# (LNn_CFG2=0x004+0x40n, GLBL_RESET=0x140, PWR_CFG=0x144,
# T_INIT_CFG0=0x1ec ...) have NO print in the unpatched 2ph ops -
# register readback for 0087 needs a dump patch (0088 candidate)
# if the frame-count verdict is ambiguous.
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
media-ctl -l '"msm_csiphy4":1->"msm_csid4":0[1]'
media-ctl -l '"msm_csid4":1->"msm_vfe0_rdi0":0[1]'
media-ctl --set-format '"msm_csid4":0 [SRGGB10_1X10/3264x1856 field:none]' 2>/dev/null
media-ctl --set-format '"msm_vfe0_rdi0":0 [SRGGB10_1X10/3264x1856 field:none]' 2>/dev/null
v4l2-ctl -d "$V0" --set-fmt-video=width=3264,height=1856,pixelformat=pRAA 2>&1 | tail -1
for c in 0 1 2 3 4; do B[$c]=$(irq $c); done
echo "V0=$V0 SEN=$SEN kernel=$(uname -r)"
echo "BEFORE: csid0=${B[0]} csid1=${B[1]} csid2=${B[2]} csid3=${B[3]} csid4=${B[4]}"
START=$(date '+%Y-%m-%d %H:%M:%S')
timeout 15 v4l2-ctl -d "$V0" --stream-mmap --stream-count=10 \
    --stream-to=/tmp/0087-raw.bin 2>&1 | tail -1
A0=$(date '+%Y-%m-%d %H:%M:%S')
for c in 0 1 2 3 4; do A[$c]=$(irq $c); done
echo "AFTER:  csid0=${A[0]} csid1=${A[1]} csid2=${A[2]} csid3=${A[3]} csid4=${A[4]}"
for c in 0 1 2 3 4; do
  printf "DELTA csid%s = %d\n" $c $(( ${A[$c]} - ${B[$c]} ))
done
echo "STREAM window $START..$A0"
echo "raw $(stat -c %s /tmp/0087-raw.bin 2>/dev/null) bytes"
echo "== journal (2ph hw_version + power/settle + imx615 streamed) =="
journalctl --since "$START" --until "$A0" -b 2>/dev/null | grep -aiE '2PH|csiphy|imx615|csid4|cci' | grep -av sudo | head -30
