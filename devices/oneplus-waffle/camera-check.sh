#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Stage-1 camera check: read-only verification of the front IMX615 path on the
# OnePlus 12 (waffle). Run it against a RAM boot or the installed system:
#
#   ssh atl-oneplus12 'bash -s' < devices/oneplus-waffle/camera-check.sh
#
# As the unprivileged `phone` user it reads only sysfs, /dev, the DT and the
# journal, and writes nothing. Compare against
# docs/hardware/waffle-usb-typec-plan.md's sibling camera notes and
# devices/oneplus-waffle/evidence/20261202-camera-baseline-installed.txt (the
# "before" record: /dev/video0/1 = Iris VPU, no /dev/media0, camss disabled in
# the DT, imx615.ko not on the root).
#
# Abort criteria: none of these commands touch hardware state, so a reboot is
# always the rollback. Battery/USB numbers are printed to diff against
# docs/hardware/waffle-charging-usb.md §2 - they must not move.
set -u

B=/sys/class/power_supply/qcom-battmgr-bat
U=/sys/class/power_supply/qcom-battmgr-usb
DT=/sys/firmware/devicetree/base

row() { printf '%-30s %s\n' "$1" "$2"; }
val() { cat "$1" 2>/dev/null || echo "-"; }

echo "== kernel =="
row "uname -r" "$(uname -r)"
row "uname -v" "$(uname -v)"          # which build we booted (#N = build #)
row "boot_id" "$(cat /proc/sys/kernel/random/boot_id)"
row "uptime (s)" "$(cut -d' ' -f1 /proc/uptime)"

echo
echo "== the media devices the kernel registered =="
for d in /dev/video* /dev/media* /dev/v4l-subdev*; do
  [ -e "$d" ] && row "${d#/dev/}" "$(ls -l "$d" | awk '{print $1, $3, $5, $6, $8}')"
done
echo "v4l2-ctl --list-devices:"
v4l2-ctl --list-devices 2>/dev/null | sed 's/^/  /' || echo "  (v4l2-ctl missing)"

echo
echo "== CAMSS media graph (/dev/media0) =="
if [ -e /dev/media0 ]; then
  media-ctl -p -d /dev/media0 2>/dev/null | sed 's/^/  /'
else
  echo "  no /dev/media0: CAMSS never registered"
fi

echo
echo "== camera modules: loaded? =="
for m in qcom_camss imx615 camcc_sm8650 i2c_qcom_cci videobuf2_dma_contig at24 mc videodev; do
  ref=$(lsmod 2>/dev/null | awk -v m="$m" '$1==m {print $3; f=1} END {if(!f) print "not loaded"}')
  row "lsmod $m" "$ref"
done

echo
echo "== the DT the kernel is actually running (identity = the DT node, not an i2c number) =="
# -L is required: /sys/firmware/devicetree/base reached via /proc/device-tree is a
# symlink, and find won't descend it without it.
for n in $(find -L $DT -maxdepth 2 \( -name 'isp@*' -o -name 'cci@*' \) 2>/dev/null | sort); do
  comp=$([ -f "$n/compatible" ] && tr '\0' ' ' < "$n/compatible" || echo "-")
  st=$([ -f "$n/status" ] && tr -d '\0' < "$n/status" || echo "(no status -> okay)")
  printf "  %-44s compat=%-40s status=%s\n" "${n#$DT/}" "$comp" "$st"
done
for n in $(find -L $DT -name 'camera@*' -o -name 'eeprom@*' 2>/dev/null | sort); do
  comp=$([ -f "$n/compatible" ] && tr '\0' ' ' < "$n/compatible" || echo "-")
  st=$([ -f "$n/status" ] && tr -d '\0' < "$n/status" || echo "(no status -> okay)")
  printf "  %-64s compat=%-24s status=%s\n" "${n#$DT/}" "$comp" "$st"
done
row "i2c9 alias ->" "$(readlink -f $DT/aliases/i2c9 2>/dev/null | sed "s|$DT/||")"
for ad in $DT/soc@0/geniqup@8c0000/i2c@884000; do
  for c in $(find -L "$ad" -mindepth 1 -maxdepth 1 -type d 2>/dev/null | sort); do
    printf "  child %-58s compat=%s\n" "${c#$DT/}" \
      "$([ -f "$c/compatible" ] && tr '\0' ' ' < "$c/compatible" || echo "-")"
  done
done

echo
echo "== i2c adapters: number -> DT node (never key a device on the number) =="
for ad in /sys/bus/i2c/devices/i2c-*; do
  of=$(readlink -f "$ad/of_node" 2>/dev/null)
  row "${ad##*/}" "${of#$DT/}"
done
for d in /sys/bus/i2c/devices/*-0054; do
  row "eeprom ${d##*/}" "$(basename "$(readlink "$d/driver" 2>/dev/null)" 2>/dev/null)"
done

echo
echo "== kernel log: camera subsystem (monotonic) =="
journalctl -b -o short-monotonic --no-pager 2>/dev/null |
  grep -iE "camss|imx615|csiphy|csid|vfe|camcc|cci |at24|eeprom" | sed 's/^/  /' ||
  echo "  (no camera lines)"

echo
echo "== no regression: battery / USB / units =="
row "bat/status" "$(val $B/status)"
row "bat/capacity" "$(val $B/capacity)"
row "bat/voltage_now" "$(val $B/voltage_now)"
row "usb/online" "$(val $U/online)"
row "usb/voltage_now" "$(val $U/voltage_now)"
row "usb/current_max" "$(val $U/current_max)"
row "failed units" "$(systemctl --failed --no-legend --no-pager 2>/dev/null | wc -l)"
