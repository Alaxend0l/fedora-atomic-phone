# SPDX-License-Identifier: AGPL-3.0-or-later
# record of what was run on 2026-12-02, execute with: bash <thisfile>
# shellcheck shell=bash disable=SC2010,SC2046
# Read-only: which Linux I2C number corresponds to which DT bus, and did the
# two mode-switch drivers bind? /proc/device-tree is world-readable, so no root.
DT=/proc/device-tree

echo "== DT i2c aliases -> adapter node (which SoC SE each alias names) =="
for a in $DT/__symbols__/i2c* $DT/aliases/i2c*; do
  [ -e "$a" ] || continue
  tgt=$(readlink -f "$a" 2>/dev/null)
  printf "%-22s %s\n" "${a##*/}" "${tgt#$DT/}"
done | LC_ALL=C sort -u | grep -E "i2c[0-9]+$|i2c@[0-9a-f]+$" | head -24

echo
echo "== adapters: number -> DT node -> driver -> children =="
for ad in /sys/bus/i2c/devices/i2c-*; do
  n=${ad##*/}
  of=$(readlink -f "$ad/of_node" 2>/dev/null); [ -n "$of" ] && of=${of#$DT/}
  printf "%-7s of=%-52s\n" "$n" "${of:-?}"
done

echo
echo "== the two mode switches: which adapter, which driver =="
for d in /sys/bus/i2c/devices/*-*; do
  dev=${d##*/}
  case "$dev" in *[0-9]-0*) ;; *) continue ;; esac
  comp=$(tr '\0' ' ' < "$d/of_node/compatible" 2>/dev/null)
  drv=$(basename "$(readlink "$d/driver" 2>/dev/null)" 2>/dev/null)
  of=$(readlink -f "$d/of_node" 2>/dev/null); [ -n "$of" ] && of=${of#$DT/}
  printf "%-9s drv=%-22s comp=%-42s of=%s\n" "$dev" "${drv:-none}" "$comp" "$of"
done | grep -Ei "usbss|nb7vpq|wcd9395|none|redriver" 
echo
echo "== all i2c client devices with their drivers =="
for d in /sys/bus/i2c/devices/[0-9]*-0*; do
  dev=${d##*/}
  drv=$(basename "$(readlink "$d/driver" 2>/dev/null)" 2>/dev/null)
  printf "%-9s %s\n" "$dev" "${drv:-UNBOUND}"
done | LC_ALL=C sort

echo
echo "== typec ports =="
for p in /sys/class/typec/*; do
  echo "${p##*/}: $(cat $p/data_role 2>/dev/null)/$(cat $p/power_role 2>/dev/null) $(tr '\0' ' ' < $p/of_node/compatible 2>/dev/null)"
done

echo
echo "== aux bridge / altmode module state =="
for m in pmic_glink pmic_glink_altmode typec_ucsi aux_hpd_bridge aux_bridge wcd939x_usbss nb7vpq904m i2c_qcom_geni; do
  printf "%-20s used=%s state=%s\n" "$m" "$(cat /sys/module/$m/refcnt 2>/dev/null || echo -)" "$(cat /sys/module/$m/holders/* 2>/dev/null | tr '\n' ',' )"
done
ls /sys/bus/platform/drivers/aux-bridge/ /sys/bus/platform/drivers/qcom,pmic-glink-altmode/ 2>/dev/null | tr '\n' ' '; echo
