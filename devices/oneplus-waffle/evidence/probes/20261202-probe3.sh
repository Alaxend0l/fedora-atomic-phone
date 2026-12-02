# SPDX-License-Identifier: AGPL-3.0-or-later
# record of what was run on 2026-12-02, execute with: bash <thisfile>
# shellcheck shell=bash disable=SC2010,SC2046
DT=/sys/firmware/devicetree/base
echo "== module refusals in this boot (journalctl -b) =="
journalctl -b --no-pager 2>/dev/null | grep -c "gnu.linkonce.this_module"
echo "modules refused, by name (first 10):"
journalctl -b --no-pager 2>/dev/null | grep "gnu.linkonce" | sed -n 's/.*module \([a-z0-9_]*\).*/\1/p' | sort -u | head -10 | tr '\n' ' '; echo
echo "total modules loaded: $(lsmod | grep -c .)"
echo "any 'Disagrees about version of symbol': $(journalctl -b --no-pager 2>/dev/null | grep -c 'Disagrees about version')"

echo
echo "== altmode driver: bound devices on the auxiliary bus =="
ls /sys/bus/auxiliary/devices/ 2>/dev/null | tr '\n' ' '; echo
for d in /sys/bus/auxiliary/devices/pmic_glink.*; do
  drv=$(basename "$(readlink "$d/driver" 2>/dev/null)" 2>/dev/null)
  printf "  %-28s driver=%s\n" "${d##*/}" "${drv:-UNBOUND}"
done
ls /sys/bus/auxiliary/drivers/ 2>/dev/null | tr '\n' ' '; echo

echo
echo "== typec port0 roles (this decides the VBUS question for S2b) =="
p=/sys/class/typec/port0
for f in data_role power_role preferred_data_role preference; do
  printf "  %-20s %s\n" "$f" "$(cat $p/$f 2>/dev/null || echo -)"
done
echo "  of_node: $(readlink -f $p/of_node 2>/dev/null | sed "s|$DT/||")"
echo "  partner: $(ls /sys/class/typec/port0-partner 2>/dev/null | tr '\n' ' ')"

echo
echo "== regressions vs the installed baseline =="
echo "touch:"; for f in /sys/class/input/*/device/name; do tr -d '\0\n' < "$f" 2>/dev/null; echo; done | grep -iE "touch|s3910|synaptics" | head -3
echo "haptics: $(ls /sys/class/leds/ 2>/dev/null | grep -i vibrat | tr '\n' ' ')"
echo "i2c clients: $(ls /sys/bus/i2c/devices/ | grep -E '^[0-9]+-[0-9a-f]+' | tr '\n' ' ')"
echo "speaker amps: $(lsmod | grep -c tfa9874)"
echo "gpu: $(ls /dev/dri/ 2>/dev/null | tr '\n' ' ')"
echo "wifi: $(ls /sys/class/net/ 2>/dev/null | tr '\n' ' ')"
echo "failed units: $(systemctl --no-pager --no-legend list-units --state=failed 2>/dev/null | wc -l)"
systemctl --no-pager --no-legend list-units --state=failed 2>/dev/null | head -6
