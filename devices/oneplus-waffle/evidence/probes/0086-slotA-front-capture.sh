# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0086 (slot A / LineageOS): capture the VENDOR's own C-PHY
# front-camera session as ground truth for the 0084/0085 open items -
# what the downstream -enhance CSIPHY path programs and which
# cmn-status cells (s2/s3/s4/s5/s7) light up while imx615 really
# streams. Run as root via adb on the LineageOS boot; NOTHING here
# writes to the Android system (reads + dmesg/logcat dumps only).
#
# Usage (workstation, after the owner's slot-A flip):
#   adb root
#   adb push devices/oneplus-waffle/evidence/probes/0086-slotA-front-capture.sh /data/local/tmp/
#   adb shell sh /data/local/tmp/0086-slotA-front-capture.sh logs   > 0086-a-logs.out
#   (open Camera app, switch to FRONT, let preview run)
#   adb shell sh /data/local/tmp/0086-slotA-front-capture.sh cells  > 0086-b-cells-streaming.out
#   (close the camera app)
#   adb shell sh /data/local/tmp/0086-slotA-front-capture.sh cells  > 0086-c-cells-off.out
#   adb shell sh /data/local/tmp/0086-slotA-front-capture.sh irqs   > 0086-d-irqs.out
# Then flip back to slot B (owner); outputs become
# evidence/probes/20261213-0086-slotA-front-capture*.out verbatim.
#
# Cell offsets mirror our OWN tree's names (camss-csiphy-3ph-1-0.c):
#   CMN_CSI_COMMON_CTRLn = base + 4*n  (ctrl0 :45, ctrl5 +0x14, ctrl6 +0x18)
#   CMN_CSI_COMMON_STATUSn = base + common_status_offset(0x10B0) + 4*n
#   per-lane cells as printed by the 0071 dump (Ln0 0268.., Ln1 +0x400,
#   Ln2 +0x800; settle 0208/020c).
# devmem may fail under CONFIG_STRICT_DEVMEM - that is a NAMED
# limitation, not a script bug; the logs phase stays valuable alone.

PHASE="$1"

CSIPHY4=0xacec000
CSIPHY0=0xace4000

dump_phy() {
    base=$1
    echo "== CSIPHY base $base =="
    echo "-- CMN ctrl (offset base+4n)"
    for n in 0 1 5 6; do
        printf 'ctrl%d=0x%s\n' "$n" "$(devmem "$((base + 4 * n))" 32 2>/dev/null)"
    done
    echo "-- CMN status s0..s15 (base+0x10B0+4n)"
    for n in 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15; do
        printf 's%d=0x%s ' "$n" "$(devmem "$((base + 0x10B0 + 4 * n))" 32 2>/dev/null)"
    done
    echo
    echo "-- per-lane cells (Ln0; Ln1=+0x400 Ln2=+0x800)"
    for ln in 0 1 2; do
        printf 'Ln%d settle08=0x%s settle0c=0x%s 0210=0x%s 0214=0x%s' \
            "$ln" \
            "$(devmem "$((base + 0x208 + 0x400 * ln))" 32 2>/dev/null)" \
            "$(devmem "$((base + 0x20c + 0x400 * ln))" 32 2>/dev/null)" \
            "$(devmem "$((base + 0x210 + 0x400 * ln))" 32 2>/dev/null)" \
            "$(devmem "$((base + 0x214 + 0x400 * ln))" 32 2>/dev/null)"
        for c in 0268 026c 0270 0274 0278 0288 028c 0294; do
            printf ' %s=0x%s' "$c" \
                "$(devmem "$((base + 0x$c + 0x400 * ln))" 32 2>/dev/null)"
        done
        echo
    done
}

case "$PHASE" in
    logs)
        echo "== dmesg (csiphy/cphy/hw version) =="
        dmesg | grep -iE 'csiphy|cphy|hw.?version|cam_csiphy|cci' | head -80
        echo "== logcat (camera provider/CAMX) =="
        logcat -d -s CamX CamXSensor ANDM_CAM IFACE_CAM CSPHYPHY cam 2>/dev/null | head -60
        echo "== downstream debugfs nodes =="
        ls -R /sys/kernel/debug/camera_csiphy* /sys/kernel/debug/cam_debug_info 2>/dev/null | head -40
        for f in /sys/kernel/debug/camera_csiphy/cam_csiphy*/csiphy_hw_version; do
            [ -f "$f" ] && echo "$f = $(cat "$f")"
        done
        echo "== camera props =="
        getprop | grep -iE 'camera|cam_' | head -30
        ;;
    cells)
        date
        dump_phy $CSIPHY4
        dump_phy $CSIPHY0
        ;;
    irqs)
        grep -iE 'csiphy|csid|cci|camss|ife' /proc/interrupts
        ;;
    *)
        echo "usage: $0 logs|cells|irqs" >&2
        exit 2
        ;;
esac
