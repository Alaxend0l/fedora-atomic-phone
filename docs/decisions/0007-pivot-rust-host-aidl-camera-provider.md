<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
# 0007: Pivot to the 0158 Rust host-AIDL `ICameraProvider` plan; the C A/B register loop pauses after 0208

Date: 2026-12-15. Status: accepted (owner ruling).

## Context
The rear-camera A/B loop (0160-0208, one register variable per
commit against the `ov64b`-PASS gate) closed every named axis in
the CSID interrupt/status path: sensor write path (0204), both
IRQ enable masks (0205 per-RDI `0xF0`, 0206 global `0x90`), the
`0x094` commit latch (0163-0206), the debug readout cluster
(0193/0202/0203). 0207 then LOCALIZED the lyt808 break
upstream of the RDI event generators: CSID1's per-RDI `0xEC`
bank reads `0x00000000` at every one of ~35k ISRs while CSID2
latches `0x00000cc0` every ISR — zero RDI events are ever
generated on CSID1 despite ~35k global RX ISRs.

In parallel, 0158 PREP positively grounded the host-AIDL route
end-to-end on the INSTALLED image
(`evidence/research/20261214-0158-host-aidl-protocol-grounding.md`):
the container half (`0015-libbinder-Support-host-AIDL-services-
via-dev-host-binder.patch`) already runs in the lineage-20
image (live `Waydroid: host-AIDL whitelisted` logcat proof),
the host already exposes `/dev/binder -> /dev/binderfs/binder`,
and the ONLY container gap is the `/dev/host_binder` LXC
bind-mount (agent-side, reversible). The owner ruling of
2026-12-15: "I think we should pivot to moving the camera
driver to rust now ... do the 0158 plan" — i.e. build the
Asahi-style from-scratch Rust daemons (`waydroid-host-sm` +
`waydroid-camera-provider`) rather than keep extending the C
patch series.

## Decision
- The **active goal** becomes the 0158 ranked plan:
  1. bind-mount host `/dev/binder` as `/dev/host_binder` in
     `/var/lib/waydroid/lxc/waydroid/config` (agent-side,
     backed up, no image change) and confirm `queryHostService`
     reaches handle 0;
  2. Rust `waydroid-host-sm`: minimal `android.os.IServiceManager`
     on the host binderfs handle 0;
  3. Rust `waydroid-camera-provider`: `ICameraProvider/internal/0`
     enumerating the three rear sensors via hand-serialized
     `camera_metadata_table_t` static blobs -> container
     `dumpsys media.camera` reports the devices;
  4. `ICameraDeviceSession` streaming against the camss
     `/dev/videoN` nodes, reusing the C5-proven `ov64b` path.
- The **C A/B patch loop pauses after 0208** (owner: "Finish
  0208, then pause"). The series (148 entries) and its evidence
  remain the measurement record; the mergeable end-state stays
  the handful of real fixes, not the diagnostic echoes.
- The earlier note at `HANDOFF.md:4041` ("owner host_binder
  Image") is REVIVED by 0209: the container's `/dev/host_binder`
  bind-mount and the 0015 code path work against the existing
  host node, but the host's Anbox `binder` module is a SINGLE
  global domain (the container's own servicemanager owns
  handle 0 via `/dev/anbox-binder`, and `BINDER_CTL_ADD` on a
  second `mount -t binder` returns `EINVAL` for every name) -
  a separate host-owned handle-0 domain for `waydroid-host-sm`
  needs an owner-side boot `Image` with in-tree binderfs
  (`host_binder`/`host_ns`, droidland-style).
- The Rust daemons are new from-scratch AGPL components in this
  repo (owner's 2026-12-14 Asahi framing: "start making our own
  drivers in rust similar to what Asahi Linux did"). Outbound
  D20 courtesy rules (no upstream PRs/issues/push targets) are
  unchanged; ADR 0006's inbound-source permission covers the
  archived AIDL surface and prior art.

## Consequences
- New probe numbers (0209+) label Waydroid/host-AIDL steps, not
  CSID register writes; the waffle kernel build loop idles until
  the C axis is re-opened on new evidence.
- The Rust work is not blocked on the C loop: the 0207 finding
  feeds the provider's enumeration design (which V4L2 paths
  actually deliver frames), and `ov64b` (native PASS) is the
  first streaming target.
- `docs/roadmap.md` and `HANDOFF.md` track the 0158 steps as the
  active task list; the rear-camera "all three" goal remains,
  now pursued through the container-facing stack as much as the
  host-driver stack.

## Amendment (owner ruling 2026-12-17): three explicit targets
The owner restated the end goal: all three rear cameras
(`lyt808` standard, `ov64b` telephoto, `imx581` ultrawide)
must work on **all three targets** - native Linux (V4L2),
**ATL/Andrun**, and **Waydroid** - not just Waydroid. The
layering (and ADR 0007's ranking) is unchanged; this makes the
scope explicit and rules two questions:

1. **The C A/B kernel loop stays PAUSED** (0208 finish) until
   0158 step 3 lands (`waydroid-camera-provider` registered on
   `waydroid-host-sm`'s handle 0, container `dumpsys
   media.camera` 0 -> 3). It then resumes for the two
   sensors with no native stream yet: `lyt808` (CSID1 per-RDI
   `0xEC` bank reads `0x00000000` under ~35k RX ISRs, 0 B -
   0207 localization) and `imx581` (`0x00000cc0` per ISR,
   0 B). `ov64b`'s C5 PASS (`201098240 B`) proves ONE native
   path; the native-Linux target is NOT yet met for the other
   two, only deferred.
2. **ATL reuses the same Rust daemons per binder domain**:
   0209 pinned that every `mount -t binder` gets its own
   named context (own handle 0 via `BINDER_CTL_ADD`), so one
   `waydroid-host-sm` + `waydroid-camera-provider` pair per
   domain serves Waydroid AND ATL from one codebase - no
   separate Camera2-over-V4L2 stack inside the ATL fork.
   The naming (`waydroid-*`) predates this broadening; the
   binaries are domain-agnostic (path argument).

Consequences: after step 3, split the work again - C loop for
the native gap, then the ATL binder-domain deployment
(its own handle-0 node + LXC/ATL mount entry), then step 4
`ICameraDeviceSession` streaming proven per target.
