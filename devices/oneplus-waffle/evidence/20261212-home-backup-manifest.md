# SPDX-License-Identifier: AGPL-3.0-or-later
/home -> workstation backup manifest (2026-12-12, prerequisite 2 for
the 50/50 c1 split; prerequisite 1 = M8 GPT backup b7a13740/dac6ae36)

Final: /home/alaxendol/Develop/fap-backups/20261212-phone-home/
  63 GB, 538,522 files, 0 'Permission denied' lines, no rsync error
  (log: /tmp/opencode/home-backup3.log on the workstation)

Pass history (methodology for the next backup):
  pass 1 (phone-user sender, rsync -aHAX --numeric-ids): 62 GB,
    536,284 files, 513 'Permission denied' on root-only files under
    /home/phone/atl-root/etc (0400 shadow etc.); exit 23.
    Two shadow files fetched manually via 'echo pass | sudo -S cat'
    (shadow ecb9096f..., shadow- 088746e4...).
  pass 2 (--rsync-path='echo pass | sudo -S rsync'): FAILED rsync
    code 12 'error in rsync protocol data stream' - the echo pipe
    replaces the ssh data channel as the remote rsync's stdin.
    Trap documented in /home/phone/sudo-rsync.sh.
  pass 3 (--rsync-path=/home/phone/sudo-rsync.sh, which runs
    SUDO_ASKPASS=/home/phone/askpass.sh sudo -A rsync "$@"):
    clean - sudo authenticates via the askpass helper and stdin
    stays the ssh socket. Incremental over pass 1's tree.

Restore into the new fap_home after the c1 repartition:
  rsync -aHAX --numeric-ids --rsync-path=/home/phone/sudo-rsync.sh \
      ~/Develop/fap-backups/20261212-phone-home/ atl-oneplus12:/home/
  (the --rsync-path root wrapper is REQUIRED, same as pass 3 above:
  a plain phone-user restore cannot mkdir /home/atl-root,
  /home/.waydroid-images or /home/.var-lib-flatpak/* - 11
  'Permission denied' + skipped dirs on the 2026-12-12 pass 1.)
