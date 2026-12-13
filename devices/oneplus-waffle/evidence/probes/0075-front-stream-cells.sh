#!/bin/bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# 0075 (2026-12-13, run 52): front imx615 A/B on the 0075 imx615.ko -
# the sensor-side analog of 0074 (candidate (c) of the run-51 ranking:
# stream-time regulator/XCLK sequencing between csiphy settle and
# s_stream).
#
# Under test: imx615.ko 6c384e11 (patch 0075-media-imx615-stream-time
# -cells-A-B.patch md5 d73f568a, forward git apply --check on the
# 0001-0074-replayed mini-vm tree, build log /tmp/waffle-kernel-
# 1797152615.log, applied: 0075 verified, exit 0, restaged ko mtime
# 04:22:22 < log 04:22:30). qcom-camss.ko 1d1cd669 (0074 v3) and
# ov64b.ko e82325d0 unchanged from run 51 part 2; DTB 1c2b49ef
# (<0 840000000> + <19200000>) unchanged.
#
# New named cells the ko prints (read-only, dev_info + read-only
# regulator_is_enabled/clk_get_rate/gpiod_get_value_cansleep):
#   imx615 3-0010: pre-stream cells: inclk=%lu dovdd=%d avdd=%d dvdd=%d xclr=%d
#     printed inside imx615_start_streaming immediately BEFORE the
#     0x0100 MODE_SELECT write. Expect inclk=19200000 (probe :1131
#     only checks the unprepared clock; clk_prepare_enable :1220
#     could re-parent), dovdd=1 avdd=1 dvdd=1 (bulk enable :1210
#     never read back) and xclr=0 (reset released :1232, never read
#     back). Any other value names the failing rail.
#
# The host-side ordering is already pinned by run 51 part 2
# timestamps (CSIPHY4 power-* -> CSID4 reset/configure-rx/stream=1
# -> CSIPHY4 enable settle -> imx615 streamed 0x0100=0x01), so the
# sensor s_stream runs LAST in the graph; 0075 measures the sensor's
# own rails/clock/reset at that instant.
#
# Sequence mirrors 0074-front-csid-cells.sh (8f6bcafd, dynamic SEN)
# exactly at the standard 3264x1856 format; collect the named prints
# afterwards with:
#   journalctl -b | grep -aE 'imx615 .*pre-stream cells|streamed'
# Environment pitfall pinned in run 51: on cold boots where ov64b
# fails 'Error reading reg 0x300b: -110', the camss async notifier
# never completes and NO /dev/v4l-subdev nodes exist - check
# 'journalctl -b | grep ov64b' and rebind 6-0010 first.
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
# The i2c bus number shifts across boots (3-0010 runs 40-46/47a/49/50/51,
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
