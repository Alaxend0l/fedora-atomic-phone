# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0109-research-2 (2026-12-13, zero build, read-only
# device probing): the on-device CamX power-sequence
# extraction proposed in 20261213-0109-research-lineageos-
# findings.md (a) is BLOCKED on the fap boot - Android
# logical partitions are never activated under Fedora
# Atomic Phone and fap userspace has no lpdump.

== On-device inventory (all read-only) ======================
- /dev/dm-0 = fap_root only ('dmsetup ls' -> fap_root);
  'mount | grep -e vendor -e super' empty; /vendor does not
  exist ('ls: cannot access /vendor: No such file or
  directory'); find /vendor /odm for '*imx615*'/*camx*
  returns nothing (paths absent).
- GPT partlabels exist (ls /dev/disk/by-partlabel: abl_a,
  boot_a, ... and lsblk shows sda13 16G 'super', sda15
  fap_home) but there are NO /dev/disk/by-name symlinks
  (AOSP udev naming absent in fap userspace).
- Tools present: dmsetup, mkfs.f2fs, fsck.f2fs, mount.
  Missing: lpdump (no LP metadata parser), xxd.
- Therefore the vendor logical partition inside sda13
  cannot be located (extent table in LP metadata needs
  lpdump) and cannot be ro-mounted without hand-writing an
  LP metadata parser - against the repo rule 'prefer
  existing packages' (lpdump is AOSP system/extras, not
  packaged in the fap rootfs).

== Where the named constants live ==========================
The QC/OPLUS CamX per-sensor power_up_sequence /
power_down_sequence step lists + delays for imx615 are
compiled data in the vendor camera HAL binaries inside the
vendor logical partition (not XML files in /vendor/etc/
camera - that dir does not exist on this build; OPLUS ships
them inside .so blobs). Reaching them requires either:
(i) an offline firmware workstream - download the OxygenOS
SM8650 super.img from OnePlus OSS on the workstation
(multi-GB), unpack + lpdump/unsparse with AOSP tooling,
then strings/disassemble the sensor HAL - a new side
workstream, no device risk; or
(ii) add lpdump (AOSP extras) to the fap image - a disk
write to fap_root + rebuild, i.e. owner-authorized image
maintenance, for a read that may still end in disassembly.

== Verdict ==================================================
Grounding 0109/rail-order in QC-NAMED CamX constants is not
cheaply reachable on-device; the vendor-named MTK source
(imx615-mtk.c) remains the only file-level anchor. The
sensor-side stageable space ends at: 0109 = XCLR release
before inclk (last non-degenerate permutation, an unnamed
guess) - or declare the search closed and pivot. The offline
firmware extraction stays a candidate workstream (record in
findings, not started).

== Pitfall pinned ===========================================
Under fap, Android logical partitions (super/sda13) are
never dm-activated: no /vendor, no by-name symlinks, no
lpdump - any 'read the vendor partition' plan needs the
offline firmware route or an image change (owner-authorized
write), not just a mount.
