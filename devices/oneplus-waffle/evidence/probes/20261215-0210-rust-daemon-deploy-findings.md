# SPDX-License-Identifier: AGPL-3.0-or-later
# 0210 Rust daemon deploy (0158 plan, agent-side path 1): static
# aarch64-musl cross-builds run on the phone's Fedora host via
# /usr/local/bin - no image flash; `waydroid-host-sm` exits 3
# exactly as 0209 predicted (no host binderfs domain)
# (2026-12-15, boot unchanged, owner-side flash untouched)

## Goal

Deploy `services/waydroid-aidl/` (commits `0f688e1`..`50dd7ad`)
to the phone WITHOUT `just flash` (owner-gated) using the
writable-overlay path, and smoke-run both binaries.

## How

1. Workstation cross-build (x86_64 host):
   `rustup target add aarch64-unknown-linux-musl`;
   `cargo build --release --target aarch64-unknown-linux-musl`
   -> fully static, stripped aarch64 ELF (390-393 KB each).
   `.cargo/config.toml` sets `linker = "rust-lld"` for the
   target: without it the host `cc` fed x86_64 `ld.bfd` the
   aarch64-only `--fix-cortex-a53-843419` flag
   ("unrecognized option", commit message of `50dd7ad`).
2. `scp` to the phone ssh user's home (`/home/phone` - the
   ssh login is `phone`, NOT `alaxendol`; a first install
   attempt using `/home/alaxendol/...` failed with
   `cannot stat`, `scp -q` had hidden nothing because the
   transfer itself succeeded).
3. `sudo install -m 755 /home/phone/waydroid-* /usr/local/bin/`
   then `rm` the home copies.

## Evidence (phone, as root via sudo)

- md5 chain (workstation -> phone, no drift):
  `waydroid-host-sm b0a5638759dff10afddc83d59d90a457`,
  `waydroid-camera-provider 126c0ca62a2e64ff75151334ea5c24ed`
  identical before and after `install`.
- `/usr/local` on this bootc image is a REAL writable
  directory (`drwxr-xr-x root`, dated Nov 20, `findmnt`
  shows no separate mount) - sudo writes land without an
  ostree overlay surprise; still root-writable only, agent
  sudo path as permitted.
- `waydroid-camera-provider` exit 0:
  ```
  ICameraProvider/internal/0: device@1.0/internal/0 (lyt808 (standard, CSID1))
  ICameraProvider/internal/0: device@1.0/internal/1 (ov64b (telephoto, CSID0))
  ICameraProvider/internal/0: device@1.0/internal/2 (imx581 (ultrawide, CSID2))
  ```
- `waydroid-host-sm` exit 3:
  `/dev/host_binderfs/binder: No such file or directory (os
  error 2) (0209: host binderfs domain missing)` - the
  binary's documented gate on the owner-side in-tree-binderfs
  boot Image.

## Context checks (unchanged from 0209)

- LXC config still carries the 0209 final line
  `lxc.mount.entry = /dev/anbox-binder dev/host_binder ...`
  (the cancelled background sed predates the committed
  state; no cleanup needed).
- `waydroid status`: `Session: RUNNING / Container: FROZEN`
  (idle-suspend is normal), `waydroid-container active`.

## Verdict

- **POSITIVE**: path 1 works end-to-end - cross-compiled
  static binaries deploy to the phone's `/usr/local/bin` with
  md5-verified integrity and run natively; `host-sm`'s exit 3
  matches the 0209 blocker precisely.
- Still gated for the RUNTIME half of 0158 steps 2-4: the
  owner-side boot Image with in-tree binderfs
  (`host_binder`/`host_ns`), after which `BINDER_SET_
  CONTEXT_MGR` + the `serve()` loop (unit-tested in
  `50dd7ad`) plug into `/dev/host_binderfs/binder`, and the
  pinned AIDL method-code/tag assumptions get their on-device
  cross-check.
