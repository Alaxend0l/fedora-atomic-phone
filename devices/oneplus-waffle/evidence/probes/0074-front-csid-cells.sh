#!/bin/bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# 0074 (2026-12-13, run 51): front imx615 A/B on the 0074 ko - the
# CSID-side analog of 0071 (candidate (b) of the run-50 ranking: the
# CSID4 rx path accepting a settled C-PHY link).
#
# Under test: qcom-camss.ko a813c22c (patch 0074-media-camss-csid-gen3
# -rx-cells-A-B.patch md5 3f7f4df9, forward git apply --check on the
# 0001-0071-replayed mini-vm tree, build log /tmp/waffle-kernel-
# 1797149136.log, applied: 0074 verified). imx615.ko / ov64b.ko / DTB
# 1c2b49ef (<0 840000000> + <19200000>) unchanged from runs 49-50.
#
# New named cells the ko prints (read-only, dev_info + readl only):
#   CSID4 stream=1 rdi0 cfg0 rx-mask buf-mask rdi-ctrl top-mask
#     - CSID_RDI_CTRL(0)=0x504 (camss-csid-gen3.c :89-92): did the
#       RDI_CTRL_START_CMD=BIT(0) from __csid_ctrl_rdi :149-157 latch?
#     - CSID_TOP_IRQ_MASK=0x80 (:40): does it read 0x2001 as
#       csid_reset :341-342 writes?
#   CSID4 reset: rst-cfg rst-cmd top-mask
#     - CSID_RST_CFG=0xC expects 0x11 (RST_LOCATION|RST_MODE :27-29),
#       CSID_RST_CMD=0x10 expects 0x5 (SELECT_HW_RST|SELECT_IRQ_RST
#       :31-32) right after the strobes.
# Named fact from the v1 build failure (-Wimplicit-function-declaration):
# the gen3 map (:59-63) has NO CSID_CSI2_RDIN_IRQ_MASK register (only
# STATUS 0xEC / CLEAR 0xF4 / SET 0xF8, unlike gen2 :34), so the
# "RDI0 irq masked at reset" idea is closed by construction.
#
# Sequence mirrors 0064-front-five-csid.sh (0f093c14, dynamic SEN)
# exactly at the standard 3264x1856 format; collect the named prints
# afterwards with:
#   journalctl -b | grep -aE 'CSID4 (stream|reset|configure-rx|ISR|isr)'
set -u
irq() { grep -m1 "msm_csid$1" /proc/interrupts | awk '{s=0;for(i=2;i<=9;i++)s+=$i}END{print s}'; }
declare -a B A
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
# The i2c bus number shifts across boots (3-0010 runs 40-46/47a/49/50,
# 7-0010 47b/48) - resolve the entity name from the graph instead of
# hardcoding, else this set-format silently no-ops.
SEN=$(media-ctl -p 2>/dev/null | grep -oE 'imx615 [0-9]+-0010' | head -1)
media-ctl --set-format "\"${SEN}\":0 [SRGGB10_1X10/3264x1856 field:none]" 2>/dev/null
media-ctl -l '"msm_csiphy4":1->"msm_csid4":0[1]'
media-ctl -l '"msm_csid4":1->"msm_vfe0_rdi0":0[1]'
media-ctl --set-format '"msm_csid4":0 [SRGGB10_1X10/3264x1856 field:none]' 2>/dev/null
media-ctl --set-format '"msm_vfe0_rdi0":0 [SRGGB10_1X10/3264x1856 field:none]' 2>/dev/null
v4l2-ctl -d "$V0" --set-fmt-video=width=3264,height=1856,pixelformat=pRAA 2>&1 | tail -1
for c in 0 1 2 3 4; do B[$c]=$(irq $c); done
echo "BEFORE: csid0=${B[0]} csid1=${B[1]} csid2=${B[2]} csid3=${B[3]} csid4=${B[4]}"
timeout 15 v4l2-ctl -d "$V0" --stream-mmap --stream-count=10 \
    --stream-to=/home/phone/rv-imx615.raw 2>&1 | tail -1
for c in 0 1 2 3 4; do A[$c]=$(irq $c); done
echo "AFTER:  csid0=${A[0]} csid1=${A[1]} csid2=${A[2]} csid3=${A[3]} csid4=${A[4]}"
for c in 0 1 2 3 4; do
  printf "DELTA csid%s = %d\n" $c $(( ${A[$c]} - ${B[$c]} ))
done
echo "raw $(stat -c %s /home/phone/rv-imx615.raw 2>/dev/null) bytes"
