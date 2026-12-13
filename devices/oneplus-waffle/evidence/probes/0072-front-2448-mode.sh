#!/bin/bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# 0072 (2026-12-13, run 50): front imx615 A/B with the vendor-matching
# 3264x2448 mode row as the ACTIVE mode - zero-rebuild, userspace only.
#
# Grounded candidate (run-49 ranking, 0070 evidence; mode-table audit
# 20261212-imx615-mode-table-audit.out :57-65 and the in-tree diff of
# mode_3264x2448_regs :412 vs mode_3264x1856_regs :490): every run so
# far forced 3264x1856, whose row deviates from the vendor setting on
# ALL FOUR timing cells (0x0307 tree=0xf9 ven=0x24, 0x030d 0x13 vs
# 0x06, 0x030e 0x04 vs 0x01, plus the 0070-patched 0x0305/0x0310),
# while the 2448 row matches the vendor VERBATIM on every freq/timing
# cell (0x0305=0x04 native, 0x0310=0x01 :460, 0x0307=0x24, 0x030d=0x06,
# 0x030e=0x01) and spells 0x0303=0x02 in a single write (matching the
# 0057 read-back). Both rows share link_freq_idx=0 and pclk=350400000,
# so the CSIPHY-side frequency axis is untouched - the ONLY variable is
# which reg_list the sensor latches at s_stream.
#
# Zero-rebuild A/B: same boot as run 49 - qcom-camss.ko efcb86f0
# (0071), imx615.ko 026b3d01 (0070), ov64b.ko 56a18a72, DTB 1c2b49ef
# (<0 840000000> + <19200000>). No patch, no ko swap, no reboot, no
# flash. Sequence mirrors 0064-front-five-csid.sh (0f093c14, dynamic
# SEN) exactly, with 1856 -> 2448 in the four format lines.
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
# The i2c bus number shifts across boots (3-0010 runs 40-46/47a/49,
# 7-0010 47b/48) - resolve the entity name from the graph instead of
# hardcoding, else this set-format silently no-ops.
SEN=$(media-ctl -p 2>/dev/null | grep -oE 'imx615 [0-9]+-0010' | head -1)
media-ctl --set-format "\"${SEN}\":0 [SRGGB10_1X10/3264x2448 field:none]" 2>/dev/null
media-ctl -l '"msm_csiphy4":1->"msm_csid4":0[1]'
media-ctl -l '"msm_csid4":1->"msm_vfe0_rdi0":0[1]'
media-ctl --set-format '"msm_csid4":0 [SRGGB10_1X10/3264x2448 field:none]' 2>/dev/null
media-ctl --set-format '"msm_vfe0_rdi0":0 [SRGGB10_1X10/3264x2448 field:none]' 2>/dev/null
v4l2-ctl -d "$V0" --set-fmt-video=width=3264,height=2448,pixelformat=pRAA 2>&1 | tail -1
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
