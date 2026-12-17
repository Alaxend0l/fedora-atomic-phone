# SPDX-License-Identifier: AGPL-3.0-or-later
# 0213-prep Rust-binder boot Image: the 7.4-rc3 waffle-voice tree
# carries ONLY the Rust binder (ANDROID_BINDER_IPC_RUST; the C
# ANDROID/ANDROID_BINDERFS symbols are gone), waffle.config already
# sets it, and the installed phone Image predates those lines
# (`mount -t binderfs` -> unknown filesystem) - so the 0158 gate is
# a NEW owner-flashed Image from main (2026-12-17, no flash yet)

## Goal

Prepare the owner-side boot Image that gives the host an in-tree
binderfs domain (`/dev/host_binderfs/binder`) for 0158 steps 2-4
(0209 blocker: the Anbox `binder` module has ONE global domain).

## What the 0209-era assumption got wrong (falsified by the build)

- `fap.config` + `CONFIG_ANDROID=y`/`CONFIG_ANDROID_BINDERFS=y`
  (commit `896c536`) guessed the C binder surface: the build's own
  config-check died with `CONFIG_ANDROID: want y, got n` - the
  pinned DaDDevil waffle-voice v7.4-rc3 `drivers/android/Kconfig`
  menu contains ONLY `ANDROID_BINDER_IPC_RUST` (depends on
  RUST/MMU/NET); the C symbols no longer exist in 7.4-rc.
- The right fragment is `devices/oneplus-waffle/build-env/waffle.config`
  (waffle-tree-only; `fap.config` is shared with the Fedora 7.3.4
  tree where `ANDROID_BINDER_IPC_RUST` is absent): it ALREADY
  commits `CONFIG_RUST=y`, `CONFIG_ANDROID_BINDER_IPC_RUST=y`,
  `CONFIG_ANDROID_BINDER_DEVICES=""` (lines 108-110) - reverted
  `896c536` as `a579c66`.

## Phone counter-evidence (why a new Image is truly needed)

On the installed `7.4.0-rc3-fap-waffle+` (boot unchanged):

- `/proc/filesystems` -> only `nodev binder` (no `binderfs`);
- `modinfo binder` -> `filename: (builtin)`, author
  `Wedson Almeida Filho` (the Anbox out-of-tree module);
- `sudo mount -t binderfs binderfs /tmp/bf` -> `unknown filesystem
  type 'binderfs'` (exit 32).

=> the installed boot Image predates the Rust-binder
`waffle.config` lines; a fresh build from current `main` + owner
`just flash` is the gate, exactly as 0209 concluded - now with the
correct Kconfig identity (Rust binder, not C binder).

## Build chain (atl-harness path, mini-vm)

- `atlh waffle-build --detach --repo ~/Develop/fap-0213 --mode ''`
  (slim) on a clean worktree - the mini-vm's main checkout stays
  untouched (dirty C-loop `series` + untracked 0130/0131 kos).
- Sync gotchas pinned: the mini-vm has NO GitHub private key
  (`~/.ssh` = authorized_keys only) -> `git fetch
  /tmp/fap-main.bundle main:refs/remotes/origin/main` from an scp'd
  `git bundle`; `git worktree add` then `git checkout origin/main`
  to move it.
- `main` itself was broken for clean checkouts: `series:35` listed
  `0056-media-imx615-drop-vendor-absent-0xe186-A-B.patch` since
  the 0151-era refresh but the file was never committed (the C
  loop's untracked local copy masked it) - committed as `fda672b`.
- Log-path pitfall (atlh): `ls /tmp/waffle-kernel-*17975*` glob
  missed `...1797506983.log` (substring `17975` is not a prefix) -
  the "status exists but log vanished" mystery was a mis-glob, the
  file is written at launch.
- **`--repo ~/...` quoting trap (root cause of the phantom
  failures)**: every launch with `status=1` within seconds and NO
  log = `cd /home/alaxendol/Develop/fap-0213` (the WORKSTATION
  home!) failed inside the inner `bash -c` before `> {log}` could
  run - the `&&` short-circuits the redirect, but `echo $? >
  {status}` still runs, so the job looks like a 1-second build
  failure. An unquoted `--repo ~/path` on the workstation command
  line is expanded by the LOCAL bash before ssh ever sees it;
  `~ expands remotely` (atlh help) requires quoting:
  `--repo '~/Develop/fap-0213'`, or pass the absolute remote path
  (`/home/alaxendol.guest/Develop/fap-0213` - the mini home is
  `alaxendol.guest`, not `alaxendol`) as done here. `--detach`
  printing the epoch-named paths and exiting 0 makes this look
  like a real build failure; a follow-up atl-harness hardening
  could reject a local-expanded `/home/<user>` path or re-quote
  automatically.

## Stage chain (`kernel` alone is not flashable)

- `fap-waffle-build.sh kernel` builds Image + modules only (exit 0,
  `fragment check: ok` proved the `waffle.config` Rust-binder
  symbols survive `olddefconfig`); the flashable
  `boot_b/fap-boot_b.img` + `ramboot/waffle-uniloader-v4*.img`
  come from the separate `images` stage, which `die`s unless
  `kernel`, `dtb` and `initramfs` ran first ("run kernel, dtb and
  initramfs first").
- Run each stage as its own `atlh waffle-build --target` job:
  `--target 'dtb initramfs images'` (multi-word) poisons the
  unquoted log path (`/tmp/waffle-dtb initramfs images-<epoch>.log`)
  - a follow-up atl-harness hardening could quote `{target}` in
  `launch_argv` (src/waffle.rs:48).
- The podman volume caches the compile, so `dtb` (~45 s),
  `initramfs` (~60 s) and `images` (~90 s) after a fresh `kernel`
  build are quick.

## Verdict

- **Built (2026-12-17, mini-vm, clean worktree `fap-0213` @ `a579c66`)**:
  `kernel` (exit 0, `fragment check: ok`), `dtb`, `initramfs`,
  `images` all exit 0; exported `~/Develop/fap-build/waffle/`
  `boot_b/fap-boot_b.img` (201326592 B, sha256 `90e97bad...`),
  `parts/Image` (35400192 B), `parts/kernel.config` confirms
  `CONFIG_RUST=y`, `CONFIG_ANDROID_BINDER_IPC_RUST=y`,
  `CONFIG_ANDROID_BINDER_DEVICES=""`; BUILDINFO: waffle-voice
  `9359fc74` + 148 patches, `7.4.0-rc3-fap-waffle+`, header v4.
- **Owner gate ready**: fastboot (Power+VolDown) + `just flash`
  (`tools/flash.sh devices/oneplus-waffle output`, boot slot, no
  erase); quick check `mkdir /tmp/bf && mount -t binderfs binderfs
  /tmp/bf && ls /tmp/bf` -> expect fstype `binderfs` with `binder
  binder-control features/`.
- Then agent-side LXC entry retarget + the 0213 probe
  (`BINDER_CTL_ADD`, `service check`, `dumpsys media.camera` 0->3).
- No change to the 0209 blocker model - only the symbol identity
  (Rust vs C binder) and the confirming on-device
  `unknown filesystem type 'binderfs'`.
