# SPDX-License-Identifier: AGPL-3.0-or-later
# Run on the OnePlus host as the uid-1000 phone user. This is the
# reliable post-boot cameraserver restart: stop, kill the old PID, start,
# then capture both the new process's logcat and the framework's own dump.
set -u
prefix=${1:?usage: restart-cameraserver.sh OUTPUT-PREFIX}
logcat="/home/phone/${prefix}-logcat.txt"
dumpsys="/home/phone/${prefix}-dumpsys.txt"

timeout 40 waydroid logcat >"$logcat" 2>/dev/null &
logcat_pid=$!
sleep 1
old=$(waydroid shell pidof cameraserver | tr -d '\r')
echo "old_cameraserver=$old"
waydroid shell stop cameraserver
waydroid shell kill -9 "$old"
waydroid shell start cameraserver
sleep 15
new=$(waydroid shell pidof cameraserver | tr -d '\r')
echo "new_cameraserver=$new"
waydroid shell dumpsys media.camera >"$dumpsys" 2>&1
kill "$logcat_pid" 2>/dev/null || true
wait "$logcat_pid" 2>/dev/null || true

head -35 "$dumpsys"
echo "== new cameraserver errors =="
grep " $new " "$logcat" | grep -E 'associateClass|CameraProviderManager|CameraDevice|CameraDeviceSession|Status|UNEXPECTED|BAD_TYPE|Transaction error|Number of camera' | tail -100 || true
echo "== provider transactions =="
journalctl -b --no-pager -u waydroid-camera-provider | tail -70
