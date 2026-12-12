#!/bin/bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# fap-repartition-c1.sh - Fedora/LineageOS 50/50 userdata split (option c1)
#
# Shrinks LUN 0's `userdata` to ~half and adds `fap_home` for the rest,
# re-formats both (f2fs cannot shrink; metadata encryption regenerates
# keys on first Android boot - documented c1 cost: LineageOS /data wipe).
#
# Run with /home NOT mounted. Two ways:
#   a) `systemctl mask home.mount var-lib-flatpak.mount && umount
#      /var/lib/flatpak /home` from the running system (ssh stays
#      up; the mask stops systemd remounting during the window;
#      `unmask` afterwards) - PREFERRED, since emergency.target on
#      a phone has no keyboard to answer the root-shell prompt; or
#   b) emergency.target (only the root FS mounts).
# The script REFUSES otherwise: sgdisk -d 14 under a mounted
# /dev/sda14 (or a busy umount) is the classic repartition-
# corruption trap.
#
# Prerequisites (all pinned before running):
#   - M8 GPT backup: evidence/gpt/sda-gpt-{primary,secondary}.img
#     (b7a13740 / dac6ae36), header CRC verified, 3 copies;
#   - M9 super backup (super.img ec05dcc9 + super-lpmeta-1MiB.img
#     d259524a), /home backup manifest 2570bc4 (63 GB, 538522 files);
#   - gdisk on the phone (dnf5, container-image rootfs). WHY sgdisk,
#     not fdisk: fdisk 2.42.4 has NO GPT PARTNAME edit (dry run:
#     expert-mode `N` = "unknown command") and names are what
#     /dev/disk/by-partlabel and the fstab need;
#   - battery > 50%, owner present (destructive window).
#
# GPT facts (from the M8 backup, 4096-byte LBAs, sda = 123786240):
#   sda13 super:    99052   - 4293355   (16 GiB, never touched)
#   sda14 userdata: 4293356 - 123786234 (119492879 LBAs = 455.8 GiB)
# The tail is split in half (128 KiB-quantized):
#   half   = (119492879 / 2) / 32 * 32 = 59746432
#   target userdata: 4293356 - 64039787, fap_home: 64039788 - 123786234
# Dry-run facts (mini-vm, loop0 -b 4096 over a 123786240-LBA image -
# match the real size exactly: a 1-LBA-short image silently produced
# empty tables): sgdisk aligns NEW partitions to 256-LBA boundaries
# by default (`-a 0` rejected: "Attempt to set partition alignment to
# 0!"), so the realized table is
#   userdata: 4293376 - 64039787   (227.9 GiB, f2fs)
#   fap_home: 64039936 - 123786234 (227.9 GiB, ext4 label fap-home)
# The +180/+148 LBA nudges are harmless (both re-formatted) and
# nothing at or before super keeps its exact stock boundaries
# untouched. Recreated partitions get type GUID 8300 instead of
# stock 'unknown' - Android and the fstab address them via
# PARTNAME/LABEL (/dev/disk/by-partlabel, LABEL=fap-home, already
# in /etc/fstab with nofail), not the type.
set -euo pipefail

DISK=/dev/sda
UM_START=4293356
LAST=123786234
TOTAL=$(( LAST - UM_START + 1 ))           # 119492879
HALF=$(( (TOTAL / 2) / 32 * 32 ))          # 59746432
UM_END=$(( UM_START + HALF - 1 ))         # 64039787
FH_START=$(( UM_END + 1 ))                # 64039788

# Guard 0: never run with /home (or its bind) mounted - emergency.target.
if findmnt /home >/dev/null || findmnt /var/lib/flatpak >/dev/null; then
  echo "ABORT: /home or /var/lib/flatpak is mounted - 'systemctl mask home.mount var-lib-flatpak.mount && umount /var/lib/flatpak /home' first"
  exit 1
fi

# Guard 1: the live table must match the M8 backup layout exactly.
sgdisk -p "$DISK" | grep -Eq '^ *14[[:space:]]+4293356[[:space:]]+123786234' || {
  echo "unexpected partition table - aborting"; sgdisk -p "$DISK"; exit 1; }

echo "current: userdata $UM_START-$LAST ($TOTAL LBAs)"
echo "split:   userdata $UM_START-$UM_END  fap_home $FH_START-$LAST"

# 2. GPT write (the risky step; rollback = dd the M8 images back).
sgdisk -d 14 \
       -n 14:$UM_START:$UM_END -c 14:userdata \
       -n 15:$FH_START:$LAST   -c 15:fap_home \
       -w "$DISK"
partprobe "$DISK" 2>/dev/null || true
udevadm trigger --subsystem-match=block
udevadm settle

# Guard 2: both PARTNAME links must exist before formatting anything.
ls -l /dev/disk/by-partlabel/userdata /dev/disk/by-partlabel/fap_home
sgdisk -p "$DISK" | grep -E 'userdata|fap_home'

# 3. format fresh (Android regenerates the dm-default-key key dir on
#    first slot-a boot - the c1-documented wipe; LABEL=fap-home is
#    what /etc/fstab already references for /home).
mkfs.f2fs -f /dev/disk/by-partlabel/userdata
mkfs.ext4 -q -L fap-home /dev/disk/by-partlabel/fap_home

# No manual `mount /home` here: in emergency mode fstab is not
# active, and a hand-mounted /home (without the /var/lib/flatpak
# bind) would be a half-state. The next normal boot mounts both
# from fstab.
echo "repartition done; reboot -> slot a (fresh LineageOS /data), then restore /home"
