# SPDX-License-Identifier: AGPL-3.0-or-later
# 0211 Rust daemon refresh deploy (0158 steps 2-3 wiring):
# `waydroid-host-sm` now carries the real `serve()` loop and
# `waydroid-camera-provider` gains `BnCameraDevice`
# (`getCameraCharacteristics` reply half); re-deployed to the
# phone's `/usr/local/bin`, `host-sm` exit 3 gate unchanged
# (2026-12-17, boot unchanged, owner-side flash untouched)

## Goal

Re-deploy `services/waydroid-aidl/` after the offline commits
(`CD_*` method codes + `write_camera_metadata` in `binder-core`,
new `camera-provider::device` `BnCameraDevice`, and `host-sm`
`main()` wired to `serve::serve(&LinuxBinder, registry::dispatch)`)
using the 0210 agent-side path 1, and re-smoke both binaries.

## How (0210 procedure replayed)

1. `cargo build --release --target aarch64-unknown-linux-musl`
   -> static stripped aarch64 ELFs. Build from INSIDE the
   workspace directory: `cargo build --manifest-path
   <path>/Cargo.toml` run from the repo root does NOT load
   the workspace `.cargo/config.toml` (cargo discovers
   config from the CWD upward, not the manifest's dir), and
   the link dies with `ld.bfd: unrecognized option
   '--fix-cortex-a53-843419'` despite the committed
   `[target.aarch64-unknown-linux-musl] linker = "rust-lld"`;
   `RUSTFLAGS="-C linker=rust-lld"` also works (0210 note
   refined - the config file is correct, the invocation cwd
   was not).
2. `scp` to `/home/phone`, `sudo install -m 755` to
   `/usr/local/bin`.
3. Pitfalls pinned today:
   - ssh host alias is `atl-oneplus12` (`HostName
     waffle.local`, `HostKeyAlias oneplus12` in `~/.ssh/
     config`); bare `ssh oneplus12` fails `Could not resolve
     hostname` - `HostKeyAlias` validates keys, it is not a
     resolvable name.
   - the secrets file `~/.config/opencode/secrets/
     phone-pass.env` defines `PHONE_SUDO_PASS`, NOT
     `PHONE_PASS`; `$PHONE_PASS` expanded to the empty
     string inside the single-quoted remote command and
     sudo burned one "Sorry, try again." + "no password was
     provided". Interpolate as `ssh ... "echo
     '$PHONE_SUDO_PASS' | sudo -S ..."` (local double
     quotes, inner single quotes, `\$?` escaped).
   - `/tmp/opencode` is swept periodically by the harness
     host (a 16:30 binary was gone by 11:43 the next day);
     copy build artifacts and deploy within one step.

## Evidence (phone, as root via sudo)

- md5 chain (workstation -> phone, no drift):
  `waydroid-host-sm 66c198d8d09bfe64352f366687b2d11e`
  (NEW: `serve()` loop + `LinuxBinder::open` in `main()`),
  `waydroid-camera-provider 126c0ca62a2e64ff75151334ea5c24ed`
  (UNCHANGED from 0210 - the new `device.rs` module is not
  yet reached by `main()`'s smoke path, which only prints
  the id table).
- `waydroid-camera-provider` exit 0:
  ```
  ICameraProvider/internal/0: device@1.0/internal/0 (lyt808 (standard, CSID1))
  ICameraProvider/internal/0: device@1.0/internal/1 (ov64b (telephoto, CSID0))
  ICameraProvider/internal/0: device@1.0/internal/2 (imx581 (ultrawide, CSID2))
  ```
- `waydroid-host-sm` exit 3:
  `/dev/host_binderfs/binder: No such file or directory (os
  error 2) (0209: host binderfs domain missing)` - the same
  documented owner-side in-tree-binderfs boot Image gate;
  now reached through `LinuxBinder::open` instead of
  `File::open`, which is the code path `serve()` will use
  once the node exists.

## Offline gate (workstation, before deploy)

- `cargo fmt` + `cargo clippy --workspace --all-targets` clean;
  `cargo test --workspace` 27 passed (9 binder-core + 13
  camera-provider incl. 5 new `BnCameraDevice` tests + 5
  host-sm registry).
- `./tools/check-spdx.sh` green.

## Verdict

- **POSITIVE**: the agent-side path 1 round-trip (build ->
  scp -> install -> smoke) replays cleanly with the new
  wiring; `host-sm`'s exit 3 still matches the 0209 blocker,
  now via the production `LinuxBinder::open` call.
- Unchanged gate for the RUNTIME half of 0158 steps 2-4: the
  owner-side boot Image with in-tree binderfs
  (`host_binder`/`host_ns`). `BnCameraDevice::dispatch_handle`
  (handle N -> `CAMERAS[N-1]`, `getCameraCharacteristics`
  answering the `metadata.rs` blob as a `CameraMetadata`
  `byte[]`, `open` returning a placeholder session handle
  100+N, torch calls answering unsupported/-1 per D27) is
  unit-tested and waits only for `serve()` to run.
