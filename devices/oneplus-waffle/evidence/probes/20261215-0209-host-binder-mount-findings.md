# SPDX-License-Identifier: AGPL-3.0-or-later
# 0209 host-AIDL mount - POSITIVE (plumbing) + BLOCKED (domain
# separation): `/dev/host_binder` appears in the container and
# 0015 `queryHostService` answers `service check` (not found),
# but the host's Anbox `binder` module is ONE global domain -
# a separate handle-0 for `waydroid-host-sm` needs an
# owner-side in-tree-binderfs boot Image (2026-12-15, boot
# 123, no ko change, config backup `config.0209.bak`)

## Hypothesis (0158 ranked step 1)

Add `lxc.mount.entry = /dev/binder dev/host_binder none
bind,rw,create=file 0 0` to
`/var/lib/waydroid/lxc/waydroid/config`, restart the
container, and confirm libbinder 0015 `queryHostService`
reaches handle 0 (the container half of the 0158 host-AIDL
camera route).

## What actually happened (chronology)

1. `config` backed up (`config.0209.bak`), entry appended
   with source `/dev/binder` -> container start FAILED:
   `lxc-start ... ERROR mount_entry: Failed to mount
   "/dev/binder" on ".../dev/host_binder": No such file or
   directory` - the host's `/dev/binder -> /dev/binderfs/binder`
   symlink is DANGLING: the Anbox out-of-tree module's
   binderfs (fstype `binder`, NOT `binderfs`) carries only
   `anbox-binder`/`anbox-vndbinder`/`anbox-hwbinder`/
   `binder-control` + `features/` (extended_error,
   freeze_notification, oneway_spam_detection,
   transaction_report) - no plain `binder` node on boot 123
   (0158's boot-69 observation of the same symlink predated
   this check; the node never existed here).
2. `mount -t binderfs` -> "unknown filesystem type"; the
   correct fstype is `binder` (`mount | grep binder` shows
   `binder on /dev/binderfs type binder` twice - the known
   double-mount). A SECOND mount (`/dev/host_binderfs`)
   SUCCEEDS and shows `binder-control` (minor 506,5) +
   `features/`, but replicating waydroid's own node-creation
   recipe (`drivers.py:allocBinderNodes`:
   `BINDER_CTL_ADD = IOWR(98,1,264)`,
   `struct.pack('256sII', name, 0, 0)`) on the new
   `binder-control` returns `EINVAL` for EVERY name
   (`binder`, `host_binder`, `binder2`) - the Anbox module
   supports node allocation ONLY on its primary mount: ONE
   global binder domain system-wide. The container's own
   servicemanager claims handle 0 of that domain via
   `/dev/anbox-binder` at session start.
3. Re-pointed the entry at the existing `/dev/anbox-binder`:
   container starts clean, `ls /dev/host_binder` ->
   `/dev/host_binder` (POSITIVE: mount plumbing + 0015
   whitelist + `queryHostService` code path all execute;
   handle 0 = the container's own SM, so the host query
   trivially resolves to the same domain).

## Verification (`waydroid shell`, root)

- `waydroid status`: `Session: RUNNING / Container: RUNNING`.
- `waydroid shell ls /dev/host_binder` -> `/dev/host_binder`.
- logcat: `ServiceManager: Waydroid: host-AIDL whitelisted:
  android.hardware.camera.provider.ICameraProvider` (+
  `IAllocator`) in container PIDs 33/70/119/91.
- `waydroid shell service check
  android.hardware.camera.provider.ICameraProvider/internal/0`
  -> `not found` (pre-provider baseline; no open error on
  /dev/host_binder = the mount half works).
- `waydroid shell dumpsys media.camera` ->
  `Number of camera devices: 0` (baseline for 0158 step 3).

## CLI pitfalls pinned

- This waydroid build has NO `start` action: choices are
  `session|container|...`; `waydroid session start` from
  ssh needs `XDG_RUNTIME_DIR=/run/user/1000
  WAYLAND_DISPLAY=wayland-1` (the host compositor is
  `wayland-1`, per `config_session`; the default
  `wayland-0` socket doesn't exist -> "are you running a
  Wayland compositor?" and a silent STOPPED), and
  `waydroid shell` REQUIRES root ("Action "shell" needs
  root access") -> `echo pass | sudo -S -p '' bash -c
  'timeout N waydroid shell ... < /dev/null'`.
- `echo pass | sudo -S cmd </dev/null` - the TRAILING
  redirect REPLACES the pipe as sudo's stdin -> "no password
  was provided"; nest the `< /dev/null` INSIDE `bash -c`.
- `waydroid container start` prints "Container service is
  already running" while the LXC is STOPPED (systemd unit
  no-op); `waydroid session start` with the right Wayland
  env is the working path.

## Verdict

- **POSITIVE**: the container-side gap 0158 identified is
  closed - `/dev/host_binder` exists, 0015 loads the
  whitelist and its `queryHostService` path runs without an
  open failure, baseline `Number of camera devices: 0`.
- **BLOCKED (host side, owner-gated)**: the Anbox `binder`
  module's single-global-domain design means
  `waydroid-host-sm` cannot own a SEPARATE handle 0 on the
  current boot Image - `BINDER_CTL_ADD` on a second mount
  returns EINVAL. 0158's "host handle 0 is unclaimed on
  Fedora" assumption is corrected (ADR 0007 amended): the
  MVP ordering now needs an owner-side boot Image with
  in-tree binderfs (`host_binder`/`host_ns`, droidland-style)
  before `waydroid-host-sm` can register; until then the
  Rust side advances via the hermetic `binder-core` codec
  (`services/waydroid-aidl/`, unit-tested offline).

## Next

- Owner ask: boot Image with mainline binderfs (the fap
  kernel already builds `binder` as a module - in-tree
  `binderfs` with multi-mount node creation).
- Agent-side meanwhile: grow `binder-core` (AIDL message
  framing, `IServiceManager` method codes) against the
  archived 0015 patch + android13 AIDL surface, and prepare
  the `camera_metadata_table_t` serializer for 0158 step 3.
