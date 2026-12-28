# SPDX-License-Identifier: AGPL-3.0-or-later
# Run as root on the OnePlus host. The Android session itself remains the
# uid-1000 Waydroid session; root is only needed by the waydroid CLI to issue
# shell/container commands and to read the host-side provider/kernel evidence.
set -u
prefix=${1:?usage: open-camera-probe.sh OUTPUT-PREFIX [CAMERA_ID]}
camera_id=${2:-0}
logcat="/home/phone/${prefix}-logcat.txt"
dumpsys="/home/phone/${prefix}-dumpsys.txt"
provider="/home/phone/${prefix}-provider.txt"

waydroid shell logcat -c >/dev/null 2>&1 || true
timeout 55 waydroid logcat >"$logcat" 2>/dev/null &
logcat_pid=$!
sleep 1
waydroid shell am force-stop net.sourceforge.opencamera
waydroid shell -- am start -W -n net.sourceforge.opencamera/.MainActivity \
  -a android.media.action.STILL_IMAGE_CAMERA \
  --es camera_id "$camera_id" >"/home/phone/${prefix}-launch.txt" 2>&1 || true
sleep 18
waydroid shell dumpsys media.camera >"$dumpsys" 2>&1
kill "$logcat_pid" 2>/dev/null || true
wait "$logcat_pid" 2>/dev/null || true
journalctl -b --no-pager -u waydroid-camera-provider | tail -180 >"$provider"

cat "/home/phone/${prefix}-launch.txt"
echo "== dumpsys =="
head -100 "$dumpsys"
echo "== app/camera errors =="
grep -E 'net.sourceforge.opencamera|Camera2|CameraDevice|CameraDeviceSession|CameraProviderManager|configureStreams|processCaptureRequest|open\(|UNEXPECTED|BAD_TYPE|Transaction error|Number of camera|Camera3|CameraService' "$logcat" | tail -220 || true
echo "== provider =="
tail -100 "$provider"
