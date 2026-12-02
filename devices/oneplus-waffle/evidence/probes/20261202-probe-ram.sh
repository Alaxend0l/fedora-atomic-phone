# SPDX-License-Identifier: AGPL-3.0-or-later
# record of what was run on 2026-12-02, execute with: bash <thisfile>
# shellcheck shell=bash disable=SC2010,SC2046
# Read-only: did the --full vehicle fix the two blockers, and what does S2a show?
echo "== kernel =="
uname -v; cat /proc/uptime

echo "== blocker 1: module refusals (was 161) =="
dmesg | grep -c "gnu.linkonce.this_module section size"
echo "insmod failures from fap-init:"
dmesg | grep -c "fap-init: insmod"
echo "modules now loaded: $(lsmod | grep -c .)"
lsmod | awk 'NR>1{print $1}' | sort | head -12 | tr '\n' ' '; echo

echo "== blocker 2: battery telemetry (was absent) =="
ls /sys/class/power_supply/ | tr '\n' ' '; echo
for a in status capacity voltage_now charge_counter temp; do
  printf "bat/%-14s %s\n" "$a" "$(cat /sys/class/power_supply/qcom-battmgr-bat/$a 2>/dev/null || echo MISSING)"
done

echo "== S2a: the two buses and their devices =="
ls /sys/bus/i2c/devices/ | tr '\n' ' '; echo
echo "i2c-3: $(ls -d /sys/bus/i2c/devices/i2c-3 2>/dev/null || echo MISSING)"
echo "i2c-6: $(ls -d /sys/bus/i2c/devices/i2c-6 2>/dev/null || echo MISSING)"
for d in 3-000e 6-001c; do
  p=/sys/bus/i2c/devices/$d
  printf "%-8s %s\n" "$d" "$([ -d $p ] && { tr -d '\0' < $p/of_node/compatible; echo " driver=$(basename $(readlink $p/driver 2>/dev/null || echo none))"; } || echo MISSING)"
done

echo "== S2a: altmode / typec =="
echo "devices_deferred: $(cat /sys/bus/amba/devices/*/deferred_probe 2>/dev/null)$(cat /sys/kernel/debug/devices_deferred 2>/dev/null | tr '\n' ' ')"
echo "typec class:"; ls /sys/class/typec/ 2>/dev/null | tr '\n' ' '; echo
echo "aux deferred lines:"
lsmod | grep -c pmic_glink_altmode
echo "== i2c adapter drivers =="
lsmod | grep -E "i2c_qcom_geni|i2c_dev" | head -3
