# SPDX-License-Identifier: AGPL-3.0-or-later
# 0212 camera-provider serve wiring (0158 step 3): the deployed
# binary now speaks binder - `serve_node` (no handle-0 claim)
# + `target_handle` router (0 -> ICameraProvider, 1..3 ->
# ICameraDevice); smoke mode contract kept; exit 3 gate
# unchanged (2026-12-17, boot unchanged, no flash)

## Goal

Make `waydroid-camera-provider` actually serve the handles it
advertises (0211 note: `device.rs` was unit-tested but not
reachable from `main()`'s smoke path), without stealing
handle 0 from `waydroid-host-sm` (0209 domain model).

## What changed

- `binder-core::serve`: split the loop body into
  `serve_loop`; `serve()` = `BINDER_SET_CONTEXT_MGR` + loop
  (host-sm, context manager), NEW `serve_node()` = loop only
  (provider, non-context-manager node). Unit test
  `serve_claims_and_serve_node_does_not` pins the claim
  difference via `FakeDevM.claimed` (BR_DEAD_REPLY ends the
  loop).
- `camera-provider::main`: two modes -
  - no args: SMOKE (0210 contract) - print the three
    `device@1.0/internal/0..2` ids, exit 0;
  - `waydroid-camera-provider /dev/host_binderfs/binder`:
    `LinuxBinder::open` (exit 3 on the 0209 missing-domain
    gate) then `serve_node` with the router
    `target_handle` 0 -> `BnCameraProvider::dispatch`,
    1..=3 -> `BnCameraDevice::dispatch_handle`,
    else (sessions `100+N`) -> MVP empty reply until the
    `ICameraDeviceSession` surface (step 4).
- **PINNED AS ASSUMPTION**: the driver's server-side
  `target_handle` for locally-created objects follows
  creation order (provider=0, devices=1..3). libbinder
  itself routes by the `flat_binder_object` `cookie` - the
  robust key - so the 0213 on-device cross-check must confirm
  or re-key this before step 4.

## Evidence (phone, sudo install, 0210/0211 path 1)

- md5 chain workstation -> `/usr/local/bin` identical:
  `waydroid-host-sm cec472501b41b19928f618bb9f35844d`
  (rebuilt against changed binder-core),
  `waydroid-camera-provider c2a31852783861e417c71c16bbf8c8bc`.
- `waydroid-camera-provider` (no args) exit 0 + the three
  ids - smoke contract preserved.
- `waydroid-camera-provider /dev/host_binderfs/binder`
  exit 3: `/dev/host_binderfs/binder: No such file or
  directory (os error 2) (0209: host binderfs domain
  missing)` - same owner-Image gate as host-sm, now on the
  provider's production open path.
- `waydroid-host-sm` exit 3 (unchanged).

## Offline gate

`cargo fmt` + `cargo clippy --workspace --all-targets` clean;
`cargo test --workspace` 29 passed (10 binder-core incl. the
new claim test, 14 camera-provider incl. the router test,
5 host-sm); `./tools/check-spdx.sh` green.

## Verdict

- **POSITIVE (offline + deploy)**: the provider binary is now
  binder-capable end-to-end behind the same exit-3 gate; the
  smoke/deploy contract from 0210 is untouched.
- Unchanged gate for 0158 runtime: the owner-side boot Image
  with in-tree binderfs; then `serve_node` runs and the
  `target_handle` ordering assumption gets its on-device
  cross-check (0213).
