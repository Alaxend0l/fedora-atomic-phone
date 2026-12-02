<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
# 0004: Fedora bootc stays the base; Nix is a build-input tool, not end-user packaging

Date: 2026-12-02. Status: accepted.

## Context
As the port aims to grow past the OnePlus 12, the question came up whether to
replace the Fedora Atomic (bootc) base with a NixOS-based system, for its
semi-immutability, declarative config, and reproducible builds.

Two separate benefits get conflated and have to be kept apart:

1. **End-user packaging** — what format users install apps in.
2. **Build reproducibility** — what produces the kernel, `.ko` and DTB
   artifacts the image consumes.

Reality check on each (as of 2026):
- bootc already provides the semi-immutability, rollback and staged-update
  behaviour (ostree/composefs, `bootc upgrade`), and Flatpak is first-class on
  it (see `oneplus12-flatpak-home`, `features.yaml`). postmarketOS — the
  model for "one folder per device" (D3/`docs/decisions/0003`) — scales to
  hundreds of devices without Nix, so multi-device reach does not require it.
- Mobile NixOS has no SM8650/Pineapple support; its per-device level defaults
  to "unsupported". Adopting NixOS would mean funding that port, not
  inheriting it.
- Nix's user surface is a terminal (`nix profile`, flakes, `nix-env`). On a
  touchscreen phone there is no first-class Nix store UI, so it is a poor
  end-user packaging format.

## Decision
- The base remains **Fedora bootc** (D1, D3): the measured boot chain
  (`uniloader`, tiny-init, `fap.netroot=`/`fap.root=lp:fap_root`,
  `flash boot_b`/`fap_root`, fastboot/dtbo/super) and the evidence rules 1–6
  gates (`modules.builtin` `fd87ccfa…`, the 5231-`.ko` `cmp`) stay untouched.
- **End-user packaging is Flatpak** (GUI store, touch-friendly, already in the
  base→desktop→opt-in→device layering, D3). Snap is acceptable as an
  additional option but is less native to a Fedora-centric image, so Flatpak
  stays the first-class path.
- **Nix is used only as a hermetic build-input tool** inside the `podman`
  build container (`fap-waffle-build.sh`), never as an install format and
  never on the phone root. It produces the `kernel`/`.ko`/`.dtb` that the
  existing `dnf5 --installroot` + `modroot` copy consumes exactly as today.

## Consequences
- Nix's real wins here are narrow and concrete, and they *strengthen* the
  existing gates rather than replace them:
  - A flake lock pins the exact kernel tree, clang/LLVM, `pahole`, `dtc` and
    kbuild deps → byte-reproducible `imx615.ko`, `qcom-camss.ko`, DTBs. Same
    `sha256`s as the rule-1/2 gates, but now defensibly identical across
    runners instead of "we set `FAP_PINNED=1` and hope".
  - Genuine cross-compilation: an x86_64 runner (`bazzite`) builds the aarch64
    modules/DTB deterministically, rather than each runner's local toolchain
    (`atl-mini-vm` aarch64, the phone) drifting — the `OUT=`/build-volume
    layout's current pain.
  - Hermetic, network-free builds enforce the intent already encoded in
    `FAP_OFFLINE=1`: inputs are the Nix store, not the host's `/usr`.
- Hard boundary: **Nix produces artifacts, dnf5 installs them.** The moment a
  Nix-built binary lands in the rootfs it inherits a second glibc/ABI story the
  Waydroid binder and the turnip/GBM stack cannot easily join. So `/nix` lives
  in the *build volume*, not the phone root.
- What Nix-as-build-input does **not** buy: NixOS-style system declarativity
  (`configuration.nix` generating `/etc`, systemd units, services, host kernel
  modules). Those stay rpm-ostree/bootc plus the repo's own `rootfs/`, `ucm/`
  and `installroot/etc/modules-load.d/` mechanisms; out-of-tree drivers still
  build against the Fedora kernel tree.
- Not decided here: *when* to add Nix to the build container. It is a future
  build-tooling step, tracked under the multi-device/CI direction, not part of
  the current camera or USB-C work.
