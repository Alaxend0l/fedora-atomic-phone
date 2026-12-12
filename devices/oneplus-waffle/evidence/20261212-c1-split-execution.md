# SPDX-License-Identifier: AGPL-3.0-or-later
# c1 50/50 split — execution and /home restore verification (2026-12-12)

Closes the split milestone opened by `fap-repartition-c1.sh`
(repo md5 `5332a9ce`, dry-run-validated in `ae8da2e`). Prerequisites
pinned beforehand: M8 GPT backups (`b7a13740`/`dac6ae36`, header CRC
verified, 3 copies — `evidence/gpt/`) and the 63 GB `/home` backup
manifest (`20261212-home-backup-manifest.md`, 538,522 files).

## The write window (explicit owner "go")

- Pre-write state: `qbootctl -s a` staged slot a, battery 100 %.
  (The agent-run `qbootctl -s a` + reboot remain the flagged
  deviation in the earlier evidence, not re-litigated here.)
- `fap-repartition-c1.sh` rewrote LUN 0's GPT: `sda13` `super`
  extents UNTOUCHED (`99052-4293355`, 16 GiB — Option A held, the
  24.0-20261210 image set was never flashed), `sda14` `userdata`
  shrunk, `sda15` `fap_home` appended.
- Recovery's "can't load Android system, data may be corrupt" on
  first slot-a boot = the expected symptom of virgin `userdata`;
  owner ran **Factory data reset** (safe: sda14 only + regenerated
  dm-default-key keys; `super`/`fap_home`/backups untouched).
- Slot b switch to Fedora: owner's hands (`qbootctl`/fastboot by
  the owner; the agent's `fastboot --set-active=b` job timed out
  waiting because the owner had already flipped it — no extra
  write).

## Final on-disk table (read-only `sfdisk -l /dev/sda`, 2026-12-12)

```
Disk /dev/sda: 472.21 GiB, 507028439040 bytes, 123786240 sectors
Units: sectors of 1 * 4096 = 4096 bytes
Disklabel type: gpt
/dev/sda13    99052   4293355   4194304    16G unknown        -> dm -> fap_root 8G  -> /
/dev/sda14  4293356  64039787  59746432   227.9G Linux filesystem (f2fs, Android /data)
/dev/sda15 64039788 123786234  59746447   227.9G Linux filesystem (ext4 LABEL=fap-home -> /home)
```

Caveats pinned as predicted/documented:
- `partprobe` is absent on the phone (the script handles re-read
  without it).
- `sda15` start `64039788` is 81,920 B off a 256-LBA boundary
  (mkfs.ext4 warned "alignment is offset by 81920 bytes"); the
  dry-run had predicted a different alignment shift
  (`4293376`/`64039936`). Harmless for now; next to item 3
  (alignment I/O measurement) in Next steps.
- `fap_root` remains exactly 8 GiB (`8589934592 B`), 84 % used at
  the last check — the resize follow-up stays open.
- `home.mount`/`var-lib-flatpak.mount` unmasked; `findmnt` shows
  `/home` = sda15 ext4 and `/var/lib/flatpak` = the
  `sda15[/.var-lib-flatpak]` bind.

## First slot-b boot: the black screen (root cause + fix)

Fresh `fap_home` had no `/home/phone`, so `sddm-helper` died on
`chdir(/home/phone)` on every greeter attempt (ssh warned "Could
not chdir to home directory"); `loginctl` showed session 680 on
tty1 with no greeter, while `card1-DSI-1: connected` proved the
display path was healthy. Fix: `mkdir -p /home/phone && chown
1000:1000 && chmod 700` + `systemctl restart sddm` → greeter back
(owner confirmed). The `uptime 1 min` vs sddm `21min ago` skew is
the known PMIC-RTC pre-chrony jump, not a second boot.

## Restore verification (the gate for the full-DT-dump item 3a)

- Pass 1 (phone-user rsync, as the manifest's snippet said):
  30,880/538,522 files — 11 top-level `Permission denied`
  (`/home/atl-root`, `/home/.waydroid-images`,
  `/home/.var-lib-flatpak/*` can't be mkdir'd by uid 1000 on a
  root-owned `/home`) + a mid-run broken pipe (code 255). The
  manifest snippet now carries `--rsync-path=/home/phone/sudo-rsync.sh`
  (`c803785`).
- Pass 2 (`--rsync-path=/home/phone/sudo-rsync.sh`, sudo -A via
  `askpass.sh` so stdin stays the ssh socket — the pass-3
  methodology from the manifest): 538,518/538,522, 4 denials —
  the sender couldn't open the workstation copies of
  `phone/atl-root/etc/{shadow,shadow-,gshadow,gshadow-}`, saved
  during backup with mode `--w-------` (0200, **no read bit**).
- Pass 3 (`chmod 0600` the four copies, targeted rsync): final
  **`find /home -type f` = 538,522 — exact manifest match**, and
  the four hashes equal the manifest's manually-fetched values:
  `shadow ecb9096f…`, `shadow- 088746e4…`,
  `gshadow 9941f7ff…`, `gshadow- d8ceecf1…` (on-phone modes
  `-rw------- phone:phone`).
- Totals: `du -sh /home` = 63 G, `df` 63 G used / 150 G free
  (30 %), `systemctl is-system-running` = running, sddm active.

**Split milestone: CLOSED.** Consequence: the queued full
live-vendor-DT tree dump (Next steps 3a,
`evidence/dt/README.md`) is now unblocked for the next slot-a
boot.
