#!/bin/bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# 0064 (2026-12-12, class (g) follow-up): five-CSID /proc/interrupts
# snapshot around ONE front imx615 attempt.
#
# Grounded candidate (evidence/dt/20261212-vendor-dt-slotA.md): the
# vendor DT shows the FULL csid0/1/2 csiphy_rx_clk =
# CAM_CC_CSID_CSIPHY_RX_CLK (52) under cam_cc_cphy_rx_clk_src - the
# same rx-clock family CSIPHY4 feeds - while mainline drives only
# csid4 = csid_lite1 (0xacd0000, CAM_CC_IFE_LITE_CPHY_RX_CLK 83).
# Prediction to test: if the front digit actually arrives at a FULL
# CSID's rx, its named IRQ counts packets while csid4 stays at the
# +1 reset-done alone.
#
# Zero-rebuild A/B: qcom-camss.ko 4899826b (0063 v2), imx615.ko
# fc08601e, ov64b.ko ec5b799b, run-37 DTB - byte-identical to run 40
# (sha256 verified same boot). The ONLY variable is the observation:
# all five msm_csid0..4 /proc/interrupts counters before/after, plus
# the existing 0063 journal lines. The ko-MMIO all-instance variant
# is DELIBERATELY NOT taken: readl of a CSID block whose cam_cc GDSC
# is unpowered risks an unreturnable bus hang on a phone we must not
# hard-reset; /proc/interrupts needs no MMIO at all.
# Sequence mirrors imx615-sfmt.sh (run 40 front attempt) exactly.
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
# run 47b fix: the i2c bus number shifts across boots (3-0010 on
# runs 40-46/47a, 7-0010 on 47b) - resolve the entity name from the
# graph instead of hardcoding, else this set-format silently no-ops.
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
