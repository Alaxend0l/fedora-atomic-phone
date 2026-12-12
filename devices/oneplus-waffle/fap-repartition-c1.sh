#!/bin/bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# fap-repartition-c1.sh - Fedora/LineageOS 50/50 userdata split (option c1)
#
# Shrinks LUN 0's `userdata` to ~half and adds `fap_home` for the rest,
# re-formats both (f2fs cannot shrink; metadata encryption regenerates
# keys on first Android boot - documented c1 cost: LineageOS /data wipe),
# then mounts fap_home at /home for the restore step.
#
# Prerequisites (pinned before running):
#   - M8 GPT backup: evidence/gpt/sda-gpt-{primary,secondary}.img
#     (b7a13740 / dac6ae36), header CRC verified, 3 copies;
#   - Fedora /home backup complete (rsync log + file count recorded);
#   - gdisk on the phone (dnf5 on the container-image rootfs, DONE
#     2026-12-12). WHY sgdisk, not fdisk: fdisk 2.42.4 has NO GPT
#     PARTNAME edit (dry run: expert-mode `N` = "unknown command") and
#     names are what /dev/disk/by-partlabel and the fstab need;
#   - battery > 50%, owner present (destructive window).
#
# GPT facts (from the M8 backup, 4096-byte LBAs, sda = 123786240 LBAs):
#   sda13 super:    99052   - 4293355   (16 GiB, never touched)
#   sda14 userdata: 4293356 - 123786234 (119492879 LBAs = 455.8 GiB)
# The tail is split in half (128 KiB-quantized):
#   half   = (119492879 / 2) / 32 * 32 = 59746432
#   target userdata: 4293356 - 64039787, fap_home: 64039788 - 123786234
# Dry-run facts (mini-vm, loop0 -b 4096 over a 123786240-LBA image,
# mirroring the real geometry - a 1-LBA-short image silently behaved
# oddly, so match the size exactly): sgdisk aligns NEW partitions to
# 256-LBA boundaries by default (`-a 0` is rejected: "Attempt to set
# partition alignment to 0!"), so the realized table is
#   userdata: 4293376 - 64039787   (227.9 GiB, f2fs)
#   fap_home: 64039936 - 123786234 (227.9 GiB, ext4)
# The +180/+148 LBA nudges are harmless (both are re-formatted) and
# `super`/everything before it keeps its stock odd boundaries. sgdisk
# writes on exit by default; the trailing -w is explicit, not needed.
# Recreated partitions get type GUID 8300 (Linux filesystem) instead
# of stock 'unknown' - Android and the Fedora initramfs address them
# via PARTNAME (/dev/disk/by-partlabel), not the type.
set -euo pipefail

DISK=/dev/sda
UM_START=4293356
LAST=123786234
TOTAL=$(( LAST - UM_START + 1 ))           # 119492879
HALF=$(( (TOTAL / 2) / 32 * 32 ))          # 59746432
UM_END=$(( UM_START + HALF - 1 ))         # 64039787
FH_START=$(( UM_END + 1 ))                # 64039788

# Guard: current table must match the M8 backup layout exactly.
sgdisk -p "$DISK" | grep -Eq '^ *14[[:space:]]+4293356[[:space:]]+123786234' || {
  echo "unexpected partition table - aborting"; sgdisk -p "$DISK"; exit 1; }

echo "current: userdata $UM_START-$LAST ($TOTAL LBAs)"
echo "split:   userdata $UM_START-$UM_END  fap_home $FH_START-$LAST"

# 1. GPT write (the risky step; rollback = dd the M8 images back)
sgdisk -d 14 \
       -n 14:$UM_START:$UM_END -c 14:userdata \
       -n 15:$FH_START:$LAST   -c 15:fap_home \
       -w "$DISK"
partprobe "$DISK" 2>/dev/null || true
udevadm trigger --subsystem-match=block
udevadm settle
ls -l /dev/disk/by-partlabel/userdata /dev/disk/by-partlabel/fap_home
sgdisk -p "$DISK" | grep -E 'userdata|fap_home'

# 2. format fresh (Android regenerates the dm-default-key key dir on
#    first slot-a boot - the c1-documented wipe; label for humans,
#    by-partlabel for the mount)
mkfs.f2fs -f /dev/disk/by-partlabel/userdata
mkfs.ext4 -q -L fap-home /dev/disk/by-partlabel/fap_home

# 3. mount at /home on Fedora (data restore runs after the slot-a
#    first boot, then reboot slot b and rsync the backup back)
mount /dev/disk/by-partlabel/fap_home /home
echo "repartition done; now boot slot a (fresh LineageOS /data)"
