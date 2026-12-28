#!/bin/bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Arm and measure the two native outputs required by one AIDL camera session:
#   sensor -> selected CSIPHY -> selected CSID -+-> VFE0/RDI0 -> UYVY preview
#                                               +-> VFE1/RDI0 -> packed RAW still
# Run as root on oneplus12 after the provider/cameraserver has been stopped.
# Usage: arm-dual-route.sh LABEL SENSOR_ENTITY CSIPHY CSID BUS_FMT WIDTH HEIGHT COUNT
set -euo pipefail

label=$1
sensor=$2
phy=$3
csid=$4
bus_fmt=$5
width=$6
height=$7
count=$8

raw_fourcc=
case "$bus_fmt" in
  SGBRG10_1X10) raw_fourcc=pGAA ;;
  SRGGB10_1X10) raw_fourcc=pRAA ;;
  *) echo "unsupported sensor bus format: $bus_fmt" >&2; exit 2 ;;
esac
preview_w=1280
preview_h=720
preview_fourcc=UYVY
still_w=$width
still_h=$height

video_node() {
  local wanted=$1 n
  for n in $(seq 2 18); do
    if [ "$(cat "/sys/class/video4linux/video$n/name" 2>/dev/null)" = "$wanted" ]; then
      echo "/dev/video$n"
      return 0
    fi
  done
  echo "cannot resolve $wanted" >&2
  return 1
}

preview_node=$(video_node msm_vfe0_video0)
still_node=$(video_node msm_vfe1_video0)
irq_before() {
  grep -m1 "msm_csid$csid" /proc/interrupts | awk '{s=0; for (i=2; i<=NF; i++) s+=$i; print s}'
}

# No helper may own either output node when the graph is changed.
pkill -x 0158-capture 2>/dev/null || true
sleep 1

# Tear down every old rear-sensor route, in the reverse direction required by
# the immutable sensor->CSIPHY links. Keep the sensor drivers themselves loaded.
# In particular, do not leave csid2 -> vfe2_rdi0 armed from the preceding
# single-pipe experiment: it would make the CSID interrupt delta look healthy
# even when neither Android output is producing a frame.
for c in 0 1 2 3 4; do
  for vfe in 0 1 2 3 4; do
    for rdi in 0 1 2 3; do
      media-ctl -l "\"msm_csid$c\":$((rdi + 1))->\"msm_vfe${vfe}_rdi${rdi}\":0[0]" >/dev/null 2>&1 || true
    done
  done
done
for c in 0 1 2; do
  media-ctl -l "\"msm_csiphy$c\":1->\"msm_csid$c\":0[0]" >/dev/null 2>&1 || true
done

# Program the sensor mode first. This is the mode the still pipeline will
# actually deliver; the Android pixel-array size is not silently substituted.
media-ctl --set-format "\"$sensor\":0 [$bus_fmt/${width}x${height} field:none]"
media-ctl -l "\"$sensor\":0->\"msm_csiphy$phy\":0[1]"
media-ctl --set-format "\"msm_csiphy$phy\":0 [$bus_fmt/${width}x${height} field:none]"
media-ctl --set-format "\"msm_csiphy$phy\":1 [$bus_fmt/${width}x${height} field:none]"
media-ctl -l "\"msm_csiphy$phy\":1->\"msm_csid$csid\":0[1]"
media-ctl --set-format "\"msm_csid$csid\":0 [$bus_fmt/${width}x${height} field:none]"
media-ctl --set-format "\"msm_csid$csid\":1 [$bus_fmt/${width}x${height} field:none]"

# Both RDI0 sinks see the same raw CSI payload. Their source pads deliberately
# differ: VFE0 performs demosaic/scaling to packed 4:2:2, VFE1 dumps the
# unmodified full-mode Bayer frame for JPEG encoding.
media-ctl --set-format "\"msm_vfe0_rdi0\":0 [$bus_fmt/${width}x${height} field:none]"
media-ctl --set-format "\"msm_vfe0_rdi0\":1 [UYVY8_1X16/${preview_w}x${preview_h} field:none]"
media-ctl --set-format "\"msm_vfe1_rdi0\":0 [$bus_fmt/${width}x${height} field:none]"
media-ctl --set-format "\"msm_vfe1_rdi0\":1 [$bus_fmt/${width}x${height} field:none]"
media-ctl -l "\"msm_csid$csid\":1->\"msm_vfe0_rdi0\":0[1]"
media-ctl -l "\"msm_csid$csid\":1->\"msm_vfe1_rdi0\":0[1]"

