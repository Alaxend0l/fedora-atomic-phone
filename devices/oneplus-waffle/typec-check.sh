#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# S2a check: read-only verification after RAM-booting the DT that enables
# &i2c3/&i2c6 (the buses carrying typec-mux@e and typec-mux@1c).
# Run it on the phone, before and after the boot, and diff the two:
#
#   ssh root@$FAP_PHONE 'bash -s' < devices/oneplus-waffle/typec-check.sh
#
# (As the unprivileged `phone` user it works too on this image; only the
# /sys/kernel/debug/qcom-battmgr lines need root.)
#
# Reads nothing but sysfs, debugfs and the journal, and writes nothing. Compare
# its output against docs/hardware/waffle-usb-typec-plan.md §5 (S2a: expected
# effects) and docs/hardware/waffle-charging-usb.md §2 (the battery baseline).
# Abort criteria are in §5 S2a: any battery number that moves the wrong way
# means reboot (a reboot is always the rollback; nothing was flashed).
set -u

B=/sys/class/power_supply/qcom-battmgr-bat
U=/sys/class/power_supply/qcom-battmgr-usb

row() { printf '%-28s %s\n' "$1" "$2"; }
val() { cat "$1" 2>/dev/null || echo "-"; }

echo "== kernel =="
row "uname -r" "$(uname -r)"
row "uname -v" "$(uname -v)"          # which build we booted (#N = build #)

echo
echo "== the two buses S2a enables (expect: enabled, one device each) =="
# Identify buses and devices by DT path, never by adapter number: the Linux
# i2c-N number is allocated in driver-probe order, so it moves between boots.
# Measured 2026-12-02 in a RAM boot: the two S2a buses came up as i2c-1 and
# i2c-2, while i2c-3 was an unrelated bus (i2c@884000) - the old hard-coded
# `i2c-3`/`6-001c` checks were both wrong, reporting MISSING for present buses
# and present for an unrelated one.
# Prints the sysfs device whose of_node path ends with $1 (e.g.
# "geniqup@ac0000/i2c@a8c000"). Suffix match, not substring: the substring
# version also matched the mux children of that bus.
find_of() {
    local c p
    for c in /sys/bus/i2c/devices/*/of_node; do
        p=$(readlink -f "$c")
        if [[ "${p:0-${#1}}" == *"$1" ]]; then
            echo "${c%/of_node}"
            return 0
        fi
    done
    return 1
}
for bus in "geniqup@ac0000/i2c@a8c000" "geniqup@ac0000/i2c@a98000"; do
    ad=$(find_of "$bus")
    if [ -n "$ad" ]; then
        row "${bus##*/} adapter" "present (${ad##*/})"
    else
        row "${bus##*/} adapter" "MISSING"
    fi
done
for mux in typec-mux@e typec-mux@1c; do
    dd=$(find_of "$mux")
    if [ -n "$dd" ]; then
        drv=$(readlink -f "$dd/driver" 2>/dev/null)
        row "$mux (${dd##*/})" "${drv##*/}"    # empty = present but bound to no driver
    else
        row "$mux" "MISSING (bus down, probe failed or I2C address wrong)"
    fi
done
row "modules" "$(lsmod | awk '$1 ~ /wcd939x_usbss|nb7vpq904m|pmic_glink|typec/ {printf "%s(%s) ", $1, $3}')"

echo
echo "== altmode provider (the thing that defers today) =="
row "devices_deferred" "$(cut -f1 /sys/kernel/debug/devices_deferred 2>/dev/null | tr '\n' ' ')"
row "/sys/class/typec" "$(ls /sys/class/typec 2>/dev/null | tr '\n' ' ')"
for c in /sys/class/typec/*; do
    [ -e "$c" ] || continue
    n=$(basename "$c")
    dr=$(val "$c/data_role"); pr=$(val "$c/power_role")
    row "typec/$n" "data_role=$dr power_role=$pr partner=$([ -e "$c/partner" ] && echo yes || echo no)"
done
echo "altmode/ucsi log:"
journalctl -b -o cat --no-pager 2>/dev/null |
    grep -iE "pmic_glink_altmode|typec-mux|wcd939x|nb7vpq|ucsi_glink|PPM init" |
    sed 's/^/  /' | tail -15

echo
echo "== battery: must match the unplugged/plugged baseline, not get worse =="
for a in status capacity voltage_now current_now temp charge_counter cycle_count; do
    row "bat/$a" "$(val "$B/$a")"
done
for a in online type voltage_now current_now input_current_limit current_max; do
    row "usb/$a" "$(val "$U/$a")"
done

echo
echo "== charge-control surface: unchanged from the baseline, and untouched =="
# Pre-existing on this device, not caused by S2a: the compatible
# "oneplus,waffle-pmic-glink" turns on qcom_battmgr's OPLUS quirk, which makes
# usb/voltage_now and usb/current_now root-writable and creates
# /sys/kernel/debug/qcom-battmgr. Listing them proves S2a did not widen it.
# Read the 0400 files only — never write direct_charge, charge_current_uA,
# input_current_limit_uA or fixed_voltage_mV (docs/hardware/waffle-charging-usb.md,
# "The write surface that is live on waffle").
w=""
for f in "$B" "$U"; do
    for a in "$f"/*; do
        [ -f "$a" ] || continue                     # skip the dirs and symlinks
        bn=$(basename "$a")
        [ "$bn" = uevent ] && continue              # writable by design, harmless
        m=$(stat -c '%A' "$a" 2>/dev/null)          # mode, not our access: works as root too
        case "$m" in -[rw]*w*) w="$w$(basename "$f")/$bn($m) " ;; esac
    done
done
row "psy attrs with a write bit" "${w# }"
for f in pps charger thermal mos_state direct_state; do
    p=/sys/kernel/debug/qcom-battmgr/$f
    if [ -r "$p" ]; then row "debugfs/$f" "$(head -1 "$p")"; else row "debugfs/$f" "-"; fi
done

echo
echo "== the port must still work as a peripheral gadget =="
row "udc" "$(ls /sys/class/udc 2>/dev/null | tr '\n' ' ')"
udc=$(ls /sys/class/udc 2>/dev/null | head -1)
row "udc state" "$(val "/sys/class/udc/$udc/state")"
row "usb dr_mode" "$(val /sys/firmware/devicetree/base/soc@0/usb@a600000/dr_mode | tr -d '\0')"
rs=""
for d in /sys/class/usb_role/*/role; do
    [ -e "$d" ] && rs="$rs$(basename "$(dirname "$d")")=$(cat "$d") "
done
row "role switch" "$rs"

echo
echo "== health of the image as a whole =="
row "failed units" "$(systemctl --failed --no-legend 2>/dev/null | awk '{print $2}' | tr '\n' ' ')"
for r in /sys/class/remoteproc/*; do
    [ -e "$r/name" ] || continue
    printf '%s=%s ' "$(cat "$r/name")" "$(cat "$r/state")"
done
echo
row "sound card" "$(arecord -l 2>/dev/null | grep -c 'OnePlus 12')"
row "errors this boot" "$(journalctl -b -p err --no-legend 2>/dev/null | wc -l)"

echo
echo "Rollback: reboot normally. Nothing was written to any partition."
