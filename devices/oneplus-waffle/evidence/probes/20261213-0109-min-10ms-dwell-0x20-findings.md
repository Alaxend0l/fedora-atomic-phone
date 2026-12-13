# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0109 (2026-12-13, run 73/boot 25): re-adding 0105
# (detect at slave_addr 0x20) with the 0110-VENDOR-NAMED
# >=10 ms power_off dwell (msleep(10) as the last
# power_off statement, matching power_down_advance .264 ->
# power_up_advance .274 = 10 ms) still NAKs at the detect
# gate: NEGATIVE. The address cell stays closed under fap
# sequencing; the vendor's own first-try 0x20 failure is
# best explained by its differing init content (0101 axis,
# CLOSED), not the dwell time.

== Boot 25 detect gate (the primary readout) =================
[    6.032378] imx615 3-0010: failed to read sensor ID from 0x0016: -5
[    6.033538] imx615 3-0010: failed to find sensor: -5
[    6.047509] imx615 3-0010: probe with driver imx615 failed with error -5
uptime -s 2026-12-13 19:11:26 (fresh RTC); disk ko md5
5bbc8e60 verified; no 'identified successfully' line.
Identical -5 to 0105/run 70 (7803890, boot 20) despite the
10 ms floor -> the dwell is NOT the missing condition for
0x20; the entity stays 3-0010 (DT reg 0x10) with the
driver probing 0x20 (0105 hunk).

== Staging / variable isolation =============================
65-patch build 1797185188 ('applied: 0105' log line 61,
'applied: 0109' line 65); imx615.ko 5bbc8e60; qcom-camss
ad85b9d5 byte-identical. Vs the 0105 build 4f8be019 the
imx615 delta is 0107/0108 order hunks (both CLOSED, runs
71-72) + msleep(10) at power_off's end - the single new
cell.

== Collateral: boot 25 display + fap-home anomalies =========
Neither caused by the ko; both pinned for later triage:
- BLACK CONSOLE despite healthy display stack: ssh alive,
  card1-DSI-1 'connected/enabled/dpms On', 'fbcon: Taking
  over console', vtcon1 bind=1, systemctl --failed empty,
  dmesg no DRM/panel errors. setterm -blank 0 -powerdown 0
  + chvt 1/0 did not restore visible output; writing
  dpms via sysfs is 'Permission denied'; /sys/class/
  backlight present but EMPTY (no brightness device
  registered this boot).
- fap-home (sda15, 227.9G) NOT MOUNTED: /home/phone showed
  the stale rootfs dir (Desktop/... + old rv-*.raw), so
  the backup kos (imx615-0108-live.ko etc.) were invisible
  ('cp: cannot stat ... No such file or directory');
  journalctl shows NO systemd-fsck@...fap-home entry this
  boot (unit never ran). No 0109-code path touches the
  display or fap-home; suspect an unlucky boot, verify on
  boot 26 (revert ko already staged on disk).
- Recovery (0105 pitfall #9 applies): failed-probe ko NOT
  hot-restorable; /lib/modules/.../imx615.ko reverted to
  87f9dfed from the workstation copy /tmp/opencode/
  imx615-0108.ko (md5 verified on the phone) - ONE owner
  reboot restores the 0x10 baseline + fap-home + console.

== Verdict ==================================================
0109 CLOSED NEGATIVE: the 0110-named 10 ms power-down gap
does not flip the 0x20 detect gate. Named-address cell
remains NEGATIVE on fap; 0105 (7803890) stands with the
dwell axis now also excluded. Remaining 0110-named host/
row candidates go next per owner ruling: 0111 = host
link_freq/Datarate (358.15 MHz / 716300000 vs 840000000),
0112 = CSIPHY4 timer_clk 400 MHz (re-ground 0079's 480
against 6.1 clk_summary), 0113 = mode row width 3280
(0xcd0-era QC row vs mode_3264x1856).

== ADDENDUM: boot 26 verification + owner-approved fsck =====
Boot 26 (uptime -s 2026-12-13 19:28:26, ko 87f9dfed on
disk): detect baseline restored ('id 0x0615, fab 0xb4' at
3-0010). fsck STILL exit 4 (same 'Directory inode
14417975' - corruption persistent, not transient).
**fb0 STILL absent on boot 26** (/dev/fb* missing,
/sys/class/graphics only 'fbcon') - black console
persists across reboots: fap_boot/display-bringup suspect
(chronic, not a one-boot race); headless A/B unaffected.

Owner-authorized offline repair (boot 26): the failed
systemd-fsck@ unit sat in an auto-restart loop
(home.mount queued job re-spawning fsck.ext4 -> 'is in
use' exit 8 three times); clearing required
'systemctl cancel <job>' + mask/stop/unmask around
'e2fsck -f -y /dev/disk/by-label/fap-home' (exit 1,
'FILE SYSTEM WAS MODIFIED'). Corruption localized:
/phone/.cache/mesa_shader_cache/84 (inode 14417975) -
'.'/'..' entries + rec_len/illegal-char damage salvaged,
2 inodes reconnected to lost+found, refcounts fixed.
mesa_shader_cache (GPU-written, boot-critical? no) fits a
mid-shutdown UFS flush-loss window. After repair
home.mount starts clean; backup chain verified:
imx615-0108-live.ko 87f9dfed, imx615-0109.ko 5bbc8e60,
imx615-0108.ko 87f9dfed (41 kos visible under /home/phone
again). Pitfall pinned: systemd-fsck@ failure loop needs
job cancel + mask, not just stop; 'mount | grep fap-home'
misses the '/dev/sda15 on /home' line - use findmnt.
