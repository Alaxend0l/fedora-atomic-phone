# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0089 (2026-12-13, boot 7, owner-authorized "write the disk"):
# repair of the fap-home ext4 corruption that caused the boot-7
# black screen, and the named EBUSY pitfall that blocked the first
# fsck attempts.

== Context ===============================================================
Boot 7 (13:16:34) incident (pinned in 20261213-0087-front-2ph-ab-findings.md):
systemd-fsck@fap-home exit 4 retry loop ("Directory inode 14417975,
block #0, offset 0: directory corrupted") -> unit storm -> sddm
UnitAllocationFailed -> ~2 min black screen; fap-home (sda15, 224 GB,
c1 start 64039788 = 81,920 B off a 256-LBA boundary - the named risk
candidate) left UNMOUNTED, /home/phone an empty root-fs scaffold.
Agent held the disk write until the owner authorized ("write the
disk", 13:33).

== EBUSY pitfall (named) =================================================
`e2fsck -f -y /dev/disk/by-label/fap-home` -> "is in use" exit 8
THREE times despite:
- `findmnt /home/phone` empty, no swap, no /sys holders, `lsof`
  silent, no other mount namespace referencing sda15 (full ns scan);
- `systemctl stop udisks2` (udisksd pid 694 stopped) - still EBUSY.
Root cause found via `systemctl list-units --all 'systemd-fsck*'`:
the retry-loop unit
`systemd-fsck@dev-disk-by\x2dlabel-fap\x2dhome.service` was still
`activating (start)` - each restart attempt opens the block device,
and between attempts the unit holds it (raw `O_EXCL` probe:
errno 16 EBUSY on /dev/sda15; also note /dev/block/sda15 does NOT
exist on this image - ENOENT - use /dev/sda15 or the by-label link).
Fix: `systemctl stop 'systemd-fsck@dev-disk-by\x2dlabel-fap\x2dhome.service'`
+ `reset-failed` -> device free.

== Repair ================================================================
13:35:12-13:35:14 `e2fsck -f -y /dev/disk/by-label/fap-home` exit 1
(errors fixed, "FILE SYSTEM WAS MODIFIED"):
Pass 2 (the boot-time offender):
  Directory inode 14417975, block #0, offset 0: directory corrupted -> Salvage yes
  Missing '.' in inode 14417975 -> Fix yes
  Entry '..' has invalid inode # 1921475500 -> Clear yes
  two entries with illegal characters (NUL-padded garbage) -> Fix yes
  offset 392 corrupted -> Salvage yes
  entry rec_len 40995 should be 41007 -> Fix yes
Pass 3: '..' in **/phone/.cache/mesa_shader_cache/84** (14417975)
repointed to /phone/.cache/mesa_shader_cache (14417951) - the
corrupt directory was a mesa shader-cache subdirectory (cache, not
user data).
Pass 4: ref counts fixed (14417951 254->253); orphan inode 14418790
connected to /lost+found.
Pass 5: 439774/14942208 files, 17523322/59746447 blocks.

== Post-state ============================================================
After the fsck completed, the disk's udev event let the normal
`/home` mount succeed without a reboot: findmnt shows /dev/sda15 on
/home, 224G 63G 150G 30%.
/home/phone contents restored - 120 .sh/.ko entries; byte-exact
spot checks: rear-verify-sfmt.sh b5500c47 (same as the workstation
backup), qcom-camss-0079-live.ko fccb8c3e, qcom-camss-0087.ko
dd4cc426.
Next owner reboot (boot 8) should fsck-clean; the /tmp-based run
scripts can go back to /home/phone paths.

== Verdict ===============================================================
fap-home corruption REPAIRED (owner-authorized disk write). Named
pitfall: a retrying `activating (start)` systemd-fsck@<dev> unit
holds its device EBUSY - `systemctl stop` that unit before any
manual e2fsck, regardless of lsof/findmnt looking idle. Corruption
sat in a mesa shader-cache subtree; no evidence of app/camera data
loss (orphan inode 14418790 -> lost+found only). The c1
256-LBA-alignment candidate remains open for WHY (this is now
proof it can bite, not root cause); keep monitoring.