v4l2-ctl -d "$preview_node" --set-fmt-video="width=$preview_w,height=$preview_h,pixelformat=$preview_fourcc"
v4l2-ctl -d "$still_node" --set-fmt-video="width=$still_w,height=$still_h,pixelformat=$raw_fourcc"

# Fail here, before any AIDL success can be claimed, if either output did not
# retain the requested format or either mutable link did not stick.
media-ctl -p >"/home/phone/0158-${label}-dual.media.txt"
v4l2-ctl -d "$preview_node" --all >"/home/phone/0158-${label}-preview.fmt.txt"
v4l2-ctl -d "$still_node" --all >"/home/phone/0158-${label}-still.fmt.txt"
grep -q "Pixel Format      : 'UYVY'" "/home/phone/0158-${label}-preview.fmt.txt"
grep -q "Pixel Format      : '$raw_fourcc'" "/home/phone/0158-${label}-still.fmt.txt"
grep -q "Width/Height      : $preview_w/$preview_h" "/home/phone/0158-${label}-preview.fmt.txt"
grep -q "Width/Height      : $still_w/$still_h" "/home/phone/0158-${label}-still.fmt.txt"

before=$(irq_before)
preview_raw="/home/phone/0158-${label}-preview.raw"
still_raw="/home/phone/0158-${label}-still.raw"
rm -f "$preview_raw" "$still_raw"

# Both nodes stream concurrently. A single CSID interrupt stream must drive
# both VFEs; if only one helper completes, this is not a valid dual-pipe arm.
timeout 35 /home/phone/0158-capture "$preview_node" "$preview_raw" "$count" \
  "$preview_w" "$preview_h" "$preview_fourcc" >"/home/phone/0158-${label}-preview.capture.log" 2>&1 &
p1=$!
timeout 35 /home/phone/0158-capture "$still_node" "$still_raw" "$count" \
  "$still_w" "$still_h" "$raw_fourcc" >"/home/phone/0158-${label}-still.capture.log" 2>&1 &
p2=$!
set +e
wait "$p1"; rc_preview=$?
wait "$p2"; rc_still=$?
set -e
after=$(irq_before)

preview_size=$(stat -c %s "$preview_raw" 2>/dev/null || echo 0)
still_size=$(stat -c %s "$still_raw" 2>/dev/null || echo 0)
preview_plane=$(sed -n 's/.*Size Image     : \([0-9][0-9]*\).*/\1/p' "/home/phone/0158-${label}-preview.fmt.txt" | head -1)
still_plane=$(sed -n 's/.*Size Image     : \([0-9][0-9]*\).*/\1/p' "/home/phone/0158-${label}-still.fmt.txt" | head -1)
expected_preview=$((count * preview_plane))
expected_still=$((count * still_plane))

{
  echo "label=$label"
  echo "sensor=$sensor csiphy=$phy csid=$csid bus_fmt=$bus_fmt"
  echo "preview=$preview_node ($preview_w x $preview_h UYVY, VFE0/RDI0)"
  echo "still=$still_node ($still_w x $still_h $raw_fourcc, VFE1/RDI0)"
  echo "csid_irq_before=$before csid_irq_after=$after delta=$((after - before))"
  echo "preview_rc=$rc_preview still_rc=$rc_still"
  echo "preview_bytes=$preview_size expected=$expected_preview plane=$preview_plane"
  echo "still_bytes=$still_size expected=$expected_still plane=$still_plane"
  sha256sum "$preview_raw" "$still_raw" 2>/dev/null || true
} | tee "/home/phone/0158-${label}-dual.result"

cat "/home/phone/0158-${label}-preview.capture.log"
cat "/home/phone/0158-${label}-still.capture.log"

[ "$rc_preview" -eq 0 ] && [ "$rc_still" -eq 0 ] && \
  [ "$preview_size" -eq "$expected_preview" ] && [ "$still_size" -eq "$expected_still" ] && \
  [ "$((after - before))" -gt 0 ]
