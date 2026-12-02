<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
# OnePlus 12 (waffle): measurement evidence, pinned in git

Why this directory exists: on 2026-11-21 the kernel `.config` of the build that
was **installed** on the phone was never saved anywhere, and on 2026-11-23 a
candidate built from a different config was RAM-booted against the installed
root. The result was 161 module refusals (`.gnu.linkonce.this_module section
size must match`) and a wasted boot — see HANDOFF.md 2026-12-01, "config drift".
Anything under `/tmp` also gets cleaned between sessions: the 2026-12-01
baseline snapshots were already gone by 2026-12-02 morning. So the reference
data that gates a kernel swap is recorded here as text. Binaries are not
committed; they are identified by SHA256 and by their on-disk location.

## Files

| File | What it is |
|---|---|
| `20261202-installed-modules.builtin.txt` | `modules.builtin` of the kernel **installed on the phone** (#20, built 2026-11-21): the 539 built-ins the root has **no `.ko` for**. A candidate that flips one of these to a module (or vice versa) breaks the installed root. |
| `20261202-installed-modules-ko.txt` | every `.ko` present on the installed root (5230 paths). |
| `20261202-vehicle-SHA256SUMS.txt` | SHA256 of the exact `--full` artifacts RAM-booted on 2026-12-02 and passed S2a. Binaries live at `~/Develop/fap-build/waffle-full/` (workstation + atl-mini-vm), not in git. |
| `20261202-vehicle-ko-delta.txt` | the gate result: builtins byte-identical, 0 phone `.ko` missing, 1 vehicle-only `.ko` (`imx615`), FATAL flips 0 (the failed SLIM build had 10). |
| `20261202-komod-sizes.txt` | `.gnu.linkonce.this_module` sizes for installed vs SLIM-2026-11-23 vs FULL-2026-12-01. With MODVERSIONS off this number is the **only** module-compatibility guard; the SLIM mismatches were the 2026-12-01 failure mechanism, and the FULL build matches everywhere sampled. |
| `20261202-s2a-before.txt` | `typec-check.sh` output on the installed kernel, 2026-12-02 (pre-boot baseline). |
| `20261202-s2a-after.txt` | `typec-check.sh` (DT-path version) output on the RAM-booted vehicle: S2a pass record. |
| `20261202-s2a-negative-control.txt` | same script on installed `#20` after the rollback: reports MISSING everywhere + the deferral line back — proves the lookup never matches spuriously. |
| `20261202-s2b-vehicle-SHA256SUMS.txt` | SHA256 of the S2b vehicle (`oneplus12-typec-s2b` @ `31a44f8`) built 2026-12-02; compare with the S2a vehicle's SHA256SUMS above. |
| `20261202-s2b-dtb-diff.txt` | built install-DTB diff S2a vehicle → S2b vehicle: exactly the `dr_mode`/`usb-role-switch` hunk (and the near-miss record: the first build had lost S2a's bus enables). |
| `20261202-s2b-ko-secsize-sweep.txt` | section-size sweep of both vehicles' module trees (5231 `.ko`): identical except `kheaders.ko`, which embeds a build-time tarball. Proves the vehicles' module code is identical despite byte-level rebuild timestamps. |
| `20261202-s2b-after.txt` | `typec-check.sh` (role-switch probe fixed) on the RAM-booted S2b vehicle: pass record — role class device `a600000.usb-role-switch=device`, `dr_mode=otg`, gadget configured with cable plugged. |
| `20261202-s2b-journal.txt` | journal excerpts of the same boot: new `usb@a600000 ↔ connector@0` cycle pair (graph edge live), zero ucsi/PPM failure lines, no deferred probes left. |
| `20261202-s2b-charger-swap.txt` | owner's cable→wall-charger→cable test on the same boot: connector-change noise only, gadget recovered, `otg_vbus` regulator present but disabled throughout. |
| `20261202-s2b-negative-control.txt` | same script on installed `#20` after the rollback: every S2b trait absent (incl. the blank role-switch line) — closes the S2b A/B. |
| `20261202-merge-main-rebuild.txt` | merged `main` (`b47bf61`) rebuilt on `atl-mini-vm`: install-DTB sha256 **identical** to the booted S2b vehicle, same 5231 `.ko`, `modules.builtin` sha identical, and the SPDX-headered patches `0011`/`0012` apply. Says what it does not prove (the compile was incremental). |
| `20261202-s33-ppm-installed.txt` | S3 item 3, read-only on installed `#20`: the `PPM init failed, stop trying` line appears on 3/3 installed boots at monotonic 226.6–228.5 s and on 0/3 RAM boots; `-EPROBE_DEFER` is measured impossible (no `usb-role-switch` anywhere in the live DT, the disabled adapters still leave their mux child nodes in the graph, and the walk skips rather than defers), so it is `-EAGAIN` from the ADSP PPM 1 s after a `ucsi_register()` that only runs ~225 s into the boot. Proves the DT change neither causes nor cures it. |
| `20261202-kernel21-installed-boot.txt` | The installed build after the owner flashed the gated artifact to `boot_b`: `#1 SMP … Wed Dec 2 13:01:40 UTC 2026` (`root@8cc6a8ff3335` = the clean-room build), `/sys/class/typec/port0` **+ `port0-partner` now present** on the phone (was absent on `#20`), 0 module-section refusals, no failed units, modem/adsp/cdsp running, battery surface unchanged — and **no `PPM init failed, stop trying` at uptime 265 s** (3/3 `#20` boots printed it at ~226 s), with no `PPM init succeeded after N attempts` either, meaning the PPM answered on the *first* try. |
| `20261202-kernel21-installed-modules-ko.txt` | Rule-2 re-capture of the installed root after the flash: 5230 `.ko` paths, `cmp`-identical to the pre-flash `#20` list (flashing `boot_b` never rewrites the root's module tree — which is why the pre-flash gate was mandatory). |
| `20261202-kernel21-modules.builtin.txt` | Same, `modules.builtin`: 539 entries, sha `fd87ccfa…` identical to `#20` and to the clean-room build (rule-1 FATAL count 0 across the install). |
| `20261202-camera-baseline-installed.txt` | Camera baseline on the flashed install DT (first time the stage-1 `aa182d4` nodes are on storage): `/dev/video0/1` are the **Iris VPU**, not CAMSS — no `/dev/media0`, no `camss`/`imx615` in `lsmod`; but `i2c9` (`i2c@884000`) is up with `at24 3-0054` (24c32, read-only) and `cci0/1` + `csiphy0/1/2` off as designed. **Root cause found:** the flashed DTB (`fcf86bd2…`) has the complete `sony,imx615` ↔ `isp@acb6000/port@4` graph but `isp@acb6000 status = "disabled"` from `fap.dtsi:184`, which `cameras.dtsi` never re-enabled — now fixed, rule-4 gate = one hunk, install DTB `9a468e80…`. Second blocker: the build's one extra `.ko` **is** `imx615.ko`, missing from the root. §7 records the gated camss+dyndbg `boot_b` (rules 1–2/4/6: `9642a60f…`, snapshot on both hosts) and the owner-approved file-level `imx615.ko` copy (`b3fe1e67…`) **installed on the root** via `sudo` (root ssh still refused): root `.ko` count 5230 → 5231, `modules.builtin` unchanged, `modprobe --dry-run` resolves, `/dev/media0` still absent pre-flash. |
| `20261202-main-clean-rebuild-gate.txt` | Clean-room `--full` rebuild of merged `main` @ `6caebaf` (`out-waffle-full` deleted first, ~20 min): all four DTBs and `kernel.config` **byte-identical** to the measured S2b vehicle, 539 built-ins sha identical, 5231 `.ko` `cmp`-identical, 0 installed `.ko` missing, 7/7 patches apply — closes rule 5's "compile was incremental" caveat. Also the pre-flash gate + the dated `snapshots/20261202-main/` rollback copy (rule 6), why `Image`/`initramfs`/tarball shas still differ (`uname -v` build date + container hostname + gzip mtimes), and the follow-up diagnostic build's rule-4 DTB hunk (`0d524bf6…`, one `bootargs` line) plus which partition carries which diagnostic (`boot_b` = dyndbg, `fap_root` = `fap-waffle.conf`, only via the separate `installroot` command). |
| `20261202-bootb-rollback-inventory.txt` | every `boot_b` image that survives in `~/Develop/fap-build` on both machines, hashed (`f3e6118f…` slim, `45721f16…` `--full`, `7795c851…` S2b) — none matches the `d01416bd…`/`7feeffad…` shas HANDOFF attributes to the installed `boot_b`, and the cited `install-waydroid-net/boot_b/` path no longer exists (`images` `rm -rf`s `OUT/boot_b`). The only independently pinned anchor on disk is the stock `5bc8c79d…` in the phone repo's partition backup. |
| `20261202-s2a-ramboot-journal.txt` | `journalctl -b` excerpts from the RAM boot: both muxes bound, `geni_i2c a8c000.i2c`/`a98000.i2c` up, dependency cycles between `typec-mux@*` and `/pmic-glink/connector@0` resolved by the core. |
| `probes/` | the read-only probe scripts used and their raw output (kept so the numbers above can be re-derived; `dmesg` is denied to the `phone` user — use `journalctl -b`). |

## Rules this directory encodes

1. **Before RAM-booting a candidate against the installed root, gate it against
   the two lists above** (builtin/`.ko` overlap = FATAL count must be 0, and
   spot-check `.gnu.linkonce.this_module` sizes against `komod-sizes.txt`).
   A `.config` comparison is not sufficient — that is what failed on 2026-12-01.
2. **After any successful install of a new kernel build, re-capture both lists
   and a copy of the build's `.config`** here (name them by build number, e.g.
   `20261202-kernel21-*`), and record the artifacts' SHA256. The installed
   kernel #20's own `.config` was never captured; its effective config was
   reconstructed from `BUILDINFO` of a `--full` rebuild (HANDOFF.md
   2026-12-02). If a later root still carries
   `/usr/lib/modules/<ver>/config`, capture it when convenient.
3. **Never key I2C (or any) identity on the Linux bus number.** Numbers are
   allocated in probe order and moved between boots (SoC `i2c3`/`i2c6` appeared
   as `i2c-1`/`i2c-2` on 2026-12-02, while `i2c-3` was an unrelated bus). Use
   the `of_node` path under `/sys/firmware/devicetree/base`, as `typec-check.sh`
   now does.
4. **Gate each stage against the *previous stage*, not only against the
   installed build**: diff the built DTBs of adjacent stages (`dtc -O dts`)
   and expect exactly the intended hunk. On 2026-12-02 this caught an S2b
   build that had silently lost S2a (the dtsi was synced from the hygiene
   branch, which forked before the S2a commit — sync DT changes from the
   branch under test: `oneplus12-typec-s2b`, worktree `~/Develop/fap-s2b`).
5. **After merging, rebuild from the merge and compare to the measured
   artifacts.** A clean merge proves the *text* combined correctly, not that
   the merged tree still builds what was booted — the merge can drop a file
   another branch needed, or land a change nobody compiled. On 2026-12-02 the
   merged `main` rebuilt to an install-DTB with the same sha256 as the vehicle
   the phone RAM-booted (`20261202-merge-main-rebuild.txt`).
6. **A build output directory is not a rollback plan.** `fap-waffle-build.sh
   images` recreates `OUT/{ramboot,parts,boot_b}` from scratch (`rm -rf`,
   `:571`), so the previous `boot_b` is overwritten by the next build and the
   shas quoted in old notes stop resolving. Before flashing, copy the gated
   image to a dated path that no build touches, and treat the phone repo's
   `backup/partitions-20261120/boot_b.img` (`5bc8c79d…`, INSTALL.md :532) as
   the only independently pinned anchor — see
   `20261202-bootb-rollback-inventory.txt`.
