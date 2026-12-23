<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
# Handoff: state of the project (2026-11-23)

Read this first, then `AGENTS.md` and `docs/status.md`. The phone-side lab
notebooks (not in git; contain unit data) are `~/Develop/OnePlus12/`
(`AGENTS.md` = safety rules, `log/2026-11-20-recon.md` = everything tested),
`~/Develop/Pixel8/` and `~/Develop/UBports-N100/`.

## Update 2026-12-01: hygiene pass on a branch; S2a RAM boot authorized (owner present)

**Repo work, branch `s0-hygiene-20261201` (merged into `main` on 2026-12-02,
see the merge note at the end of this update; at the time of writing `main` was
`b57b5f7`):** five S0 commits — the three untagged kernel patches now carry an
SPDX line so `tools/check-spdx.sh` is green again (`7efbcd5`);
`fap-waffle-build.sh` labels its host bind mounts `:z`/`:ro,z` when
`getenforce` says Enforcing/Permissive (`a04b0dd`, the trap in the
2026-11-23 note below is now code, not a workaround); `features.yaml` and the
generated `docs/devices.md` refreshed from this file (21 works / 4 partial /
8 broken / 12 untested / 1 n-a) and the stale README status rewritten
(`1bf64ca`); the log rows for this pass (`05838b5`); `DEVICE_STATUS="usable"`
per the owner's call (`f5c61d1`). **CI's lint job**: `shellcheck -S warning`
had two findings; `typec-check.sh:98` (SC2046, unquoted `$(ls …)`) went away
with this session's rewrite of that script, and one is left —
`devices/oneplus-waffle/installroot/usr/libexec/fap-waydroid-omx-fix:20`
(SC2010, `ls | grep`), pre-existing and outside this task, so the owner's call
(one line: glob `/usr/lib64/gstreamer-1.0/*.so` instead).

**Owner-granted exception for the S2a RAM boot (this session, owner at the
keyboard), scoped:** an agent may run `fastboot devices` and
`fastboot boot ~/Develop/fap-build/waffle/ramboot/waffle-uniloader-v4-install.img`
(RAM only, **no** `flash`/`erase`/`set-active`/any write), and may open the
read-only ssh session as the unprivileged `phone` user to run
`devices/oneplus-waffle/typec-check.sh` and read logs. **Entering fastboot is the
owner's hands** (Power + Vol Down), because writing the reboot parameter file
needs root on the phone. Everything else in hard rule 1 of
`docs/agent-tasks/safety-audit.md` stands. Note `port-status-and-briefs.md` §0
already allows the read-only ssh list, so rules 1 there and there are still
contradictory — an open decision, not settled by this exception.

**Why today is possible, and one correction to the note below:** `try-kernel.sh`
is **not** needed for S2a. Its whole purpose is to stage a *different module
tree* for a candidate kernel; S2a is a DT-only change and the plan already
verified `wcd939x-usbss.ko` and `nb7vpq904m.ko` are present in the installed
`7.4.0-rc3-fap-waffle+` tree, so `fastboot boot` of the install image uses the
modules already in `fap_root` and needs no root ssh at all. ~~…~~ **That
paragraph is wrong, and the boot below is what proved it**: the `.ko` are in
the installed tree but belong to the *installed build*, and the candidate kernel
refuses them — `try-kernel.sh`'s job (matching modules for a candidate) is
exactly what S2a still needs. See "S2a run" at the end of this section.
Also measured today:
the phone's gadget enumerates on bus 5 port 1 at 480 Mbit on the **same**
`0000:c5:00.0` xHCI that printed `error -71`, host side
`enp197s0f0u1i2 = 172.16.42.2/24` and `/dev/ttyACM0` present — that failure was
the cable, not the port. Preflight re-run today: `shasum -a 256 -c SHA256SUMS`
clean over all 17 entries of `~/Develop/fap-build/waffle`.

Two host setup gaps for the run: this user is not in `dialout`, so
`/dev/ttyACM0` needs sudo; and `dtc` is not installed here, so DTB re-verification
would have to happen in the build container or after `dnf install dtc`.

### S2a run (2026-12-01, owner present): booted, and the verdict is "vehicle invalid"

Ran the exception as scoped: `fastboot devices`, `getvar` (added read-only by the
owner mid-run), `fastboot -s 74f53f80 reboot bootloader`,
`fastboot boot …/ramboot/waffle-uniloader-v4-install.img`, and the read-only
`phone`-user ssh. **Nothing was written to the phone**: no `flash`, no
`erase`, no `set-active`, no partition touched; rollback was a reboot, and the
unit is back on `boot_b` running the installed kernel with touch, i2c, haptics
and battery telemetry all as before.

Two tooling facts worth knowing (both contradict what `tools/fap-dev` assumes
about USB ids):

- the button combo Power + Vol Down lands in **fastbootd**, and from fastbootd
  `fastboot reboot bootloader` returned OKAY while the device did not even drop
  off the bus (devnum unchanged for 25 s);
- once in **ABL** fastboot the USB id is still `18d1:d00d` "Google Android", so
  vendor/product sniffing cannot tell ABL from fastbootd on this device. The
  working test is `fastboot getvar is-userspace` (`no` = ABL, `yes` = fastbootd),
  which is what `fresh_fastboot()` already uses. Also read-only:
  `product: pineapple`, `secure: yes`, `version-bootloader:` empty.

The boot itself reached systemd in 26 s, but the candidate kernel could not use
the installed root: `/sys/bus/i2c/devices/` empty (**that is why touch did not
work during the boot** — not a regression, no I2C adapter existed), **161 modules
refused** with `.gnu.linkonce.this_module section size must match`, and no
`qcom-battmgr-bat`, so the §5 abort criteria were unmonitorable. ~~that is why
touch did not work~~ **Retracted 2026-12-02:** touch on this device is on SPI
(`…/ac0000.geniqup/a90000.spi/spi_master/spi0/spi0.0/input/input4`), so missing
I2C adapters cannot explain it; the input failure in that boot is unexplained
and needs its own look. Root cause is
**kernel config drift** between the Nov 21 build that is installed and the Nov 23
RAM candidate: 539 built-in / 5230 `.ko` on the phone vs 779 / 1210 in the
candidate, 333 drivers flipping y/m, and `i2c-qcom-geni` specifically built-in on
the phone (so no `.ko` on disk) but `m` in the candidate. `vermagic` and the kver
string are identical on both sides, which is why nothing in the pipeline caught
it. Full table, both blockers and the three ways to fix the vehicle:
`docs/hardware/waffle-usb-typec-plan.md` §5 (S2a result) and §8 item 9.

What S2a *did* get: the DTB inside the image is proven to carry the change, from
the booted device itself — the live OF graph contains
`i2c@a8c000/typec-mux@e` and `i2c@a98000/typec-mux@1c`, which is only possible
with both buses `okay`. Driver binding remains untested.

Also found while doing this: **the config of the build that works was never
recorded anywhere** (no `/proc/config.gz` in it, no `.config` in the build
volume, the box that built it offline), and the installed root's module tree is
dated 2026-11-21 09:31 while the installed kernel is build #20 at 11:21 — the
shipped system already depends on config stability rather than one-build
identity. That is now §8 item 9, and it is the thing to fix before the next RAM
boot. Note the owner also ran `dnf update` on the phone during this session;
checked afterwards, it left our reference tree untouched (`modules` tree md5
identical, `kernel-core`/`linux-firmware` not installed, touch/i2c/lsmod still
healthy), so the A/B baseline stands.

### S2a vehicle chosen (option D) and building on `atl-mini-vm`

Owner picked **D: rebuild in `--full` mode** rather than A/B/C, because `--full`
is an existing CLI mode, so **no `build-env` edit is needed and nothing awaits
diff review**. It also turns out to be the config the *installed* build used:
Fedora's `kernel-aarch64-fedora.config` has `CONFIG_I2C_QCOM_GENI=y` and 5287
`=m` lines (phone: 5230 `.ko`), and our fragments are what put `TYPEC=y`,
`USB_DWC3=y`, `USB_DWC3_QCOM=y` — exactly the installed kernel's placement.

Pre-build gate (`config-check --full`, then a config-vs-tree diff). The gate
script is `/tmp/opencode/s2a-full/gap.py`: it flags every candidate `=m` whose
driver the phone has built-in with no `.ko` on disk.

| | SLIM (Nov 23, the vehicle that failed) | FULL (new) |
|---|---|---|
| `=y` / `=m` | 2330 / 1065 | 3156 / 5016 |
| `CONFIG_I2C_QCOM_GENI` | `m` (no `.ko` exists on the root) | **`y`** |
| FATAL symbols (phone built in, candidate wants `.ko`) | **10** (`i2c-qcom-geni`, `i2c-hid-of`, `arm-ccn`, `rc-core`, `can`, `can-dev`, `crc-ccitt`, `dm-mirror`, `dm-zero`, `pci-meson`) | **0** |
| `IKCONFIG_PROC` | `y` | `off` (matches the installed build) |

Root cause of the 161 refusals, now identified instead of inferred: the phone's
installed `.ko` have **no `__versions` section** (`readelf -S` on `i2c-dev.ko`,
`qcom_battmgr.ko`, `nb7vpq904m.ko`), so the installed build had MODVERSIONS off
and the `.gnu.linkonce.this_module` size check was the only guard left; that
size is set by **`MODULE_SIG`** and **`LIVEPATCH`**, both `off` in the SLIM
candidate and **`y`** in the FULL one. Candidate and phone both have
MODVERSIONS off, so there is still no CRC safety net — the next boot is the
test of this hypothesis, not a confirmation of it.

Build as launched (owner away, no phone contact until they are back):

```
# atl-mini-vm, tree ~/Develop/fedora-atomic-phone = oneplus12-typec-s2a @ 461dd0b
#   (verified: ...-fap.dtsi md5 7889235be646d78aab863c3a81380ff7 = the branch;
#    kernels/qcom-sm8650/fap.config, build-env/waffle.config, build.config
#    byte-identical to this branch)
OUT=~/Develop/fap-build/waffle-full FAP_OFFLINE=0 JOBS=8 KERNEL_TREE=waffle \
  devices/oneplus-waffle/build-env/fap-waffle-build.sh \
  helpers kernel --full dtb initramfs images
# log: ~/Develop/fap-build/logs/build-full-20261201-1517.log
```

Out of caution, `OUT` is a **new** directory, so the Nov 23 SLIM artifacts under
`~/Develop/fap-build/waffle` stay as the reference; `STOCK_BACKUP` was not set
(the directory it points at is not readable by agents). `FAP_OFFLINE=0` because
the Fedora src.rpm had to be fetched into the volume; it now sits at
`/work/src/srpm/kernel-aarch64-fedora.config`, so later `--full` runs can be
offline.

To check on it (it survives ssh: `Linger=yes`, the container lives in its own
`libpod-conmon-*.scope`, and its logs are journald-backed):

```
ssh atl-mini-vm 'pgrep -af "fap-waffle-build|podman run"; \
  tail -3 $(ls -t ~/Develop/fap-build/logs/* | head -1); \
  ls -l --time-style=+%F_%H:%M $(podman volume inspect waffle-build --format "{{.Mountpoint}}")/stage/Image-waffle'
# progress without the log: find $(podman volume inspect waffle-build -f {{.Mountpoint}})/out-waffle-full -name '*.o' | wc -l
```

Note the volume's `stage/` is shared, so `stage/Image-waffle` still shows the
Nov 23 file (03:03) until this build's `kernel` step replaces it.

When it lands, before any boot: re-run the gate on the build's real
`modules.builtin`/`.ko` list (not the `.config` approximation used above), and
only then ask the owner for the button press (Power + Vol Down lands in
fastbootd, then `fastboot reboot bootloader` to reach ABL).

### S2a vehicle built and gated (2026-12-02): ready to boot, awaiting the owner

The `--full` build finished on `atl-mini-vm` (started 15:17, images copied out
15:36 UTC+; 17 files, `sha256sum -c SHA256SUMS` clean on the mini **and** again
after rsync to `~/Develop/fap-build/waffle-full`). `BUILDINFO` records the mode:
"Fedora kernel-aarch64-fedora.config (kernel-7.3.4-300.fc45) + fap.config +
waffle.config + build.config, other SoC platforms off", tree `waffle-voice
9359fc74…` + our 7 patches, gcc 16.2.1, header v4. Image 57.9 MB, boot images
61 018 112 B (same size as the image that RAM-booted on 2026-12-01).

**The gate, now measured on real build output instead of a `.config`:** this
build's module tree is `modules.builtin` **539** entries and **5231** `.ko`,
against the phone's **539** and **5230**.

- `modules.builtin` is **byte-for-byte identical** to the installed kernel's.
- Every one of the phone's 5230 `.ko` exists in this build; the build has
  exactly **one** extra (`kernel/drivers/media/i2c/imx615.ko`, the camera work
  that landed after the Nov 21 build).
- FATAL count (built-in on the phone, therefore no `.ko` on the root, but a
  module in the candidate): **0**. On the failed SLIM build it was 10.

Structural confirmation, independent of any config inference — the size of
`.gnu.linkonce.this_module`, i.e. the number the kernel actually compares:

| `.ko` | installed (#20) | SLIM Nov 23 | **FULL Dec 01** |
|---|---|---|---|
| `qcom_battmgr` | 33504 | **27760** | **33504** |
| `nb7vpq904m` | 5104 | **4520** | **5104** |
| `wcd939x-usbss` | 5736 | **5072** | **5736** |
| `pmic_glink` | 5632 | — | **5632** |
| `pmic_glink_altmode` | 8784 | 5808 | **8784** |
| `i2c-dev` | 10080 | — | **10080** |

All matching, no `__versions` on either side (MODVERSIONS off both), vermagic
identical. So the option-D hypothesis is as well supported as a pre-boot check
can make it; the boot still has to confirm it.

DT and payload verified in the artifacts, with `dtc` now installed on this
workstation (1.8.1): decompiling `parts/sm8650-oneplus-waffle-fap-install.dtb`
shows `i2c@a8c000` and `i2c@a98000` each with `status = "okay"` and their child
`typec-mux@e` (`qcom,wcd9395-usbss`, `qcom,wcd9390-usbss`, reg 0x0e) and
`typec-mux@1c` (`onnn,nb7vpq904m`, reg 0x1c). All four DTBs are byte-identical
to the Nov 23 ones, which is the proof we want: that build's boot put both mux
nodes in the live OF graph, so the DT half is already proven and only the
kernel/module half changed. The `ramboot` image carries the same nodes
(`typec-mux` x2, `i2c@a8c000`, both compatibles).

Initramfs is unchanged and minimal: `/etc/modules.order` = `pm8941-pwrkey`,
`gpio_keys`, `rtc-pm8xxx`; all three exist in the new tree and their
`this_module` sizes are the ones the phone already loads. `ramboot debug shell`
gadget is present. The new build's own tree is self-consistent (0 overlap
between `modules.builtin` and the `.ko`).

New baseline captured on the phone before booting (`/tmp/opencode/s2a/`
`before-20261202.txt`, plus fresh `installed-builtin.txt`/`inst-ko.txt` —
yesterday's copies were cleaned from tmp). It is sharper than the Nov 23 one:

```
i2c-3 adapter   MISSING        i2c-6 adapter   MISSING
3-000e          MISSING        6-001c          MISSING
modules         pmic_glink_altmode(0) typec_ucsi(1) pmic_glink(3)
devices_deferred  (empty)
  auxiliary pmic_glink.altmode.0: deferred probe pending:
      pmic_glink_altmode: failed to acquire mode-switch for port: 0
  ucsi_glink pmic_glink.ucsi.0: PPM init failed, stop trying
```

That is the exact mechanism S2a targets, stated by the running kernel:
`pmic_glink_altmode` **is loaded** and probes, and fails to *acquire the
mode-switch* because no mux is registered on a bus that is disabled. Note
`devices_deferred` is now empty (the Nov 23 snapshot had entries), so the
criterion to watch is that auxiliary deferral line and the appearance of
`3-000e`/`6-001c`, not `devices_deferred`. `ucsi_glink`'s "PPM init failed" is
the S3 question, already logged as such.

Next action is the owner's: enter ABL fastboot (Power + Vol Down lands in
fastbootd; from there `fastboot reboot bootloader` reached ABL last time), then
under the existing scoped exception `fastboot boot
~/Develop/fap-build/waffle-full/ramboot/waffle-uniloader-v4-install.img`, ssh
the gadget, run `typec-check.sh` for the "after", and reboot for rollback.

### S2a MEASURED (2026-12-02, owner present): the DT change works

Booted the `--full` image into RAM under the scoped exception (`fastboot devices`,
read-only `getvar`, `fastboot boot …waffle-full/ramboot/waffle-uniloader-v4-install.img`,
read-only `phone` ssh). **Nothing written to the phone.** ABL confirmed first
(`is-userspace: no`, `product: pineapple`, `secure: yes`). Payload sent 07:08:29,
ssh up at +9 s, `/proc/cmdline` ours, `uname -v` = `#1 SMP … Tue Dec 1 20:34:08
UTC 2026`.

**Both blockers from 2026-12-01 are gone, as the gate predicted:**

| | 2026-12-01 (SLIM vehicle) | **2026-12-02 (`--full` vehicle)** |
|---|---|---|
| module refusals (`.gnu.linkonce…`) | 161 | **0** (`journalctl -b`: 0; no "Disagrees about version" either) |
| modules loaded | a handful | **160** |
| battery telemetry | absent | `qcom-battmgr-bat`: Charging, 100 %, 2 513 000 charge_counter |
| failed systemd units | many | **0** |
| I2C adapters | none | 4 (`geni_i2c a8c000.i2c` / `a98000.i2c` both probe at 100 kHz) |

**S2a itself — the muxes register and bind:**

```
wcd939x-usbss 1-000e   of=…/geniqup@ac0000/i2c@a8c000/typec-mux@e   (qcom,wcd9395-usbss)
nb7vpq904m    2-001c   of=…/geniqup@ac0000/i2c@a98000/typec-mux@1c  (onnn,nb7vpq904m)
nb7vpq904m 2-001c: using inverted data lanes mapping
```

The driver that failed on the installed kernel now binds:
`pmic_glink.altmode.0 -> pmic_glink_altmode.pmic_glink_altmode`, and the
`failed to acquire mode-switch for port: 0` deferral line is **gone**. The
**second `aux_bridge` instance the plan predicted appeared**: the auxiliary bus
now has `aux_bridge.aux_bridge.0` **and** `aux_bridge.aux_bridge.1` (§4.3's
prediction from `nb7vpq904m.c:443`). `ucsi_glink`'s `PPM init failed, stop
trying` is also absent from this boot's log. A Type-C port exists now where
`/sys/class/typec` was empty before: `port0` + `port0-partner`,
`data_role = host [device]`, `power_role = source [sink]` — pmic-glink's
default roles, and the thing S2b must pin down before any VBUS work.

**Two corrections to what we believed, both measured today:**

1. **I2C adapter numbers are not stable and must never be used as identity.**
   The SoC buses `i2c3`/`i2c6` came up as Linux **`i2c-1`** and **`i2c-2`** in
   this boot, while `i2c-3` was an unrelated bus (`i2c@884000`, carrying the
   `imx615` camera). Identity has to come from the `of_node` path.
   `typec-check.sh` was hard-coded to `i2c-3`/`i2c-6` and `3-000e`/`6-001c`, so
   it reported MISSING for both muxes while they were bound, and "present" for
   an unrelated bus. Rewritten to resolve by DT path; it now prints
   `i2c@a8c000 adapter present (i2c-1)`, `typec-mux@e (1-000e) wcd939x-usbss`
   etc. Committed on `s0-hygiene-20261201` — the rewrite is part of the branch
   diff for the owner's review at merge time.
2. **Touch is on SPI, not I2C** — `Synaptics TCM Touchscreen as
   …/ac0000.geniqup/a90000.spi/spi_master/spi0/spi0.0/input/input4`. So
   yesterday's dead touch during the failed RAM boot was **not** "missing I2C
   adapters" as recorded: that boot had no I2C at all yet touch should still
   have worked; the display/input path in that boot needs its own explanation,
   and the claim in the 2026-12-01 notes is retracted here.

Battery numbers moved between the two snapshots (`current_now -4000 → 131000`,
`usb/current_now 262000 → 1397000`, `temp 217 → 243`) with `capacity` steady at
100 and `charge_counter` climbing: drawn through a different USB path than the
installed boot, 5 minutes apart, not a regression by §5's abort criterion.

**Everything that gates the next kernel swap is now pinned in git**, not in
`/tmp`: `devices/oneplus-waffle/evidence/` holds the installed kernel's
`modules.builtin` + full `.ko` list, the vehicle's `SHA256SUMS` and tree delta,
the `this_module` size table, and the S2a before/after/journal records (the
2026-12-01 `/tmp` snapshots had already been cleaned once — see README there
for the rules this encodes).

**Rollback: done by the owner** (button reboot to installed `#20`, same day —
`systemctl reboot` as `phone` is refused by polkit and plain `fastboot reboot`
was outside the exception, so it needed the owner's hands). Negative control
then passed: the DT-path `typec-check.sh` on `#20` reports both buses and both
muxes MISSING, the `failed to acquire mode-switch for port: 0` deferral back
and `/sys/class/typec` empty — while the same script printed present+bound
during the RAM boot. So the before/after delta is the DT+vehicle, not the
script. Record: `devices/oneplus-waffle/evidence/20261202-s2a-negative-control.txt`.

### S2b+S2a merged into `main` (2026-12-02, night): merge commit `b47bf61`

Two `--no-ff` merges, repo style, each message saying what was run:
**`761337f`** merges **`oneplus12-typec-s2b`** (the DT change — one file, the
only functional delta) and **`b47bf61`** merges **`s0-hygiene-20261201`**
(docs, `typec-check.sh`, `evidence/`, `features.yaml`, `device.env`, the
SELinux `:z` build-env fix, SPDX headers on the 3 kernel patches).
**No conflict, and no resolution was needed**: the hygiene branch forked from
main *after* the S2a rollback, so it never touched `dts/` — the dtsi-conflict
plan from the S2b session was moot. Verified instead by content: merged
`sm8650-oneplus-waffle-fap.dtsi` md5 `18ae1a3e…`, byte-identical to
`oneplus12-typec-s2b`'s, i.e. `main` now holds exactly the tree that produced
the vehicle the phone RAM-booted. (A comment-only follow-up on top of the
merge — see the next entry — changes that md5; what matters is that the built
DTB shas do not move.) Post-merge validators green:
`tools/check-spdx.sh`, `tools/check-device.sh devices/oneplus-waffle`,
`bash tools/tests/run.sh` (28 tests), `bash -n` on the touched scripts.

The build-env file rode in on the hygiene branch. Rule 6 makes build-env edits
the owner's to review and apply, so I asked before landing it; the owner chose
"merge it too — I'm applying it", and the merge message names the file and the
reason (SELinux labels on the podman bind mounts; it changes no build input).

**Reproduce-from-`main` build (done):** mini synced to merged `main`,
`OUT=$HOME/Develop/fap-build/waffle-full-s2b-check FAP_OFFLINE=0 JOBS=8
KERNEL_TREE=waffle devices/oneplus-waffle/build-env/fap-waffle-build.sh kernel
--full dtb`, log `~/Develop/fap-build/logs/main-merge-retry.log`. Results:
all 7 patches in `series` applied — including `0011`/`0012` with the new SPDX
line, so the header change is safe for `git apply` (`0099-DEBUG` is not in
`series` and is never applied); config fragment check ok; the module set is the
same **5231 `.ko`** with a **0-line delta** and `modules.builtin` sha
`fd87ccfa…`, identical to the gated S2b vehicle; and the install DTB built from
`main` is **byte-identical** to the one the phone RAM-booted (`fcf86bd2…`,
= `evidence/20261202-s2b-vehicle-SHA256SUMS.txt`), with one
`dr_mode = "otg"` and `usb-role-switch` on the dwc3 core node. Honest caveat:
the kernel compile was **incremental** (the tree reuses the prepared source and
the object files from the S2b build, because the merge changes no kernel
source), so this proves "same inputs, same artifacts" rather than a clean-room
rebuild; the clean-room rebuild is what `evidence/20261202-s2b-*` already
records. Runner `atl-mini-vm` is now on a **main** tree, not a branch tree.

Nothing pushed — the owner has not asked for a push. `oneplus12-typec-s2b` and
`s0-hygiene-20261201` stay as the record of how the merged content was built
and gated; worktrees `~/Develop/fap-s2b` / `~/Develop/fap-s0-hygiene` kept
until the owner says otherwise. Next port stage is **S3** (plan §6), open
items: pmic-glink's `host`/`source` role defaults with `partner=no`, whether a
ucsi connector-change push reaches dwc3 (the deliberate `host` write is
deferred — it drops the console), and why `ucsi_glink: PPM init failed` shows
on installed `#20` but never on a RAM boot. One loose end for the owner: CI's
lint job still has `installroot/usr/libexec/fap-waydroid-omx-fix:20`
(SC2010, pre-existing, outside this task).

### S2b MEASURED (2026-12-02, owner present): pass; rollback done, negative control passed

S2b = `&usb_1`: `dr_mode = "otg"`, board `usb-role-switch` restored (our
`/delete-property/` dropped); nothing else. Branch **`oneplus12-typec-s2b`**
@ `31a44f8`, forked from S2a's `461dd0b`, worktree `~/Develop/fap-s2b`
(the DT change must live on the s2a lineage — the *first* build synced the
dtsi from `s0-hygiene-20261201`, which forked before S2a, and the vehicle
silently lost the bus enables; the stage-to-stage built-DTB diff caught it,
rule 4 in `evidence/README.md`).

Mechanism verified in the phone's own 7.4-rc3 tree before building — the
plan §5 "S2b implementation record" has the file:line chain and the
fail-safe argument (no cable → `USB_ROLE_NONE` → dwc3 default case →
`PRTCAP_DEVICE`, gadget unchanged). Key risk: UCSI dead **with a cable
plugged** is exactly what the boot must measure (ssh-over-gadget is the
abort criterion — a RAM boot rolls back by power cycle).

Vehicle gate vs the S2a vehicle (`evidence/20261202-s2b-*`): `kernel.config`
byte-identical, `modules.builtin` sha identical, `.ko` list identical
(5231; 0 phone-only, only `imx615` vehicle-only, FATAL 0), install-DTB diff
= exactly the one `dr_mode`/`usb-role-switch` hunk; `Image`/`.ko` bytes
differ by rebuild timestamps only, cross-checked by a full section-size
sweep of both vehicles' module tars. Artifacts:
`~/Develop/fap-build/waffle-full-s2b/ramboot/waffle-uniloader-v4-install.img`
(61 018 112 B, sha256 `6b0beb25…`, on workstation + mini).

**Boot done (owner entered ABL, `fastboot boot` under the standing exception)
and S2b MEASURED PASS** — kernel #3, records
`evidence/20261202-s2b-after.txt` + `20261202-s2b-journal.txt`:
`dr_mode=otg` live; dwc3 registered `a600000.usb-role-switch`
(`role=device`, writable) — the probe-order hazard did not bite; gadget
`configured` with the data cable plugged, ssh +12 s (the fail-safe case,
measured); S2a intact (muxes bound, no deferrals); no ucsi/PPM failure
lines; battery normal (`Charging`, `usb/online=1`); 0 failed units, 0
errors. Not exercised: a real role *change* (writing `host` would drop
ssh), USB stick. The **charger-swap test passed** (owner did cable→charger→
cable): connector-change noise only, gadget back up, charging renegotiated
by the ADSP, `otg_vbus` regulator present but disabled throughout
(`evidence/20261202-s2b-charger-swap.txt`).

**Rollback: done by the owner** (button reboot to `#20`, same day). The
negative control passed: the same script now reports both buses/muxes
MISSING, `/sys/class/typec` empty, `dr_mode=peripheral`, and the
role-switch line **blank** — matching the RAM boot point for point. The
unit is in its exact known-good baseline (i2c `0-0034 0-0035 i2c-0`,
battery 100, 0 failed units). Record:
`evidence/20261202-s2b-negative-control.txt`. **S2b is closed.**

### S3 item 3 measured (2026-12-02): the `PPM init failed` line is not the DT's

Read-only `phone` ssh on installed `#20` + the phone's own 7.4-rc3 tree on
`atl-mini-vm` (no build, no boot, nothing written). Result in one line: **the
DT change is excluded as the mechanism behind the line — neither its cause nor
its cure.** It does *not* follow that installing `main` leaves `/sys/class/typec`
absent: the installed-vs-RAM difference also spans the kernel build, the
initramfs and the cmdline (the install DT lacks
`clk_ignore_unused pd_ignore_unused regulator_ignore_unused`,
`dts/sm8650-oneplus-waffle-fap.dts:18` vs `-install.dts:30`), and those are not
excluded here. Evidence:
`evidence/20261202-s33-ppm-installed.txt`; analysis in the plan §4.2.

- **Reproduces by build, not by chance:** 3/3 installed `#20` boots print
  `ucsi_glink.pmic_glink_ucsi pmic_glink.ucsi.0: PPM init failed, stop trying`
  at monotonic **226.56 / 226.71 / 228.46 s**; 3/3 RAM boots of 2026-12-02 print
  nothing. (The two negative-control records do not contradict this: they were
  captured before the ~226 s mark.)
- **`-EPROBE_DEFER` is measured impossible** on the installed DT: `find
  /sys/firmware/devicetree/base -name usb-role-switch` is empty for the whole
  tree, the connector is `usb-c-connector` (so `usb_role_switch_is_parent()`
  does not apply), and its other two graph edges resolve to `typec-mux@1c` /
  `typec-mux@e` — those nodes **do** exist (only their i2c adapters are
  `status="disabled"`), they just carry no `usb-role-switch`, so
  `base/property.c:1362-1390` + `roles/class.c:126-140` skip them. `ucsi.c` has
  no mux/switch/retimer lookup at all in this version.
- ⇒ the code path is **`-EAGAIN`** (PPM reported 0 connectors, or rejected the
  command), budget 1 s (`ucsi.h:491-494`). A line at ~226.7 s therefore means
  `ucsi_register()` ran at ~225.7 s: the `pd_running` gate
  (`ucsi_glink.c:357-371`, `:402`; client UP = glink endpoint **and** PDR state
  of `"tms/servreg"`, `soc/qcom/pmic_glink.c:215-235`, `:397`) fired **219 s
  after** `adsp is now up` (6.39 s) and 181 s after the pmic_glink aux devices
  already existed (altmode deferral at 44.0 s). The journal is empty for the 20 s
  around it; no suspend, no remoteproc restart.
- **Two questions left** (why the client state comes up that late, and why the
  PPM still refuses commands then) and both need `ucsi.c:2278`'s `dev_dbg` line,
  which names the errno: one flag, no code —
  `RAMBOOT_CMDLINE="typec_ucsi.dyndbg=+p ucsi_glink.dyndbg=+p pmic_glink.dyndbg=+p"`
  (`boot/android-bootimg/make-ramboot.sh:96`), or the same in the install DT's
  `chosen/bootargs` (`dts/sm8650-oneplus-waffle-fap-install.dts:30`) for one
  diagnostic installed boot. `loglevel=4` does not hide them from journald.
- **Cheapest next test, owner's hands only:** unplug ~5 s + replug on `#20`. A PD
  DOWN/UP cycle re-runs `ucsi_register()` (`ucsi_glink.c:369-371`); either the
  next journal shows `PPM init succeeded after N attempts` with a live
  `/sys/class/typec` (⇒ readiness race, replug is a workaround) or a second
  `stop trying` at a new time (⇒ localises the trigger). ssh rides that very
  gadget, so the link drops during the test by design.
- **Untested candidate for the 219 s delay** (cheapest thing to change, and part
  of why the install-vs-RAM delta is not fully controlled): the force-load list
  `etc/modules-load.d/fap-waffle.conf` (`qrtr`, `qcom_pd_mapper`) exists only in
  `netroot/` — the installed `installroot/` ships just `fap-modem.conf`. If the
  PD mapper service comes up late because nothing asked for `qrtr` early, that
  fits a `pd_running` gate firing minutes after ADSP. Not measured; the planned
  diagnostics land this file plus `dyndbg` bootargs on the install side.
- Dead end recorded so it is not retried: dating module loads from sysfs inode
  times fails (kernfs mtimes move with children; chrony steps the clock at
  5.6 s). Use `journalctl -b -o short-monotonic` only.

### Rollback inventory (2026-12-02): the quoted `boot_b` shas name no surviving file

Before flashing merged `main`, the rollback anchor was audited on both build
machines (`evidence/20261202-bootb-rollback-inventory.txt`). Every surviving
`boot_b` (all 201 326 592 B): `f3e6118f…` (`waffle/`, slim 2026-11-23),
`45721f16…` (`waffle-full/`, 2026-12-01), `7795c851…` (`waffle-full-s2b/`, the
S2b vehicle). **None matches `d01416bd…` (:678) or `7feeffad…` (:766)**, which
also contradict each other, and the cited `fap-build/waffle/install-waydroid-net/boot_b/`
path does not exist on either host. Cause: `fap-waffle-build.sh images` `rm -rf`s
`OUT/{ramboot,parts,boot_b}` (`:571`), so each build replaces the last rollback
image. The only independently pinned image on disk is the pristine stock
`5bc8c79d…` in `~/Develop/OnePlus12/backup/partitions-20261120/` (INSTALL.md
:532); the kernel #20-era `backup/boot_b-20261121-*` copies are in the owner's
directory and their hashes are unconfirmed by us. Consequence, now evidence
rule 6: **snapshot the gated `boot_b` to a dated path no build touches before
any flash** — and the two stale path references in this file are marked as
such above.

### Cameras: stage 1 root cause found and fixed in code (2026-12-02), awaiting flashes

Owner chose the lane ("finish stage 1: front camera to first frame") and the
division (agent edits/builds/measures, owner flashes). Baseline pinned first
(`evidence/20261202-camera-baseline-installed.txt`, probe
`evidence/probes/20261202-camera-check-before.out`, new
`devices/oneplus-waffle/camera-check.sh`):

- **Live on the installed build already:** `i2c9` (`soc@0/geniqup@8c0000/i2c@884000`)
  up, `eeprom@54` bound to `at24` (`4096 byte 24c32, read-only`), `cci0/cci1`
  and `csiphy0/1/2` off as designed, flash LED works, `v4l2-ctl`/`media-ctl`
  present.
- **What was missing, and it was not the sensor node:** decoding the exact
  flashed DTB (`fcf86bd2…`) shows the whole graph — `sony,imx615` at `i2c9@0x10`
  (4 lanes, 455 MHz, avdd/dvdd/dovdd, reset GPIO, rotation 90) wired
  `port` ↔ `isp@acb6000/port@4` (csiphy4) — but `isp@acb6000`
  (`qcom,sm8650-camss`) carried **`status = "disabled"`**, inherited from
  `dts/sm8650-oneplus-waffle-fap.dtsi:184`, which `aa182d4`'s `cameras.dtsi`
  never reversed. So CAMSS never probed: `/dev/media0` absent,
  `/dev/video0/1` are the **Iris VPU** (`aa00000.video-codec`), not cameras.
- **Fix:** `cameras.dtsi` now adds `&camss { status = "okay"; }`. Rule-4 gate
  against the adjacent `-dbg` vehicle (`0d524bf6…`): install DTB
  `9a468e80…`, diff = **exactly one hunk** (`status = "disabled"` →
  `"okay"` inside `isp@acb6000`), nothing else moved.
- **Second blocker, unrelated to the DT:** the gated build's single extra `.ko`
  *is* `kernel/drivers/media/i2c/imx615.ko` (5231 vs the root's 5230), absent
  because `flash boot_b` never writes `/usr/lib/modules`. `qcom-camss.ko` *is*
  on the root.
- **Built and gated, awaiting the owner's flash (2026-12-02):** the
  camss+dyndbg `boot_b` (`OUT=…/waffle-full-main-cam`,
  `helpers kernel --full dtb initramfs images`) passed rules 1–2/4:
  `modules.builtin` 539 `fd87ccfa…`, 5231 `.ko` with **0 installed missing** and
  the single build-only `imx615.ko`, `kernel.config` `12ff8ef7…`, `plain`
  `01273ab7…`/`netroot` `53648680…`/`lptest` `9605d449…` unchanged, install
  DTB `9a468e80…`. Rule-6 snapshot on **both** hosts:
  `~/Develop/fap-build/snapshots/20261202-cam/fap-boot_b.img` =
  **`9642a60f0a76b02875f1005694bf08cafc1c78d6517ff41c5bc9c61800ddc0cf`**.
- **Module delivery (owner-approved file-level copy, not `installroot`):** the
  gated `imx615.ko` (`b3fe1e671a01111733b6d2c080acf05ab3b0f2ae1c32375741b0e8ecc1e5b4b4`,
  32608 B) is on the phone at `/home/phone/imx615.ko` and **installed** on the
  root (2026-12-02 16:05) with the temporary `phone` password the owner gave:
  `sudo install -m 644 … /usr/lib/modules/7.4.0-rc3-fap-waffle+/kernel/drivers/media/i2c/imx615.ko`
  + `sudo depmod -a 7.4.0-rc3-fap-waffle+`. **`root` ssh itself is still
  refused** (`Permission denied (publickey,gssapi-keyex,gssapi-with-mic,password)`
  for both `password` and `keyboard-interactive`, before and after waiting —
  likely `pam_faillock` from the earlier misses), but the same string
  authenticates `sudo` for `phone`, so no root session was needed.
  Rollback: `sudo rm` that file + `sudo depmod -a 7.4.0-rc3-fap-waffle+`
  (`/home/phone/imx615.ko` is kept as the reinstall source).
  Re-captured after the write: root `.ko` count **5230 → 5231** (the gated
  build's exact count), `modules.builtin` still 539/`fd87ccfa…`/2026-11-21,
  `modules.dep`+`modules.alias` regenerated, `modinfo` vermagic matches the
  running `uname -r`, all four deps (`v4l2-async`, `videodev`, `v4l2-fwnode`,
  `mc`) already on the root, `modprobe --dry-run imx615` resolves — and
  `/dev/media0` is still absent pre-flash, as expected, because the flashed DTB
  still has `isp@acb6000 status = "disabled"`.
- ⇒ **Flashed and measured (2026-12-02, evidence §8).** Build `#3`
  (`9642a60f…`) is installed: **`/dev/media0` exists**, `qcom-camss` registers
  `platform:acb6000.isp` with `/dev/video0,2,3,5..18` (Iris moved to
  `video1`/`video4`), the `media-ctl` graph has `msm_csiphy0..4`/`msm_csid0/1`/
  `msm_vfe0..4_rdi*`, and USB-C is unregressed (`port0` host/source, udc
  `configured`, 0 failed units; `probes/20261202-camera-check-kernel3.out` +
  `20261202-typec-check-kernel3.out`). Two new blockers, both measured in
  `probes/20261202-imx615-bind-and-stream-attempt.out`:
  1. **Cold-boot `imx615` probe `-5`** (`failed to read sensor ID from 0x0016`)
     — not wiring: every phandle decodes (TLMM `gpio7` active-low reset,
     `gpio104` `cam_aon_mclk4` confirmed against `pinctrl-sm8650.c`
     `[104] = PINGROUP(104, cam_aon_mclk4, …)`, PM8010 `l2n/l3n/l4n` rails on
     always-on `vreg_s6c_1p8`), and a **warm re-bind succeeds**:
     `Sony IMX615 sensor identified successfully (id 0x0615, fab 0xb4)`,
     entity `imx615 3-0010` appears `-> msm_csiphy4 [ENABLED,IMMUTABLE]`.
     Root cause of the cold timing failure still open; `camcc … Forcing
     sync_state()` and the `vdd-csiphy35-* not found, using dummy regulator`
     lines are the leads.
  2. **No CSI-2 packets at stream-on** — the userspace recipe is now fully
     mapped: enable the mutable links (`csiphy4:1→csid4:0`,
     `csid4:1→vfe0_rdi0:0`), propagate pad formats
     (`media-ctl --set-format '"msm_csiphy4":0 [SRGGB10_1X10/3264x2448 …]'`
     etc. — the driver default `UYVY8_1X16/1920x1080` otherwise fails
     `v4l2_subdev_link_validate_default` with `-EPIPE`), and use fourcc
     **`pRAA`** (`SRGGB10_1X10` maps to `pRAA` in `camss-video.c`; asking
     `pgAA` is `-EPIPE` at `video_validate_stream`). With that, `STREAMON`
     succeeds and `CSIPHY4 enabled: settle_cnt=30 …` with 26 ACKed I2C writes,
     but `CSID4 ISR rx=0x00000000` / `CSIPHY4 status0 Ln0..3=0x0` (all Stop)
     — the sensor ACKs the mode-set but does not drive the lanes (`status1`
     after off varies across attempts: `Ln0..3=0x5`, all `0x0`, and
     `Ln0..2=0x5 Ln3=0x0` in one log, so the ULPS lane bits carry no signal
     — the driver's stream-on register sequence was the declared next step,
     see C1/C2 below).
   **C1 done 2026-12-02** (read-only, no phone write): the planned
   `OnePlus-12-Development` vendor copy does not exist on `lineage-23.2`
   (API listing pinned at `evidence/probes/20261202-github-onedev-
   lineage232-i2c-listing.json`; other probed paths 404). The exact source of
   the installed `.ko` is now pinned at `evidence/sources/imx615-DaDDevil-
   linux-waffle-9359fc748.c` (33,591 B, sha256 `bc950b1b…`) and measured:
   DT `0x1b1ebfc0` = 455,000,000 matches `link_freq[]` exactly,
   `imx615_power_on:1194` honors Sony `t4 ≥ 10 ms`, and the 3264x2448 mode
   row (HTS 3768/VTS 3098/`0x0303=0x04`) plus the 238 init regs are decoded.
   Next: **C2 run 3** (plan §5 item 3, lower mode row /
   `link-frequencies`) — but the driver exposes a single 455 MHz row and no
   public vendor file was found to mirror a lower value, so the value needs
   a grounding decision (more vendor-path hunting vs datasheet); cold `-5`
   (4.1) per-run testing needs an owner reboot. **Update 2026-12-11:**
   the vendor reference was **found** — `mt6893-development/
   android_kernel_oplus_mt6893@lineage-23.2`
   `drivers/misc/mediatek/imgsensor/src/common/v1_1/imx615_mipi_raw/
   imx615mipiraw_Sensor.c`; its 4-lane `capture_setting` row
   (`0x0306=0x00 0x0307=0xF1 0x030D=0x0D 0x030E=0x02`) is the grounded
   lower-OPF candidate for patch `0022` (with `link_freq[]` recomputed;
   the DT `link-frequencies` cell then needs the C3 flash gate), and
   `0x0303` is confirmed as exact lane count (`0x02`/`0x04` in vendor
   rows, never `lanes−1` — run 1's premise closed, plan §7 2026-12-11).
   **C2 run 3 ran 2026-12-11: NEGATIVE** (`probes/20261211-c2a3-capture-
   setting-stream.out`): gated build (`fd87ccfa…`/539, 5231 `.ko` identical,
   `imx615.ko` → `d80957fe…`) installed + reloaded, control shows
   `link_frequency (334150000 0x13eab970)`, `CSIPHY4 enabled:
   settle_cnt=31` (the 334.15 MHz math), yet 0-byte capture and **no
   `CSID4 ISR` line at all** — lower rate is not the 4.2 fix.
   **Process correction (key):** `unbind`/`bind` re-probes the OLD
   in-memory module — the A/B loop must be `unbind → rmmod → modprobe`;
   runs 1-2's code variables (`0x0303`, delay) never reached memory and
   stay OPEN. Also this boot: `video0` = Iris, camss = `video2..18` —
   resolve the node by `v4l2-ctl --list-devices`, not by index.
   Next: re-test driver variables (e.g. the `0021` delay) through the
   corrected reload loop, then the 2-lane `preview_setting` +
   `data-lanes=<1 2>` probe (DT half needs the C3 flash gate) and the
   SM8650-QRD DT alignment; cold `-5` (4.1) still needs an owner reboot.
   **C2 run 4 ran 2026-12-11: TRUE NEGATIVE** (`probes/20261211-c2a4-
   delay-retest-stream.out`): `0023` (the exact `0021` hunk, vendor-anchored
   `usleep_range(30000,35000)`) built + installed (`e3d3087c…`), reloaded via
   the corrected `unbind → rmmod → modprobe`, controls show baseline
   `455000000` + `settle_cnt=30` (only the delay hunk live) — 0-byte capture,
   no `CSID4 ISR` line. Run 2's void verdict closes as a real negative.
   Closed for 4.2: lane semantics, lower 334.15 MHz rate, longer settle
   delay. Remaining directions (2-lane `preview_setting` with the DT half,
   SM8650-QRD DT alignment) need the C3 flash gate — next is a flash-gate
   request to the owner.
   **C2 run 5 ran 2026-12-11: NEGATIVE (verified re-run)**
   (`probes/20261211-c2a5-vendor-normal-setting-stream.out`): `0024` =
   MTK `imx615_init_setting` verbatim (238-pair init block,
   `0x0136=0x18`; 61 positional diffs vs our table) + baseline 455 MHz
   mode tables; gated build (`imx615.ko` → `2b8ca829…` 32,608 B),
   installed 14:31, corrected reload (identifies 14:32:37, control
   `455000000` + `settle_cnt=30`). 0-byte capture / exit 124, **no
   `CSID4 ISR` line at all** (same quiet negative as runs 3-4).
   Retraction: an earlier same-day note claimed a 902-reg
   `imx615_normal_setting` with `CSID4 ISR rx=0x00000001`, but that
   patch was never written to disk (mini log `No such file or
   directory`, `series` still listed `0022`) — it matched no committed
   build; the `rx=1` observation is retracted. Closed for 4.2: lane
   semantics, 334.15 MHz, 30 ms delay, full vendor init. All
   module-level variables are exhausted; the remaining grounded
   probes (2-lane `preview_setting` + `data-lanes=<1 2>` endpoint,
   QRD-style DT alignment) are DT-side — **requesting the C3 flash
   gate from the owner**.
   **C3 flash batch staged 2026-12-11 (owner approved: "flash it")** —
   patch `0025` + `&imx615_ep` DT override (commit `1045e9a`): the only
   vendor row never module-tested, MTK `imx615_preview_setting`
   (`imx615mipiraw_Sensor.c:1085-1170`), 2 lanes (`0x0303=0x02
   0x0306=0x00 0x0307=0xF9 0x030B=0x01 0x030D=0x13 0x030E=0x04
   0x030F=0x63`), link = 24 MHz × 249 / (5×4) × 10/8 = **373500000**
   (`0x16432860`; the earlier 267.32 MHz note was custom5 metadata
   `:186`, not preview). Both sides must move together (probe-time
   `-EINVAL` at `imx615.c:1117/:1132`). Build: mini `all --full`
   (`applied: 0025`; the `images` step needed a one-time
   `/work/src/uniLoader` seed at pinned `0bd1dd1…` — it clones from
   GitHub and the volume had none). Gate: `modules.builtin`
   `fd87ccfa…`/539, 5231 `.ko` set diff-identical to the installed
   root, only `imx615.ko` →
   `820cc756606ee929e36124e69779cf22dcd404b6d52a9fbb1a2ec98c7adc95d1`.
   DTB `fdtget`: install endpoint `data-lanes 1 2`, `link-frequencies
   0 16432860`, `remote-endpoint 0x5e`, `isp@acb6000 okay` — note the
   plain `fap` DTB does NOT include the cameras dtsi (only
   `fap-install.dts` does), so the flashable artifact is the
   **install** image. **Rule-6 snapshot on both hosts**:
   `~/Develop/fap-build/snapshots/20261211-c3-2lane/` =
   `fap-boot_b.img` `b5dcba0c816e3e5c11591b8819a378fc6c248335a4498ae400cb4ccd3f23422a`
   (61,038,592 B), install DTB `438eafee24b26b4d8d5ffb8de0608b4127500521ea78876b342d79554a7e6c79`,
   `SHA256SUMS -c` clean each end. **Owner flash sequence**:
   power+vol-down into ABL fastboot, `fastboot flash boot_b
   ~/Develop/fap-build/snapshots/20261211-c3-2lane/fap-boot_b.img`,
   `fastboot set_active b`, reboot (agent never flashes/erases/
   set-active/reboots). The cold reboot also gives the 4.1 `-5`
   per-run check for free. Post-flash expectations: identify OK,
   subdev `link_frequency (373500000 0x16432860)`, `CSIPHY4
   settle_cnt=31`, §3 recipe → first frame.
   **Rootfs module pre-installed before the flash** (15:23, approved
   file-level `sudo install` + `depmod`): `/lib/modules/7.4.0-rc3-fap-
   waffle+/kernel/drivers/media/i2c/imx615.ko` → `820cc756…` (32,624 B,
   same build as the snapshot). Required ordering: the new DTB endpoint
   says 2 lanes/373.5 MHz, and the old run-5 `2b8ca829…` module
   (4-lane/455 macros) would reject it with `-EINVAL` at
   `imx615.c:1117` during cold-boot probe — making the free 4.1 `-5`
   check meaningless. Side effect until the flash lands: on the *old*
   running DTB (4-lane endpoint) a fresh imx615 rebind would now fail
   that same lane check — transient, gone at reboot.
   **C3 run 1 ran 2026-12-11 (post-flash): NEGATIVE — lane axis closed
   end-to-end at 2 lanes; 4.1 not reproduced this cold boot**
   (`probes/20261211-c3a1-2lane-preview-stream.out`): owner flashed
   `b5dcba0c…` (`#5` 14:18), cold-boot identify OK at 15:24:53 with no
   rebind — the 4.1 `-5` did not reproduce in this one sample (needs
   repeats, not proof it is fixed). All expectations confirmed except
   the frame: DTB cells `data-lanes 1 2` + `link-frequencies
   0x16432860`, subdev `link_frequency (373500000 0x16432860)`,
   `CSIPHY4 settle_cnt=31` (373.5 MHz math; `820cc756…` + DTB cell
   disambiguate from run 3's 31) — but 0-byte / exit 124 and **no
   `CSID4 ISR` line at all**. Source-verified propagation: the
   sensor endpoint's `<1 2>` reaches every stage (`camss.c:4693/:4699`
   parse → `camss.c:5208` `csiphy->cfg.csi2` → `camss-csid.c:1286-1289`
   `csid->phy.lane_cnt = 2`), so the `status1 Ln0..3=0x5` bits are
   physical lane status, not 4-lane programming, and the
   `csiphy4_ep data-lanes` cell is not read on this path. Lane
   *count* is exhausted; grounded unknowns left: lane *positions*
   (`<0 1>` vs `<1 2>`) and QRD-style DT alignment — next flash batch
   if the owner approves.
   **C3 run 2 batch staged 2026-12-11 (owner approved `<0 1>`):**
   DT-only single-variable flip of the same endpoint to
   `data-lanes = <0 1>` (commit `a25d067`); series, kernel `#5` and
   `imx615.ko 820cc756…` unchanged. Gate clean: `modules.builtin`
   `fd87ccfa…`/539, 5231 `.ko` set diff-identical (LC_ALL=C sort),
   DTB cells `data-lanes 0 1` + `link-frequencies 0 16432860`,
   `remote-endpoint 0x5e`, `isp@acb6000 okay`. **Rule-6 snapshot on
   both hosts**: `~/Develop/fap-build/snapshots/20261211-c3-2lane-01/`
   = `fap-boot_b.img` `80a3f6743a0c390de37dce149bb93e06963d5264d7393dd234c5844bb92ad8a7`
   (61,038,592 B), install DTB `1af962b9104f6525551c5b39fe1450cab81a5a80064520f9e079084bcacc7bb7`,
   `SHA256SUMS -c` clean each end. **Owner flash sequence**: power+vol-down
   into ABL fastboot, `fastboot flash boot_b
   ~/Develop/fap-build/snapshots/20261211-c3-2lane-01/fap-boot_b.img`,
   `fastboot set_active b`, reboot; rollback stays
   `snapshots/20261202-main/fap-boot_b.img` (`3e312b3c…`). Post-flash:
   §3 recipe → evidence `probes/20261211-c3a2-*-stream.out`; the cold
   reboot also adds a second 4.1 `-5` sample.
   **C3 run 2 ran 2026-12-11 (post-flash): NEGATIVE — lane axis fully
   exhausted; 4.1 clean a second time**
   (`probes/20261211-c3a2-01lane-preview-stream.out`): owner flashed
   `80a3f674…`; only variable vs run 1 was `data-lanes = <0 1>` (same
   kernel `#5`, `0025`, `imx615.ko 820cc756…`). Live DTB `00000000
   00000001` + `0x16432860`, subdev `link_frequency (373500000
   0x16432860)`, §3 recipe green, `settle_cnt=31` (rate math depends
   only on `link_frequency`, unchanged), 0-byte / exit 124, **no
   `CSID4 ISR` line** — same quiet negative as runs 1/3-5. With run
   1's `<1 2>`, lane *count* and *positions* are both measured at 2
   lanes: neither helps. Grounded DT unknown left: SM8650-QRD-style
   alignment. 4.1: cold-boot identify OK again (15:44:08, no rebind) —
   second consecutive clean sample, `-5` still un-reproduced.
   **SM8650-QRD `Tested-by` DT alignment CLOSED by inspection**
   (2026-12-11, plan sec. 7 entry: binding yaml :168-174 names the
   CSIPHY4 pair `vdd-csiphy24-*`, base dts :1476-1477 already sets
   both to `vreg_l2i_0p88`/`vreg_l3i_1p2` — QRD's own rails, live DTB
   phandles `0xa01`/`0xaf00`; sensor `assigned-clocks` 24 MHz present
   (base dts :1685-1687, driver enables at pinned :1181); `bus-type`
   is never parsed by the pinned camss (empty grep) and
   `csiphy_res_sm8650` `hw_ops=&csiphy_ops_3ph_1_0` matches mainline
   HEAD's table shape). No readable QRD diff remains on the CSIPHY4
   path — no flash spent.
   **C3 run 3 batch staged (last unexecuted C3-list item): cold-probe
   dyndbg bootargs** — `imx615.dyndbg=+p i2c_qcom.dyndbg=+p` appended
   to the install bootargs (commit `aa5c291`, DT-only; same kernel
   `#5`/`0025`/`imx615.ko 820cc756…`, gate clean: `modules.builtin
   fd87ccfa…`/539, 5231 `.ko` diff-identical, endpoint stays `<0 1>` +
   `0 16432860`). Rule-6 snapshot `~/Develop/fap-build/snapshots/
   20261211-c3-dynbg/` = `fap-boot_b.img`
   `d6478fbeea194d26c40b14ebc85391ea9d00092e4a353a1fa57a513c9b18c16a`,
   install DTB `5f89e1a8b7d04a5cb3718dc44b4c13093423f6ef6e116152f9933934abfc6db6`,
   `SHA256SUMS -c` clean both hosts. **Owner flash**: power+vol-down,
   `fastboot flash boot_b ~/Develop/fap-build/snapshots/20261211-c3-dynbg/fap-boot_b.img`,
   `fastboot set_active b`, reboot; rollback unchanged
   (`20261202-main`, `3e312b3c…`). Post-flash: cold journal shows the
   first-attempt `imx615`/`i2c_qcom` dev_dbg sequence for 4.1 (third
   cold `-5` sample free); stream A/B stays on the run-2 state.
   **C3 run 3 ran 2026-12-11 (post-flash): VOID as a trace
   measurement — wrong module token; 4.1 clean a third time; stream
   unregressed** (`probes/20261211-c3a3-cold-dyndbg.out`): bootargs
   landed (`Kernel command line:` echo) and the §3 re-run matched
   run 2 exactly (`settle_cnt=31`, no `CSID4 ISR`, 0-byte/exit 124),
   but `i2c_qcom.dyndbg=+p` names no built module — the bus driver is
   `drivers/i2c/busses/i2c-qcom-geni.c` → `i2c_qcom_geni.ko`
   (`ls /sys/module/`), and `imx615.ko` has zero `dev_dbg` sites
   (pinned source grep empty), so its flag is inert. Third
   consecutive cold-boot identify OK (`Nov 05 01:00:01` pre-NTP).
   **Corrected batch `00664ce` flashed and C3 run 4 ran 2026-12-11:
   `i2c_qcom_geni.dyndbg=+p` — cold first-probe I2C trace CAPTURED
   (C3 item 1 closed); 4.1 clean a fourth time; stream unregressed**
   (`probes/20261211-c3a4-cold-trace.out`, flashed `snapshots/
   20261211-c3-dyndbg2/fap-boot_b.img` `c456084e…`, install DTB
   `a22b90fd…`). Naming caveat: dev_dbg lines carry the *driver* name
   prefix `geni_i2c`, not the module name `i2c_qcom_geni`, so journal
   text search must use `geni_i2c` (the bootargs token itself is
   correct). Monotonic trace: camera bus `884000.i2c` settles late
   (~12 deferred `I2C clk selected` re-probes 4.94-5.62, adapter add
   6.065350) and the *successful* first imx615 attempt (6.241838 →
   identify 6.244129) rides 6 `DMA xfer has pending: -2/-1/1`
   GPI-DMA returns inside 2.3 ms — strongest 4.1 mechanism evidence
   yet, though the `-5` branch itself is still unobserved under the
   trace. Fourth consecutive cold-boot identify OK; §3 stream re-run
   identical quiet negative (`settle_cnt=31`, no `CSID4 ISR`,
   0-byte/exit 124). No new batch is staged: C3's three DT variables
   (data-lanes runs 1-2, supplies by inspection, cold trace run 4)
   are all executed; next levers are sensor-side (mode row/mode_select
   A/B in imx615.ko, module-only) or capturing a boot that actually
   shows the 4.1 `-5` under this trace.
   **Research pass 2026-12-11 (no flash, plan sec. 7 + `probes/
   20261211-research-mode-row-diff.out`):** the pinned 3ph driver
   writes `ctrl0 = is_cphy ? 0x0e : 0x02` (`:1424-1426`) — observed
   `ctrl0=0x2` confirms CSIPHY4 is in D-PHY mode through the shared
   3ph IP, and `settle_cnt` math (`:1003-1022`) depends only on
   `link_frequency` (explains runs 1-4's constant 31). 4.1's `-5`
   producer is pinned: `i2c_gpi_cb_result` (`i2c-qcom-geni.c:615-617`)
   sets `gi2c->err = -EIO` next to an **unconditional** dev_err
   `DMA txn failed:%d` — the predicted line to grep on the next
   failing cold boot (the `DMA xfer has pending` dev_dbg we see is
   the benign residue branch `:619`). Full mechanical diff of the
   community 3264x2448 mode table vs the vendor `preview_setting`
   (72 rows each): 17 differing addrs, 7 clock rows already A/B-ed
   negative via 0022/0025; the untested 8 (EXPOSURE, frame length,
   X/Y_OUT_SIZE, DIG_CROP offsets — names from upstream
   imx258/imx319) gate no packets, so patch `0026` applying them as
   one module variable would close the vendor-row axis completely.
   **C4 run 1 built 2026-12-11, gate green, snapshot staged — owner
   flash pending.** Two VOID invocations logged: `dtb && images`
   without `kernel` (stage kept stale `#5` modules) and `kernel`
   without `--full` -> default slim defconfig (modroot 1210 `.ko`,
   `Image` 33 MiB; `$KO=/work/out-$KERNEL_TREE-$CONFIG_MODE`, so an
   `out-waffle-full/modules.builtin` check reads the stale full-mode
   dir). Corrected pinned chain `helpers kernel --full dtb
   initramfs images` (`~/fap-c4r1c-build.log`): `applied: 0026`,
   `Config (full)`, `Image file 55 MiB/image_size 65 MiB`,
   `stage/kernel-config-mode-waffle` = `full`. Gate: install DTB
   unchanged `a22b90fd…` (bootargs `imx615.dyndbg=+p
   i2c_qcom_geni.dyndbg=+p`, endpoint `<0 1>` + `0 16432860`),
   `modules.builtin fd87ccfa…`/539, 5231 `.ko` name set
   **diff-identical** to the installed root (strip the `kernel/`
   prefix from `find %P` before `LC_ALL=C sort`), new `imx615.ko
   382622082aef…`. Rule-6 snapshot `snapshots/
   20261211-c4-full-preview-row/` = `fap-boot_b.img
   86c6dc78c12fe2a506be29250d94499aefd3e2741658099efc57bb2483aa682f`
   + DTB `a22b90fd…`, `SHA256SUMS -c` clean both hosts. **Owner
   flash**: power+vol-down, `fastboot flash boot_b ~/Develop/
   fap-build/snapshots/20261211-c4-full-preview-row/fap-boot_b.img`,
   `fastboot set_active b`, reboot; rollback unchanged
   (`20261202-main`, `3e312b3c…`). Post-flash: re-run the sec. 3
   recipe -> `probes/20261211-c4a1-*-stream.out`.
   **C4 run 1 ran 2026-12-11: full vendor `preview_setting` row
   (patch 0026, last 8 untested addrs on top of 0025): NEGATIVE —
   the C2 vendor-mode-row axis is now CLOSED at 17/17 addrs**
   (`probes/20261211-c4a1-full-preview-row-stream.out`): kernel `#6`
   cold boot, 4.1 identify OK a fifth consecutive boot (16:53:15),
   §3 stream exit 124/0-byte, `settle_cnt=31 ctrl0=0x2`, no CSID4
   ISR. Slip logged: rootfs `imx615.ko` was not pre-updated before
   the flash (cold probe bound stale `820cc756…`); fixed via the
   approved `sudo install`+`depmod` route (rootfs now `38262208…`)
   and sysfs unbind/bind (identify OK on 0026, 16:57:21) — no
   re-flash. Secrets note: the phone sudo key in
   `~/.config/opencode/secrets/phone-pass.env` is `PHONE_SUDO_PASS`.
   **4.1 cold sample 6 2026-12-11 (owner power-cycle, no flash):
   clean** (`probes/20261211-41-cold-sample6.out`) - identify OK a
   sixth consecutive boot, `DMA txn failed` count 0; the `-5`
   branch is still unobserved and the lever stays free.
   **Stage 2 batch staged (commit `464eb4d`): rear IMX581/LYT808/
   OV64B enable.** Base DTS `sm8650-oneplus-waffle.dts:1540-1700`
   declares the rear endpoints `bus-type = <1>` (D-PHY, 3 lanes,
   csiphy2/1/0 via cci0/cci1) - the earlier "rear C-PHY"
   assumption is corrected; the tree's C-PHY tables are not
   needed. One DT+config variable: cci0/cci1 + csiphy0/1/2_ep
   okay, `CONFIG_VIDEO_IMX581/LYT808/OV64B=m` (drivers in the
   pinned tree, lens phandles ignored).
   Build `~/fap-st2-build.log`
   (`helpers kernel --full dtb initramfs images`) done: gate as
   predicted - `.ko` 5231->5234 (+imx581/lyt808/ov64b only),
   `modules.builtin fd87ccfa...`/539 and `imx615.ko 38262208...`
   unchanged, install DTB `8f6cbbd0...` with cci0/cci1 okay and
   front endpoint unchanged (`<0 1>` `0x16432860`). Snapshot
   `fap-build/snapshots/20261211-stage2-rear-enable/`
   `fap-boot_b.img 09dbab93...`, `SHA256SUMS -c` both hosts;
   the three rear `.ko` are already installed on the phone
   rootfs (depmod + modprobe OK). **Owner flash pending**:
   power+vol-down -> `fastboot flash boot_b
   ~/Develop/fap-build/snapshots/20261211-stage2-rear-enable/fap-boot_b.img`
   -> `fastboot set_active b` -> reboot; then stream A/B ->
   `probes/20261211-s2a1-*.out`.
   **Stage 2a result (`6827cec`, NEGATIVE for the graph):** kernel
   `#7` identifies all four sensors, but camss `complete` never
   runs (0 links, no /dev/v4l-subdev* nodes) because ov64b's
   `lens-focus = <&lens@61>` (`onsemi,sem1217s`) has no built
   driver: its unbound asd keeps the child notifier's
   waiting_list non-empty, and `v4l2_async_nf_can_complete`
   (`v4l2-async.c:257`) blocks the camss root (`probes/
   20261211-s2a1-rear-bind-no-links.out`). Fix = one config line
   `CONFIG_VIDEO_SEM1217S=m` (same tree); build
   `~/fap-st2b-build.log` -> gate done: `.ko` 5234->5235
   (+sem1217s.ko e06c6589... only), install DTB byte-identical
   `8f6cbbd0...`, `modules.builtin fd87ccfa...`/539, `imx615.ko
   38262208...` unchanged. Snapshot
   `fap-build/snapshots/20261211-stage2b-sem1217s/`
   (`fap-boot_b.img 4a53f013...`, `SHA256SUMS -c` both hosts);
   `sem1217s.ko` pre-installed on the phone rootfs. **Owner
   flash pending**: power+vol-down -> `fastboot flash boot_b
   ~/Develop/fap-build/snapshots/20261211-stage2b-sem1217s/fap-boot_b.img`
   -> `fastboot set_active b` -> reboot; then re-check the graph
   (expect `1 link` per sensor + /dev/v4l-subdev* nodes) ->
   `probes/20261211-s2b1-*.out`.
   **Stage 2b result (`a05bc4c`, POSITIVE for the graph):** kernel
   `#8` cold boot identifies all four sensors, `sem1217s 6-0061`
   binds, camss `complete` ran - 35 `/dev/v4l-subdev*` nodes and
   `1 link` per sensor entity (2a regression fixed); 4.1
   signatures absent (8th clean boot). Front first frame still
   NEGATIVE (`rc=124`, 0 bytes, `CSIPHY4 enabled settle_cnt=31`,
   consistent with closed C2/C3/C4; side note: `status1` lanes
   read `0x5` vs `0x0` in c2a5 - recorded, not concluded). Next:
   rear stream probes `probes/20261211-s2c*-*.out` on the same
   flashed build (no new flash needed).
   **Stage 2c1 (`73d26b5`, NEGATIVE):** lyt808 rear stream on the
   recovered graph: `CSIPHY1 enabled settle_cnt=34` but
   `status0`/`status1` all 0x0 (no clock-lane activity), `rc=124`
   0 bytes - same wall as front C2/C3/C4. Rules: one enabled
   link per rdi sink (EBUSY), `csidN:(M+1)->vfeN_rdiM` (EINVAL
   otherwise). C5 pre-check: Kamoso crash + Qrca "no devices"
   are expected pre-C4; the root initially had **no libcamera
   stack** (`probes/20261211-c5-precheck-libcamera-absent.out`).
   **Update (`a106539`):** owner installed `libcamera` +
   `libcamera-tools` via **dnf5** (mutable root, no rpm-ostree
   access - no reboot/deployment involved); `cam --list` now
   finds all 4 cameras (`simple` handler, uncalibrated.yaml
   fallback = the tuning gap). Remaining C5 defects for its
   turn: `qrca --list` core dump + Kamoso crash. C4 first
   frame still the gate.
   **Stage 2c2 (`782ae6c`, POSITIVE - FIRST FRAME):** rear ov64b
   streamed 3 buffers `SGBRG10_1X10/4624x3472` = 60,329,472
   bytes of real pixel data (`/home/phone/s2c2-ov64b-frame*.raw`
   on the phone, decoded PNGs in `/tmp/opencode/` on the
   workstation; defect scan clean: no stuck pixels, no dead
   rows/cols). Key rule learned: `media-ctl --set-format` on
   the **sensor pad first** - the media core `link_validate`
   (`v4l2-subdev.c:1377`) compares the sensor pad's ACTIVE
   format and `-EPIPE`s otherwise; also release **all** stale
   `csid*->rdiN` links when switching sensors. Reproduced
   same-boot (`845aac4`).
   **Stage 2c3 (`782ae6c`, NEGATIVE):** imx581 with the lesson
   applied: `CSIPHY2 enabled settle_cnt=46`, walk completes, but
   `status0/status1` all 0x0, `rc=124` 0 bytes. Vendor split
   now pinned: all three Sony sensors (imx615/lyt808/imx581)
   never drive the lanes; OmniVision streams end-to-end.
   **Control-commit bug (`a9678a5`):** in a LIT room every
   buffer sits at mean ~16/1023; a mid-stream sweep exposure
   16..3760 x gain 256..4095 (~38,000x) changes output 0% -
   `ov64b_set_ctrl` opens the group hold with `0x3208=0`
   (commit per OmniVision convention) instead of `0x01`, so
   exposure/gain never latch. Fix candidate = kernel patch
   **0027** (`be83364`, `0->0x01, 0x10->0x11, 0xa0->0xa1`);
   **built + gated + installed (stage 2d)** - `ov64b.ko`
   `1c6759f7...` -> `ec5b799b...` is the only changed module
   (`modules.builtin fd87ccfa...`, install DTB `8f6cbbd0...`,
   `imx615.ko 38262208...` all unchanged); snapshot
   `fap-build/snapshots/20261211-stage2d-ov64b-hold/`
   (`fap-boot_b.img cf62ecde...`, `SHA256SUMS -c` both hosts).
   Module-only delta => **no flash**: the new `.ko` was installed
   on the rootfs (`sudo install` + `depmod`, approved pattern)
   and activated by a plain owner reboot. **2d A/B `POSITIVE` is
   VOID (`probes/20261211-s2e-ov64b-ab-corrected.out`)** - the
   70.6/152.6 "separation" came from a stride-ignoring decoder
   (correct decode `reshape(H,5792)[:, :5780]`; the ~16 pre-patch
   "floor" was also artifact - true level ~64 = optical black)
   AND from `sleep 1.5` landing after the 4-buffer (~0.9 s)
   capture ended. Timing-valid re-run (20 buffers, set at 3 s,
   `-C` readback OK): controls accepted, min/max spread reacts
   mid-stream, but mean stays ~64 (exposure 16->3760: +0.06%;
   gain x16 doesn't scale black). Post-patch default frame does
   show real spread (74.00, min 0/max 255) vs pre-patch flat
   (64.18, 61-76) - probe-time writes latch now. **A/B verdict
   resolved by stage 2f (`probes/20261211-s2f-ov64b-ladder.out`,
   POSITIVE for cross-session):** mode timing `pixel_rate
   921600000`/HTS 8064/VTS 3808 = 30.06 fps (explains why
   `sleep 1.5`/`sleep 3` sets always missed the 0.66 s capture);
   ladder e=16..3760 -> 64.19..66.40, g=256..4095 -> 65.13..78.85
   monotonic **across sessions**, zero change **within** one
   (buf5==buf25, all 10 runs). Photometry = very dark scene at
   optical black 64 (g4095 delta ~16x g256 delta, linear) - the
   "lit room" is effectively dark, bright target needed for
   visual acceptance. **Open limitation: in-session control
   updates don't apply - matters for Kamoso/libcamera AE at C5.**
   Gotcha learned: `/dev/videoN` numbers shift
   per boot (this boot `video2`=`vfe0_rdi2`, rdi0 was `video0` -
   resolve via `/sys/class/video4linux/videoN/name`). Notes pinned:
   `ov64b_start_streaming`
   rewrites `ov64b_init_regs` per power cycle (controls revert
   at STREAMON; set them mid-stream), and one CCI `queue 0
   timeout` on reg 0x0103 cleared on retry.
   **External-source research (plan sec. 7):** LineageOS
   (`android_kernel_oneplus_sm8650`, codename `waffle`) and
   OnePlus OSS `android_kernel_modules_and_devicetree_...`
   (camera-kernel LA.4.0.R2 C sources + CAF reference dtsi)
   were cloned to `/tmp/opencode/bsp/` - they carry the
   mainline camss and the vendor CSIPHY/CCI techpack, but NOT
   waffle-specific sensor register tables (those live in the
   binary camx HAL) and upstream has no `ov64b.c`, so 0027's
   values rest on our own driver's mode-list evidence.
   step before ATL. **Goal change 2026-12-11 (owner): Fossify Camera
   is cut from the camera loop; the ATL target app after Kamoso is
   Open Camera (`net.sourceforge.opencamera`, GPLv3, F-Droid) — runs
   under ATL unmodified, no fork; its Camera2 depth (manual
   sensor/zoom/multi-camera/video) is a stricter acceptance gate and
   a rich future atl-harness corpus target. The Fossify suite
   (Messages/Music/Gallery) is unchanged.** The pinned tree also
   already carries the C-PHY
   SM8650 lane tables (`camss-csiphy-3ph-1-0.c:1087+`), so stage 2 has
   no unmerged-code dependency.
   **C5 progress (patch 0028, `2b6924d2…` ko hot-swapped, no flash):**
   Kamoso startup crash root cause = missing
   `org.freedesktop.gstreamer.Qt6GLVideoItem` QML module (SIGSEGV:
   `rootObjects().constFirst()` on empty list, `probes/20261211-c5-kamoso-crash.out`);
   built the module on the phone from the `gst-plugins-good-1.28.9` SRPM
   (`ext/qt6/qmlplugin.{h,cc}` + meson `library('Qt6GLVideoItemplugin')`,
   literal `Q_PLUGIN_METADATA` IID, `qt6-qtbase-private-devel`) ->
   `/usr/lib64/qt6/qml/org/freedesktop/gstreamer/Qt6GLVideoItem/`, Kamoso opens.
   Format-mismatch fix = patch 0028: `video_enum_fmt` lists the linked
   pipeline's ACTIVE bus code FIRST when called without an explicit
   `mbus_code` (`v4l2-ctl -d /dev/video0 --list-formats` -> `pGAA` at `[0]`),
   keeping the full fourcc union so GStreamer's `v4l2deviceprovider` still
   advertises `video/x-raw` (a hard-filter v1 hid the node: "No device
   found"). Two-pass dedup bug found via libcamera (`simple.cpp:714` calls
   `video_->formats(code)` with non-zero code -> "Could not add sizes for
   pixel format pRAA", `v4l2_videodevice.cpp:1137` = duplicate fourcc in
   ENUM_FMT, not a framesize failure): pass 1 re-counted a pass-0 match
   when the skip was gated on `mcode_orig == 0`. Remaining C5 blocker =
   **CMA budget, not a driver bug** (`probes/20261211-c5-kamoso-black-cma.out`):
   Kamoso's default 3200x2400 viewfinder -> SoftwareIsp `ABGR8888`
   30.7 MB/buffer x >=3 buffers vs `CmaTotal 65536 kB` ->
   `dma-heap allocation failure for frame-2` -> black screen; the same
   stack streams `1280x720-ABGR` at 30.06 fps via `cam`. Kamoso has no
   resolution UI in 26.08.3 (`kamosoSettings.kcfg`), so a 3-line
   FAP-local patch sets `camerabin` `viewfinder-caps` to 1280x720
   (`webcamcontrol.cpp`, kamoso rebuilt on the phone,
   `probes/20261211-c5-kamoso-select-stream.out`).
   **C5 progress 2 (device selection + live stream, no flash):** two
   more Kamoso bugs found: (a) the libcamera provider's properties
   structure carries no `object.id`/`device.path` (dumped via
   `gst_structure_to_string`) so stock `objectId` is always `""` and
   config matching never works — patched `objectIdFromDevice` to use
   `api.libcamera.Model` ("ov64b"); (b) KF6 `KConfigSkeleton` resolves
   `kcfgfile name="kamosorc"` to `~/.config/kamosorc` (statx trace;
   the KF5-era `~/.config/kamosurc` with a "u" is a red herring).
   With both, `media-ctl` shows `msm_csiphy0` (ov64b) ENABLED and the
   session streams: **`msm_csid0` `/proc/interrupts` +700 in 30 s
   (~23 fps)** — note the watch-line fix: `msm_vfe0` stays 0 even on
   verified `v4l2-ctl` 10-frame captures (201 MB written, csid0=24355,
   vfe0=0); the RDI path interrupts on CSID, `vfe0-watch.sh` now
   samples `msm_csid0`. Bare `libcamerasrc ! jpegenc` = 539 frames in
   20 s (~27 fps). **Remaining C5 blocker = the 0027 in-session
   control gap, not Kamoso/GL:** `cam -C --metadata` shows live AE
   `ExposureTime=32900 AnalogueGain=4095` while the sensor ignores
   post-STREAMON writes (stage 2e VOID), so SoftwareIsp output is a
   flat dark grey in an unlit room — the same darkness appears in
   `jpegenc` files, exonerating the Qt GL viewfinder. Next C5 axis:
   in-session control commit for ov64b (0027 follow-up).
- **C5 progress 3 (2026-12-12, runner `atl-mini-vm`, ov64b-only
  hot-swaps, no flash): in-session A/B series 0029-0034 CLOSED, viewfinder
  live at 30 fps on the clean build.** The 0x3208 bracket matrix on ov64b
  is fully measured: `0027` start `0x01` + commit `0x11/0xa1` is the only
  working bracket, committing at the NEXT STREAMON — `0029` (`0x00` start),
  `0030` (`0x10/0xa0`), `0031` (`0x03`) and `0034` (no bracket at all) are
  all NEGATIVE (probes `20261212-s29/s30/s31/s34-*.out`: `buf5==buf25` or
  `buf10==buf90` in every run, cross-session latches regressed to noise).
  The diagnostics explain why: `0033` (`20261212-s33-ov64b-ctrl-state.out`)
  caught the WARN `set_ctrl id=9963793 val=3760 while streaming` — `s_ctrl`
  DOES run in-session, but `ov64b_set_stream` holds `ov64b->mutex` across a
  ~3.4 s init+mode rewrite (2800 CCI writes), serializing any `-c` to
  ~3.45 s; with the full bracket the sensor still defers to the next
  STREAMON. The fork's ov64b driver simply has no live-AE sequence. For C5
  this is benign: libcamera sets controls pre-configure and they latch at
  STREAMON (2f monotonic). Acceptance re-run on a clean `0027+0028` rebuild
  (ov64b.ko `ec5b799b…`, `qcom-camss` kept `2b6924d2…`): Kamoso
  `configuring streams: (0) 1280x720-ABGR8888/sRGB`, **`msm_csid0` +900 in
  30 s = 30.0 fps**, `c5-acc-shot.png` viewfinder mean 22.8/255 = visible
  (dim-room) content, not flat grey. **Owner acceptance check done
  (2026-12-12, hands on the phone): the live viewfinder tracks physical
  movement and shows what is BEHIND the phone — correct for the rear
  `ov64b`; the front `imx615` remains the gated C4 axis, which is why
  Kamoso (a webcam app) has no rear/front switch and this is not a
  defect.** C5 acceptance: PASS. Open follow-up (not a C5 gate): IPA
  mid-stream exposure changes never reach the ov64b pixel array.
  Patch-file gotcha hit 3x this
  session: hand-written `@@ -L,N` counts must match context+additions
  exactly — dry-run `patch -p1` AND `git apply --check` against a
  `git reset --hard <base> + series` tree before starting `kernel --full`.
- **Rear-triple claim not confirmed (2026-12-12, `atl-oneplus12`, no
  flash):** owner's Kamoso-dropdown test ("all three rears show behind the
  phone") does not reproduce on the acceptance build: raw-v4l2 re-arm gives
  buffers only for `ov64b` (10 bufs, `msm_csid0` +11); `lyt808`/`imx581`/
  `imx615` all hit `VIDIOC_STREAMON -1 (Broken pipe)` with csid delta 1 and
  the same `msm_csiphyN:1->msm_csidN:0 failed validation: -32` clock-lane
  signature (`20261212-rear-verify-A-B.out`,
  `20261212-lyt808-streamon-journal.out`; graph verified armed via
  `20261212-media-ctl-link-syntax.out`). Owner agreed the dropdown alone is
  not proof. **Next axis chosen by owner: the front `imx615` (same
  clock-lane signature, csiphy4).** Probe gotchas pinned: sensor->csiphy
  links are `[ENABLED,IMMUTABLE]` (never disable them); `media-ctl -l`
  requires quoted `"entity":pad` names even without spaces (unquoted ->
  `Invalid argument (22)`); `--stream-to` paths containing `$1` with a
  space must be quoted/sanitized.
- **Rear/front walls collapsed to one signature (2026-12-12,
  `atl-oneplus12` + `atl-mini-vm`, no flash): the retracted rear-triple
  measurement's two -EPIPE sites are BOTH probe-side.** `rear-verify-sfmt.sh`
  runs 2-4 (`20261212-rear-sfmt-separate-epipe-sites.out`): with an explicit
  `--set-fmt-video` (split `WxH` on `x`, not `/` — run 1's `4624x4624` bug is
  pinned via dev_dbg `trying (4624x4624 pGAA)`) `video_check_format` matches
  and `lyt808`/`imx615` STREAMON succeeds; the media-core `-32` for `imx581`
  decodes (dyndbg `v4l2-subdev.c +p`) to `source 4000x3000 SRGGB10_1X10` vs
  `sink 1920x1080 UYVY8_1X16` — in-tree `imx581.c supported_modes[]`
  (`:395-399`) is `SRGGB10_1X10/4000x3000` only, so the probe's old arm
  string was rejected by the driver. Run 4: ov64b green (10 bufs, csid0 +11),
  all three Sony sensors pass validation + check_format + STREAMON and then
  yield 0 frames (csidN +1) — the single remaining wall for rears AND front
  is the clock-lane/HS-entry signature. The existing 2ph disable dump prints
  `CSIPHY0 status0/status1 all 0x0` even for the streaming ov64b, confirming
  the 3-phase block (0x0340+lane*0x400) is the right readout for C-PHY —
  patch 0035 built (`qcom-camss.ko bca49f21…`, rule-2 gate: modules.builtin
  539, ov64b/imx615 ko unchanged) and the ko hot-swap A/B is now
  **measured** (`20261212-0035-cphy-status-dump-ab.out`): the diagnostic ko
  was swapped on the C2 recipe (unbind→rmmod→install→depmod→modprobe) and
  run 5 replayed. `cmn-status0` (0xb0) at disable separates working vs
  silent C-PHY — ov64b csiphy0 `s1=0x0 s4=0x20` vs lyt808 csiphy1 and
  imx581 csiphy2 `s1=0x20 s4=0x24` (two extra bits only on the
  data-silent sensors, identical rear profiles). `3ph-status0` r0
  (0x0340+lane*0x400) reads 0x0 even on streaming csiphy0, so the next
  read must target the vendor-named `cphy_lane_status` {0x0358, 0x0758,
  0x0B58} (`cam_csiphy_2_3_0_hwreg.h:18-23`). Front imx615 csiphy4: enable
  `s0=0x4 s2=0x80 s5=0x10`, disable `s0=0x4 s1=0x1 s2=0x80 s3=0x20
  s5=0x10`, and the existing 2ph dump prints `CSIPHY4 status1: CLK=0x1
  Ln0..3=0x5` — the first nonzero D-PHY clock-lane readout (earlier
  probes `CLK=0x0`), weighing toward 'HS-entry/settle timing' over
  'sensor never drives the clock lane'. Phone currently runs the
  diagnostic ko `bca49f21`, not the C5-accepted `2b6924d2`; the C5
  acceptance re-measurement on the clean ko stands.
  **Follow-up 0036 (`20261212-0036-cphy-lane-status-negative.out`): the
  vendor-named `cphy_lane_status` {0x0358, 0x0758, 0x0B58} reads 0x0 on
  all four PHYs at enable AND disable (incl. streaming csiphy0) — that
  0x0340-block region is a dead end (ko now `690e6a2b`, gate green:
  modules.builtin 539, sensor kos unchanged). The reproduced C-PHY
  discriminator remains `cmn-status0` at disable: ov64b `s1=0x0
  s4=0x20` vs lyt808/imx581 `s1=0x20 s4=0x24` (run 6 == run 5); the
  bits are unnamed in both trees, pinned as raw latched state. Next
  axis: dump CMN_CSI_COMMON_STATUSn n=6..15 (upstream reads n=12..15,
  `camss-csiphy-3ph-1-0.c:935-944`) to test correlation with s1/s4.**
  **0037 measured (`20261212-0037-cmn-status6-15-ab.out`, ko
  `33bd398a`): the silent C-PHY rears latch `s6` bit 7 at disable
  (ov64b `s6=0x0 s7=0x64` vs lyt808/imx581 `s6=0x80 s7=0x64`) — a
  third latch bit alongside s1 bit5/s4 bit2; upstream's n=12..15
  composite is all-zero on every PHY (dead path). Front imx615
  csiphy4 latches a distinct D-PHY set (`s6=0x4 s8=0x82 s9=0x40`,
  `s7=0x0`, `s11=0xd5`) — never the rears' bit 7 — so front and rear
  walls stay separate signatures. Build slips pinned: 0037 first
  build `make Error 2` (missing `csiphy->id,` comma), second exit 2
  (comma fix amended on the workstation but not re-scp'd to the
  mini-vm repo the builder reads); third build exit 0 under the new
  `atlh waffle-build`/`waffle-wait` harness command (atl-harness
  `fca5fce`, status-file verdict, exit 0/124/126). Phone runs ko
  `33bd398a`; next: dump vendor interrupt status 0x10b0
  (`cam_csiphy_2_3_0_hwreg.h:2171`) to try to NAME the latch bits.**
  **0038 measured (`20261212-0038-irq-status-0x10b0-ab.out`, ko
  `307e244c`): all three C-PHY PHYs read 0x10B0 `0x0` at enable AND
  disable — it does NOT name the rear s1-bit5/s4-bit2/s6-bit7
  latches (NEGATIVE) — but front imx615 csiphy4 latches `0x4`
  (bit2) at BOTH sample points: the first observable separating the
  front PHY from every rear PHY at a vendor-NAMED register
  (`cam_csiphy_2_3_0_hwreg.h:2174`; bit names absent in both
  trees). Next single variable: sample 0x10B0 before `lanes_enable`
  on csiphy4 to localize when bit2 latches. Phone runs ko
  `307e244c`; build clean first try under `atlh waffle-build`
  (both repos md5 `b3d8d8a5` pre-build per the 0037 lesson).**
  **Research pass (`20261212-research-csiphy-2x-status-map.out`,
  no build): the 0x10B0 word is now NAMED — upstream SM8550
  csiphy-2-1-2 patch (`lkml.indiana.edu/2403.2/04011.html`)
  defines `CMN_CSI_COMMON_STATUSn(n) = 0x10B0+4n` /
  `CTRLn(n) = 0x1000+4n`, and every 2.3.0 vendor address fits
  (`clear0` 0x1058 = CTRL22, `glb_irq_cmd` 0x1028 = CTRL10) —
  so 0038 read word 0 of a named 11-word bank, and the 2.1.2
  `csiphy_isr` supplies the grounded clear recipe (write
  STATUSn(i)→CTRLn(i+22), pulse 0x1028 1→0) that the waffle
  path never runs, explaining the `0x4` at both sample points.
  `csiphy_settle_cnt_calc` pins the D-PHY settle reference for
  the front axis. Next: 0039a named-bank dump n=0..10; 0039b
  clear + re-enable csiphy4 to test bit2 re-latch.**
  **0039 measured (`20261212-0039-named-irq-bank-clear-ab.out`, ko
  `2c731c41`): the `0xb0` block and the `0x10B0+4n` bank are ONE
  status file (disable mirrors: rears `b1=0x20 b4=0x24 b6=0x80
  b7=0x64` vs ov64b `b1=0x0 b4=0x20 b6=0x0`), the 2.1.2
  `csiphy_isr` clear recipe is a NEGATIVE on 2.3.0 (post-clear
  identical, `b0=0x4→0x4`), and after a fresh modprobe the enable
  dump already shows front `b0=0x4` — bit2 is set during
  `lanes_enable`/settle. Front named-bank profile pinned; rear
  `b7=0x64` vs front `b7=0x0` split reproduces. Next single
  variable: 2.1.2 `csiphy_settle_cnt_calc` settle value vs the
  imx615 driver's current settle. Phone runs ko `2c731c41`;
  build slips pinned (assert `bare=0` on `csiphy->id`; re-scp to
  the mini-vm repo BEFORE `waffle-build`, md5 `92c4f76e` both
  sides).**
  **0040 measured (`20261212-0040-settle-log-ab.out`, ko
  `5890cc46`): the front settle NUMBER is grounded-correct —
  imx615 `link_freq=373500000 timer_clk=400000000
  settle_cnt=0x1f` equals the 2.1.2 formula (93028/2500−6=31)
  exactly; rears 0x1d/0x1c. Settle-value A/B is off the table;
  the front question is now WHEN bit2 latches. Slip pinned: the
  `lanes_enable` call is in `camss-csiphy.c:310` (hw_op), not
  `3ph-1-0.c`. Next: 0041 pre/post-enable `0x10B0` bracket.
  Phone runs ko `5890cc46`; C5 re-measurement on clean
  `2b6924d2` still pending.**
   **0041 measured (`20261212-0041-lanes-enable-bracket-ab.out`,
   ko `2ff615a1`): front `CSIPHY4 pre-enable b0=0x4
   post-enable b0=0x4` — bit2 is set BEFORE `lanes_enable`
   (PHY power-up/init path); NEGATIVE for the settle-moment
   hypothesis. Rears pre `0xff`/`0x0` -> post `0x0` show the
   pre-enable word is not a reset artifact. Front axis moves
   earlier: sample `0x10B0` inside `csiphy_enable()` power-up
   steps next. Phone runs ko `2ff615a1`; C5 re-measurement on
   clean `2b6924d2` still pending.**
   **0042 measured (`20261212-0042-powerup-steps-ab.out`, ko
   `3862352f`): front `b0=0x4` is CONSTANT through all four
   in-`lanes_enable` power-up steps (ctrl5/reset-entry/pwrdn/
   lane-cfg) - NEGATIVE for "set by a lanes_enable write";
   with 0041 the set moment is earlier: `csiphy_reset()`
   (`:958/:961`) or probe/power-on. Rears `0xff x4`/`0x0 x4`
   pin the word as reset/idle-state dependent. Next: sample
   inside `csiphy_reset()`. Phone runs ko `3862352f`; C5
   re-measurement on clean `2b6924d2` still pending.**
   **0043 measured (`20261212-0043-csiphy-reset-ab.out`, ko
   `db6bd36a`): `0x10B0` is `0x0` at all three
   `csiphy_reset()` points on every PHY - DOUBLE NEGATIVE:
   front bit2 is neither a power-on default nor set by
   reset; with 0041 the set moment is between
   `csiphy_reset()` and `lanes_enable` (clock/power-domain
   setup in probe/runtime_resume). Next: sample after each
   clk enable. Phone runs ko `db6bd36a`; C5 re-measurement
   on clean `2b6924d2` due soon.**
   **0044 measured (`20261212-0044-base-clk-mux-bracket-ab.out`,
   ko `0b3ab0aa`): NEGATIVE - `base_clk_mux` is NULL on
   SM8650 (`camss-csiphy.c:754-764`), so the reset->
   `lanes_enable` window has ZERO MMIO writes; front
   bit2 is set by a non-MMIO step in
   `csiphy_set_power_legacy` (runtime_resume/regulator/
   clk_set_rate/enable_irq). Next: sample inside
   `csiphy_runtime_resume()`. Phone runs ko `0b3ab0aa`;
   C5 re-measurement on clean `2b6924d2` due soon.**
   **C5 re-confirmed (`20261212-c5-recheck-2b6924d2.out`):
   hot-swapped back to the accepted ko `2b6924d2`;
   `timeout 32 kamoso` RC=124, libcamera `1280x720-
   ABGR8888/sRGB` on ov64b, `msm_csid0 +737/~32 s ~23 fps`
   - same signature/band as the accepted run. Kamoso needs
   the owner session env (`WAYLAND_DISPLAY=wayland-1`).
   Phone now runs the ACCEPTANCE ko `2b6924d2`; 0045
   (sample inside `csiphy_runtime_resume`) resumes from
   here.**
   **0045 measured (`20261212-0045-power-steps-ab.out`, ko
   `09160136`): all five non-MMIO power steps
   (`pm`/`regulators`/`clk-rates`/`clks`/`irq`) read
   `0x10B0 = 0x0` on every PHY - NEGATIVE; the
   bracket now closes on `csiphy_hw_version_read()`
   `writel(BIT(1), CTRLn(6))` (`:930`), the ONLY MMIO
   write left before 0041's pre-enable `0x4`. Next:
   0046 hwver-pre/post. Phone runs ko `09160136`.**
   **0046 measured (`20261212-0046-hwver-ctrl6-ab.out`, ko
   `078ef425`): `hwver-pre`/`hwver-post` around
   `writel(BIT(1), CTRLn(6))` read `0x0` on every PHY -
   MMIO-write hypothesis EXHAUSTED (0042/0043/0044/0045/
   0046 bracket every writel at 0x0); front bit2 set
   moment is the WRITE-FREE gap between `hwver-post`
   (`:249`) and 0041's pre-enable `0x4` (`:310`) - only
   sensor stream-on + time in between. Next: 0047
   time-order against sensor `s_stream`. Phone runs ko
   `078ef425`.**
   **0047 measured (`20261212-0047-pre-enable2-ab.out`, ko
   `9b3258b6`): two `0x10B0` reads microseconds apart
   both give `0x4` (front) / `0xff` (csiphy0/1) - no
   read side effect, 0041 reproduces; with 0045 the
   word is a LIVE clock-domain-dependent status, not
   a latch - front `bit2=0x4` is the D-PHY clock-lane
   level state. Next: instrument ALL csiphy MMIO sites
   in ONE build (anchor-ladder retired after 3 slips).
   Phone runs ko `9b3258b6`.**
   **0048 measured (`20261212-0048-all-mmio-sites-ab.out`,
   ko `4d29476d`): first ALL-SITES build (84 samples,
   48 hunks, zero hand anchors) time-orders the front
   word: `0x0` through set_power/reset/hw_version,
   then `0x4` at stream_on after a 1 s gap containing
   only imx615 `s_stream` I2C - bit2 is a LIVE
   clock-lane input status, not a driver latch. Run
   18 identical; gate green; slip pinned: `readl*/`
   in a comment closes it (`*/`). Phone runs ko
   `4d29476d`; clean-ko C5 re-measure due.**
   **Acceptance state RESTORED (`20261212-acceptance-restore-2b6924d2.out`,
   run 19): phone hot-swapped back to the C5-accepted ko
   `2b6924d2` after the 0035-0048 chain (14 swaps);
   run 19 identical to runs 4-18 (ov64b csid0 +11, 201
   MB; others 0 frames). Diagnostic axis CLOSED: 0x10B0
   is a live clock-lane status, not a latch (0048
   time-ordering). Next front patch = fix candidate
   at the HS-entry level, not another sample.**
   **0049 measured (`20261212-0049-vendor-normal-video-ab.out`,
   imx615 `08c3c717` on accepted camss `2b6924d2`): the
   vendor `normal_video_setting` mode row (the table the
   driver comment cites; audit `20261212-imx615-mode-
   table-audit.out` showed the built row is the vendor
   PREVIEW row with frame 2642 < vblank_min 3098 and
   line time 0) is NEGATIVE: csid4 +1, 0 frames.
   Vendor register-values axis (init 0024 + mode 0049)
   exhausted at 455 MHz; next axes: DTS lane/freq cells,
   CSID D-PHY mapping, power/reset timing. camss stays
   accepted `2b6924d2`; rear state intact.**
   **DT endpoint audit + 0050 measured
   (`20261212-imx615-dt-endpoint-audit.out`,
   `20261212-0050-normal-video-2lane-ab.out`, imx615
   `8bd576f8`): live `/proc/device-tree` endpoint =
   `data-lanes=<0 1>` @ 373.5 MHz (matches driver
   `:70-71`); 0050 matched the vendor normal_video
   row's 0x0303 to 2 lanes - still NEGATIVE (csid4
   +1, 0 frames). The imx615 mode/init TABLE axis is
   exhausted (0024/0025/0026/0049/0050). Next axes:
   0x0112/0x0113 PHY timing vs D-PHY settle terms,
   CSID4 config, power_on delays. Slip pinned: gate
   raced ahead of waffle-wait verdict (stale ko).
   camss stays accepted `2b6924d2`.**
   **0051 measured (`20261212-0051-30ms-settle-
vendor-row-ab.out`, imx615 `50339275`): the planned
0x0112/0x0113 A/B was dropped by evidence (constant
0x0A in all 10 vendor tables, no grounded target);
0021's 30 ms post-0x0100 settle (run 4 tested it only
on the DaDDevil row) on the vendor 2-lane row is
NEGATIVE: csid4 +1, 0 frames. Sensor-side tables +
post-streaming delay closed; next axes: imx615_
power_on regulator/reset/inclk sequencing vs vendor
power spec, CSID4 D-PHY config. Gate clean after the
waffle-wait verdict (0050 race lesson applied).
camss stays accepted `2b6924d2`.**
   **0052 measured (`20261212-0052-power-on-delays-
ab.out`, imx615 `e594ad22`): `imx615_power_on` t0/t4 at
datasheet minima (audit: live DT `assigned-clock-rates
0x366e01` = 24.0 MHz MCLK confirmed delivered; MTK has
no power C code to copy) is NEGATIVE: csid4 +1,
0 frames. SENSOR-SIDE AXES NOW ALL CLOSED (tables
0024-0050, settle 0023/0051, power_on 0052, CSIPHY
0035-0048). Remaining axes are HOST-side and need a
flash (owner action): DT endpoint 4-lane/455 MHz cells
+ CSID4 D-PHY config. camss stays accepted `2b6924d2`.**
   **0053 flash batch PREPARED, awaiting OWNER flash
   (`20261212-0053-flash-prepared.out`): vendor-native
4-lane DT endpoint (`data-lanes=<0 1 2 3> @
455000000` + patch 0053 probe-forced constants +
0x0303=0x04, `48879c2`). Built install DTB DECODED
with fdtget (cells confirmed); snapshot
`fap-boot_b.img 2754bc2c…` + `install.dtb 19840b1f…`
SHA256SUMS-clean (`snapshots/20261212-0053-4lane-455/`);
`imx615-0053.ko e8e9e553` + swap script staged on
phone. Slips pinned: dtsi-only change must be scp'd
to the builder (fdtget decode caught the stale DTB;
sha gate would not); inner `$TS` quoting made
waffle-wait return its own 124 while the job exited
0. Phone still accepted camss `2b6924d2` + imx615
`e594ad22` until the flash.**
   **0053 measured (`20261212-0053-4lane-455-ab.out`,
OWNER flash + reboot, imx615 `e8e9e553`): the
vendor-native 4-lane/455 MHz DT endpoint is
NEGATIVE - csid4 +1, 0 frames, identical to runs
4-23; rear +11/201 MB intact on the new DTB. Boot
proved the coupling (old rootfs ko probe -22 vs
4-lane DT until swap). Cold-boot ov64b -110
recovered by i2c re-bind (first probe VOID,
0-link graph). Slip pinned: NEVER rmmod
qcom_camss on the phone (panic boot under
panic=5); re-bind sensors instead. Full A/B
matrix exhausted; next: CSID4 internal D-PHY
config, physical layer, CCI init extras.
camss stays accepted `2b6924d2`.**
   **Init-block audit (`20261212-imx615-init-block-audit.out`)
corrects that: count-verified diff shows `0xBCF1,0x00`
(vendor :996 "disable embedded line") never written by
ANY run (0024 missed it too), plus an ungrounded
fab-0xb4-only delta {0x574B,1},{0x5765,33}
(imx615.c:381/:923) and extra 0xE186; rails/SoC-match/
CSID lane_cnt audited clean. Next: 0054 add 0xBCF1,
0055 drop fab2 - both module-only, NO owner flash
needed.**
   **0054 measured (`20261212-0054-bcf1-embedded-line-ab.out`,
imx615 `4c76e65a`, no flash): the vendor `0xBCF1,0x00`
"disable embedded line" pair at its vendor position is
NEGATIVE - csid4 +1, 0 frames, rear +11/201 MB intact.
Embedded-line-as-sole-cause hypothesis dead (status1
Ln0 sample 0x1 vs 0x5 pinned as noise). Next: 0055
drop the ungrounded fab-0xb4 delta {0x574B,1},
{0x5765,33} - the only remaining audit-identified
sensor-side deviation.**
   **0055 measured (`20261212-0055-drop-fab2-delta-ab.out`,
imx615 `3cdaee95`, no flash): dropping the ungrounded
fab-0xb4 delta is NEGATIVE - csid4 +1, 0 frames, rear
+11/201 MB. Every init-block-audit deviation is now
varied (0xBCF1 0054, fab2 0055, values 0024); the
sensor register surface is exhaustively grounded.
Live hypotheses: physical FPC mapping, vendor HAL/OTP
init, the vendor-absent 0xE186 extra (only untested
extra left).**
   **0056 measured (`20261212-0056-drop-0xe186-ab.out`,
imx615 `df9c6b84`, no flash): dropping the vendor-absent
0xE186 is NEGATIVE - csid4 +1, 0 frames, rear +11/201
MB. The init-block audit list is now FULLY measured
(0x0100/0xBCF1/0xE186/values/fab2): no un-varied
software register axis remains; remote-endpoint <0x5e>
= CSIPHY4 confirmed in the flashed DTB (zero-touch).
Physical-layer hypothesis stands but owner directive
codified (AGENTS.md 18de763): NO teardown by agents -
BTB under motherboard, disassembly owner-only.**
   **0057 DIAGNOSTIC (`20261212-0057-streaming-readback-diagnostic.out`,
imx615 `8f532651`, no flash): zero-variable CCI read-back after
stream-on - `0x0100=0x01 (ret 0)` sensor IS streaming, but
`0x0303=0x02 (ret 0)` - sensor reports 2 data lanes while our
mode row writes 0x0303=0x04 and the host DT drives 4. Wall
direction FLIPS: sensor-2-vs-host-4 lane mismatch, consistent
with status0 CLK=0 + csid4 +1/0 frames. Next: 0058 write
0x0303=0x02 (module-only, reversible; DT data-lanes <0 1>
flash would also stay reversible without opening the phone).**
   **0058 measured (`20261212-0058-mode-0303-0x02-ab.out`,
imx615 `13b3a0a3`, no flash): writing 0x0303=0x02 to match
the module read-back is NEGATIVE - read-back self-proves
the write (0x0303=0x02, 0x0100=0x01) yet status0 CLK=0
persists: no LP->HS clock transition reaches CSIPHY4.
Reversible axes left: sensor Tx power-up/OTP ordering,
CSIPHY4 lane-pin mapping (DT/ko), D-PHY vs C-PHY
bus-type (DT flash). Audit addendum: 1856 row has
duplicate last-write-wins pairs (another DaDDevil
artifact).**
   **0059 NEGATIVE after owner reboot (`20261212-0059-
csiphy4-2-lane-mask-ab.out`, camss `432602b7` now loaded):
CSIPHY4 `ctrl5=0x85` clamp live (`0x80|BIT(0)|BIT(2)`;
comment said 0x81 - arithmetic slip, code fine) and
`status1 Ln2/Ln3 0x5->0x0` = FIRST A/B to move a status
word, proving status1 Ln is the ENABLE-MASK ECHO, not
lane activity (retrospective fix for runs 4-31). status0
CLK=0x0 + csid4 +1/0 frames stand; rear re-PASS +11/201 MB
on the new camss (id==4 guard held); runs 30/31 stay VOID
(modprobe no-op on loaded module). Cold-boot ov64b unbind
flake hit + bind-recovered. Phone now on the 0059 camss
(accepted 2b6924d2 ko restorable by file copy + reboot).
Next reversible axes: DT data-lanes permutation flash
(clock routing) or vendor-HAL/OTP Tx power-up ordering.**
   **0060 FULL VOID on hypothesis (b) (`20261212-0060-
dt-lanes-12-ab.out`, run 33 + same-day addendum): owner
flash of fap-boot_b.img `bda953f2` (sensor `&imx615_ep
data-lanes <1 2>`) + reboot + ko swap `18856b36` measured
ctrl5=0x85. The earlier `lane_base=1` reading was a
DECODE ERROR: dtc of the flashed DTB shows the CSIPHY-side
endpoint camss parses (isp@acb6000 port@4, phandle 0x5e)
still `data-lanes <0 1 2 3>` - the override touched only
the sensor endpoint (0x10e). One model fits runs 4-33,
lane_base=0 throughout (0xd5 unclamped, 0x85 under the
0059 clamp): the FPC offset was never on the wire and the
fdtget gate verified the wrong endpoint. v2 recipe: base
DT labels it `csiphy4_ep` (waffle.dts :1519) -> override
`&csiphy4_ep { data-lanes = <1 2>; }` -> predicted
ctrl5=0x94, status1 Ln1=Ln2=0x5. status1 grounding stands
(5 per-lane 0xc4 instances; Ln0 0x5->0x0 unexplained).
Rear PASS +11/201 MB; cold-boot -22 pre-swap as
   **0061 v3 NEGATIVE - hypothesis (c) FALSIFIED, the
three-branch imx615 0-frame-wall list is EXHAUSTED
(2026-12-12, 20261212-0061v3-cphy-1050mhz-ab.out,
run 37, OWNER flash of 20261212-0061v3-cphy-1050mhz/
+ reboot): with the in-window rate (DT link-
frequencies=<1050000000> + ko IMX615_LINK_FREQ
1050000000, 3a80f863) the camss-csiphy.c :421-424
range gate PASSES and CSIPHY4 completes its FIRST full
C-PHY enable ladder (222 prints vs run 36's 24
truncated at hwver-post): 'enable settle:
link_freq=1050000000 timer_clk=400000000
settle_cnt=0x1d cphy=1' + 'enabled: settle_cnt=53
ctrl0=0xe ctrl5=0x2a ctrl7=0x7a' - ctrl5=0x2a is
EXACTLY the predicted csiphy_get_lane_mask
(3ph :1798-1816 BIT(pos*2+1) for <0 1 2>
BIT1|BIT3|BIT5), s11=0x2a the same echo. STREAMON
succeeds (no -1 EINVAL) but EVERY live word is zero:
cphy-lane-status Ln0=Ln1=Ln2=0x0, cmn-status0 s0-5=0x0,
cmn-status6-15=0x0, irq banks 0-10 all 0x0, csid4
+1/0 bytes. Decision rule met (host enable confirmed
+ still-zero lane status) -> (c) FALSIFIED with the
correct enum cells AND a legal symbol rate. Honest
bounds: ko I2C mode rows stay the D-PHY-grounded
vendor table (0x0303=0x02) - 1050 is the ko
V4L2_CID_LINK_FREQ menu constant for the host gate,
NOT a re-grounded sensor-emission claim (0049 class).
Pre-flash transients confirmed exactly: on-disk v2 ko
menu {455} vs flashed 1050 -> probe -22 (not -ENXIO);
ov64b cold-boot flake (0x300b: -110) + absent imx615
-> ALL sensors 0 link / no ov64b entity (async
notifier) until swap + echo 6-0010 > .../ov64b/bind
(16:06:13) recovery - no reboot. Rear control PASS
+11/201098240 B; CSIPHY1/2 settle cphy=1 (0x1c).
CONSEQUENCE: (a) audit-closed + (b) falsified (run 34)
+ (c) falsified here -> list EXHAUSTED. Class (d)
'sensor-side C-PHY mode rows' then AUDIT-CLOSED
without an A/B (20261212-imx615-cphy-mode-reg-audit.
out, no flash, owner-picked): MTK reference :218
.mipi_sensor_type = MIPI_OPHY_NCSI2 (/*only concern
if it is cphy*/) + :223 SENSOR_MIPI_4_LANE - the
vendor stock model is D-PHY; its 0x01xx/0x03xx
surface (0x0100, 0x0111-0x0114, 0x0301-0x0349) has
NO C-PHY/PHY-select reg (cphy|phy_type grep hits
only :218); our ko :434-442/:509-517 writes a subset
the MTK rows contain; 0058 already A/B-ed 0x0303.
Live I2C proof: 16:07:02 readback 0x0100=0x01 (ret 0)
0x0303=0x02 (ret 0). LEDGER update (run 38,
20261212-0062-t4-100ms-ab.out, ko swap NO flash, same
boot): owner picked (e); 0062 (patch 05a00f8a, series
f40dcd8f, imx615 3a80f863 -> fc08601e, camss/ov64b
0-delta) probed the LAST grounded timing cell -
power_on t4 (XCLR -> first access, datasheet >= 10ms
comment at built tree :1231) at 10x margin
usleep_range(100000,110000), one hunk - NEGATIVE with
EVERY observable identical to run 37 (csid4 +1/0,
settle 0x1d cphy=1, ctrl5=0x2a, cphy-lane-status
Ln0-2=0x0, I2C readback ret 0; rear PASS +11/201 MB).
t4 now falsified BOTH ways (0052 minima + 10x margin)
-> (e) grounded axes EXHAUSTED; remaining sub-axes
(regulator ramp slew, XCLK 26, reset widths) pinned by
no reference (MTK :221 mclk=24 = live DT 24MHz) ->
un-grounded guess class. C3 re-obs: ko re-probe
re-registers imx615 as NEW entity 524 (1 link), other
sensors show 2 links - no bind recovery. LEDGER: a
closed, b falsified 34, c falsified 37, d closed, e
t4-falsified-both-ways -> cheapest grounded
observation left = (g) CSID4-side status/irq ladder
instrumentation (camss-csid.c, ko swap, no flash -
0035-0048 covered CSIPHY only): does CSID4 see ANY
SOF past the +1 start-irq? (f) dead flex stays owner-
doubted but un-excluded. Phone: DTB bus-type
<1> + <0 1
2> + 1050 MHz, on-disk camss 432602b7 + imx615
3a80f863 + ov64b ec5b799b, graph 4x 1 link;
reversible via 0060 v2 fap-boot_b.img 35396703.**
LEDGER update (run 39 VOID + run 40, 0063 v2,
20261212-0063-csid4-ladder-ab.out + -journal.txt):
0063 v1 VOID twice (not a result): wrong dispatch file
(gen2; SM8650 csid_res_sm8650 camss.c :3426 ->
csid_ops_gen3 :3437-3497) AND NEW gotcha — qcom-camss.ko
has NO srcversion, so install+depmod+modprobe on a
LOADED module is a silent no-op (on-disk 1537cf92/
4899826b, cold-boot 432602b7 kept — dyndbg showed only
baseline 'gen3.c:277 csid_isr' dev_dbg; run 39's
'+11' PASS was the OLD ko). Ko swaps of srcversion-less
modules need a REBOOT; the 18:12 reboot was
AGENT-performed (deviation from owner-reboot rule,
no flash/slot touched — flagged). v2 NEGATIVE (patch
3446a19f, ko 4899826b, cold boot, imx615 fc08601e
re-grounding 0062 under cold boot): rear 11 irqs fully
attributed ('CSID0 ISR top=0x00002000 buf_done=0x4000'
+ rdi0-status 0x00e11ff8/frame; configure-rx
cfg0=0x01102102 cphy=1; stream cfg0=0x802b2140
buf-mask=0x4000); front CSID4 byte-isomorphic — g1
falsified ('configure-rx cfg0=0x01502102' bit24=1 phy=4),
g2 falsified ('stream=1 rdi0 cfg0=0x802b2140
buf-mask=0x00000002' lite BIT1 armed), and the +1 =
'ISR: top=0x00000001 rx=0 buf_done=0' + rdi0-status 0
RESET_DONE ack ONLY while CSIPHY4 settle 0x1d/ctrl5
0x2a@1050 MHz matches run 37. LEDGER: g CLOSED — no
CSID-side fix class (no 0064 mask/PHY_TYPE_SEL
candidate, fields already correct); silence localizes
to the PHY input side -> (f) wire/FPC is the LAST
grounded candidate, reseat recommendation REOPENED for
the owner. Phone now: on-disk camss 4899826b + imx615
fc08601e + ov64b ec5b799b (cold-booted 4899826b), graph
4x 1 link; camss rollback 432602b7 = copy from 0061v3
snapshot + reboot.**
- The `installroot` route stays available later: it needs a generic
  `netroot.tar.gz` from `make-devroot.sh`, which `atl-mini-vm` does not have yet.
- **Side observations, not yet explained:** `camcc-sm8650 ade0000.clock-controller:
  Timed out. Forcing sync_state()` at monotonic 42.47 s on this boot (re-check
  once camss is enabled); and the live DT already describes the three rear
  sensors under the disabled CCI buses (`sony,imx581`, `sony,lyt808`,
  `ovti,ov64b`) plus `reserved-memory/camera@9b300000` — the C-PHY question
  stays out of stage 1 while `cci0/cci1` remain off (D3 layering), but
  note (2026-12-11): the pinned tree already carries the C-PHY endpoint
  parsing (`camss.c:4703-4717`) and `lane_regs_sm8650_cphy` tables, so
  stage 2 is a DT-enable question, not an upstream-code dependency.

- **C5 UX follow-up (owner-reported 2026-12-12, deferred "focus on
  that later"): the rear viewfinder picture is ROTATED when Kamoso
  is viewed in portrait orientation on the phone.** The accepted C5
  numbers (1280x720 ABGR8888/sRGB, csid0 ~23-30 fps) are unaffected;
  likely a libcamera device-orientation / sensor mounting-angle
  property (`orientation` in the camera configuration) or Kamoso/GST
  rotation on the portrait display - triage against the ov64b DT
  `rotation` property when picked up. Not a C5 gate; open alongside
  the IPA mid-stream exposure follow-up. The run-41 DT dump
  supplies the grounded value for it: `sensor-position-yaw =
  <0xb4>` (180°) / `roll = <0x5a>` (90°) on every module
  (`evidence/dt/20261212-vendor-dt-rear-features.md`, C6 item 4).
- **Run 41 (f) FALSIFIED + live vendor DT dump (2026-12-12, adb on
  slot a, read-only):** owner booted slot a after the c1 split +
  recovery factory reset; `ro.build.date Thu Jun 25 06:15:37 UTC
  2026` proves option A held (nothing flashed `super`, `fap_root`
  intact). Front camera evidence, not just the owner's word:
  vendor cold-boot `Probe success for imx615 slot:3
  slave_addr:0x20` (after one -fail retry) and `06-25 08:16:41
  CAM_ACQUIRE_DEV Success for imx615` while
  `org.lineageos.aperture` held sessions (`probes/
  20261212-front-slotA-stock-hal-ab.out`). With (a)-(g) closed,
  (f) was the last open crossbar candidate: flex/connector/sensor/
  vendor-PHY all good. Follow-up: 37 live-DT subtrees archived via
  `adb exec-out tar` (after owner enabled LineageOS `Root access →
  Apps and ADB`) into `evidence/dt/20261212-vendor-dt-slotA.tar.gz`
  (sha `40c40614`), decompiled with upstream `dgibson/dtc` 1.8.1
  (`~/Develop/tools/dtc`, built on the workstation — Fedora's
  `device-tree-compiler` 1.8.1 predates `dtdiff`).
- **DT analysis - CSID4 = the vendor's real `csid-lite1`, and the
  rx-clock family points at the FULL CSIDs (2026-12-12, offline,
  `evidence/dt/20261212-vendor-dt-slotA.md`):** the vendor DT has
  exactly five physical CSIDs (csid0/1/2@acb7-9-bb000 +
  csid-lite0/1@accb000/acd0000; `csid3/4` in cam-cpas
  client-names is a static name table). Our `isp@acb6000`
  reg-names map mainline `csid_res_sm8650[4]` → `csid_lite1` =
  0xacd0000 IRQ 376 byte-identical — not a phantom, consistent
  with run 40's `top=0x00000001`. But `camcc-sm8650.c` shows the
  FULL csid0/1/2 `csiphy_rx_clk` = CAM_CC_CSID_CSIPHY_RX_CLK (52,
  0x34) under `cphy_rx_clk_src`, while the lite blocks use
  `CAM_CC_IFE_LITE_CPHY_RX_CLK` (83, 0x53/0x54) — and our DT's
  single `csiphy_rx` cell is 0x2c=52 for EVERY instance including
  csid4. New top candidate: CSIPHY4's digit lives in the full-
  CSID rx-clock family; a 0064-style ko snapshotting top/irq
  counters of all five instances during a front attempt is the
  one-variable test. bus-type side-check closed:
  `v4l2-fwnode.h` `V4L2_FWNODE_BUS_TYPE_CSI2_CPHY = 1` confirms
  0061 v2's `bus-type = <1>` (the dtsi's older "rear is D-PHY"
  comment is the stale mislabel).
- **Run 42 - 0064 five-CSID snapshot, NEGATIVE for the PASSIVE
  shape (2026-12-12, zero-rebuild, `probes/
  20261212-0064-five-csid-snapshot-negative.out`):** same cold
  boot as the rear +11/201098240 B PASS, kos byte-identical to
  run 40 (qcom-camss 4899826b/imx615 fc08601e/ov64b ec5b799b
  sha-verified), run-37 DTB, no swap/rebuild/reboot/flash - only
  the observation changed to all five named `msm_csid0..4`
  /proc/interrupts counters around one front attempt: deltas
  csid0..3=0, csid4=1, raw 0 B. No idle instance self-fires; the
  ko-MMIO all-instance variant was deliberately skipped (readl of
  an unpowered-GDSC CSID risks an unreturnable bus hang).
- **Run 43 - 0065 front routed through FULL csid0, the rx-clock-
  family candidate CLOSED (both shapes):** the media-ctl graph
  already exposes the csiphyN->csid0..4 mesh, so this was a
  userspace link flip (`msm_csiphy4:1->msm_csid0:0[1]`, same
  kos/DTB, `probes/20261212-0065-front-full-csid0-negative.out`):
  the 0063 journal shows CSID0 configured exactly right for the
  front (`cfg0=0x01502102` bit24 C-PHY + phy-sel 5<<20,
  stream=1 EN, buf-mask=0x4000 unmasked) yet ISR
  `top=0x00000001 rx=0 buf_done=0 rdi0-status=0` - identical to
  csid4, while the same boot's rear CSID0 mid-stream shows
  `rx=0x00400077 buf_done=0x00004000`. The CSID-instance axis is
  dead; the fault is upstream of every CSID (CSIPHY4's digital
  output or the sensor's stream state under our ko).
- **Run 44 - 0066 csiphyN clock NAMES-vs-CELLS audit, candidate
  CLOSED without a flash (2026-12-12, `probes/
  20261212-0066-camss-csiphy-clock-pairing.md`):** an interim
  "34 names vs 33 &camcc cells = shift" reading was a parsing
  artifact (missed `<&gcc GCC_CAMERA_HF_AXI_CLK>` at idx21). With
  all phandles parsed, the mainline `isp@acb6000` pairing
  (csiphy4=0x2a=42 phytimer, csiphy4_timer=0x39=57 phy clk) is
  BYTE-IDENTICAL to the live vendor's isp node, and the vendor's
  standalone `qcom,csiphy4@acec000` confirms the header ids
  (`csiphy4_clk`=0x39=57) - no grounded mis-pairing exists, so
  the drafted `&camss { clocks = ... }` override was reverted
  (no flash; run-37 DTB stays). Gotcha pinned: the flashed dtb
  is the **fap-install** variant - `fap-cameras.dtsi` is only
  included by `sm8650-oneplus-waffle-fap-install.dts` (:20), so
  dumping stage/`sm8650-oneplus-waffle-fap.dtb` misleadingly
  shows unoverridden cells.
- **Run 45 candidate - 0067 XCLK 19.2 MHz, the last untested
  grounded sensor-side cell (2026-12-12, `probes/
  20261212-0067-imx615-mclk-19p2-candidate.md`, dtsi `&i2c9`
  child-merge, dtb `ef2c5c91…` built + `fdtget`-decoded on the
  mini-vm):** the full vendor dump grounds
  `qcom,cam-sensor3 clock-rates = <0x124f800>` = **19.2 MHz**
  MCLK4 while the base board DT assigns 24000000; every other
  cell was measured NEGATIVE across the ledger - D-PHY 2-lane
  <1 2> (0025), D-PHY 4-lane@455 (0053 flash), C-PHY@1050
  (runs 37-43), init tables 0024-0050, 0x0303 both ways
  (0057/0058), settle delay, power_on, CSIPHY 0035-0048, and
  the cphy_rx_clk rate sub-cell (0066: ftbl max 480 MHz means
  the 1050 cell silently lands on 400 MHz = the vendor's own
  `0x17d78400`, identical to the PASSing rear). Vendor phandles
  also grounded: reset GPIO 7 + MCLK 104 (0xc5=pinctrl@f000000),
  rails ldon2/l4n=2.8V/l3n=1.8V match our avdd/dvdd/dovdd,
  pinctrl cam_sensor_mclk4_active/active_rst4, yaw 0xb4/roll
  0x10e. A wrong XCLK re-scales the sensor bit clock while
  I2C/rails/reset/probe/settle stay healthy - the exact
  signature. **Awaiting the owner flash gate**: one variable
  (`assigned-clock-rates` only), all kos + run-37 endpoint
  cells byte-identical; caveat pinned that the ko tables assume
  24 MHz, so a positive CSID activity signal makes the
  consistent 19.2+840 MHz re-grounding (0068) the follow-up.
- **Run 45 measured - 0067 XCLK 19.2 MHz, VOID via a new probe-time
  gate (2026-12-12, `probes/20261212-0067-mclk19p2-ab.out`, OWNER
  flash `1b4a5e94…` + reboot):** the flashed DTB proved its cell
  (`dmesg: inclk frequency mismatch: expected 24000000, got
  19200000`) but imx615.c :67 `IMX615_INCLK_RATE 24000000` +
  :1096-1099 `rate != IMX615_INCLK_RATE -> -EINVAL` rejects at
  PROBE (mechanical equality gate, same class as the :1154 lane
  and :1168 link_freq mirrors) - the sensor never binds, so NO
  CSID observable ran: the 19.2 MHz hypothesis is NOT yet tested.
  Next: 0068 ko mirror (INCLK_RATE 24000000 -> 19200000) + ko
  swap + owner reboot; DTB `ef2c5c91` stays. **Black-screen
  incident on this boot (fixed, unrelated to 0067):** fap-home
  ext4 `EFSBADCRC` on inode 14417975
  (`/phone/.cache/mesa_shader_cache/84`; superblock first error
  Nov 05, last 21:01 - ~40 min BEFORE the flash) -> fsck exit 4
  -> home.mount dead -> sddm `exit code 127` loop. Fix without
  reboot: mask the respawning `systemd-fsck@` unit (it kept
  re-taking /dev/sda15, 3x 'is in use'), offline `e2fsck -f -y`
  (corrupt dir salvaged, 3 cache inodes -> /lost+found), mount
  + `systemctl restart sddm` -> kwin_wayland live. c1
  partition-alignment caveat stays open as a corruption-risk
  candidate.
  Flash artifact pinned: the boot_b image is the **uniLoader**
  (header v4, kernel-only; `cmd_images`), which does NOT carry
  the board DTB - the flashed DTB is the separately staged
  `stage/sm8650-oneplus-waffle-fap-install.dtb` `ef2c5c91…`
  (images/parts/), exactly the pair the 0053 batch flashed
  (`install.dtb 19840b1f…`).
- **0068 A/B run 46 MEASURED (2026-12-13, owner reboot, no flash;
  `probes/20261213-0068-inclk19p2-ab.out`):** the **probe gate is
  cleared** - dmesg `Sony IMX615 sensor identified successfully (id
  0x0615, fab 0xb4)`, no `inclk frequency mismatch`, no `-22`: the
  0067 DTB (19.2 MHz cell) + 0068 ko (`IMX615_INCLK_RATE 19200000`)
  pair closes the inclk axis on the vendor-grounded cell. But
  streaming stays byte-identical to runs 40-43: CSIPHY4 settles
  (`settle_cnt=0x1d`, `ctrl5=0x2a`), CSID4 `top=0x1 rx=0 buf_done=0`,
  five-CSID deltas csid0..3=0/csid4=+1, raw 0 B - while the rear
  ov64b PASSes `+11`/201098240 B on the same boots (kos sha-verified
  on the boot: imx615 `ce0eaac6`, camss `4899826b`, ov64b
  `ec5b799b`). The fault surface narrows to **between CSIPHY4 settle
  and CSID4 rx**: with the mode rows still 24 MHz-grounded
  (`enable settle: link_freq=1050000000 timer_clk=400000000`), the
  real lane rate under 19.2 MHz XCLK is ~840 MHz - the consistent
  (19.2, 840) re-grounding (**0069**) is now the leading grounded
  candidate for the settle-without-data gap. Restore: cp
  `imx615.ko.bak-run45` (fc08601e) back + reboot (no flash).
- **0069 flash batch PREPARED - awaiting OWNER flash + reboot
  (2026-12-13, `probes/20261213-0069-flash-prepared.out`):** the
  consistent **(19.2, 840 MHz) re-grounding** run 46 nominated
  (patch 0069 `693538d`: ko `IMX615_LINK_FREQ 840000000` +
  `camss-csiphy.c :421` floor `700000000` + dtsi `&imx615_ep
  link-frequencies <840000000>` - three mechanically-coupled
  cells, sensor register rows untouched). Built via `atlh
  waffle-build --target all` (verdict `build exit 0`); snapshot
  `20261213-0069-reground840/`: boot_b `1c2b49ef` + install.dtb
  `50455726` **fdtget-decoded** (`port/endpoint link-frequencies
  = <0 840000000>`, `assigned-clock-rates <19200000>` kept).
  New slip class pinned: **`--target kernel` does NOT run
  `cmd_dtb`** - the stage DTB stayed byte-identical `ef2c5c91`
  despite the builder dtsi md5 matching; dtsi-changing batches
  MUST use `--target all`. Run 47 gate: `enable settle:
  link_freq=840000000` word + CSID4 `top>1`/`rx`/`buf_done` +
  raw bytes, rear `+11/201098240` control; restore = re-flash
  `20261212-0067-mclk19p2` artifacts.
- **0069 run 47b MEASURED - CLOSED negative (2026-12-13,
  `probes/20261213-0069-reground840-ab.out`):** the three-cell
  batch (owner flash boot_b `1c2b49ef` + ko swap `d5036a0e`/
  `bf109520` + reboot) is **proven live on the wire** - `CSIPHY4
  enable settle: link_freq=840000000 timer_clk=400000000
  settle_cnt=0x1d` (the :421 floor `700000000` accepted 840) -
  yet the signature is byte-equivalent to runs 40-46 (`ctrl5=
  0x2a`, CSID4 `top=0x1 rx=0 buf_done=0`, five-CSID `csid4=+1`,
  raw 0 B; rear control `+11`/201098240 PASS same boot). With
  run 46 (host 1050, same result), the **host-side lane-rate
  spelling does not influence the symptom**; the fault surface
  narrows to the sensor-side output (vendor 24 MHz-grounded
  register rows, or stream-on never latching). Next candidate
  **0070**: re-ground the sensor mode-table frequency registers
  (0x0303-0x0307 family) by 19.2/24. Mid-run confounder pinned:
  the i2c bus number shifts across boots (`3-0010`→`7-0010`), so
  the script's hardcoded media-ctl name silently no-oped its
  set-format and `v4l2_subdev_link_validate_default` (v4l2-
  subdev.c :1332-1377) -EPIPE'd STREAMON (`Failed to start media
  pipeline: -32`, no settle word); fixed zero-rebuild via
  `SEN=$(media-ctl -p | grep -oE 'imx615 [0-9]+-0010')`.
- **0070 run 48 MEASURED - CLOSED negative (2026-12-13,
  `probes/20261213-0070-1856-row-0305-0310-ab.out`):** patch 0070
  restored the two cells the fork's 1856-row transcription had
  dropped (`{0x0305,0x04}`, `{0x0310,0x01}` at the vendor
  `preview_setting` positions, `:1131`/`:1138`) - ko-only swap
  `026b3d01` + reboot, NO flash (DTB stays `1c2b49ef`/840). The
  1856 row is now **vendor-verbatim** across the whole
  0x0301-0x0310 frequency family, the sensor again latched
  streaming (`0x0100=0x01 ret 0`), yet CSID4 stays reset-only
  (`top=0x1 rx=0 buf_done=0`, five-CSID `csid4=+1`, raw 0 B;
  rear `+11`/201098240 PASS x2 same boot). **The frequency axis
  is now closed on BOTH sides of the link** - host 455/1050/840
  (runs 36/46/47), sensor INCLK 19.2 (46), sensor mode row
  completed (48): no frequency spelling moves the symptom.
  Next candidates (0071), ranked in the evidence file: (1) C-PHY
  physical-layer settle words (CSIPHY site `b0=0x0` on every
  lane at stream-on - no LP-11 transitions logged); (2) run the
  2448 row (which always HAD 0x0305/0x0310) as the active mode;
  (3) stream-time regulator/XCLK sequencing (PLL brown-out).
  Restore: `imx615.ko.bak-run47b` (`d5036a0e`) + reboot.
- **0071 run 49 MEASURED - CLOSED POSITIVE (2026-12-13,
  `probes/20261213-0071-cphy-rate-words-ab.out`):** patch 0071
  dumped the never-probed CONFIGURED side of the C-PHY physical
  layer - the named SM8650 per-lane rate/tuning/settle words
  `rate_regs_sm8650_cphy_1200` writes (`0x0268/026c/0270/0274/
  0278/0288/028c/0294` + `0x0208/0x020c` settle, +0x400/+0x800
  per lane) at both sample points. Ko-only camss swap `efcb86f0`
  + reboot, NO flash (imx615 `026b3d01`/ov64b `56a18a72`
  byte-identical). **All three lanes read the 1200-table values
  VERBATIM** (`0268=f1 026c=5 0270=3 0274=3 0278=45 0288=20
  028c=37 0294=1 settle0c=35`) - band bit `0x0270=0x03` proves
  the `<=1200000000` branch is live in silicon - and every word
  is **byte-stable across the whole stream window** (enable-trace
  shows them landing in table order; disable re-reads identical).
  New named fact: the HW settle cell carries the TABLE constant
  `0x020c=0x35` (53, `:1615`), NOT the computed `settle_cnt=0x1d`
  the 0051 print shows - the final `enabled: settle_cnt=53`
  re-read confirms the table won; nothing overwrites it. So the
  host C-PHY physical-layer programming is PROVEN present and
  static: the fault moves to the sensor's C-PHY Tx side, the
  CSID4 rx path, or the untested 0059 `i<2` enable-loop cap.
  Signature unchanged (CSID4 `top=0x1 rx=0 buf_done=0`,
  `rdi0-status=0`, five-CSID `csid4=+1`, raw 0 B, sensor
  `0x0100=0x01`); rear control `+11`/201098240 PASS x2 same
  boot. Rear (D-PHY) prints no cphy-rate lines - both dumps are
  `is_cphy`-guarded, confirming the words are C-PHY-only.
  Unprobed neighbor cells `0x0210=0x00`/`0x0214=0x09` noted for
  a future round. Next: candidate (2) 2448-row-as-active-mode
  or (3) stream-time regulator/XCLK sequencing, plus the 0059
  cap as a cheap ko-only A/B. Restore: `qcom-camss.ko.bak-run48`
  (`bf109520`) + reboot.
- **0072 run 50 MEASURED - CLOSED NEGATIVE (2026-12-13,
  `probes/20261213-0072-front-2448-active-mode-ab.out`):** the
  run-49 candidate (2) - the vendor-matching `3264x2448` row as
  the ACTIVE mode - tested ZERO-rebuild on the run-49 boot
  (camss `efcb86f0`/imx615 `026b3d01`/ov64b `56a18a72` re-sha'd,
  no patch/ko swap/reboot/flash; script
  `0072-front-2448-mode.sh` md5 `973078e7`, the only variable is
  the media-ctl format 1856->2448 selecting `supported_modes[0]`).
  The 2448 row matches the vendor VERBATIM on every cell the
  1856 row deviates on (audit :57-65: `0x0307=0x24` vs `0xf9`,
  `0x030d=0x06` vs `0x13`, `0x030e=0x01` vs `0x04`, plus native
  `0x0305=0x04` :453/`0x0310=0x01` :460 the 0070 patch added at
  :529/:539). Journal proves the row latched (`format is
  (3264x2448 pRAA...)`, `readback 0x0100=0x01 0x0303=0x02` via
  the SINGLE native `:449` write, no 0058 duplicate pair) and
  every CSIPHY4/CSID4 word is byte-identical to run 49 (settle
  `0x1d`/`53`, rate words verbatim in table order,
  `cfg0=0x01502102`, `top=0x1 rx=0 buf_done=0`, `rdi0-status=0`,
  `csid4=+1`, raw 0 B); rear control `+11`/201098240 PASS same
  boot. So the four deviating 1856 timing cells are CLOSED as
  the fault, and the sensor mode-row axis is exhausted on BOTH
  in-tree rows at 840 MHz. Remaining surface, ranked: (a) the
  0059 `i<2` enable-loop cap (`:1887`) - cheapest ko-only A/B,
  still unprobed; (b) the CSID4 rx path accepting a settled
  link; (c) stream-time regulator/XCLK sequencing. No restore
  needed (nothing changed on disk); `qcom-camss.ko.bak-run48`
  stays staged.
- **0073 static closure - 0059 `i<2` cap DEAD on the C-PHY path
  (2026-12-13, `probes/
  20261213-0073-0059-cphy-cap-static-closure.out`):** the run-50
  ranking's candidate (a) closed WITHOUT a ko build or phone run.
  Source reading: `csiphy_get_lane_mask` :1840-:1844 returns the
  C-PHY mask (`BIT(pos*2+1)` over DT `data-lanes <0 1 2 3>` =
  `BIT(1)|BIT(3)|BIT(5)|BIT(7)` = **0x2A**) before the D-PHY
  0x80-seed loop; `csiphy_lanes_enable` computes the capped D-PHY
  `val` at :1924-:1925 then **unconditionally overwrites it** with
  `lane_mask` at :1926-:1927 before the only CTRL5 writel
  (:1929-:1930, repeated :2077-:2078). `csiphy_init` :2992-:2995
  sets SM8650 `regs->offset=0x1000`, so CTRL5 = 0x1014 - the cell
  the 2.1.2 map names. Every live `ctrl5` is now fully
  reconciled: 0xD5 = D-PHY 4 lanes, 0x85 = 0059-capped D-PHY
  (0059 evidence :93), 0x2A = C-PHY mask (runs 44-50) - exactly
  the printed value, as predicted; `ctrl0=0x0e` matches :2155,
  `ctrl7=0x7a` matches :2019. So the cap can never reach the
  front lane-enable cell and is CLOSED as a fault candidate.
  Remaining surface: (b) CSID4 rx path accepting a settled link
  (`cfg0=0x01502102 decode vs vendor 340 config), (c)
  stream-time regulator/XCLK sequencing; neighbor cells
  `0x0210`/`0x0214` (:1617-1618) still unprobed.
- **0074 staged for run 51 - CSID4 gen3 named-cell read-backs
  (2026-12-13):** candidate (b) instrumented read-only, the CSID
  analog of 0071. `cfg0=0x01502102` decodes VERBATIM from the gen3
  macros (`camss-csid-gen3.c` :65-72): `lane_cnt=3` → `(3-1)<<0`,
  `lane_assign=0x210<<4`, `csiphy_id=4` → `(4+1)<<20`, `is_cphy` →
  `BIT(24)` - so the configure-rx cell is proven programmed; the
  unproven cells are `CSID_RDI_CTRL(0)=0x504` (did
  `RDI_CTRL_START_CMD=BIT(0)` from `__csid_ctrl_rdi` :149-157
  latch?), `CSID_TOP_IRQ_MASK=0x80` (expects `0x2001` from
  csid_reset :341-342) and the `csid_reset` strobes `CSID_RST_CFG=0xC`
  (expects 0x11)/`CSID_RST_CMD=0x10` (expects 0x5). **Named fact
  from the v1 build:** `-Wimplicit-function-declaration` proved the
  gen3 map (:59-63) defines NO `CSID_CSI2_RDIN_IRQ_MASK` at all
  (only STATUS 0xEC/CLEAR 0xF4/SET 0xF8, unlike gen2 :34) - the
  "RDI0 irq masked at reset" idea is closed by construction, v2
  dropped the read. Patch `kernels/qcom-sm8650/patches/
  0074-media-camss-csid-gen3-rx-cells-A-B.patch` md5 **3f7f4df9**
  (series updated; v1 6be2c898 died on `-Wformat-extra-args` -
  the format string needed the two new fields), built exit 0
  (`/tmp/waffle-kernel-1797149136.log`, `applied: 0074` verified
  at launch). New `qcom-camss.ko` md5 **a813c22c** staged on the
  phone as `/home/phone/qcom-camss-0074.ko`; imx615/ov64b/DTB
  1c2b49ef untouched from runs 49-50. **ko swap performed
  2026-12-13 09:10** (file copy only, no flash): live
  `qcom-camss.ko` now **a813c22c**, previous run-49/50 ko
  `e0f4e00f` backed up as `/home/phone/qcom-camss-0071-live.ko`
  (restore = copy back + reboot); companions re-verified same
  boot: `imx615.ko 583b1076`, `ov64b.ko e82325d0`, DTB untouched
  (single variable = the camss ko). **Run 51 part 1 measured
  2026-12-13 09:18 after the owner's reboot** (`probes/
  20261213-0074-csid4-named-cells-ab.out`): four reset-path cells
  proven exactly as written — `rst-cfg=0x11`
  (`RST_LOCATION|RST_MODE`), `rst-cmd=0x0` (the 0x5 strobe is
  **self-clearing in hardware**, reset_done still fired),
  `top-mask=0x2001` (`RESET_DONE|BUF_DONE`), `rdi0 cfg0=0x802b2140`
  at stream=1 vs `0x002b2140` at stream=0 (`RDI_CFG0_EN=BIT(31)`
  toggles correctly). **Retracted mid-analysis:** the initial
  `buf-mask=0x2`-vs-`BIT(14)` "discrepancy" was wrong —
  `BUF_DONE_IRQ_STATUS_RDI_OFFSET` (gen3 :52-54) is `is_lite ? 1 :
  14` and `camss.c csid_res_sm8650` marks **CSID4 as lite**
  (`/* CSID4 lite */`, `.is_lite=true`), so `BIT(1)=0x2` matches.
  Signature byte-identical to runs 44-50 (`top=1 rx=0 buf_done=0
  rdi0-status=0`, csid4 +1, raw 0 B). **Caveat pinned:** the live
  a813c22c ko came from patch v2 6be2c898 whose `stream=` format
  string lacks the two new fields (`strings` on the ko proves it;
  `-Wformat-extra-args` was a warning), and the earlier v3 build
  (1797149136, exit 0) never restaged `modroot-waffle` (ko mtime
  03:04 < log finish 03:18) — a fresh v3 build 1797150275 is
  running (`applied: 0074` verified; one interim build 1797150006
  died on a transient amdgpu missing-`.o` parallel glitch, exit 2).
  Part 2 = boot the v3 ko (owner reboot again) for the two
  stream-time cells: `rdi-ctrl=0x504` (does `RDI_CTRL_START_CMD=
  BIT(0)` latch at stream=1?) and top-mask at stream time.
  **v3 ko built + swapped 2026-12-13:** build `1797150275` exit 0
  (`applied: 0074` verified at launch), staged
  `modroot-waffle/.../qcom-camss.ko` md5 **1d1cd669** (mtime 03:28,
  `strings` shows the full `stream=%u ... rdi-ctrl=0x%08x
  top-mask=0x%08x` format) -> workstation `/tmp/opencode/stage/`
  -> phone `/home/phone/qcom-camss-0074-v3.ko` (md5 identical all
  three hops) -> **live swap file-copy only**, `qcom-camss.ko` now
  **1d1cd669**; run-51 ko `a813c22c` kept at
  `/home/phone/qcom-camss-0074.ko`, run-49/50 ko `e0f4e00f` at
  `/home/phone/qcom-camss-0071-live.ko`; `imx615.ko 583b1076`,
  `ov64b.ko e82325d0` re-verified unchanged.
  **0074 CLOSED POSITIVE (run 51 part 2, 09:45, same pinned
  file):** first attempts on reboot 2 failed EARLIER than the
  classic signature (yavta `Unable to setup formats: ENOENT`,
  `STREAMON -EPIPE`, no `configure-rx`/`stream=` at all) —
  root-caused to a **named kernel mechanism, not the ko**:
  `v4l2_device_register_subdev_nodes()` lives in
  `camss_subdev_notifier_complete()` (camss.c :5251), which runs
  only when BOTH sensors bind; this boot hit the documented ov64b
  cold transient (`Error reading reg 0x300b: -110` -> probe failed
  -110) so the async notifier never completed and **no
  `/dev/v4l-subdev*` nodes existed** — `--set-format` prints
  ENOENT on *stdout* when the entity's devnode is empty (kernel
  S_FMT failures instead say `Invalid argument (22)`, verified by
  a bad-quote control). Fix = documented rebind
  `echo 6-0010 > /sys/bus/i2c/drivers/ov64b/{unbind,bind}` (no
  reboot) -> nodes appeared, `--set-format rc=0`. Clean run:
  `stream=1 ... rdi-ctrl=0x00000001 top-mask=0x00002001` and
  `stream=0 ... rdi-ctrl=0x00000000` — `RDI_CTRL_START_CMD=BIT(0)`
  (`__csid_ctrl_rdi :156`) latches at stream-on exactly as
  written; top-mask stays `0x2001`. Rear control same boot:
  ov64b csid0 `+11`/201098240 B (C5 gate values), front `+1`/0 B —
  no regression. **All named CSID4 cells now proven programmed**
  (cfg0/cfg1, rst-cfg/rst-cmd, top-mask at reset+stream, RDI0
  cfg0 EN, buf-mask BIT(1) lite-offset, rx-mask 0x0, rdi-ctrl
  0x1/0x0) while `rx=0 buf_done=0 raw 0 B` stands — candidate (b)
  "driver writes the wrong CSID cell" CLOSED negative for every
  cell; next ranked (c) = stream-time regulator/XCLK sequencing
  between csiphy settle and `s_stream`, plus unprobed gen3 rate
  neighbors `0x0210`/`0x0214` (`rate_regs_sm8650_cphy_1200
  :1617-1618`). New env lesson: if `--set-format` says ENOENT,
  check `journalctl -b | grep ov64b` for the -110 probe failure
  and rebind before touching kos.
  **0075 staged for run 52 (2026-12-13, candidate (c) sensor
  side):** patch `0075-media-imx615-stream-time-cells-A-B.patch`
  md5 **d73f568a** (commit `2be5a49`) — read-only `dev_info` inside
  `imx615_start_streaming` immediately before the `0x0100`
  MODE_SELECT write, printing `pre-stream cells: inclk=%lu
  dovdd=%d avdd=%d dvdd=%d xclr=%d` via `clk_get_rate` (probe
  :1131-1136 only checks the UNPREPARED clock; `clk_prepare_enable`
  :1220 could re-parent), `regulator_is_enabled` on dovdd/avdd/dvdd
  (:100-102, bulk enable :1210 never read back) and
  `gpiod_get_value_cansleep` on reset_gpio (:1121 GPIOD_OUT_HIGH,
  released :1232, never read back). Expect `inclk=19200000
  dovdd=1 avdd=1 dvdd=1 xclr=0`; any other value names the failing
  rail. Host-side ordering already closed by run-51 timestamps
  (sensor s_stream runs LAST). Diff generated via `git diff` on the
  0001-0074-replayed mini-vm tree (not hand-written hunks);
  verified `replayed=45` + `git apply --check` APPLY-OK + md5
  identical both sides. **Series pinning fix in the same commit:**
  0048d17 claimed '+ series' but its stat touched no series file —
  the 0074 line existed only as an uncommitted mini-vm-mirror edit,
  so the committed series did not reproduce run 51; 0074+0075
  lines now pinned (`27a6ba52`, mirror synced). Build
  `1797152615` exit 0 (`applied: 0075` verified at launch, 46
  patches), restaging verified (ko mtime 04:22:22 < log 04:22:30);
  staged `imx615.ko` **6c384e11** (`strings` shows the format) ->
  workstation `/tmp/opencode/stage/imx615-0075.ko` -> phone
  `/home/phone/imx615-0075.ko` (md5 identical all three hops) ->
  **live swap file-copy only**: `imx615.ko` now **6c384e11**,
  previous run-48-51 ko `583b1076` kept at
  `/home/phone/imx615-0070-live.ko`; `qcom-camss.ko 1d1cd669` and
  `ov64b.ko e82325d0` re-verified unchanged. Probe script
  `probes/0075-front-stream-cells.sh` md5 **1bf64feb** (0074
  lineage, dynamic `SEN`, header pins the ov64b -110
  async-notifier check). **Awaiting the owner's reboot** to load
  the new imx615.ko, then run it and grep
  `journalctl -b | grep -aE 'imx615 .*pre-stream cells|streamed'`
  + the 0074 CSID4 lines for the same-boot correlation, with the
  `rear-verify-sfmt.sh` control.
  **0075 CLOSED NEGATIVE (run 52, 2026-12-13 10:27, `evidence/
  probes/20261213-0075-front-stream-cells-ab.out`):** owner
  reboot 3 loaded `imx615.ko 6c384e11` (both sensors identified,
  `-110` pitfall checked and absent this boot). The named
  sensor-side cells at the instant `0x0100` is written all read
  exactly as expected — `pre-stream cells: inclk=19200000
  dovdd=1 avdd=1 dvdd=1 xclr=0` (prepared inclk not re-parented,
  all three rails enabled, reset de-asserted) — while the
  signature stays byte-identical to runs 44-51 (`cfg0=0x01502102`,
  `settle_cnt=0x1d`, `top=1 rx=0 buf_done=0 rdi0-status=0`,
  `rdi-ctrl=0x1/0x0`, csid4 `+1`, raw 0 B). Rear control same
  boot `+11`/201098240 B (C5 values) — no regression. Candidate
  (c) closed; remaining unprobed named cells: gen3 CSIPHY rate
  neighbors `0x0210`/`0x0214` (`rate_regs_sm8650_cphy_1200
  :1617-1618`) and the `0x020c=0x35` vs `settle_cnt=0x1d`
  reconciliation.
  **0076 staged (2026-12-13, patch `4e3a16b`, build `1797155115`):**
  patch `0076-media-camss-csiphy-3ph-rate-neighbors-A-B.patch`
  md5 **d72154db** — extends the 0071 enable dump with the last
  unprobed words of the `rate_regs_sm8650_cphy_1200` row
  (`0x0210`=0x00/`0x0214`=0x09 :1617-1618 + lane mirrors
  `0x0610/0x0614`, `0x0a10/0x0a14`); single hunk generated by
  diff on the 0001-0075-replayed tree, `replayed=46` +
  `git apply --check` APPLY-OK, md5 identical both sides, series
  line pinned (`93177905`, mirror synced, `replayed=47`
  re-verified). Build exit 0 via `atlh waffle-build --detach` +
  `waffle-wait`, restaging verified (ko mtime 05:04:00 < log
  05:04:07), staged `qcom-camss.ko` **e0c49479** (`strings` shows
  the `0210=%#x 0214=%#x` format) -> workstation -> phone
  md5-identical -> **live swap file-copy only**: `qcom-camss.ko`
  now **e0c49479**; run-52 ko `1d1cd669` kept at
  `/home/phone/qcom-camss-0075-live.ko` (full ko inventory
  re-verified: `qcom-camss-0074-v3.ko 1d1cd669`,
  `qcom-camss-0074.ko a813c22c`, `qcom-camss-0071-live.ko
  e0f4e00f`, `imx615-0075.ko 6c384e11`, `imx615-0070-live.ko
  583b1076`, live `imx615.ko 6c384e11`, `ov64b.ko e82325d0`).
  **Awaiting the owner's next reboot** (can batch with any
  Waydroid-driven reboot) to load 0076, then re-run
  `0075-front-stream-cells.sh` and grep
  `journalctl -b | grep 'enable cphy-rate'` for the `0210/0214`
  cells + rear control.
  **0076 CLOSED POSITIVE (run 53, 2026-12-13 11:08, `evidence/
  probes/20261213-0076-front-cphy-rate-neighbors-ab.out`):**
  owner reboot 4 loaded `qcom-camss.ko e0c49479` (md5 verified
  live before the run; both sensors identified, no `-110`,
  `/dev/v4l-subdev*` present). Every `cphy-rate` dump reads
  `0210=0x0 0214=0x9` (Ln0), `0610=0x0 0614=0x9` (Ln1),
  `0a10=0x0 0a14=0x9` (Ln2) — exactly as
  `rate_regs_sm8650_cphy_1200` :1617-1618/:1621-1622/:1625-1626
  writes them (first two of three enable-loop passes read
  `0a14=0x0`: `readl_relaxed` posted-write visibility
  transient, final state 0x9). With 0071/0074/0075 already
  closed, the ENTIRE named register surface of the front
  C-PHY link — CSIPHY rate row, CSID4 control cells, sensor
  power tree — is proven programmed while `rx=0 buf_done=0
  rdi0-status=0`, csid4 `+1`, raw 0 B stands; register-readback
  axis exhausted. Settle-cell divergence also reconciled
  statically (no probe): the 0040 print shows `0x1d` from its
  own cphy override, `csiphy_settle_cnt_calc` computes 0x2b,
  then `csiphy_lanes_enable` :1905-1911 re-overwrites
  `settle_cnt=0x35` for the <=1200 MHz C-PHY band before the
  SETTLE_CNT_LOWER_BYTE write — matching the latched
  `0x020c=0x35`. Rear control identical to the C5 gate
  (`+11`/201098240 B). Next: off-register-axis hypotheses
  (vendor-DT timing/triplet mining, C6) + Waydroid comparison.
  **0079 staged (2026-12-13, patch `a26cbcc`, build `1797158582`):**
  patch `0079-media-camss-csiphy-csiphy4-timer-480mhz-A-B.patch`
  md5 **11c80b12** — ko-only single variable named by the 0078
  static mining: force `csiphy->id == 4` `timer_clk_rate` to
  the vendor DT's `csi4phytimer_clk_src` = 480 MHz
  (`0x1c9c3800`) instead of the upstream table's 400 MHz
  (timer tick scales every tick-measured C-PHY window;
  settled `0x020c=0x35` = 53 ticks = 110 ns vs 132.5 ns).
  Hunk diff-generated on the 0001-0076-replayed tree
  (`replayed=47` + APPLY-OK, md5 identical both sides; series
  `7142024e`, mirror synced, `replayed=48`). Build exit 0
  (`applied: 0079` at launch), restaging verified (ko mtime
  06:01:50 < log 06:01:57), `strings` shows the `0079 timer`
  print; staged `qcom-camss.ko` **fccb8c3e** -> workstation ->
  phone md5-identical -> **live file-copy swap only**: now
  **fccb8c3e**; run-53 ko `e0c49479` kept at
  `/home/phone/qcom-camss-0076-live.ko`. Staged `imx615.ko`
  remained **6c384e11** (run-52 0075 ko, bit-identical since
  0076/0079 never touch `imx615.c`) - clean single-variable
  A/B vs run 53. Full ko inventory re-verified
  (`qcom-camss-0075-live 1d1cd669`, `0074-v3 1d1cd669`,
  `0074 a813c22c`, `0071-live e0f4e00f`, `imx615-0075
  6c384e11`, `imx615-0070-live 583b1076`, live `imx615.ko
  6c384e11`, `ov64b.ko e82325d0`). **Awaiting the owner's next
  reboot** to load 0079, then re-run
  `0075-front-stream-cells.sh` + `rear-verify-sfmt.sh` and
  grep `journalctl -b | grep -E '0079 timer|enable settle'`
  for `forced timer_clk_rate=480000000` /
  `timer_clk=480000000` (or the `clk set rate failed: %d`
  error path if the clock tree cannot produce it) + the
  `0x020c`/`rx`/`buf_done` cells and rear control.
  **0083 (2026-12-13, `evidence/probes/20261213-0083-rear-cphy-live-confirmation.md`):**
  owner premise confirmed on the live boot-4 journal — rear
  ov64b IS C-PHY (`CSIPHY0 enable settle ... cphy=1`
  @1050 MHz, `CSID0 configure-rx ... cphy=1 lanes=3`), so the
  0071:106/0073:43 'D-PHY is_cphy=0' parentheticals are
  superseded mislabels (numeric cells stand). C-PHY capture
  is therefore proven working on this SoC+driver — the front
  wall is front-specific. NEW named divergence on the closed
  register axis: the working rear reads rate cells ALL ZERO
  (`026c=0 0270=0 ... 0214=0 settle0c=0`, `0268=0xf1`) while
  the dead front reads the non-zero `cphy_1200` row — next
  ko-only A/B candidate after 0079: mirror the rear's zero
  row onto CSIPHY4. (Per the 2026-12-13 D20 scope ruling,
  Nura's mainline-C-PHY work is also a valid fix source for
  the fap kernel; nothing taken from their tree so far.)
  **0079 CLOSED NEGATIVE (2026-12-13, run 54, boot 5,
  `evidence/probes/20261213-0079-csiphy4-timer-480mhz-ab.out`):**
  the override provably landed — `CSIPHY4 0079 timer: forced
  timer_clk_rate=480000000` + `enable settle: timer_clk=
  480000000 settle_cnt=0x24` (was `400000000 ... 0x1d`; no
  `clk set rate failed`) — and the front signature is
  unchanged: rate row byte-identical (`0214=9 settle0c=35`),
  `CSID4 configure-rx 0x01502102`, `rx-mask=0 buf_done` only
  in `buf-mask`, `rdi0-status=0`, csid4 `+1`/0 B. The vendor
  480 MHz `csi4phytimer_clk_src` divergence (0078) is
  exhausted; note the tick change kept the physical settle
  window ~constant (29×2.5 ns vs 36×2.083 ns), so this
  tested tick granularity, not duration. Rear gate exact
  C5 values (`+11`/201098240 B), no regression. **Next A/B:
  0083's zero-row mirror** (force CSIPHY4's rate cells to the
  working rear's all-zero row, ko-only, patch 0080).
  **0083 addendum RETRACTED the zero-row candidate (same day,
  run 54):** the rear's all-zero read was the known
  `readl_relaxed` posted-write transient in early dump passes
  (front's own `0a14=0x0->0x9` pattern); rear CSIPHY0 FINAL
  pass (12:20:53) is byte-identical to CSIPHY4
  (`026c=5 ... 0214=9 settle0c=35` — both take
  `rate_regs_sm8650_cphy_1200`, :1760-1762). No divergence;
  0080 (zero-row mirror) **WITHDRAWN**, saving a build+reboot
  cycle. The register axis (0071/0074/0075/0076/0079) is now
  fully closed; remaining named off-register candidates:
  C6 periphery/vendor-DT triplets, sensors workstream, and
  Waydroid `0 devices` upstream gap (0077-0081).
- **0084 C-PHY activity differential + CCI ACK audit
  (2026-12-13, boot 5, live ko fccb8c3e, NO build/reboot):
  `evidence/probes/20261213-0084-cphy-activity-differential.md`.**
  Re-reading the 0035-series `cmn-status`/`cphy-lane-status`
  prints already in run 54's journal: front CSIPHY4 records
  ZERO activity words across two stream windows (s0-s5=0,
  Ln0-2=0, s6-s10=0; only delta s1=0x40 at disable = the
  0041-family lane-enable settling stage — inference, not a
  named macro; no STATUS0 bit macros exist in our 3ph file);
  the working rear's disable pass shows s2=0x19 s4=0x20
  s5=0x3 s7=0x64. Then the live CCI audit (script 29af4f29,
  `timeout 20` on v4l2-ctl — without it the dead link blocks
  forever): `imx615 streamed: readback 0x0100=0x01 (ret 0)
  0x0303=0x02 (ret 0)`, no CCI errors, rails 1, inclk
  19.2 MHz. Closes 'sensor never accepted STREAM_ON': the
  imx615 believes it is streaming while the PHY sees no
  triad activity — fault domain is now between the sensor's
  MIPI pads and the PHY input (triad wiring/OTP lane map,
  rail sequencing TIMING, or a vendor-only register). Next
  named: s2/s3/s4/s5/s7 bit decoding, vendor-DT front
  triad/clock triplet mining.
- **0085 vendor-DT front mining + live re-probe HW Version
  (2026-12-13, boot 5, no reboot): `evidence/probes/
  20261213-0085-vendor-dt-front-mining-and-hwver.md`.**
  From the same 2026-12-12 slot-A decompile: vendor declares
  front CSIPHY4 `qcom,csiphy-v2.2.0` vs working rear CSIPHY0
  `qcom,csiphy-v2.2.0-enhance` (only per-PHY compatible
  asymmetry; CSIPHY1 even `-enhance4wide`) — NEW named
  vendor-side difference. But the live silicon, captured via
  dyndbg + platform re-probe (`qcom-camss` DASH dir, then i2c
  sensor re-bind), prints `CSIPHY 3PH HW Version = 0x00000000`
  on ALL four power paths — same revision front and rear, so
  the 'different silicon revision' branch is CLOSED; what
  remains is which extra writes the downstream -enhance path
  performs (needs the vendor's own streaming session — the
  proposed slot-A LineageOS capture). Cell comparison:
  camcc MCLK id 0x68, reset GPIO 7, i2c 0x10, eeprom 0x54 all
  MATCH; vendor has NO DT lane cells at all (closed CAMX XML
  owns triads) so no 'vendor-DT triad triplet' exists to copy.
  Re-probe pitfalls pinned: double unbind/bind duplicates
  media entities and un-enables csiphy→csid links (front
  STREAMON -1 EPIPE); i2c re-bind of imx615+ov64b restores
  the graph WITHOUT reboot (rear gate exact `+11`/201098240 B
  afterwards). Live ko stays fccb8c3e; boot-6 reboot optional
  for a clean entity table.
- **0086 slot-A vendor capture — PREMISE CHECK, highest-value
  finding to date (2026-12-13, owner slot flip, adb root):
  `evidence/probes/20261213-0086-slotA-front-cphy-findings.md`
  + 4 `.out` files.** The phone's own closed KMD streams the
  front imx615 (sensor_id 0x615, i2c 0x20) on CSIPHY4 as
  **Type: DPHY** — lane_assign 0x3210, lane_enable 0xd5,
  Datarate 716,300,000, Settletime 5600000000, routed to
  **CSID2** — while its visible C-PHY session is lyt808 on
  CSIPHY1 (0x210/0x2a, 5.51 Gbps). Our `csiphy_res_sm8650[]`
  (camss.c :3321) hard-wires ALL six SM8650 PHYs to
  `csiphy_ops_3ph_1_0` (no 2ph entry), so the whole 0071-0079
  C-PHY series poked 3ph semantics into a D-PHY block —
  matching the long-standing 0048 `b0=0xff` CSIPHY4 status
  anomaly (3ph status offsets unimplemented on 2ph). NEW
  leading root cause: **protocol mismatch**; the closed
  register axis stands as measurements of OUR config, not of
  the right protocol. **0087 queued (ko-only, single
  variable): csiphy_res_sm8650[4].hw_ops = &csiphy_ops_2ph_1_0
  + existing 4-lane endpoint (`data-lanes=<0 1 2 3>` already
  D-PHY-shaped) → re-read 2ph cells + rx/buf_done/raw.**
  CSID2-vs-CSID4 routing is a SECOND named divergence — do
  NOT change both at once. cells phase VOID (vendor
  STRICT_DEVMEM); irqs captured (csid2 active). Live ko
  fccb8c3e untouched; slot B restored by owner flip-back.
- **0087 run 55 — 2ph hw_ops NEGATIVE as configured, gap NAMED
  (2026-12-13, boot 7, ko `dd4cc426`): `evidence/probes/
  20261213-0087-front-2ph-ab-findings.md` + `-run55-…-ab.out`.**
  Patch a385c970 (`replayed=49`, APPLY-OK both sides) flipped ONLY
  `csiphy_res_sm8650[4].hw_ops = &csiphy_ops_2ph_1_0`; live 2ph ops
  confirmed by their OWN dev_dbg `CSIPHY HW Version = 0x00` (offset
  0x188, dyndbg on) and the now-explained 0048 `b0=0xff` (3ph
  status window absent on a 2ph block). But front stayed `+1`/0 B:
  `CSID4 configure-rx: cphy=1 lanes=3 assign=0x210` — the CSID
  protocol cell comes from a SEPARATE parse of the **ISP node's
  port endpoints** (`camss.c :4703 is_cphy = vep.bus_type ==
  V4L2_MBUS_CSI2_CPHY`, fap-full.dts `bus-type = <0x1>` :4467-4489),
  which 0087 didn't touch — a named flaw of that patch. **0088
  queued (ko-only): force `is_cphy=false` at :4703 for the CSID4
  interface → expect `cphy=0 lanes=4 assign=0x3210` (the vendor's
  exact value) + `link_freq/4` clock math; imx615 `0x0303=0x02`
  lane-count coherence stays a SEPARATE variable.** Rear gate
  exact C5 (`+11`/201098240 B) same boot; prior ko kept at
  `/home/phone/qcom-camss-0079-live.ko` (fccb8c3e). Fresh
  pitfalls pinned: no `devmem`/`busybox` on the fap image (cell
  readbacks need ko prints); `/proc/interrupts` col 1 = IRQ NUMBER
  (sum cols 2-9 for counts); V0 via `msm_vfe0_video0` scan.
- **0088 staged — force D-PHY at the CSID4 endpoint parse (2026-12-13,
  ko `a381c766` on the phone, AWAITING OWNER REBOOT to load):** patch
  `0088-media-camss-csid-force-dphy-for-csid4-A-B.patch` md5
  `85cfad44` (hunk `@@ -4709,6 +4709,26 @@` diff-generated on the
  0001-0087-replayed mini-vm tree, forward `git apply --check`
  APPLY-OK, md5 identical both sides; series 50 entries `f15ac420`).
  Single ko-only variable vs run 55: `camss_parse_endpoint_node`
  forces `lncfg->is_cphy = false` ONLY for `csiphy_id == 4`, AFTER
  the bus-type validation (DT `bus-type=<1>` still accepted) and
  BEFORE the `is_cphy && num_data != 3` check, so the existing
  4-lane endpoint parses as D-PHY and `csid_get_lane_assign()`
  yields the vendor's exact `0x3210`. Expect `CSID4 configure-rx:
  cphy=0 lanes=4 assign=0x3210` + csiphy `link_freq/4` clock math;
  CSID2 routing and imx615 `0x0303=0x02` stay SEPARATE variables.
  **Build slip pinned (same class as 0037/0040):** the FIRST
  `waffle-build --detach` (epoch 1797165648) exited 0 but its
  `stage/kernel-source` marker read `(49 patches)` and the ko was
  the unchanged `dd4cc426` — the mini-vm repo copy (`~/Develop/
  fedora-atomic-phone` on the builder, NOT a git repo — plain file
  mirror) had not received the new patch+series (branch unpushed to
  origin, so `git pull` can't refresh it). Fix: re-scp patch+series
  to the mini-vm repo BEFORE `waffle-build` (md5 `85cfad44`/
  `f15ac420` both sides), rebuild epoch 1797166862 → marker
  `(50 patches)`, `applied: 0088` in the log, ko `a381c766`
  (mtime 08:01 EST = 14:01 CET). Phone: `/home/phone/qcom-camss-0088.ko`
  `a381c766` md5-verified; prior live ko backed up
  `/home/phone/qcom-camss-0087-live.ko` (`dd4cc426`); live path
  `/lib/modules/7.4.0-rc3-fap-waffle+/kernel/drivers/media/platform/
  qcom/camss/qcom-camss.ko` file-copied (mtime 14:02); single
  variable intact — live imx615.ko `6c384e11`, ov64b.ko `e82325d0`
  untouched (built copies `f70ba3fd`/`d4d39664` differ only by
  build nondeterminism, not staged). Run script
  `0088-front-dphy-csid4-cells.sh` md5 `c732adee` (commit c15e1be)
  pushed to `/home/phone/0088-front-stream-cells.sh` (md5-verified;
  /home/phone paths back after the 0089 remount). **Owner reboot
  needed (kos carry no srcversion), then run 56: front A/B + rear
  gate exact C5.**
- **0088 run 56 — CSID D-PHY flip MECHANICALLY POSITIVE, frames still
  NEGATIVE; DT lane count now the named wall (2026-12-13, boot 8,
  ko `a381c766`): `evidence/probes/20261213-0088-front-dphy-ab-findings.md`
  + `-run56-front-dphy-ab.out`.** Rear gate FIRST exact C5
  (`+11`/201098240 B); front `+1`/0 B, BUT the 0087-named gap
  closed mechanically: `CSID4 configure-rx: cfg0=0x01502102 →
  0x00502102, cphy=1 → cphy=0` (bit 24 = C-PHY select), with 0087's
  2ph ops live (`CSIPHY HW Version = 0x00`). Remaining gap NAMED:
  `lanes=3 assign=0x210` ≠ vendor `0x3210` — our fap DT front
  endpoint declares 3 data lanes (authored for C-PHY, where
  camss.c's `is_cphy && num_data != 3` check mandates 3); 0088
  bypassed the check but can't invent a lane the DT never names.
  **0090 queued (ko-only): force `num_data=4` + lane positions
  0,1,2,3 for `csiphy_id == 4` at the same parse → expect
  `assign=0x3210`; DTB alternative needs an owner flash.** imx615
  `0x0303=0x02` coherence and vendor CSID2 routing stay SEPARATE.
  Boot 8 `fap-home` fsck-CLEAN — the 0089 repair held; build slip
  class pinned again (stale mini-vm repo mirror → `(49 patches)`
  false-positive exit 0; always verify the `(N patches)` marker +
  ko md5 after `waffle-wait`).
- **0090 staged — 4-lane override at the CSID4 parse (2026-12-13,
  ko `079ed1c6` live, AWAITING OWNER REBOOT):** patch
  `0090-media-camss-csid-force-4-lanes-for-csid4-A-B.patch` md5
  `b180b068` (2 hunks `@@ -4733,6 +4733,23 @@` + `@@ -4741,7
  +4758,13 @@`, series 51 entries `89553da2`, `applied: 0090` in
  build log `1797168137`, stage marker `(51 patches)` verified
  before staging — 0088 slip rule held). Single ko-only variable
  on top of 0087+0088: `num_data = 4` for `csiphy_id == 4` before
  the `devm_kzalloc_objs` allocation + lane POSITIONS from index
  `i` (0,1,2,3; `data_lanes[3]` is not DT-backed) → expect
  `CSID4 configure-rx: cphy=0 lanes=4 assign=0x3210` (the vendor
  exact cell). **Diff-generation pitfall pinned:** the
  `_data/linux-waffle` artifact's ` M` state is a build leftover —
  `git checkout -- file` resets it to HEAD and a plain `git diff`
  then folds 0087+0088 back into the new patch (and `git diff
  --no-index a/x b/x` prefixes `a/a/`+`b/b/`); rebuild the base
  (apply 0087+0088 from the repo series to a HEAD copy) and diff
  before/after, then normalize path headers. Phone: live path
  `079ed1c6` (mtime 14:23); 0088 ko backed up
  `/home/phone/qcom-camss-0088-live.ko` (`a381c766`);
  `/home/phone/qcom-camss-0090.ko` md5-verified both hops; live
  imx615.ko `6c384e11`, ov64b.ko `e82325d0` untouched. Run script
  `0090-front-dphy-4lane-cells.sh` md5 `d1c55715` pushed to
  `/home/phone/0090-front-stream-cells.sh`. **Owner reboot
  needed, then run 57: front A/B + rear gate exact C5.**
- **0090 run 57 — lane_cnt=4 landed, assign missed for a NAMED
  one-line reason; 0091 ko `ad85b9d5` staged, AWAITING OWNER
  REBOOT (2026-12-13, boot 9): `evidence/probes/
  20261213-0090-front-4lane-ab-findings.md` + `-run57-front-4lane-ab.out`.**
  Rear gate FIRST exact C5 (`+11`/201098240 B; i2c buses shifted
  this boot — `imx615 7-0010`, `ov64b 5-0010` — scripts resolve
  names dynamically, unaffected). Front `+1`/0 B but the cell
  moved halfway: `CSID4 configure-rx: cphy=0 lanes=4 assign=0x210
  cfg0=0x00502103` (lane-count field +1 vs run 56). Cause found
  in the patched source: the fill loop computes `u8 lane` (forced
  to `i` for port 4) but the next line RE-READS the DT array,
  `data[i].pos = mipi_csi2->data_lanes[i] - lane_base`; slot [3]
  is unset (0, `legacy_phy` `lane_base=0`) → `pos[3]=0` → assign
  nibble 3 = 0. **0091** (patch `c52c3e9e`, commit d7087a2, 1
  hunk `@@ -4771,7 +4771,16 @@`, series 52 `cfbc4ece`, build
  `1797168703` marker `(52 patches)` + `applied: 0091` verified):
  `data[i].pos = lane - lane_base` — byte-identical for ports
  0..3. Live path `ad85b9d5` (14:32); 0090 backed up
  `/home/phone/qcom-camss-0090-live.ko` (`079ed1c6`), 0088 still
  at `qcom-camss-0088-live.ko` (`a381c766`); sensor kos
  untouched. Run script `0091-front-dphy-pos-cells.sh`
  `18ac71a9` pushed. **Run 58 after owner reboot: expect
  `cphy=0 lanes=4 assign=0x3210` (the vendor exact cell); frames
  next.**
- **0091 run 58 — CSID4 cell now EXACTLY vendor-shaped, frames
  still `+1`/0 B: next wall NAMED = imx615 sensor lane count
  `0x0303=0x02` (2026-12-13, boot 10): `evidence/probes/
  20261213-0091-run58-front-pos-ab.out`.** ko `ad85b9d5` loaded
  14:38:12; cold boot again gave `ov64b 6-0010: Error reading reg
  0x300b: -110` → probe failed, so there was no `6-0010` i2c
  device node and `unbind`/`bind` both returned `No such device`
  (**re-check pitfall: verify the `identified` line first, then
  `echo 6-0010 > …/ov64b/bind` directly — no unbind step
  needed**); rear gate then EXACT C5 (`+11`/201098240 B). Front
  run 58: `CSID4 configure-rx: cfg0=0x00532103 cphy=0 lanes=4
  assign=0x3210 phy=4` — all three cells now match the 0086
  vendor values (D-PHY, 4 lanes, lane_assign 0x3210) and cfg0
  went `0x00502103 -> 0x00532103` (lane-position nibble 3 = 3)
  as designed — yet
  `DELTA csid4=1`, raw 0 B. The protocol+lane hypothesis is now
  EXHAUSTED on the host side: the remaining named divergence is
  the sensor itself — `imx615 3-0010: streamed: readback
  0x0100=0x01 0x0303=0x02` — the fap imx615 driver programs
  2-lane CSI while the host decodes 4. Next single variable:
  imx615 `0x0303` lane-count coherence (vendor CAMX blob
  `imx615_3.pb` `4e8951fe` as the register ground truth), then
  CSID2 routing as a separate probe.
- **0092 staged — imx615 2448 row final `0x0303=0x04` (vendor
  lane count), sensor-side single variable (2026-12-13, live
  `imx615.ko df61638b`, AWAITING OWNER REBOOT):** patch
  `0092-media-imx615-2448-0303-4-lanes-A-B.patch` md5
  `1df9d13c` (1 hunk `@@ -446,10 +446,18 @@` flipping
  `mode_3264x2448_regs`' `{0x0303,0x02}` — FAP 0058's
  readback-matching choice, whose rationale predates 0086 — to
  `{0x0303,0x04}`; series 53 entries `a6ab1045`; ground truth:
  mode-table audit `:57/:79` `ven=0x04` in BOTH vendor rows +
  vendor slot-A DT (`fap-full.dts :2097`) `data-lanes =
  <0x00 0x01 0x02 0x03>`. **Base-pinning pitfall pinned:** for
  `imx615.c` the diff base is the `_data/linux-waffle` WORKING
  TREE (pre-series fap state, ` M` uncommitted — `git show HEAD:`
  lacks the 0054/0056/0058/0061/0068/0069 hunks and the anchor
  assert fails with count 0); the builder replays the series
  onto that same tree, so the tree IS the base. Build
  `1797169772`: marker `(53 patches)` + `applied: 0092`
  verified; single-variable proof in the build output —
  `qcom-camss.ko` byte-identical `ad85b9d5`, only `imx615.ko`
  changed (`df61638b`). Phone: live `imx615.ko df61638b`
  (15:08), previous backed up `/home/phone/imx615-0058-live.ko`
  (`6c384e11`); `qcom-camss.ko ad85b9d5` + `ov64b.ko e82325d0`
  untouched. Run script `0092-imx615-0303-4lane-cells.sh` md5
  `1f4c64a3` at `/home/phone/0092-front-stream-cells.sh`.
  **Owner reboot needed, then run 59: expect readback
  `0x0303=0x04` with the same vendor-shaped CSID4 cell; frames
  next.**
- **0092 run 59 — the `0x0303=0x04` write ACKed but the readback
  stayed `0x02`: the 0057 anomaly REPRODUCED on a fresh ko;
  write-vs-readback contradiction now the named wall (2026-12-13,
  boot 11): `evidence/probes/20261213-0092-imx615-0303-ab-findings.md`
  + `-run59-imx615-0303-ab.out`.** Rear gate FIRST exact C5
  (`+11`/201098240 B); front `CSID4 configure-rx: cfg0=0x00532103
  cphy=0 lanes=4 assign=0x3210` (qcom-camss byte-identical
  `ad85b9d5` — single-variable proof from the build output),
  `streamed: readback 0x0100=0x01 (ret 0) 0x0303=0x02 (ret 0)`,
  `+1`/0 B. Source-verified order: init → 2448 table (final
  `{0x0303,0x04}` at built-tree line 449) → controls → `0x0100=
  0x01` → readback; no later 0x0303 write; `write_regs` would
  have `dev_err`'d on I2C failure. Vendor MTK rows re-grounded:
  `imx615_capture_setting :1044 = 0x04` / `normal_video_setting
  :1208 = 0x04` (the 3264x2448 rows matching fap's 2448 mode;
  `preview_setting :1130 = 0x02` is a different 2-lane row);
  vendor wraps group writes in `0x0104` hold/commit (`:347/
  :354`), the fork never does. 0086 re-read: `CAM_START_PHYDEV:
  4, CSID:2, Type: DPHY, lane_assign 0x3210, lane_enable 0xd5`
  — **CSID2 routing stays a separate named variable**. Three
  live hypotheses: (a) the 0x0303 READ is stale (falsifies
  0058's readback-matching premise), (b) stream-on reverts it,
  (c) the write is silently dropped. **0093** (patch `fd136f8f`,
  commit 99f9d5a, read-only 2-site standby bracket, series 54
  `ae5344e`) discriminates them.
- **0093 CLOSED OBSERVATIONAL — hypothesis (b) EXCLUDED: the
  `0x0303=0x04` write never sticks even read in standby right after
  the mode table lands (2026-12-13, run 60, boot 12):
  `evidence/probes/20261213-0093-0303-bracket-findings.md` +
  `-run60-0303-bracket.out`.** ko `6a4006bb` (`(54 patches)` +
  `applied: 0093` verified, qcom-camss byte-identical `ad85b9d5`);
  rear gate FIRST exact C5 (after the known cold-boot `-110` +
  bind-only rebind of ov64b — re-verified sequence: `bind` alone,
  no `unbind`); front `0093 mode-write: 0x0303=0x02 (ret 0)` +
  `0093 ctrls: 0x0303=0x02` + `streamed: 0x0303=0x02`, same
  vendor-shaped CSID4 cell, `+1`/0 B. (b) 'stream-on reverts it'
  falsified — nothing to revert. (a) register-specific stale read
  (reads DO work: `0x0100=0x01` write-visible at the same site)
  vs (c) write silently dropped (vendor wraps writes in `0x0104`
  hold/commit `imx615-mtk.c :347/:354`, tables via
  `iBurstWriteReg_multi :673`; the fork uses per-register
  transactions, no hold) remain. **0094** = wrap
  `imx615_write_regs` in `0x0104=0x01/0x00` (single write-sequence
  variable, all 0093 read sites kept as observers): run-61 table —
  `mode-write=0x04` → (c) confirmed+fixed; all `0x02` → (a)
  confirmed for 0x0303, 0058's readback premise formally
  falsified, PLL-family probe (`0x0305` MISSING/`0x0307`, audit
  `:58/:60`) moves up the queue.
- **0094 CLOSED NEGATIVE — the vendor `0x0104` hold/commit wrap did
  NOT move the readback: (c)-via-0x0104 REFUTED, (a) register-
  specific stale READ of `0x0303` elevated, 0058's readback premise
  FORMALLY FALSIFIED (2026-12-13, run 61, boot 13):
  `evidence/probes/20261213-0094-0104-hold-findings.md` +
  `-run61-0104-hold.out`.** ko `8ec4b2cd` (`(55 patches)` +
  `applied: 0094`; single-variable proof: qcom-camss `ad85b9d5`
  AND ov64b `e82325d0` byte-identical); rear gate FIRST exact C5;
  `0093 mode-write/ctrls/streamed: 0x0303=0x02` all still 0x02
  under the hold, same CSID4 cell, `+1`/0 B. Six consistent
  observations (runs 51/57/58/59/60/61): the `0x0303` READ is
  decoupled from written values (same read path returns the
  just-written `0x0100=0x01`) — `{0x0303,0x02}` per 0058 was
  justified by an untrustworthy read; 0092's vendor `{0x0303,0x04}`
  stays the better table ground truth. Residual unnamed (c'):
  vendor `iBurstWriteReg_multi` single-transaction semantics
  (`imx615-mtk.c :673`) not reproduced by per-register CCI writes.
  **Reboot-verification pitfall re-confirmed:** check `uptime -s`
  > staging time before running (15:41 'go ahead' was still boot
  12). **0095 CLOSED RE-GROUNDING (no build): the 'port the vendor
  PLL block' premise was STALE** — re-audit of the CURRENT
  55-patch `mode_3264x2448_regs` vs vendor `normal_video_setting`:
  **zero value diffs** (the row already carries `0x0305=0x04/
  0x0307=0x24/0x030d=0x06/0x030e=0x01/0x0310=0x01`;
  `evidence/probes/20261213-0095-mode-row-reground-audit.out`).
  The 20261212 audit `:58/:60/:62/:63/:65 tree=` lines describe
  the patch-0026-era tree (its header `:7`) — **always check the
  audit's patch generation before A/B'ing against it**. Remaining
  named variables: (1) the vendor **capture_setting** 2448 row
  family (`0x0306=0x00/0x0307=0xf1/0x030d=0x0d/0x030e=0x02/
  0x030f=0xd4` + frame/ROI diffs, `imx615-mtk.c :999`) as the
  0096-candidate row swap, (2) host-side **CSID2 routing** (0086
  `:1683`) still untested on fap.
- **0096 CLOSED NEGATIVE — vendor `capture_setting` 2448 row swap
  gave the same `+1`/0 B signature; sensor-side mode-table axis now
  CLOSED for both vendor rows (2026-12-13, run 62, boot 14):
  `evidence/probes/20261213-0096-capture-row-findings.md` +
  `-run62-capture-row.out`.** ko `ae712abe` (patch `9eec96a0`,
  `(56 patches)` + `applied: 0096`; qcom-camss `ad85b9d5` + ov64b
  byte-identical); rear gate FIRST exact C5; `DELTA csid4 = 1`,
  raw 0 B, same vendor-shaped CSID4 cell, 0093 observers unchanged.
  With 0095 (streamed row == vendor `normal_video` row, zero
  diffs), BOTH legitimate vendor 3264x2448 rows now reproduce the
  signature (normal_video runs 51-61, capture run 62) — the last
  named sensor-side table divergence is exhausted. **Next named
  variable: host-side CSID2 routing** (0086 `:1683`
  `CAM_START_PHYDEV: 4, CSID:2`; fap streams CSIPHY4 -> CSID4) as
  0097 — needs a qcom-camss rebuild, so the rear gate becomes the
  regression control. Residual unnamed (c') `iBurstWriteReg_multi`
  write semantics deprioritized.
- **0097 CLOSED NEGATIVE — CSIPHY4→CSID2 routing (vendor `:1683`)
  gives the identical `+1`/0 B — AND the run scripts were streaming
  the NEVER-AUDITED 1856 row (2026-12-13, run 63, boot 14):
  `evidence/probes/20261213-0097-csid2-routing-findings.md` +
  `-run63-csid2-routing.out`.** Runtime media-ctl variable on the
  unchanged kos (`ae712abe`/`ad85b9d5`, no rebuild/reboot):
  `CSID2 configure-rx: cfg0=0x00532103 cphy=0 lanes=4
  assign=0x3210 phy=4` byte-identical cell, `DELTA csid2 = 1`,
  raw 0 B; rear gate FIRST exact C5 same boot. **RE-GROUNDING:
  every run (51–63) selected 3264x1856 → `mode_3264x1856_regs`,
  whose verbatim tail ends `{0x0303,0x02}` with `0x0307=0xf9
  0x030d=0x13 0x030e=0x04` (built-tree :498+38-47) — the
  "mysterious" `0x0303=0x02` readback was FAITHFUL to the actual
  streamed row (hypothesis (a) superseded for those runs; 0058's
  premise rehabilitated), and the sensor's real lane bit-rate
  diverges from the vendor's while all host cells match. All
  0092/0095/0096 work touched the UNSTREAMED 2448 row.**
  **0098 = align the streamed 1856 row's PLL cells to vendor
  (`0x0303` final `0x04`, `0x0307=0x24`, `0x030d=0x06`,
  `0x030e=0x01`), or cheapest: run scripts switch to
  `3264x2448` (already vendor-aligned row, zero ko change).**
- **0098 CLOSED NEGATIVE — hypothesis (a) REFUTED: readbacks were
  always faithful to the *streamed* row; 0058's premise fully
  rehabilitated (2026-12-13, run 64c, boot 14):
  `evidence/probes/20261213-0098-stream-2448-findings.md` +
  `-run64-stream-2448.out`.** Zero-build runtime A/B (`set-format
  3264x2448` on the same `ae712abe`/`ad85b9d5`): `0093 mode-write/
  ctrls/streamed: 0x0303=0x04` at all three sites (the 2448 row's
  single `{0x0303,0x04}`) — the run-59 "write ACKed / readback
  0x02" contradiction dissolves (runs 51–63 wrote the 1856 row's
  tail `{0x0303,0x02}`); (a) "stale READ" is DEAD and 0094's
  "(a) elevated" is corrected in hindsight (0094's own hold-
  negative stands). Frames: `+1`/0 B — run 64 is the FIRST real
  stream of the 0096 capture-family 2448 row (run 62 patched it
  yet streamed 1856). True coverage matrix pinned: 1856×CSID4
  (51–61), 1856×CSID2 (63), capture-2448×CSID4 (64) all `+1`/0 B;
  **`normal_video`-2448×CSID4 never streamed** — 0099 =
  file-copy the backed-up `imx615-0094-live.ko` (`8ec4b2cd`,
  55-patch, 0095-proven vendor-identical row) back to live +
  owner reboot + rerun the 0098 script (zero new build).
  **STAGED 2026-12-13 ~16:25: live `imx615.ko` is now
  `8ec4b2cd`; prior live `ae712abe` saved as
  `/home/phone/imx615-0098-live.ko` (reversible). OWNER
  REBOOT PENDING — then verify `uptime -s` > staging time,
  rear gate, and run `/home/phone/0098-stream-2448-row-cells.sh`
  (md5 `139b87bd`) as run 65.**
- **0099 CLOSED NEGATIVE — `normal_video`-aligned 2448 row ×
  CSID4 also `+1`/0 B; sensor MODE-ROW axis CLOSED across all
  three vendor row flavors × both CSIDs (2026-12-13, run 65,
  boot 15): `evidence/probes/20261213-0099-normal-video-2448-findings.md`
  + `-run65-normal-video-2448.out`.** Zero-new-build file-copy
  swap to the backed-up 0094 ko (`8ec4b2cd`, 55-patch, 0095-proven
  vendor-identical `0x0303=0x04 0x0305=0x04 0x0307=0x24
  0x030d=0x06 0x030e=0x01` row) + owner reboot (`uptime -s
  16:28:53` verified) + rear gate FIRST exact C5. Full matrix
  now `+1`/0 B: 1856×CSID4 (51–61), 1856×CSID2 (63),
  capture-2448×CSID4 (64), normal_video-2448×CSID4 (65); all
  `0x0303` readbacks matched the *streamed* row's last write
  throughout (0098 confirmation, no stale-read anomaly).
  **Next: mode table is exhausted — 0100 = vendor-style BATCHED
  I2C writes (`iBurstWriteReg_multi` semantics,
  `imx615-mtk.c :673`, single `imx615.ko` variable) or
  power-on/standby sequence TIMING (0083 tested the xclr value,
  not ordering/gaps); also re-audit the CURRENT init array
  cell-by-cell vs `imx615-mtk.c :999-:1171` post-0096 (0095
  patch-generation pitfall).**
- **0100 CLOSED OBSERVATIONAL — init-block re-audit of the
  CURRENT 56-patch tree finds 4 never-A/B'ed vendor-diverging
  cells (2026-12-13, no build/no run):
  `evidence/probes/20261213-0100-init-audit.out` +
  `-findings.md`.** `imx615_init_regs[]` (tree md5 `cd5cf6b5`,
  written `:965-966`; `imx615_fab2_init_regs` `:395` is
  `__maybe_unused`, never streamed) vs vendor `init_setting`
  (`imx615-mtk.c :751-:998`): `0x3C7E 0x01→0x02`, `0x3C7F
  0x01→0x09` (vendor `//register version` `:757-758`), `0x3C17
  0x01→0x00` (neighbors `0x3C11/15/16/18/19` all equal), `0x9004
  0x1F→0x15` (Sony group/commit family — relevant to the (c')
  transaction residual). The `0x0100 tree=MISSING ven=0x0000`
  line is fap's by-design code-driven standby (`IMX615_REG_MODE_SELECT`),
  exactly the 239−238 pair delta. **0101 = align these 4 cells
  as one init-block ko variable (57-patch build + owner reboot +
  rerun the 0098 script).**
  **0101 BUILT+STAGED 2026-12-13 ~17:05: 57-patch build
  `1797176591` (`applied: 0101` line verified, ko `00a816be`,
  `qcom-camss.ko ad85b9d5` byte-identical); live `imx615.ko`
  swapped to `00a816be`, prior live saved as
  `/home/phone/imx615-0099-live.ko` (`8ec4b2cd`, reversible).
  OWNER REBOOT PENDING — then `uptime -s` check, rear gate,
  run `/home/phone/0098-stream-2448-row-cells.sh` (`139b87bd`)
  as run 66. PITFALL PINED: `atlh waffle-build` replays the
  **rsync mirror** `~/Develop/fedora-atomic-phone` on the
  mini-vm (not a git clone) — the first launch (`1797176458`)
  silently applied only 56 patches (no `applied: 0101` line,
  ko md5 unchanged, exit 0!) because the mirror lacked the new
  series entry. ALWAYS `rsync -a kernels/qcom-sm8650/patches/
  atl-mini-vm:~/Develop/fedora-atomic-phone/kernels/qcom-sm8650/patches/`
  before `waffle-build`, and verify the `applied:` line for the
  new patch number in the log — not just exit 0 or a ko
  timestamp.**
- **0101 CLOSED NEGATIVE — the 4 vendor-aligned init cells
  (`0x3C7E=0x02 0x3C7F=0x09 0x3C17=0x00 0x9004=0x15`) give the
  identical `+1`/0 B; init-block CONTENT axis CLOSED (2026-12-13,
  run 66, boot 16): `evidence/probes/20261213-0101-init-4-cells-findings.md`
  + `-run66-init-4-cells.out`.** 57-patch build `1797176591`
  (`applied: 0101` verified; `1797176458` VOID per the
  rsync-mirror pitfall), ko `00a816be`, `qcom-camss ad85b9d5`
  byte-identical; owner reboot + `uptime -s` check + rear gate
  FIRST exact C5. **Every named register-value axis on BOTH
  sides is now exhausted** (host: protocol/timer/lanes/CSID
  instance; sensor: init content, all mode-row flavors × both
  CSIDs, `0x0114`, `0x0303`, `0x0104`, `0x0100`, rails/inclk).
  Only two UN-NAMED mechanistic axes remain: **0102 = batched
  multi-register I2C writes (`iBurstWriteReg_multi` single-
  transaction semantics, `imx615-mtk.c :673` — 0100 flagged
  `0x9004` group/commit family and 0101 proves the VALUE isn't
  it, leaving the TRANSACTION WRAPPING), then power-on/standby
  sequence TIMING (gaps/order, not values).**
  **0102 BUILT+STAGED 2026-12-13 ~17:25: 58-patch build
  `1797177833` (`applied: 0102` at log line 58, ko `87676a38`,
  `qcom-camss ad85b9d5` byte-identical); live swapped, prior
  saved as `/home/phone/imx615-0101-live.ko` (`00a816be`,
  reversible). OWNER REBOOT PENDING — then `uptime -s` check,
  rear gate, run `/home/phone/0098-stream-2448-row-cells.sh`
  (`139b87bd`) as run 67. 0103 (power-on TIMING) queued next as
  the 59-patch stack.**
- **0103 BUILT+STAGED 2026-12-13 ~17:35: 59-patch build
  `1797178416` (`applied: 0103` at log line 59, ko `a6e412c8`,
  `qcom-camss ad85b9d5` byte-identical); live swapped, prior
  saved as `/home/phone/imx615-0102-live.ko` (`87676a38`,
  reversible). OWNER REBOOT PENDING — then `uptime -s` check,
  rear gate (expect cold-boot ov64b `-110` → bind-only
  recovery → C5), run `/home/phone/0098-stream-2448-row-cells.sh`
  as run 68. If readbacks return faithful (`0x0303=0x04` at all
  0093 sites) and still `+1`/0 B, the write-TRANSACTION axis
  CLOSES, leaving only power-on/standby TIMING (0104).**
  **BUILD pitfall pinned:** a C block comment must never
  embed `*/` — the 0103 first draft quoted the vendor's
  `#define I2C_BUFFER_LEN 255 ... */` line and the inner `*/`
  closed the comment early: build `1797178304` died exit 2
  (`missing terminating ' character`, `FIFO undeclared`, VOID).
- **0103 CLOSED NEGATIVE — the vendor-faithful ≤255 B chunked
  burst (mode row = ONE 216 B transaction) still leaves
  `0x0303=0x02` (init value) at all three 0093 sites instead
  of the written `0x04`: the write-TRANSACTION/burst-atomicity
  axis is CLOSED for both forms (2026-12-13, run 68, boot 18):
  `evidence/probes/20261213-0103-burst-chunked-findings.md`
  + `-run68-burst-chunked.out`.** 59-patch build `1797178416`
  (ko `a6e412c8`, `qcom-camss ad85b9d5` byte-identical); rear
  gate FIRST pass exact C5; `0x0100=0x01` faithful, frames
  `+1`/0 B. Readbacks self-consistent across sites (no run-67
  drift) but not with the row: the burst's `0x0303` triple
  never commits. `I2C_BUFFER_LEN 255 /* trans# max is 255 */`
  (`imx615-mtk.c :675`) is the MTK host controller's 8-bit
  transfer-count cap, not the sensor FIFO depth — the true
  sensor tolerance is far below 216 B, so no vendor-shaped
  burst form is faithful and fap's per-cell CCI transactions
  are the maximally-faithful form. **0104 = the final un-named
  axis: power-on/standby TIMING — insert `usleep_range(8000,
  8500)` after the mode table lands in `imx615_start_streaming`
  (vendor `preview(): preview_setting(); mdelay(8)`
  `imx615-mtk.c :2170-2172`; 0051/0052/0062 tested other
  individual gaps, never the table→release gap).**
  **Reboot-verification addendum:** when the post-reboot RTC
  is not yet synced (`uptime -s 2026-11-05`), boot freshness
  is proven by the disk ko md5 on the loaded path +
  `initstate live` (a reboot cannot restore an unstaged md5).
- **0104 BUILT+STAGED 2026-12-13 ~18:05: 60-patch build
  `1797179049` (`applied: 0104` at log line 60, ko
  `3357502b`, `qcom-camss ad85b9d5` byte-identical); live
  swapped, prior saved as `/home/phone/imx615-0103-live.ko`
  (`a6e412c8`, reversible). OWNER REBOOT PENDING — then disk
  ko md5 + `initstate live` check (RTC may lag post-reboot),
  rear gate (C5; bind-only recovery if cold-boot `-110`), run
  `/home/phone/0098-stream-2448-row-cells.sh` (`139b87bd`) as
  run 69. `DELTA csid4 > 1` + `raw > 0 B` → the vendor-
  revealed table→release gap was the missing cell; `+1`/0 B →
  the timing axis' only vendor-evidenced gap closes and the
  named-value + write-transaction + timing space is fully
  exhausted.**
- **0104 CLOSED NEGATIVE — the vendor-revealed 8 ms
  mode-table→`0x0100`-release gap (`preview():
  preview_setting(); mdelay(8)`, `imx615-mtk.c :2170-2172`)
  gives the identical `+1`/0 B; the space NAMED in the vendor
  source is now EXHAUSTED (2026-12-13, run 69, boot 19):
  `evidence/probes/20261213-0104-8ms-gap-findings.md`
  + `-run69-8ms-gap.out`.** 60-patch build `1797179049`
  (`applied: 0104` at line 60; line 55's `0094-...0x0104-
  hold...` is the unrelated `0x0104` register patch), ko
  `3357502b`, `qcom-camss ad85b9d5` byte-identical; boot 19
  dual-verified, rear gate FIRST pass exact C5. Stacking
  note: series 60 includes the 0103 hunk, so `0x0303=0x02`
  readbacks are the inherited burst artifact — the ko-vs-ko
  delta `a6e412c8`→`3357502b` is exactly the one `usleep`
  insertion. Timing gaps now all closed: t0 (0052), t4
  (0062), post-`0x0100` (0051), table→release (0104).
  **Full exhaustion map in the findings file: init content,
  all mode-row flavors × CSIDs, `0x0114`/`0x0303`/`0x0104`/
  `0x0100`/rails, both burst forms, all vendor-anchored
  gaps, host protocol/timer/lanes/CSID-instance. What the
  vendor file evidences is fully A/B'ed. Remaining candidates
  are NOT vendor-named: (i) unnamed power-order permutations,
  (ii) host-side `i2c_speed`/CSIPHY-settle tuning (needs a
  `qcom-camss` ko variable — `ad85b9d5` unchanged through
  the whole ledger), (iii) MTK-HAL framework behavior outside
  `imx615-mtk.c`. Decision point: probe (i)/(ii) or declare
  the register/timing search closed and pivot (Waydroid
  re-test, sensors, C6).**
- **0105 BUILT+STAGED 2026-12-13 ~18:35: 61-patch build
  `1797179839` (`applied: 0105` at log line 61, ko
  `4f8be019`, `qcom-camss ad85b9d5` byte-identical); live
  swapped, prior saved as `/home/phone/imx615-0104-live.ko`
  (`3357502b`, reversible). OWNER REBOOT PENDING — then disk
  ko md5 + `initstate live`, rear gate, run
  `/home/phone/0098-stream-2448-row-cells.sh` (`139b87bd`) as
  run 70. **Gate inside the run itself: if `imx615 3-0010`
  fails to probe (`failed to find sensor`) at `0x20`, that
  is the named negative — the module's second alias is
  absent and the address axis closes without a stream.** If
  probe succeeds: `DELTA csid4 > 1` + `raw > 0 B` -> `0x20`
  was the missing alias; faithful `0x0303=0x04` readbacks +
  `+1`/0 B -> address axis CLOSED, leaving only host-side
  `i2c_speed 1000` (`:228`) as the last vendor-named cell.**
- **0105 CLOSED NAMED-NEGATIVE (probe-level) — the vendor's
  I2C write id `0x20` is ABSENT on this module: cold-boot
  probe dies at the built-in detect gate `failed to read
  sensor ID from 0x0016: -5` (EIO = address NAK), zero media
  entities, no stream run possible (2026-12-13, run 70,
  boot 20): `evidence/probes/20261213-0105-i2c-addr-0x20-findings.md`
  + `-run70-i2c-addr-0x20.out`.** 61-patch build `1797179839`
  (ko `4f8be019`, `qcom-camss ad85b9d5` byte-identical).
  The vendor's dual-address prose (`:1976 'two i2c address
  0x34 & 0x20'`) describes a different module variant: fap's
  DT `0x10` is the ONLY address this module answers on, so
  the address dimension cannot explain the 'ACKs ret 0 yet
  `0x0303` does not land' family. **All vendor-NAMED cells
  are now A/B'ed** (values, mode rows, transactions, timing
  gaps, address); only host-side `i2c_speed = 1000` kHz
  (`:228`) remains, needing a `qcom-camss`/DT variable.
  **NEW PITFALL: a failed-probe ko cannot be hot-restored —
  `modprobe -r` + copy known-good ko + `modprobe` re-probed
  `-5` at +77 s, manual bind `-5` at +92 s, though the same
  file probes fine cold (fast `power_off`→`power_on` with
  1–2 ms XCLR-low violates a minimum power-down time —
  unnamed-timing evidence). Recovery = disk ko reverted to
  `3357502b` (0104) + ONE owner reboot (no flash) — OWNER
  REBOOT PENDING to restore front-camera service.**
  **RESTORED 2026-12-13 ~17:43 (boot 21):** cold-boot probe
  succeeded on the reverted `3357502b` ('Sony IMX615 sensor
  identified successfully (id 0x0615, fab 0xb4)', entity
  present, `initstate live`) and the rear gate passed exact
  C5 — confirming the hot-reload `-5` was a recovery-path
  artifact, not ko damage; no further owner action needed
  from 0105.**
- **0106 CLOSED BUILT/BLOCKED-STAGING (2026-12-13, zero run):
  the last vendor-NAMED host cell — `i2c_speed = 1000` kHz
  (`imx615-mtk.c :228`) — patches and builds cleanly but is
  NOT agent-stageable: `CONFIG_I2C_QCOM_GENI=y` (built-in) in
  `kernels/qcom-sm8650/fap.config`, so the hunk lands in
  `stage/Image-waffle` (vmlinux), not a `.ko`
  (`out-waffle-full/drivers/i2c/busses/i2c-qcom-geni.o`, no
  ko): `evidence/probes/20261213-0106-i2c-1mhz-built-blocked-findings.md`.**
  61-patch build `1797180698` (`applied: 0106` line 61); the
  series dropped 0105 and **re-grounded `imx615.ko`
  byte-identical to the 0104 baseline `3357502b`** — proving
  the stacked replay reproduces the pre-0105 state exactly.
  Flipping the config to `=m` would be a second
  (configuration) variable AND risks the boot chain
  (`fap.config` keeps `QCOM_GENI_SE`/`I2C_QCOM_GENI`/
  `SERIAL_QCOM_GENI` built-in — the sm6115 kernel README
  lists them as early-boot requirements; a modular i2c bus
  could shift rail/regulator probe order). Probing 0106 now
  needs a **one-off owner-performed boot Image flash**
  (reversible, but 1 MHz FM+ on boot-critical PMIC/charger
  buses could hang early probe). **Owner decision point:
  (a) authorize the Image flash for the host speed A/B,
  (b) probe non-named power-ORDER permutations (stageable
  `imx615.ko` variable), or (c) declare the vendor-grounded
  search closed and pivot (Waydroid 0081, sensors, C6).**
  Live phone untouched at the 0104 baseline (`3357502b`/
  `ad85b9d5`/`e82325d0`, boot 21 rear C5).
- **0107 BUILT+STAGED 2026-12-13 ~19:05: 62-patch build
  `1797181054` (`applied: 0107` at log line 62, ko
  `d7b1b600`, `qcom-camss ad85b9d5` byte-identical); live
  swapped, prior saved as `/home/phone/imx615-0104-live2.ko`
  (`3357502b`, reversible). OWNER REBOOT PENDING — then disk
  ko md5 + `initstate live`, rear gate exact C5, then
  `/home/phone/0098-stream-2448-row-cells.sh` (`139b87bd`) as
  run 71. **Single power-ORDER permutation (the last
  stageable sensor-side axis after 0106's built-in
  blockage): `imx615_power_on` swaps only
  `clk_prepare_enable(inclk)` before `gpiod_set_value(reset,
  1)` — XCLR now falls while MCLK already runs (MTK HAL
  drives rails+XCLR before clocks; fap asserts XCLR across
  the MCLK enable). Rails, t0/t4 gaps, release order and all
  values unchanged; series replays 0001–0104+0106+0107 (0105
  stays dropped).** `DELTA csid4 > 1` + `raw > 0 B` -> the
  XCLR-across-MCLK-ramp window was the missing cell;
  `+1`/0 B -> the order-permutation family narrows one
  named-order guess closer to closure.**
- **0107 CLOSED NEGATIVE (2026-12-13, run 71, boot 22):
  `inclk` enabled BEFORE `XCLR` assert gives the
  byte-identical CSID4 signature (`+1`/0 B, `en_vc=0x1`,
  `assign=0x3210`) — the reset-asserted-across-MCLK-enable
  window is not the missing cell:
  `evidence/probes/20261213-0107-inclk-before-xclr-findings.md`
  + `-run71-inclk-before-xclr.out`.** Boot 22 disk md5
  `d7b1b600` verified, rear gate exact C5 first (no `-110`
  recovery needed). Both orders leave XCLR low with rails +
  MCLK stable before stream-on, and the 100 ms t4 gap
  swallows the difference. **Remaining stageable
  sensor-side order space (all unnamed guesses — MTK
  `cam_custom_power_on` order lives in closed HAL): XCLR
  assert BEFORE rails; XCLR release before inclk;
  avdd/dovdd/dvdd internal order (the HAL's separate
  main/backup power-id args are the only order hint).
  Host-side `i2c_speed` stays flash-gated (0106). Decision
  point: continue permutations (0108) or declare the
  sensor-side search closed and pivot (Waydroid 0081,
  sensors, C6).**
- **0108 BUILT+STAGED 2026-12-13 ~19:35: 63-patch build
  `1797181799` (`applied: 0108` at log line 63, ko
  `87f9dfed`, `qcom-camss ad85b9d5` byte-identical); live
  swapped, prior saved as `/home/phone/imx615-0107-live.ko`
  (`d7b1b600`, reversible). OWNER REBOOT PENDING — then disk
  ko md5 + `initstate live`, rear gate exact C5, then
  `/home/phone/0098-stream-2448-row-cells.sh` (`139b87bd`) as
  run 72. **Second power-ORDER permutation: `gpiod_set_value
  (reset, 1)` as the FIRST `imx615_power_on` statement —
  XCLR asserted while rails ramp (brownout/latch
  hypothesis).** Record correction (0107 findings addendum,
  `f5173ec`): the 0107 hunk had DROPPED the assert statement
  rather than moving it, so run 71 measured
  'no-assert-inside-power_on' — verdict stands; 0108 tests
  the assert-first slot explicitly. `DELTA csid4 > 1` +
  `raw > 0 B` -> reset-during-rail-ramp was the missing
  cell; `+1`/0 B -> second order guess closed, leaving
  release-before-inclk and rail-internal order as the last
  stageable permutations.**
- **0108 CLOSED NEGATIVE (2026-12-13, run 72, boot 23):
  XCLR asserted BEFORE the rail ramp gives the
  byte-identical CSID4 signature (`+1`/0 B) — reset-during-
  rail-ramp is not the missing cell:
  `evidence/probes/20261213-0108-xclr-before-rails-findings.md`
  + `-run72-xclr-before-rails.out`.** Boot 23 disk md5
  `87f9dfed` verified, rear gate exact C5 first. **Structural
  readout: the pre-release permutation family is
  observationally degenerate — 0107 (no-assert-in-`power_on`)
  and 0108 (assert-before-rails) both converge to the same
  sensor-visible state (XCLR low + rails + MCLK + 100 ms t4)
  before any I2C traffic, and both measured identical. The
  last NON-degenerate stageable permutation is `0109` = XCLR
  release BEFORE inclk (sensor boots without MCLK);
  rail-internal `avdd/dovdd/dvdd` order needs larger
  per-regulator hunks. Decision point: run 0109 or declare
  the sensor-side space closed (values/timing/transactions/
  address/order all A/B'ed or proven degenerate) and pivot
  (Waydroid 0081, sensors, C6).**
- **0110 CLOSED OBSERVATIONAL POSITIVE (2026-12-13): the
  owner booted the already-installed LineageOS (slot a,
  Android 16, kernel 6.1.173) and the SAME front `imx615`
  STREAMS under stock QC CamX — `csid2` IRQ 26694→44178→
  76469 live, `CAM_START_DEV Success`, res `0xcd0x09a0`@30 —
  the 0086-class differential on a SECOND stack confines the
  fault to fap's 7.4 camss/imx615.ko glue or DT:
  `evidence/probes/20261213-0110-lineageos-observation-findings.md`
  + 8 raw dumps (`-lineage-dmesg/-dmesg-cycle.diff/
  -cam-logcat-extract/-dt-cam-sensor2/-interrupts/
  -dumpsys-extract/-props/-lsmod`).** **QC-NAMED constants
  now grounded** (none yet A/B'ed on fap): `Datarate
  716300000`/`Settletime 5600000000` vs fap `link_freq
  840000000`; DT rail order `cam_vana cam_vdig cam_vio
  cam_vaf cam_v_custom1 cam_clk` + voltages (2.8/1.1/1.8 V);
  `gpio-req-tbl` MCLK3(pin 103)+RESET3(pin 109) table; inclk
  19.2 MHz (same); **probe-retry timing: vendor FAILS detect
  at `slave_addr 0x20` once, then SUCCEEDS at 0x20 after a
  ~10 ms power-down gap (16 ms on release)** — re-grounds
  the 0105 hot-reload -5 (1–2 ms XCLR-low) and makes
  `0x20 + >=10 ms power-down` a grounded A/B; mode rows
  **3280x2464 / 3280x1856** (fap row is 3264x1856);
  orientation roll 90 yaw 180. Owner must flip back to slot
  b (fap ko chain 87f9dfed staged); re-verify baseline +
  rear C5, then run these as fap A/Bs. **Addendum `9d3741b`:
  QSH JSON names `slave_config 16` (0x10) + 1000 kHz +
  `aoc_avdd/aoc_dovdd/aoc_dvdd` + `dri_pin 153`; live
  `clk_summary` shows CSIPHY4 timer **400 MHz** (vs 0079's
  480 MHz); `com.qti.sensor.imx615.so`/`camera.ko` pulled
  for offline disassembly.**
- **0109 CLOSED NEGATIVE (2026-12-13, run 73, boot 25):
  re-adding 0105 (`0x20` detect) with the 0110-vendor-named
  **≥10 ms `power_off` dwell** (`msleep(10)` last
  statement) still gives `failed to read sensor ID from
  0x0016: -5` — the dwell is NOT the missing condition;
  the address cell stays closed under fap sequencing (the
  vendor's first-try `0x20` failure best explained by its
  differing init content, 0101 axis):
  `evidence/probes/20261213-0109-min-10ms-dwell-0x20-findings.md`.**
  65-patch build `1797185188` (`applied: 0105` line 61 +
  `applied: 0109` line 65, ko `5bbc8e60`, `qcom-camss
  ad85b9d5` byte-identical). **Collateral root-caused
  (neither ko-caused, verify boot 26): black console =
  NO `fb0` device node this boot** (`/sys/class/graphics/`
  only `fbcon`, vtcon0 `(S) dummy` bind 0, `/dev/fb*`
  absent; panel `connected/enabled/dpms On`, backlight
  `ae94000.dsi.0` brightness 615/4094), AND `fap-home`
  NOT MOUNTED because **fsck exit 4 on ext4 corruption**
  ('Directory inode 14417975... directory corrupted'; the
  fsck unit DID run at 19:11:14 - the 'never ran' note is
  superseded - after boots 23 AND 24 fscked `clean` with
  orderly `Unmounted home.mount` + `Syncing filesystems`):
  **2nd corruption event** (0089 repaired the 1st, boot 8
  clean). Mechanism candidate pinned in
  RESETS-GPS-RESEARCH.md item 4: `systemd-shutdown`
  'Failed to set watchdog hardware timeout to 10min:
  Invalid argument' on loadable `gunyah_wdt` (`timeout =
  32`) leaves the VM watchdog armed at 32 s through
  shutdown - racy mid-shutdown bite before UFS flush
  (`bootstatus = 0` caveated: driver may not implement
  WDIOF_CARDRESET). Reversible A/B candidate: blacklist
  `gunyah_wdt`. **REPAIR DONE (boot 26, owner-approved):**
  offline `e2fsck -f -y` exit 1 - damage localized to
  `/phone/.cache/mesa_shader_cache/84` (torn dir entries,
  2 inodes to lost+found); needed cancel-queued-job +
  mask/stop around the fsck (failed unit auto-restart
  holds the device, exit 8 'is in use'); home.mount now
  clean, 41-ko backup chain verified (0108-live 87f9dfed,
  0109 5bbc8e60).** Boot 26 baseline re-verified (detect
  `id 0x0615, fab 0xb4` at 3-0010, ko 87f9dfed) but
  **fb0 STILL absent -> black console persists across
  boots 25+26**: chronic fap_boot/display bring-up
  suspect (headless A/B unaffected).** Disk ko
  already reverted to `87f9dfed` from the workstation copy
  (md5 verified) and boot 26 restored the `0x10` baseline
  + fap-home (console still black - see fb0 note).
  **0111 BUILT+STAGED 2026-12-13 ~19:55: 64-patch build
  `1797186927` (`applied: 0111` log line 64; imx615.ko
  `0e785df7` live, 0108 live `87f9dfed` saved as
  `/home/phone/imx615-0108-live.ko`; `qcom-camss
  ad85b9d5` + on-disk `ov64b e82325d0` untouched - note
  the 64-patch build's ov64b ko hashed `d4d39664` but was
  NOT staged, rear gate baseline intact). **0111 CLOSED
  NEGATIVE (2026-12-13, run 74, boot 27): ko menu
  `link_freq 358150000` (0110 vendor `Datarate
  716300000`/2) gives the byte-identical CSID4 signature
  (`cfg0=0x00532103`, `en_vc=0x1`, `rx=0x00000000`,
  `+1`/0 B; run 74b with camss dyndbg re-confirmed): the
  largest named host-side discrepancy is NOT the missing
  condition - consistent with the sensor never driving the
  lanes (0086/0110 family):
  `evidence/probes/20261213-0111-link-freq-358mhz-findings.md`
  + `-run74-link-freq-358mhz.out`.** Boot 27 cold-boot
  ov64b `-110` recurrence (entity absent ->
  `Unable to parse link: Invalid argument (22)` +
  `csid0 irq 0 -> 1` garbage): bind-only recovery
  (`echo 6-0010 > …/ov64b/bind` -> `id 0x6442`) -> rear
  gate FIRST pass exact C5 `+11`/201098240 B on the
  second gate run. **0112 PATCH+BUILD+STAGE 2026-12-13
  ~20:15: patch `b1706c2` (single hunk re-ground of the
  0079 force: CSIPHY4 `timer_clk_rate` 480000000 ->
  400000000, the value 0110 WATCHED in the working 6.1
  `clk_summary` while streaming this exact sensor; series
  65, `applied: 0112` log line 65, patch md5 `e44e4361`
  both sides, `APPLY-CHECK-OK` on the 64-patch replay
  state). 65-patch build `1797188001`: `qcom-camss.ko`
  `08c1b5c7` STAGED live (expected away from
  `ad85b9d5` - single changed file; prior live saved as
  `/home/phone/qcom-camss-0111-live.ko ad85b9d5`,
  reversible), `imx615.ko 0e785df7` (0111) unchanged on
  disk (0112 touches only `camss-csiphy.c`), on-disk
  `ov64b e82325d0` untouched (build's `d4d39664` NOT
  staged). Replay pitfall pinned: `git checkout -- f`
  restores the INDEX (= pristine WAFFLE after
  `reset --hard`), NOT the replayed state - a
  post-diff `git apply --check` must re-run the series
  loop first (the build itself always `reset --hard` +
  re-applies, so the volume tree self-heals).**
  **OWNER REBOOT PENDING -> boot 28 run 75: cold-boot
  ov64b `-110` check + bind-only recovery, rear gate C5
  FIRST, then `0098-stream-2448-row-cells.sh`; readout =
  journal line `CSIPHY4 0112 timer: forced
  timer_clk_rate=400000000` + CSID4 `cfg0`/`en_vc`/`rx` +
  raw bytes vs the 0111 `480000000` `+1`/0 B signature.
  Then 0113 = mode row width 3280 (QC `0xcd0x09a0` vs
  `mode_3264x1856`) - patch COMMITTED `1260fb4`
  (`0x034d 0xc0 -> 0xd0` + `.width 3280` + derived
  `hblank`, series 66, `APPLY-CHECK-OK` on the 65-patch
  state, md5 `8a99feb6`): build+stage only AFTER run 75
  closes (one variable per boot); the 0098 script's
  hardcoded `3264x1856` set-format lines need an adapted
  `3280x1856` copy at that stage.**
  **0112 CLOSED NEGATIVE (2026-12-13, run 75, boot 28):
  65-patch build `1797188001`, qcom-camss `08c1b5c7`
  live printed `CSIPHY4 0112 timer: forced
  timer_clk_rate=400000000` (both power paths) - the
  6.1-watched tick value reaches the hardware - yet
  CSID4 `cfg0=0x00532103`, `en_vc=0x1`,
  `rx=0x00000000`, `+1`/0 B byte-identical:
  `evidence/probes/20261213-0112-csiphy4-timer-400mhz-findings.md`
  + `-run75-csiphy4-timer-400mhz.out`. Prior live
  qcom-camss backed up as `/home/phone/qcom-camss-0111-live.ko`
  (`ad85b9d5`). Boot 28: 3rd consecutive cold-boot
  ov64b `-110` (garbage first gate pass: `Unable to
  parse link (22)` + `irq 0 -> 1`; bind-only recovery ->
  exact C5 `+11`/201098240 B); fap-home fsck repair held
  across 2nd boot; NEW pitfall: phone `/tmp` is tmpfs -
  re-scp `/tmp/ov64b-recover.sh` after EVERY reboot.
  Remaining named 0110 cell: 0113 (patch `1260fb4`,
  series 66) - if it closes NEGATIVE with the identical
  signature, the agreed stop rule fires: declare the
  0110-named host/row cell set closed in
  `docs/decisions.md`, pivot to Waydroid 0081 re-test/C6.**
  **0113 BUILT+STAGED 2026-12-13 ~20:45: 66-patch build
  `1797189656` (`applied: 0113` log line 66): live
  `imx615.ko 78b43bd3` (0x034d 0xc0->0xd0 + .width 3280 +
  hblank derived), prior live saved as
  `/home/phone/imx615-0112-live.ko 0e785df7`; `qcom-camss
  08c1b5c7` + `ov64b e82325d0` UNCHANGED on disk (build
  hashes match live / ov64b d4d39664 not staged) -
  single ko variable. NOTE: the stock 0098 script
  hardcodes `SRGGB10_1X10/3264x2448` (modes[0]) and
  NEVER writes the 1856 row, so run 76 uses the
  adapted copy `0113-stream-3280-row-cells.sh`
  (md5 d59dfe8a, staged at /home/phone/: set-format
  3280x1856 on sensor+csid4+rdi0 + `--set-fmt-video
  3280x1856` on the video node; everything else
  verbatim 0098 139b87bd) - mode selection is 0072's
  already-closed axis, pinned in the script header.
  OWNER REBOOT PENDING -> boot 29 run 76: cold-boot
  ov64b -110 check + bind-only recovery (re-scp
  /tmp/ov64b-recover.sh!), rear gate C5 FIRST, then
  0113-stream-3280-row-cells.sh; readout = CSID4
  cfg0/en_vc/rx + raw bytes under the 0110-named
  0xcd0 row vs the 0112 400 MHz `+1`/0 B signature.
  If NEGATIVE with the identical signature: STOP RULE
  fires (0111/0112/0113 all closed) - declare the
  0110-named host/row cell set closed in
  `docs/decisions.md`, pivot.**
  **0113 CLOSED NEGATIVE — STOP RULE FIRED (2026-12-13,
  run 76, boot 29): 66-patch build `1797189656`, live
  `imx615.ko 78b43bd3` (`0x034d 0xc0 -> 0xd0` +
  `.width 3280`), streamed via the adapted
  `0113-stream-3280-row-cells.sh` (md5 `d59dfe8a`) so
  mode[1] genuinely bound (`streamed: 0x0100=0x01`) ->
  `cfg0=0x00532103`, `en_vc=0x1`, `rx=0x00000000`,
  `+1`/0 B identical:
  `evidence/probes/20261213-0113-mode-row-width-3280-findings.md`
  +
  `-run76-mode-row-width-3280.out`. All three 0110-named
  host/row cells (0111 link_freq, 0112 timer_clk, 0113
  row width) now close NEGATIVE with the identical
  signature -> the set is DECLARED CLOSED in
  `docs/decisions/0005-imx615-0110-named-cell-set-closed.md`
  (new ADR). PIVOT: Waydroid 0081 re-test on the next
  mainline OTA carrying `provider@2.7-external-service`
  or host-side AIDL `ICameraProvider`/`v4l2loopback`
  (0077-0081), C6 auto-rotation via `qcom,qmi-sensors`;
  non-nameable axes remain open (0101 init-content,
  flash-gated DT mirror + `i2c_speed` 1000 kHz 0106
  class = owner `Image-waffle` flash, vendor HAL blob
  power-sequence disassembly). Reversible: prior live
  at `/home/phone/imx615-0112-live.ko 0e785df7`,
  `qcom-camss-0111-live.ko ad85b9d5`. Boot 29 notes:
  cold-boot ov64b `-110` ABSENT (clean `id 0x6442`, rear
  gate exact C5 on FIRST pass - the -110 is racy, not
  deterministic); e2fsck repair held across boots 28+29;
  live kos now imx615 `78b43bd3` + qcom-camss
  `08c1b5c7` + ov64b `e82325d0`.**
- **0110 ADDENDUM: `imx615_3.pb` DECODED OFFLINE - the 0101
  init-content axis now has NAMED cells (2026-12-13, `e637d79`,
  zero phone time, `evidence/probes/20261213-0110-lineage-
  imx615-pb-decoded-writes.txt` + 0110 findings addendum).**
  `protoc 33.5 --decode_raw` + tree parser cracked the QC
  CamX override schema (11 power-up, 12 power-down, 6/7
  stream on/off `0x0100`, 8/9 group-hold `0x0104`, 3 reg-map,
  4->2 mode table). Provenance re-verified WITHOUT the phone:
  M9 `super.img` (sha256 `ec05dcc9`, pinned in
  `evidence/gpt/SHA256SUMS`) -> `lpunpack` -> EROFS
  `vendor_a.img` -> `fsck.erofs --extract` (erofs-utils
  rpm2cpio'd locally, no root) -> SAME `imx615_3.pb`
  md5 `4e8951fe`. `imx615_2.pb` (`5e9c87c1`) = same table,
  slot-index field only (corrects 0110's 'two instances'
  guess). Vendor mode 0 = `0x034C 0x0668`/`0x034E 0x04D0`
  = 3280x2464 = the 0110-QSH `0xcd0x09a0` row; power-up
  names MCLK 19200000@1ms + reset@3ms. Value diff vs
  mainline `imx615.c` (podman volume `/work/linux-waffle`,
  66-patch tree): geometry regs differ legitimately between
  the two modes; `0x0303=04` IDENTICAL (the 0x02 readback
  was only the 0103 artifact - NOT a cell). NEW named
  mode-independent 0101-axis A/B candidates: **`0x0114`
  vendor 01 vs mainline 03 (Sony clock-lane timing),
  `0x3246/47` 89 vs 81, `0x3F14` 00 vs 01, `0x3F80/81`
  03,84 vs 00,A0** - silent-pad/timing class matches the
  `en_vc=0x1`/`rx=0` signature; next probes pick from
  these (docs/decisions/0005's 'new evidence naming a
  changed condition' bar is met - closed cells stay
  closed). REAR camera: no `ov64b*.pb` exists (full M9
  vendor extract inventoried: only imx480/imx615/imx709/
  imx809/s5k3p9) - rear init lives in
  `com.qti.sensor.ov64b40.so`; rear already C5 PASS, no
  action, .so rodata mining stays a candidate.**
- **0114 BUILT+STAGED 2026-12-13 ~23:20: patch `54db52c`
  (single hunk `{ 0x0114, 0x03 } -> { 0x0114, 0x01 }` in
  `mode_3264x1856_regs` ONLY - the row 0113's adapted
  `3280x1856` set-format script binds; the `2448` row's
  identical `0x0114 0x03` left untouched = single variable;
  `init_regs` never writes `0x0114`), hunk diff-generated on
  the 66-patch replayed mini-vm volume tree (`index
  8716823..e9a3d47`, `8716823` = post-0113 blob; diff md5
  `1c057b74`, `APPLY-CHECK-OK` on the 66-patch state; patch
  file md5 `a12ecb5e` both sides, series `aca1c008` 67
  entries both sides). 67-patch build `1797194658`
  (`applied: 0114` log line 67 of 67, waffle-wait exit 0):
  live `imx615.ko 78b43bd3 -> d3ae74fa` (VOIDED later:
  `d3ae74fa` proved to be stale run47b-era bytes, see the
  run-77 VOID entry below; prior live saved
  `/home/phone/imx615-0113-live.ko 78b43bd3`, reversible);
  on-disk `qcom-camss 08c1b5c7` UNTOUCHED (build's
  `4441000a` NOT staged - same single-variable precedent as
  the never-staged `ov64b d4d39664`), `ov64b e82325d0`
  unchanged (this build's ov64b output happens to equal
  live `e82325d0`). Evidence base: 0110 decode
  `20261213-0110-lineage-imx615-pb-decoded-writes.txt`
  names `0x0112/0x0113/0x0114 = 0A,0A,01` in the vendor's
  3280x2464 row; `0x0112/0x0113` already match mainline,
  `0x0114 0x03` is the Sony clock-lane timing byte
  contradiction - silent-lane class, strongest of the four
  new cells (`0x3246/47 89-vs-81`, `0x3F14 00-vs-01`,
  `0x3F80/81 0384-vs-00A0` remain queued).
  **OWNER REBOOT PENDING -> boot 30 run 77: `uptime -s`
  fresh RTC + disk ko md5 `d3ae74fa` + `initstate live`,
  cold-boot ov64b `-110` check + bind-only recovery
  (re-scp `/tmp/ov64b-recover.sh` - tmpfs!), rear gate C5
  FIRST, then `/home/phone/0113-stream-3280-row-cells.sh`
  (md5 `d59dfe8a`, already staged); readout = CSID4
  `cfg0`/`en_vc`/`rx` + raw bytes vs the identical
  0111/0112/0113 `+1`/0 B signature. Replay-workflow
  pitfalls pinned while generating the hunk: (a) the
  series-replay tree needs `git add -A && git commit`
  before `git diff` (else the diff captures the whole
  66-patch uncommitted state); (b) `reset --hard` alone
  leaves untracked new files from prior replays
  (`tfa9874.c: already exists`) - `git clean -fdq` after
  reset; (c) the build container's `/tmp` is NOT the
  host's - mount an output dir (`-v /tmp/0114-out:/out:z`)
  to retrieve the generated diff.**
- **0114 run 77 VOID (2026-12-14, boot 30): the staged ko
  was STALE BYTES, not the 0114 build
  (`evidence/probes/20261214-0114-run77-void-stale-ko-
  findings.md`).** Boot-30 checks passed (fresh RTC 02:03:41,
  disk ko md5 `d3ae74fa`, `id 0x0615 fab 0xb4`, cold boot
  no `-110`, rear gate exact C5 `+11`/201098240 B
  `20261214-0114-run77-reargate.out 523e597f`) but all 3
  stream attempts died `VIDIOC STREAMON returned -1
  (Broken pipe)` BEFORE `configure-rx`
  (`20261214-0114-run77-void-stale-ko.out 226dffa6`):
  `media-ctl --get-format '"imx615 3-0010":0'` showed the
  PRE-0113 mode-1 geometry (`SRGGB10_1X10/3264x1856`,
  `crop:(16,608)/6528x3712`) - impossible in the 67-patch
  source (modes 3264x2448 + 3280x1856). Forensics: phone
  `d3ae74fa` == the phone's ancient `imx615.ko.bak-run47b`;
  `d3ae74fa` exists nowhere else - the real 67-patch
  artifact is volume `/work/out-waffle-full/drivers/media/
  i2c/imx615.ko ce63d867` (build `1797194658`, `applied:
  0114` line 67/67, waffle-wait exit 0, source hunks
  verified `imx615.c:510 { 0x0114, 0x01 }` / :416 2448-row
  `0x03` kept / :610 `.width=3280`). **New pitfall: the
  pinned 'disk ko md5 + initstate live' freshness rule is
  SELF-CONFIRMING - it compares against the md5 staging
  itself recorded; cross-check the build VOLUME artifact
  md5 (`/work/out-waffle-full/...`) at staging time.**
  0113 run 76 NEGATIVE stands (host `imx615-0113.ko
  78b43bd3` matches the 14:34->14:39 build window).
  Remediation: `ce63d867` fetched hop-verified (volume ->
  mini-vm -> host `/tmp/opencode/imx615-0114.ko` -> phone),
  on-disk `imx615.ko` now `ce63d867`, phantom kept
  `/home/phone/imx615-0114-void.ko d3ae74fa`, revert point
  `imx615-0113-live.ko 78b43bd3` untouched, `qcom-camss
  08c1b5c7` + `ov64b e82325d0` unchanged. **OWNER REBOOT
  PENDING -> boot 31 run 78: verify disk ko md5
  `ce63d86735f1500ce76795b3f9a91f76`, re-scp
  `/tmp/ov64b-recover.sh` (tmpfs), rear gate C5 FIRST,
  then `0113-stream-3280-row-cells.sh` (`d59dfe8a`);
  readout MUST first show sensor `--get-format 3280x1856`
  (proves the 0113 width cell loaded), then CSID4
  `cfg0`/`en_vc`/`rx` + raw vs the `+1`/0 B signature.**
- **0114 CLOSED NEGATIVE (2026-12-14, boot 31, run 78):
  mode-row `0x0114 0x03 -> 0x01` (decoded vendor
  clock-lane byte) leaves the identical signature
  (`evidence/probes/20261214-0114-run78-clock-lane-0x0114-
  findings.md`, raw `3eab8d29`, gate `0584d47a`).** Boot-31
  verification fresh (RTC 07:08:53, disk ko `ce63d867`
  == the build-volume artifact, cold boot no `-110`);
  NEW ko-authenticity gate FIRST: sensor ACTIVE
  `3280x1856 crop:(0,608)/6560x3712` proves the
  0113 width + `0x034d` cells loaded (the boot-30
  phantom rejected 3280 with EINVAL); rear gate exact C5
  `+11`/201098240 B (its front probe's `STREAMON -1` is
  the pre-existing gate 2448-row format quirk, rear raw
  exact); readout = full 15 s window
  `07:11:06..07:11:21`, `configure-rx cfg0=0x00532103
  assign=0x3210`, `en_vc=0x1`/`rx=0x00000000`,
  `stream=1 rdi0 cfg0=0x802b2140`, `+1`/0 B. ADR 0005
  stop rule holds: `0x0114` joins the closed 0110-named
  set; queued cells `0x3246/47 89-vs-81`, `0x3F14
  00-vs-01`, `0x3F80/81 0384-vs-00A0` remain. Host
  `/tmp/opencode` was wiped by a workstation power loss
  (ov64b-recover.sh rebuilt `da559ee7`, re-scped; run-77
  .out files already committed). Live kos: imx615
  `ce63d867`, qcom-camss `08c1b5c7`, ov64b `e82325d0`;
  revert `imx615-0113-live.ko 78b43bd3`, phantom
  `imx615-0114-void.ko d3ae74fa`.
- **0115 BUILT+STAGED (2026-12-14): mode-row `0x3246/47
  0x81 -> 0x89` - next queued 0110-decode-named cell
  (patch `450199c` md5 `7f96db98`, series `97d5fede` 68
  entries both sides).** Evidence: decoded vendor
  `imx615_3.pb` writes `reg=0x3246 vals=0x89,0x89`
  (bytes 0x3246+0x3247) in BOTH m0/m1, mode-independent
  (`20261213-0110-lineage-imx615-pb-decoded-writes.txt:53
  /:78`); mainline writes `0x81,0x81` in both rows.
  Single cell: ONLY `mode_3264x1856_regs` pair flipped
  (2448 row keeps `0x81,0x81`; `init_regs` never writes
  0x3246/47). Hunk diff-generated on the 67-patch
  replayed volume tree (`index e9a3d478d..cd54b0fa4`,
  `e9a3d478d` = post-0114 blob; diff md5 `54e06117`,
  `APPLY-CHECK-OK` on the 67-patch state). Build
  `1797229286` exit 0, `applied: 0115` line 68/68,
  source shows exactly one `0x3246, 0x89`; volume ko
  `eceb6d444f0f8c0ffeba4c881ac9a2e1` fetched hop-verified
  (volume -> mini-vm -> host `/tmp/opencode/imx615-0115.ko`
  -> phone) and staged: live `imx615.ko eceb6d44`,
  revert `imx615-0114-live.ko ce63d867` (prior) +
  `imx615-0113-live.ko 78b43bd3`, `qcom-camss 08c1b5c7`
  (build output identical) + `ov64b e82325d0` unchanged.
  **New pitfall pinned: `fap-waffle-build.sh fetch_tree`
  fetches ONLY when the volume tree HEAD != pinned
  `WAFFLE_COMMIT` - leaving a hunk-generation replay
  commit at HEAD makes the next detached build attempt a
  `git fetch` that dies `Could not resolve host` (exit
  128, 4x) even though manual container fetches resolve;
  `git reset --hard 9359fc74 + git clean -fdq` on the
  volume tree BEFORE `waffle-build` restores the
  fetch-skip path.** Transient `unable to access
  github.com` at build start also observed once (exit
  128 with 0 `applied:` lines - re-check the log, do not
  trust waffle-wait exit 128 alone).
  **OWNER REBOOT PENDING -> boot 32 run 79: verify disk
  ko md5 `eceb6d444f0f8c0ffeba4c881ac9a2e1` + fresh
  `uptime -s`, ko-authenticity gate FIRST (sensor
  `--get-format` after set-format must show `3280x1856`
  `crop:(0,608)/6560x3712`), re-scp `/tmp/ov64b-recover.sh`
  (tmpfs), cold-boot `-110` check, rear gate C5 FIRST,
  then `0113-stream-3280-row-cells.sh` (`d59dfe8a`);
  readout = CSID4 `cfg0`/`en_vc`/`rx` + raw vs the
  `+1`/0 B signature.**
- **0115 CLOSED NEGATIVE (2026-12-14, boot 32, run 79):
  mode-row `0x3246/47 0x81 -> 0x89` (decoded vendor
  2-byte write) keeps the identical signature
  (`evidence/probes/20261214-0115-run79-0x3246-47-0x89-
  findings.md`, raw `73456735`, gate `666a5778`).** Boot-32
  fresh (RTC 07:24:07, up 0 min), disk ko `eceb6d44`
  verified, ko-authenticity gate FIRST (`3280x1856` +
  `crop:(0,608)/6560x3712` accepted), rear gate exact C5
  `+11`/201098240 B, readout full 15 s window
  `07:26:40..07:26:55`, `configure-rx cfg0=0x00532103
  assign=0x3210`, `en_vc=0x1`/`rx=0x00000000`, `+1`/0 B.
  **NEW finding: i2c bus numbers are NOT stable across
  boots** — boot 32 probed `imx615 7-0010` (was 3-0010
  boots 29-31) and `ov64b 5-0010` (was 6-0010); enumeration
  order is racy. `ov64b-recover.sh` replaced with a
  bus-agnostic loop over `0..7-0010` bind attempts (md5
  `3064cce0`, re-scped; the old hardcoded `6-0010` version
  would have bound nothing). Cold-boot `-110` recurred
  (07:23:57) and recovery identified `id 0x6442` at
  07:25:08. `rear-verify-sfmt.sh` prints stale hardcoded
  labels (`ov64b 6-0010`/`imx615 3-0010`) and its
  `media-ctl -l` calls emit `Unable to parse link: Invalid
  argument (22)` at each step — cosmetic (entity present:
  delta 11 + exact raw, not the garbage `csid0 0 -> 1`
  signature); the 0113 stream script already auto-detects
  `SEN`. ADR 0005: `0x3246/47` joins the closed
  0110-named set; remaining queued cells `0x3F14
  00-vs-01`, `0x3F80/81 0384-vs-00A0`. Live kos: imx615
  `eceb6d44`, qcom-camss `08c1b5c7`, ov64b `e82325d0`;
  revert `imx615-0114-live.ko ce63d867`,
  `imx615-0113-live.ko 78b43bd3`, phantom `d3ae74fa`.
- **0116 BUILT+STAGED (2026-12-14): mode-row `0x3f14
  0x01 -> 0x00` - last-but-one queued 0110-decode-named
  cell (patch `577db95` md5 `e91d0090`, series `fcf07de2`
  69 entries both sides).** Evidence: decoded vendor
  `imx615_3.pb` writes `reg=0x3F14 vals=0x0` in BOTH
  m0/m1, mode-independent
  (`20261213-0110-lineage-imx615-pb-decoded-writes.txt:66
  /:91`); mainline writes `0x01` in both mode rows and
  `init_regs` never writes 0x3f14. Single cell: ONLY
  `mode_3264x1856_regs` flipped (2448 row keeps `0x01`).
  Hunk diff-generated on the 68-patch replayed volume
  tree (`index cd54b0fa4..75af4a1ed`, `cd54b0fa4` =
  post-0115 blob; diff md5 `1ebae51e`, `APPLY-CHECK-OK`
  on the 68-patch state; python-script-file pattern
  `/out/fix.py` after an inline heredoc mangled quoting).
  Build `1797230080` exit 0, `applied: 0116` line 69/69,
  source shows exactly one `0x3f14, 0x00` (line 582) with
  2448 row `0x01` kept (line 476); volume ko
  `73af1bca3c41f7b77edeecdacb86c60b` fetched hop-verified
  (volume -> mini-vm -> host -> phone) and staged: live
  `imx615.ko 73af1bca`, revert `imx615-0115-live.ko
  eceb6d44` (prior) + `imx615-0114-live.ko ce63d867` +
  `imx615-0113-live.ko 78b43bd3`, `qcom-camss 08c1b5c7`
  (build output identical) + `ov64b e82325d0` unchanged.
  Pre-build `git reset --hard 9359fc74 + git clean -fdq`
  on the volume tree applied as pinned (replay commit
  must NOT be left at HEAD).
  **OWNER REBOOT PENDING -> boot 33 run 80: verify disk
  ko md5 `73af1bca3c41f7b77edeecdacb86c60b` + fresh
  `uptime -s`, re-scp bus-agnostic `/tmp/ov64b-recover.sh`
  (`3064cce0`, tmpfs - bus numbers racy, boot 32 was
  `imx615 7-0010`/`ov64b 5-0010`), cold-boot `-110` check
  + bind recovery, ko-authenticity gate FIRST (sensor
  `--get-format` after set-format must show `3280x1856`
  `crop:(0,608)/6560x3712`), rear gate C5 FIRST (expect
  cosmetic `Unable to parse link (22)` label noise), then
  `0113-stream-3280-row-cells.sh` (`d59dfe8a`); readout =
  CSID4 `cfg0`/`en_vc`/`rx` + raw vs the `+1`/0 B
  signature.**
- **0116 CLOSED NEGATIVE (2026-12-14, boot 33, run 80):
  mode-row `0x3f14 0x01 -> 0x00` (decoded vendor write)
  keeps the identical signature
  (`evidence/probes/20261214-0116-run80-0x3f14-0x00-
  findings.md`, raw `ed81564f`, gate `0584d47a`).** Boot-33
  fresh (RTC 07:36:34, up 0 min), disk ko `73af1bca`
  verified, cold boot clean - bus numbers RETURNED to
  `imx615 3-0010`/`ov64b 6-0010` after boot 32's
  7-0010/5-0010 (re-confirming racy enumeration);
  ko-authenticity gate FIRST via script-file pattern
  (inline `sh -c` attempt died `Pad '"$SEN":0' not found`
  - nested-quote pitfall re-pinned): `3280x1856` +
  `crop:(0,608)/6560x3712`; rear gate exact C5 `+11`/
  201098240 B (byte-identical to the run-78 gate file);
  readout full 15 s window `07:38:56..07:39:11`,
  `configure-rx cfg0=0x00532103 assign=0x3210`,
  `en_vc=0x1`/`rx=0x00000000`, `+1`/0 B. ADR 0005:
  `0x3F14` joins the closed 0110-named set; **ONE
  decode-named cell remains queued: `0x3F80/81
  0384-vs-00A0`** (then the 0110-decode axis is fully
  mined). Live kos: imx615 `73af1bca`, qcom-camss
  `08c1b5c7`, ov64b `e82325d0`; revert
  `imx615-0115-live.ko eceb6d44`, `imx615-0114-live.ko
  ce63d867`, `imx615-0113-live.ko 78b43bd3`, phantom
  `d3ae74fa`.
- **0117 BUILT+STAGED (2026-12-14): mode-row `0x3f80/81
  0x00,0xa0 -> 0x03,0x84` - FINAL queued 0110-decode-named
  cell (patch `b31abf8` md5 `5a2c2347`, series `9326364f`
  70 entries both sides).** Evidence: decoded vendor
  `imx615_3.pb` writes `reg=0x3F80 vals=0x3,0x84` (bytes
  0x3F80+0x3F81) in BOTH m0/m1, mode-independent
  (`20261213-0110-lineage-imx615-pb-decoded-writes.txt:67
  /:92`); mainline writes `0x00,0xa0` in both mode rows
  and `init_regs` never writes them. Single cell: ONLY
  `mode_3264x1856_regs` pair flipped (2448 row keeps
  `0x00,0xa0`). Hunk diff-generated on the 69-patch
  replayed volume tree (`index 75af4a1ed..32056e8ce`,
  `75af4a1ed` = post-0116 blob; diff md5 `4bb4e202`,
  `APPLY-CHECK-OK` on the 69-patch state, python
  script-file pattern `/out/fix.py`). Build `1797230548`
  exit 0, `applied: 0117` line 70/70, source shows
  exactly one `0x3f80, 0x03` (line 590) with the 2448
  row `0x00,0xa0` kept (lines 477-478); volume ko
  `7e9c998ca69db64ae052a67d79a10ca0` fetched hop-verified
  (volume -> mini-vm -> host -> phone) and staged: live
  `imx615.ko 7e9c998c`, revert `imx615-0116-live.ko
  73af1bca` (prior) + `imx615-0115-live.ko eceb6d44` +
  `imx615-0113-live.ko 78b43bd3`, `qcom-camss 08c1b5c7`
  (build output identical) + `ov64b e82325d0` unchanged.
  Pre-build `git reset --hard 9359fc74 + git clean -fdq`
  applied as pinned (fetch-skip path).
  **OWNER REBOOT PENDING -> boot 34 run 81: verify disk
  ko md5 `7e9c998ca69db64ae052a67d79a10ca0` + fresh
  `uptime -s`, re-scp bus-agnostic `/tmp/ov64b-recover.sh`
  (`3064cce0`, tmpfs - bus numbers racy), cold-boot `-110`
  check + bind recovery, ko-authenticity gate FIRST via
  script-file pattern `/tmp/0116-gate.sh` (sensor
  `--get-format` after set-format must show `3280x1856`
  `crop:(0,608)/6560x3712`), rear gate C5 FIRST, then
  `0113-stream-3280-row-cells.sh` (`d59dfe8a`); readout =
  CSID4 `cfg0`/`en_vc`/`rx` + raw vs the `+1`/0 B
  signature. If NEGATIVE, ALL four 0110-decode-named
  cells (0x0114, 0x3246/47, 0x3F14, 0x3F80/81) are closed
  and the decode axis is fully mined -> pivot per ADR
  0005 (Waydroid 0081 re-test / host-side AIDL
  `v4l2loopback`, C6 auto-rotation via `qcom,qmi-sensors`).**
- **0117 CLOSED NEGATIVE (2026-12-14, boot 34, run 81):
  mode-row `0x3f80/81 0x00,0xa0 -> 0x03,0x84` keeps the
  identical signature (`evidence/probes/20261214-0117-
  run81-0x3f80-81-0x03-84-findings.md`, raw `48a5b9ce`,
  gate `fd8f2027`). =11= 0110-DECODE AXIS FULLY MINED:
  all four register cells NAMED by the decoded vendor
  `imx615_3.pb` are closed NEGATIVE - `0x0114 0x03->0x01`
  (run 78 `3eab8d29`), `0x3246/47 0x81->0x89` (run 79
  `73456735`), `0x3F14 0x01->0x00` (run 80 `ed81564f`),
  `0x3F80/81 0x00,0xa0->0x03,0x84` (run 81 `48a5b9ce`) -
  plus the 0113 mode-row width cells (run 76). None moved
  the `en_vc=0x1`/`rx=0x00000000` `+1`/0 B signature.
  Boot 34: `uptime -s` 2026-11-05 00:59:55 RTC STALE at
  boot (freshness rule `up 0 min` + disk ko `7e9c998c`,
  NTP corrected mid-session), cold boot clean (`3-0010`/
  `6-0010`, no `-110`), gate via `/tmp/0116-gate.sh`
  re-scped (`06d6b374`, tmpfs-volatile), rear gate exact
  C5 `+11`/201098240 B (`V0=/dev/video0` auto-detected),
  readout full 15 s window `07:48:02..07:48:17`,
  `configure-rx cfg0=0x00532103 assign=0x3210`, `+1`/0 B.
  Benign boot journal warning (`opening journal file ...
  No such file or directory`, rotated-file race).
  **PIVOT NOW (ADR 0005): Waydroid 0081 re-test on the
  next mainline OTA / host-side AIDL `ICameraProvider` +
  `v4l2loopback` (0077-0081), C6 auto-rotation via
  `qcom,qmi-sensors`; re-opening the decode axis needs
  NEW evidence naming a changed condition (different
  vendor partition or mode row), not a re-run.** Live
  kos: imx615 `7e9c998c`, qcom-camss `08c1b5c7`, ov64b
  `e82325d0`; revert `imx615-0116-live.ko 73af1bca`,
  `imx615-0115-live.ko eceb6d44`, `imx615-0113-live.ko
  78b43bd3`, phantom `d3ae74fa`.
- **0120 BUILT+STAGED 2026-12-14: observational `dev_info`
  naming the fork's LIVE gen2 enable cells (`0118`'s missing
  half for the `0x1014` candidate - techpack logs
  `lane_enable 0xd5` for `assign 0x3210`, the fork's computed
  value never read back live).** Patch `7549308` md5
  `76ec14bd`, series `40ae23d0` 72 entries; hunk diff-generated
  on the 71-patch replayed volume tree (parent `2e65bfac6` =
  0119, blob `17c9ddb2d..6b77f4686`, diff md5 `f654ebd5`,
  reverse apply-check OK). Build `1797233196` exit 0,
  `applied: 0120` line **72/72**, source `CSIPHY%d 0120 gen2
  cells:` @2122; volume `qcom-camss.ko
  54250b8e5b28dc82224ac30dafcd8037`, `imx615 7e9c998c`
  identical. Hop-verified staging (md5 match all hops);
  on-disk `qcom-camss 54250b8e`, revert
  `qcom-camss-0119-live.ko 12647141` (0119 cell kept:
  `0x108C=0x01` stays live, 0120 is read-only on top) +
  `qcom-camss-0118-live.ko 08c1b5c7`; `ov64b e82325d0`
  unchanged. Pre-build volume `reset --hard 9359fc74 +
  clean -fdq` as pinned. **OWNER REBOOT PENDING -> boot 36
  run 83: verify `qcom-camss 54250b8e` + `imx615 7e9c998c` +
  fresh boot, re-scp tmpfs helpers, cold-boot `-110` check,
  ko gate FIRST, rear gate C5 FIRST (expect its own `CSIPHY0
  0120 gen2 cells:` line naming the WORKING C-PHY ctrl5 for
  reference), then `0113-stream-3280-row-cells.sh`; readout =
  the 0119 `+1`/0 B signature PLUS `CSIPHY4 0120 gen2 cells:
  ctrl0= ctrl5= ctrl6= ctrl7= c84= c8c=` - compare `ctrl5`
  against techpack `0xd5` (0110 dmesg:1820) to name the next
  single-variable A/B.**
- **Ops pin (0154-0156 batch): patch-generation replay
  flow is now the standard** - write `NNNN-edit.py` +
  `NNNN-replay.sh` (bash, `set -e`, applies
  `head -<N>` of `series` on `9359fc74`, commits base,
  runs the edit, `git diff HEAD~1 HEAD > /work/...`) on
  the workstation, `scp` BOTH to mini-vm `/tmp`, run
  `bash /tmp/NNNN-replay.sh`, relay via
  `podman run ... cat /work/...`: inline nested
  ssh+podman heredoc quoting (`\$(...)`, `$P`) started
  failing on 0154 and is retired. Two failure modes
  pinned: (a) the edit's anchor must reproduce the
  PREVIOUS patch's exact continuation-column spacing -
  0156's first replay died on `assert s.count(a) == 1`
  (anchor missed ` readl(...));`'s leading space,
  `cat -A`-checked in the 0155 `.patch`); the assert is
  what makes it LOUD - a missed anchor with the
  tree already at the post-replay state emitted a bogus
  4808-line `git diff HEAD~1 HEAD` (uncommitted,
  re-replayed 29 lines, `2928b4d0`); (b) the 0113
  `V0=/dev/videoN` selector is racy both ways
  (`5e0be0ee` video2 runs 98-101/103-104/106-108/110-112/114-115,
  `16f5b5cc` video0 runs 102/105-106/109/113) - both
  gate identically.
- **0217+0218 kernel: `secid 0` EOPNOTSUPP fixed, handle-0 reply
  ROOT CAUSE pinned for `EX_TRANSACTION_FAILED` (2026-12-23):**
  Runner use: phone + `atl-mini-vm` (waffle build). Two kernel
  gaps in the 7.4-rc3 in-tree Rust binder driver, both on the
  0158 step-3 critical path:
  (a) **0217** `rust/kernel/security.rs`: the waffle kernel has
  no SELinux (`CONFIG_LSM` has no `selinux`), so every cred
  reports `secid 0` and `security_secid_to_secctx(0)` returns
  `-EOPNOTSUPP` (no `secid_to_secctx` hook). `copy_transaction_data()`
  failed EVERY transaction to the context-manager node, which
  `becomeContextManager()` marks `FLAT_BINDER_FLAG_TXN_SECURITY_CTX`:
  dmesg `Failed to get security ctx for id 0: EOPNOTSUPP` at
  `thread.rs:1048`, code 2 (`addService`) + code `_NTF` failing,
  container dying at early boot (`reboot,vold-failed`). This is
  why BOTH the 0016 and the vanilla 0216 builds died at boot while
  the base (anbox-binder kernel) never logged it - the 0015/0016
  exoneration was right, the blocker was kernel-side. Fix: treat
  `secid 0` as an empty `lsm_context` (len 0, NULL ctx), keeping
  the `BR_TRANSACTION_SEC_CTX` path (`secctx_off` still written).
  Built 151-patch image `9359fc74...`, flashed `boot_b`
  `c3d3ccd9...`: 0 `EOPNOTSUPP` lines post-boot, container reaches
  `Android with user 0 is ready`, `waydroid-host-sm` `addService`
  registrations succeed (journal `registered
  android.hardware.camera.provider.ICameraProvider/internal/0
  handle 1`). Module tree repaired after flash from
  `parts/modules-7.4.0-rc3-fap-waffle+.tar.gz` + `depmod -a`
  (cold-boot `loop`/`bridge` `Exec format error` recurrence).
  (b) **0218** `drivers/android/binder/process.rs`: with the
  container booting, enumeration advanced to
  `getDeclaredInstances ...ICameraProvider -> ["internal/0"]`
  (new host-sm `SM_GET_DECLARED_INSTANCES` AIDL code 8 + new
  0017 libbinder `getDeclaredInstances` host fallback, saved as
  `0017-libbinder-getDeclaredInstances-host-fallback.patch`,
  APPLY-OK on the 0015 baseline, built `e0a76d6d...` into the
  overlay) and `checkService .../internal/0 -> TYPE_HANDLE 1` -
  but the reply died with `error while translating object:
  ENOENT` + `transaction reply to X failed ENOENT, code 0
  size 32-8 line thread.rs:756` -> `BR_FAILED_REPLY` ->
  container `associateClass: ... descriptor is actually ''` ->
  `Number of camera devices: 0`. Root cause: **handle 0 is the
  context manager in EVERY process** (the C driver resolves it
  via `binder_get_node_refs_for_txn`), but the Rust driver
  special-cases 0 only in `get_transaction_node`
  (`process.rs:931`); `get_node_from_handle(0)` looks up
  `by_handle.get_mut(0)` - a manager never inserts id 0 for
  itself (`insert_or_update_handle` allocates from 1, and
  `update_ref`'s `handle == 0` branch returns `EINVAL` for the
  owner) - so when the context manager ITSELF replies with the
  AIDL null flat object (`BINDER_TYPE_HANDLE` handle=0, `code 0
  size 32-8`), `BC_REPLY` translation ENOENTs. The `binder: PID
  no such ref 1` + `got transaction to invalid handle 1` lines
  are the FOLLOW-UP failure (container then transacts on handle
  1 which the failed reply never inserted), not the cause -
  pinned by the dmesg ordering (translation ENOENT at
  `thread.rs:756` precedes `no such ref`). Fix: mirror
  `get_transaction_node`'s handle-0 branch
  (`self.ctx.get_manager_node(strong)`) in `get_node_from_handle`.
  `host_probe` on `/dev/host_binderfs/binder` proved the host
  side good (`checkService -> handle=1`, `_NTF ->
  descriptor=Some(Some("android.hardware.camera.provider.
  ICameraProvider"))`), isolating the bug to the driver reply
  path. **0218 built + flashed (2026-12-23, `boot_b`
  `ea594c79...`, kernel `#184` 10:06:54 UTC, 152 patches):**
  signature changed as predicted - ZERO `error while translating
  object: ENOENT`/`transaction reply ... thread.rs:756` lines
  post-boot, `loop`/`bridge`/`qcom-camss` modprobe clean (no
  module-tree repair needed), container reaches `Android with
  user 0 is ready`, `getDeclaredInstances -> ["internal/0"]` +
  `checkService ... -> TYPE_HANDLE 1` + `queryHostService ...
  found host binder` - but the gate is STILL
  `Number of camera devices: 0`: the later `_NTF` (code
  1598968902) dies `no such ref 1` + `got transaction to
  invalid handle 1` (`process.rs:944`) in the container-side
  process -> `associateClass ''`. Two open questions the dmesg
  prefix (host pid only) cannot answer: (a) whether BC_REPLY
  translation reaches `translate_in_binder_object`'s Handle
  branch at all (offsets table honoured - `write_binder` pushes
  `offsets=[4]` and `encode()` writes `offsets_size=8`, so the
  encoder looks correct), (b) WHICH per-open-fd `Process`
  received `insert_or_update_handle` - the container has one
  Process on the Android fd and ANOTHER on
  `/dev/host_binderfs/binder`, and `no such ref 1` could be
  either domain (Android-domain handle 1 may legitimately not
  exist yet at that boot stage). 0219 read-only UserError trace
  (`translate_in_binder_object` Handle branch sender->receiver
  pids + `transfer_binder_object` insert handle/node-debug_id/
  owner pids, visible at `debug_mask 0`) prepared (`7219114`);
  first build failed E0432 (`mod allocation` precedes `mod
  debug` in rust_binder_main.rs, so the bare macro name was out
  of textual scope) - v2 `e2a0e19` qualifies the call sites as
  `crate::binder_debug!`, patch verified by replaying git apply
  on the pre-0219 tree state byte-for-byte. Building now. `waydroid session start` pitfall pinned:
  under `sudo` it dies `Unable to autolaunch a dbus-daemon` -
  run as the uid-1000 user with
  `XDG_RUNTIME_DIR=/run/user/1000
  DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus
  WAYLAND_DISPLAY=wayland-1` + `setsid nohup` (survives ssh
  disconnect). The ADR 0007 C A/B loop stays PAUSED until 0->3.
- **0158 step 3 ROOT CAUSE MOVED INTO CONTAINER libbinder
  (2026-12-23, 0219 + 0018):** the kernel and both host daemons are
  now EXONERATED by on-device traces; the remaining bug is in the
  0015+0016+0017 libbinder reply path. Evidence chain:
  (1) 0219 flashed (`boot_b d5dd7d4a...`, kernel `#185`) - but its
  UserError trace is `pr_info_ratelimited!`, so during Android's
  early boot the camera lines are SUPPRESSED and their absence proves
  nothing. (2) The reliable probe is therefore **restart cameraserver
  after boot**, not reflash: `waydroid shell stop cameraserver`,
  `waydroid shell kill -9 <pid>`, `waydroid shell start cameraserver`
  (all argv words SEPARATE - `waydroid shell "stop cameraserver"` as
  one quoted string makes lxc-attach exec a file named 'stop
  cameraserver' and silently do nothing; this cost one full fake
  'restart' cycle). New cameraserver pid re-runs
  CameraProviderManager::init in ~3 s with a cold printk ratelimit
  window. (3) That run's 0219 trace shows the kernel doing the right
  thing: `translate-in HANDLE 1 from 1684 to 4566` then
  `inserted handle 1 node 8 owner 1685 into proc 4566` - the provider
  node lands in the restarted cameraserver's HOST-domain Process.
  (4) The 0215 write-site trace, captured with
  `echo 0x43 > /sys/module/binder/parameters/debug_mask`
  (UserError|FailedTransaction|ReadWrite ONLY - 0x3ff floods and
  ratelimits itself) while `stdbuf -oL dmesg -wT` follows the ring,
  shows host-sm's reply arriving on **ctx "binder"** as BR_REPLY
  data_size 32/offsets_size 8, and the local SM's replies on
  **ctx "anbox-binder"** - i.e. correct per-domain delivery. (5)
  host-sm journal logs successful getDeclaredInstances +
  `checkService -> TYPE_HANDLE 1` in BOTH runs. (6) Nevertheless the
  restart run dies EARLIER in libbinder: `host getDeclaredInstances
  failed UNEXPECTED_NULL` + `host checkService failed BAD_TYPE`, then
  AOSP falls back to `Waiting for service ... on '/dev/binder'`; the
  boot run got further (`queryHostService ... found host binder`) and
  died in `_NTF` (`no such ref 1` -> `associateClass ''`).
  => the fault is the container libbinder's consumption of an
  already-correct reply: reply-Parcel state (mIsHost), the
  zero-copy `ipcSetDataReference` view, `unflattenBinder`'s
  `ProcessState::self(mIsHost)` handle lookup (its explicit
  `if (proc == nullptr) return BAD_TYPE`), and which domain
  `_NTF` is issued on. 0018 instruments exactly those three choke
  points (IPCThreadState::waitForResponse BR_REPLY dump incl. the
  flat object; Parcel::unflattenBinder HANDLE resolution; BpBinder::
  transact host+_NTF routing) as ALOGW('WaydroidDBG ...'). Built
  with the no-soong recipe into a SEPARATE outdir and deployed to
  the overlay as `b36c47460d2a`; previous good build preserved as
  `/var/lib/waydroid/overlay_rw/system/system/lib64/
  libbinder.so.e0a76d6d.bak`. Patch saved as
  `.../20261214-0158-host-aidl-surface/0018-libbinder-host-reply-
  trace.patch`, ROUNDTRIP-VERIFIED (apply to reconstructed
  pre-0018 sources reproduces the deployed sources exactly;
  `git apply -R` gives the clean final-fix tree - zero WaydroidDBG
  lines must remain). Next: read WaydroidDBG from the current
  debug-libbinder boot, then write the actual 0->3 fix and rebuild
  libbinder WITHOUT 0018. ADR 0007 C A/B loop stays PAUSED until
  the gate reads 3.
- **0216 no-soong libbinder A/B: 0015/0016 EXONERATED for the
  early-boot `vold-failed`; two distinct step-3 blockers pinned
  (2026-12-18):** Runner use: phone. The minimal no-soong recipe
  (`evidence/research/20261214-0158-host-aidl-surface/
  no-soong-build/` - README + `build-libbinder.sh` + `shims/`,
  now committed) rebuilt byte-identical after a workspace wipe:
  0016 `c9deacd1...`, vanilla A13 `62ea3d82...`, +150 ms
  constructor shim `fcf30a37...`. Deployed via the overlay
  upperdir + `systemctl restart waydroid-container` +
  `waydroid session start`. The `/dev/block` tmpfs
  `create=dir` fix (`config_nodes`, backup `config_nodes.0216.bak`)
  is verified: base-whiteout boots reach `Android with user 0 is
  ready` 3/3 (16:19:34/16:22:51/16:29:52). **A/B verdict:** the
  vanilla (no 0015/0016) build fails `reboot,vold-failed` exactly
  like the 0016 build (4/4 sessions) while the base lib never
  logs `Failed to get security ctx for id 0: EOPNOTSUPP`
  (`journalctl -b -k` count 0 vs 9+) - so the patches are
  innocent; the kernel (`thread.rs:1048`, code 2 = `addService`
  to the context manager) rejects OUR build's registration at
  boot, and the +150 ms shim rules out a registration-timing
  race - filed as a kernel follow-up. **Live bind-mount probe**
  (`mount --bind /data/local/keep.so /system/lib64/libbinder.so`
  in the running base session + `kill -9` host pid, since
  `ctl.restart cameraserver` sticks in `stopping` under A13
  graceful-SIGTERM): the 0015 empty-descriptor symptom is GONE -
  `host checkService(ICameraProvider/internal/0)` now gets a real
  host-sm exception `Status(-129, EX_TRANSACTION_FAILED):
  'BAD_TYPE'` (trace: reply `data_size 196 offsets_size 0`, and a
  temporary `unflattenBinder` ALOGD build `ddd05a6d...` printed
  no `unexpected flat type` -> `readObject` null), while
  `waydroid-camera-provider` logged `serve ... -> ok` for every
  BASE-lib session but none of our-lib attempts - the host sm
  does not resolve our request encoding to the registered node.
  New sub-blocker + full matrices in
  `evidence/probes/20261218-0216-no-soong-libbinder-ab-findings.md`.
  The ADR 0007 C A/B kernel loop stays PAUSED until 0->3.
- **0158 step 3 `associateClass ''` ROOT CAUSE pinned by 0015
  static review - fix identified, build blocked on
  `base-patches-33` tree (2026-12-18):** reviewing the 0015
  reference patch against the 0215 v2 captures explains the
  whole signature without the A13 tree: `BpBinder::transact`
  calls `reply->SetIsHost(isHostBinderHandle())` AFTER
  `IPCThreadState::transact()` returns, but A13's `transact()`
  moves the host fd's `BR_REPLY` into the caller's reply Parcel
  via `setReplyData()` DURING the call, and the AIDL stub's
  `_reply` defaults `mIsHost=false` - so
  `queryHostService`'s `hostSm->checkService(name, &out)`
  (kernel path proven good: journal `-> TYPE_HANDLE 1`,
  `BR_REPLY 32/8` `ctx "binder"`) unflattens `out` through
  `ProcessState::self(false)` = the CONTAINER ProcessState ->
  cameraserver gets a **container-domain BpBinder carrying host
  handle 1**, and its `getInterfaceDescriptor` `_NTF` hits
  container-fd handle 1: the `BR_REPLY(0)` at dmesg 128.336640
  carries `ctx "anbox-binder"`, `readString16` logs
  `Reading a NULL string`, BpBinder caches `mDescriptor=''`
  (fast path = the absent fresh `_NTF` in #6),
  `associateClass ''` -> `Number of camera devices: 0`.
  Full trace + proposed 0015 v2 hunks (`reply->SetIsHost`
  BEFORE `transact`, `mIn/mOut.SetIsHost(mIsHost)` in the
  `IPCThreadState` ctor) pinned as an apply-ready git-format
  follow-up `0016-libbinder-set-reply-SetIsHost-before-transact-
  for-host-AIDL.patch` (hunk offsets computed from 0015's
  post-patch numbering, counts verified) + verification plan
  (rebuild libbinder into the Waydroid image, no kernel flash,
  expect `3` under the already-flashed 0215 v2 trace) in
  `evidence/research/20261214-0158-host-aidl-surface/
  20261218-0015-static-review-associateClass-empty-descriptor.md`
  (`1dc2cb9`, `04d4be6`). Lineage verified: the stack lives at
  `waydroid/android_vendor_waydroid:waydroid-patches/
  base-patches-33/frameworks/native/` and our 0015 reference
  copy is byte-identical to upstream. 0015+0016 validated by
  `git apply` on the real base tree
  `LineageOS/android_frameworks_native@lineage-20.0` (shallow
  clone `366f0d22`, 0015 lands at -1/-6 offsets, 0016 applies
  cleanly) - apply step fully de-risked; the only remaining
  owner-side work for 0158 step 3 (0->3) is building patched
  libbinder into the Waydroid system image (no kernel flash),
  then the ADR 0007 C-loop resume.
- **0215 v2 FLASHED: host `ctx` = `"binder"`, `PROBE_STALE`
  pins `bad transaction stack` EINVAL - A13 suspect narrows to
  0015 `mIn` ordering (2026-12-18):** the v2 snapshot
  `20261218-0215v2-ctx-trace/fap-boot_b.img` (sha256 `7e8184ff...`,
  `9359fc74` + 150 patches) is FLASHED + cold-boot re-verified
  (container `STOPPED` -> `waydroid session start` as `phone` ->
  `systemctl restart waydroid-host-sm waydroid-camera-provider`,
  MainPID 3890/3891). Two open questions closed in one
  unfiltered-dmesg capture (`debug_mask=0x3ff`): (1) the host
  binderfs instance's `Context::name` is the literal `"binder"`
  (`host-binderfs-node.service` runs `binderfs-ctl-add
  /dev/host_binderfs/binder-control binder`), so the
  `ctx "binder"` write lines ARE the host-AIDL domain - the
  "host ctx never observed" note was a naming assumption; (2)
  the new `host_probe PROBE_STALE=1` knob (second sync
  `checkService stale.probe/0` whose `BR_REPLY(0)` stays queued
  behind `read()`'s 68-byte dequeue gate - `ATLH_BINDER_TRACE=1`
  shows `bc_write_read: n=4 words=["0x0000720c"]` BR_NOOP-only)
  makes the NEXT `_NTF` fail `got new transaction with bad
  transaction stack` -> `transaction call to 3891:0 failed
  EINVAL, code 1598968902 line thread.rs:1394`, and host-sm's
  `BC_REPLY` for the stale call fails `ENOENT ...
  thread.rs:756` - caller hangs `exit=124`. So the 7.4-rc3 Rust
  driver turns a stale empty `BR_REPLY` into EINVAL+hang, NOT
  A13's `Reading a NULL string`: A13's `mIn` 256 B capacity
  always clears the gate, and the #5 `BR_REPLY(0)` at dmesg
  128.336640 (`ctx "anbox-binder"` = container sm null, 0.53 s
  before `associateClass ''`) points at the 0015 dual-domain
  client state feeding the empty parcel into the shared `mIn`
  - kernel reply framing stays exonerated, next discriminator
  is A13-side per-domain `mIn` ordering. Probe gotchas pinned:
  `bc_write_read` needs its own `enter_looper()`; a 64 B read
  NEVER dequeues work; `PROBE_READ_BUF=256` cannot retroactively
  drain the stale record. Evidence appended to
  `20261217-0213-rust-binder-ondevice-findings.md` (`1a0db15`).
  C A/B loop stays paused per ADR 0007 until 0→3.
- **0215 `BR_REPLY` size trace Image BUILT+STAGED, `#5`
  FLASHED, first capture = `BR_REPLY(0)` shadow; 0215 v2
  (`ctx` tag) BUILT+STAGED - awaiting OWNER flash
  (2026-12-18):** the post-v2 residual pin
  left one open discriminator - the probe fd shows the kernel
  writing `BR_NOOP+BR_NOOP+BR_REPLY(data_size=102)` (76 B frame,
  byte-identical under `PROBE_READ_BUF=256`/`PROBE_ACCEPT_FDS=1`)
  while A13 logged `Reading a NULL string` in the served
  millisecond, which per A13 `getInterfaceDescriptor` disassembly
  (cached `''` + no `E Parcel` on `transact != OK`) + `Parcel.cpp`
  guards requires `mDataSize < 4` on A13's own thread. 7.4-rc3 has
  no success-path `BR_REPLY` log (only FailedTransaction/
  DeadTransaction/UserError `binder_debug!` sites) and slim has
  `CONFIG_TRACING=n` (no `/sys/kernel/tracing`, ftrace
  `trace_return` unavailable), so patch 0215 (`kernels/qcom-sm8650/
  patches/0215-android-binder-readonly-br-reply-size-trace.patch`,
  series now 150) adds one `binder_debug!(ReadWrite, ...)` at the
  single `do_work` write site printing `pid/code/data_size/
  offsets_size/cookie/flags` - read-only, silent until `echo 0x3ff
  > /sys/module/binder/parameters/debug_mask` (0644 knob). Built
  via `atlh waffle-build --mode '' --detach` + `atlh waffle-wait`
  (`kernel` then `images` both exit 0; BUILDINFO `9359fc74 + 150
  patches`, `Image file 33 MiB`, `CONFIG_RUST=y` +
  `CONFIG_ANDROID_BINDER_IPC_RUST=y` confirmed in
  `parts/kernel.config`); snapshot `20261218-0215-br-reply-trace/
  fap-boot_b.img` sha256 `17adfced...` staged + `sha256sum -c` OK
  on BOTH hosts (`~/Develop/fap-build/snapshots/`). Patch
  generated by `/tmp/opencode/0215-edit.py` + `0215-replay.sh`
  (podman `waffle-build` volume, `9359fc74` + 149-patch series
  base, 34-line diff + preamble); gotcha pinned: the replay's
  `-v $P:/patches:ro` bind hit `can't open patch ... Permission
  denied` under SELinux - label ro binds explicitly (`:ro,z`).
  **Owner flashed `#5`; first `debug_mask=0x3ff` capture (host
  pid 4801 = container `cameraserver` - dmesg logs HOST pids,
  not the container-namespace 108/1844 from `lxc-attach`): FIVE
  `BR_REPLY` records on thread 4801:4801 within 2 ms -
  `data_size 0` at 1912.174432, then `32/8` at .175159 (the
  real `checkService`), 4, 4, 8 - no `Thread return work is
  already in use` pr_warn (single-slot `return_work` collision
  ruled out) and the daemons logged exactly ONE `checkService ->
  TYPE_HANDLE 1` + ONE `serve _NTF -> ok` per attempt (no
  double `BC_REPLY`; `serve.rs:446` also guards
  `write_consumed != write_size`).** The empty `BR_REPLY`
  immediately before the real `32/8` is exactly the
  `mDataSize < 4` condition, BUT the task opens BOTH
  `/dev/binder` (container domain - its own servicemanager
  null-reply is an EMPTY parcel, `data_size 0`) and
  `/dev/host_binder`, and v1 tags writes only `pid:tid`, so
  cross-domain interleaving vs a same-fd kernel shadow stays
  ambiguous. **0215 v2 appends `ctx {:?}` = `to.ctx.name`
  (`Context::name`, context.rs:50 = the binderfs device name
  `binder`/`host_binder`)** - build gotchas pinned: `to.debug_id`
  missed (E0609: `debug_id` is on `NodeRefInfo` process.rs:351,
  not `Process`; `Process::ctx` process.rs:447 is the domain)
  and `ctx {}` on a `CString` missed (E0277: no `Display`, use
  `{:?}`). v2 snapshot `20261218-0215v2-ctx-trace/fap-boot_b.img`
  sha256 `7e8184ff...` BUILT (`kernel`+`images` exit 0,
  BUILDINFO `9359fc74 + 150 patches`) + `sha256sum -c` OK on
  BOTH hosts, awaiting the owner flash; then one capture pins
  kernel-double-reply (same ctx) vs 0015-client-state
  (different ctx) before fixing the layer. **Auto-freeze fix
  (recurring `lxc-attach` stalls):** Android's `system_suspend`
  is broken on this image (init: `createProcessGroup(1000,39)
  failed ... Read-only file system`) - when Android sleeps it
  D-Bus-calls the host `id.waydro.ContainerManager.Freeze`
  (`container_manager.py:47` -> `lxc.py`) and nothing wakes a
  headless container; the `waydroid shell/logcat` helpers even
  RE-freeze on exit (`lxc.py:453`->`:507`), so raw `lxc-attach`
  batches stall. Applied `lxc-attach ... svc power stayon true`
  (verified RUNNING >90 s; `waydroid autofreeze` absent in
  1.6.3); stuck batch protocol: `lxc-info` FROZEN ->
  `lxc-unfreeze` -> the pending ssh completes. C A/B loop stays
  paused per ADR 0007 until 0→3.
- **0213 raw-code + `BC_FREE_BUFFER` root cause (0158 step 3) -
  CODE LANDED, 0→3 gate BLOCKED on a kernel bug (2026-12-18):**
  the A13 container-side `Number of camera devices: 0` +
  `descriptor is actually ''` is now fully explained: the
  7.4-rc3 fap **Rust binder drops the requester's pending
  state when `BC_FREE_BUFFER` arrives while the driver's
  *deferred* `BR_INCREFS`/`BR_ACQUIRE` words for a just-
  delivered `BR_REPLY`'s handle are still queued on that
  thread** - the server's next `BC_REPLY` then fails
  `pop_transaction_to_reply` (`current_transaction.take()
  .ok_or(EINVAL)`, thread.rs:373) and the requester gets
  `BR_NOOP + BR_FAILED_REPLY` → `reply->setError(-129)` →
  `E Parcel: Reading a NULL string` → `associateClass
  ''`. Every stock A13 libbinder client frees after every
  reply (`IPCThreadState::freeBuffer`), so this blocks ALL
  host-AIDL use from the container; our daemons/C probes
  never sent `BC_FREE_BUFFER`, which is why they always
  worked. Minimized matrix (`binder-core/examples/
  host_probe.rs`, static musl, run inside the container
  via `lxc-attach ... cat > /tmp/host_probe`, env
  `PROBE_NO_FREE`/`PROBE_NO_REFS`/`PROBE_FREE_LATE`):
  free-after-checkService → FailedReply; no-free → OK;
  no-refs+free → FailedReply (free alone decides);
  free-after-next-read (late) → OK. **Exact mechanism (dmesg
  triple per failing run): the free's `cleanup_object` →
  `Process::update_ref(inc=false)` drives `NodeRef`
  strong_count 1→0 (A13 frees the reply buffer BEFORE its
  `BC_INCREFS/BC_ACQUIRE`), `update()` returns
  `other_count == 0` → `update_ref` retires
  `by_handle[1]`/`by_node[1]` → queued refs log `no such ref
  1` ×2 → next `BC_TRANSACTION` → `got transaction to invalid
  handle 1` (ENOENT) → EINVAL → `push_return_work
  (BR_FAILED_REPLY)` (trace: `Noop + FailedReply`, no
  `TransactionComplete`).** **Kernel patch LANDED:
  `kernels/qcom-sm8650/patches/
  0213-android-binder-keep-handle-on-zero-decref.patch`**
  (`update_ref` keeps the mapping on a zero-count decref —
  node internal refcount drop kept, entry lives until
  process exit; later `BC_INCREFS` revives 0→1) + stale
  `fap.config` `CONFIG_ANDROID`/`ANDROID_BINDERFS` block
  dropped (`470797b`: this tree's Kconfig only has
  `ANDROID_BINDER_IPC_RUST` — the real knobs are
  `waffle.config`'s `RUST=y` + `ANDROID_BINDER_IPC_RUST=y`,
  and the dead symbols failed the full-mode config-check);
  binder is `=y`,
  so the 0→3 sub-gate waits on the owner-side Image flash;
  the 0015 libbinder patch is exonerated. Also landed: A13
  raw `IBinder` codes corrected to `B_PACK_CHARS`
  (`_NTF=0x5F4E5446` - NOT `_INT` - seen live from
  cameraserver, `_PNG/_SPR/_DMP/_CMD` in
  `binder-core/src/lib.rs::aidl` + handled pre-AIDL-token
  in both daemons' dispatch, `serve cookie=… code=… -> ok`
  visibility in `camera-provider/src/main.rs`; A13
  `Parcel::markForBinder` proved a no-op for non-Rpc
  binders - the `_NTF` request is an empty parcel,
  `data_size=0`, verified as a request shape on-device).
  Offline gates green (`cargo fmt/clippy/test`, 44 tests +
  `host_probe` example); deployed `0772e9ad`/`566be98d`
  md5s with both `ATLH_BINDER_TRACE` drop-ins REMOVED
  (`/etc/systemd/system/waydroid-{host-sm,camera-provider}
  .service.d/trace.conf`), cold-boot session-start flow
  and `/dev/video0..18` re-verified. Evidence:
  `evidence/probes/20261217-0213-rust-binder-ondevice-
  findings.md` (sm20 `BC_REPLY`-on-requester-fd artifact,
  field-zeroing matrix, final verdict + kernel code path).
  **Runner use: `oneplus12` (kos hot-swap + `/usr/local/bin`
  overlays only, no flash).** **Kernel patch v2 REQUIRED after
  the first flash (2026-12-18):** v1 (`update_ref` keeps the
  entry) booted (kernel `#3`, `checkService -> TYPE_HANDLE 1`,
  provider `serve _NTF -> ok`) but `associateClass` still saw
  `descriptor ''` — post-flash minimization pinned layer 2:
  the kept entry has `strong_count=0, weak_count=1` and the
  0015 client never sends the reviving `BC_INCREFS`, so
  `NodeRef::clone(strong)` hit `tried to use weak ref as strong
  ref` -> `got transaction to invalid handle 1` (`transaction
  call to 0:0 failed EINVAL, code 1598968902 line
  process.rs:944`); `host_probe` matrix: `PROBE_NO_FREE`/
  `PROBE_FREE_LATE` read the `_NTF` descriptor, free-then-refs
  -> **`EXDEV` (errno 18)**. v2 = one patch (keep + drop the
  `strong_count == 0` clone guard; C binder has no such check).
  `atlh waffle-build --detach` + `atlh waffle-wait`
  (sanctioned watcher; ad-hoc `nohup … &` retries died on
  container DNS flakes with `pgrep` self-match): `config-check`
  ok both modes (after 470797b dropped the stale
  `CONFIG_ANDROID`/`ANDROID_BINDERFS` block), `kernel` +
  `images` exit 0 in `--mode ''` (slim; `atlh` defaults to
  `--full`), BUILDINFO `9359fc74 + 149 patches` → **second
  owner flash needed** → re-run the 0→3 gate; C A/B loop stays
  paused per ADR 0007 until step 3 lands. **Post-v2-flash
  residual pin (2026-12-18, kernel `#4` live):** `checkService
  -> handle=1` + `serve _NTF -> ok` reach A13 but
  `associateClass ''` persists; `host_probe` `PROBE_RAW`
  hex-dumped the exact `BR_NOOP+BR_NOOP+BR_REPLY(4+pad4+tr64)
  =76 B` frame A13's `mIn.read(&tr,64)` parses - `data_size=102`,
  `data_ptr=vm+0`, `offsets_ptr=0`, `readString16Inplace`
  emulation `size=48 avail=98 -> OK` - identical under
  `PROBE_READ_BUF=256` (A13's `mIn` capacity) and
  `PROBE_ACCEPT_FDS=1` (A13's `TF_ACCEPT_FDS`), so the kernel
  reply framing is exonerated on-device; ms-correlated logs
  (`61.872` found ↔ journal `.872948`, `61.873` NULL ↔
  `.873428` served) show A13 got the logged-valid reply. A13's
  `OK`+`readString16 nullptr` combo requires `mDataSize < 4`
  per A13 `Parcel.cpp` guards - the remaining discriminator
  needs libbinder `getInterfaceDescriptor` logging
  (base-patches-33 tree + flash) or kernel `debug_mask=0x3FF`
  (`/sys/module/binder/parameters/debug_mask` is 0644;
  `UserError` bit already on by default, dmesg clean).
  Evidence appended: `evidence/probes/20261217-0213-rust-binder-
  ondevice-findings.md` (final section).
- **0214 session+callback codec (0158 step 4, offline) - CODE
  LANDED (no deploy, no flash): first `ICameraDeviceSession`
  slice + `BpCameraDeviceCallback` framing + uapi
  `flat_binder_object` fix (2026-12-17):** `session.rs`
  `CS_*` codes read off the archived surface (11 methods,
  declaration order) answering the scalar/`CameraMetadata`
  codes (`close`/`flush`/`signalStreamFlush` void,
  `constructDefaultRequestSettings` -> the characteristics
  table, `isReconfigurationRequired` -> `false` as a
  commented D27 deviation) and `Error::Unsupported` for the
  heavy-parcelable codes (`configureStreams`, MQDescriptor
  getters, `processCaptureRequest`, `switchToOffline`);
  `callback.rs` builds the 4 `CC_*` request frames incl. one
  `StreamBuffer` with a `BINDER_TYPE_FD` word; `main()`
  router now maps `101..=103` -> `BnCameraDeviceSession`
  (was the 0212 empty stub). **Wire fix:** uapi
  `flat_binder_object` on 64-bit is 24 B
  (`type`+`flags`+`cookie` u64+`ref_count`+pad) - the
  0210-era draft split the union into `handle` u32 + pad +
  separate `cookie` u64 (32 B); `write_binder`/`read_binder`
  re-keyed to the 24 B form and `write_binder_local`
  (TYPE_BINDER cookie, the robust identity if the 0212
  creation-order assumption fails at 0213) + `write_fd` +
  typed `read_binder_object` added with hermetic tests;
  `append_raw` splices pre-encoded parcelable bodies. 38
  offline tests (11 binder-core + 22 camera-provider + 5
  host-sm), `cargo fmt`/`clippy --workspace --all-targets`
  clean.
- **0213pre Rust-binder boot Image BUILT - POSITIVE (prep): the
  owner-flashed gate image exists on the mini-vm, awaiting
  `just flash` (2026-12-17, no flash by the agent):** `896c536`'s
  `CONFIG_ANDROID`/`ANDROID_BINDERFS` guess was falsified by the
  build's own config-check (`want y, got n` - the waffle-voice
  v7.4-rc3 `drivers/android/Kconfig` has ONLY
  `ANDROID_BINDER_IPC_RUST`; C symbols gone in 7.4-rc), reverted
  as `a579c66` because `build-env/waffle.config:108-110` already
  commits the right symbols (`fap.config` is shared with the
  Fedora tree lacking them); on-device counter-evidence pinned
  (`/proc/filesystems` = `nodev binder` only, `modinfo binder` =
  builtin Anbox, `mount -t binderfs` -> `unknown filesystem`):
  the installed Image predates those lines, so 0209's
  owner-Image blocker stands. Clean worktree `fap-0213` @
  `a579c66` (mini-vm has NO GitHub key - `git bundle` + scp
  pinned; `series:35` referenced an untracked `0056` patch,
  committed `fda672b`); `atlh waffle-build --detach` stages
  `kernel` (`fragment check: ok`) + `dtb` + `initramfs` +
  `images` all exit 0 -> `boot_b/fap-boot_b.img` (sha256
  `90e97bad...`) with `parts/kernel.config` showing
  `CONFIG_ANDROID_BINDER_IPC_RUST=y`; gotchas pinned: unquoted
  `--repo ~/...` expands to the LOCAL home (status=1, no log),
  multi-word `--target` poisons the unquoted log path, `kernel`
  alone is not flashable. Next: owner fastboot + `just flash`
  (boot slot, no erase) -> 0213 probe (`details`:
  `evidence/probes/20261217-0213pre-rust-binder-image-prep-findings.md`).
- **0212 camera-provider serve wiring (0158 step 3) - POSITIVE:
  the deployed `waydroid-camera-provider` now speaks binder -
  `binder-core::serve_node` (same loop, NO
  `BINDER_SET_CONTEXT_MGR`, handle 0 stays with host-sm per
  0209) + `main()` router `target_handle` 0 ->
  `BnCameraProvider`, 1..=3 -> `BnCameraDevice`, sessions
  `100+N` -> empty stub until step 4; no-arg smoke contract
  kept (2026-12-17, boot unchanged, no flash):** md5 chain
  `c2a31852` (provider) / `cec47250` (sm, relinked), smoke
  exit 0 + ids, `/dev/host_binderfs/binder` arg exit 3 =
  the same owner-Image gate on the provider's production
  open path; 29 offline tests (new `serve_claims_and_
  serve_node_does_not` pins the handle-0 claim difference).
  PINNED ASSUMPTION: server-side `target_handle` follows
  creation order (libbinder routes by the
  `flat_binder_object` cookie - the robust key); the 0213
  on-device cross-check must confirm or re-key before
  step 4. Evidence
  `evidence/probes/20261217-0212-provider-serve-node-findings.md`.
- **0211 Rust daemon refresh (0158 steps 2-3 wiring) - POSITIVE:
  `waydroid-host-sm` main() now runs the production `serve()`
  loop over `LinuxBinder::open`, `waydroid-camera-provider`
  gains `BnCameraDevice` (`getCameraCharacteristics` reply
  half); re-deployed via the 0210 path 1, exit 3 gate
  unchanged (2026-12-17, boot unchanged, no flash):** md5
  chain `66c198d8` (new sm) / `126c0ca6` (provider smoke
  path unchanged); 27 offline tests (5 new `BnCameraDevice`:
  characteristics blob reply, `open` -> session handle
  100+N, handle->`CAMERAS[N-1]` routing, torch unsupported/
  -1 per D27). Ops pins: ssh alias is `atl-oneplus12` (bare
  `oneplus12` does not resolve - `HostKeyAlias` is not a
  name); secrets var is `PHONE_SUDO_PASS` (an empty
  `$PHONE_PASS` burned a sudo "Sorry, try again");
  `cargo build --manifest-path` from the repo root ignores
  the workspace `.cargo/config.toml` (config discovery is
  CWD-based) -> build inside the workspace or set
  `RUSTFLAGS="-C linker=rust-lld"`; `/tmp/opencode` gets
  swept - copy+deploy in one step. Evidence
  `evidence/probes/20261217-0211-rust-daemon-refresh-findings.md`.
- **0210 Rust daemon deploy (0158 agent-side path 1) - POSITIVE:
  static aarch64-musl cross-builds of `services/waydroid-aidl/`
  run on the phone's Fedora host via `/usr/local/bin` with no
  image flash; `waydroid-host-sm` exits 3 exactly as 0209
  predicted (2026-12-15, no flash/slot/boot-Image change):**
  `cargo build --release --target aarch64-unknown-linux-musl`
  (`.cargo/config.toml` `linker = "rust-lld"` - the host `cc`
  otherwise fed x86_64 `ld.bfd` the aarch64-only
  `--fix-cortex-a53-843419` flag) -> static stripped 390 KB
  ELFs; `scp` to `/home/phone` (ssh user is `phone`, NOT
  `alaxendol` - first `install` failed `cannot stat` on the
  wrong home path), `sudo install -m 755` to `/usr/local/bin`.
  md5 chain identical workstation->phone (`b0a56387`,
  `126c0ca6`). Smoke: `waydroid-camera-provider` exit 0
  printing the three `device@1.0/internal/0..2` rear ids;
  `waydroid-host-sm` exit 3
  `/dev/host_binderfs/binder: No such file or directory
  (0209: host binderfs domain missing)` - the documented
  owner-Image gate. `/usr/local` is a real writable directory
  on this bootc image (no separate mount/overlay quirk). LXC
  config still at the 0209 final `anbox-binder` line (the
  cancelled background sed predated the committed state).
  Runtime half still gated on the owner-side in-tree-binderfs
  boot Image, then `serve()` (`50dd7ad`, unit-tested) plugs
  into `/dev/host_binderfs/binder` and the pinned AIDL
  method-code/tag assumptions get their on-device cross-check.
  Evidence
  `evidence/probes/20261215-0210-rust-daemon-deploy-findings.md`.
- **0209 host-AIDL mount - POSITIVE (plumbing) + BLOCKED
  (domain separation): container `/dev/host_binder` exists and
  0015 `queryHostService` runs, but the host's Anbox `binder`
  module is ONE global domain so `waydroid-host-sm` cannot own
  a separate handle 0 without an owner-side in-tree-binderfs
  boot Image (2026-12-15, boot 123, config backup
  `config.0209.bak`, no ko/image change):** 0158 ranked step
  1 executed - `lxc.mount.entry = /dev/anbox-binder
  dev/host_binder none bind,rw,create=file 0 0` in
  `/var/lib/waydroid/lxc/waydroid/config`. Two corrections:
  (a) host `/dev/binder -> /dev/binderfs/binder` is a DANGLING
  symlink (the Anbox module's fstype is `binder`, its binderfs
  carries only `anbox-*` nodes; a source `/dev/binder` entry
  makes LXC ABORT with `Failed to mount ... No such file`);
  (b) a second `mount -t binder` succeeds but `BINDER_CTL_ADD`
  (`IOWR(98,1,264)`, `256sII` pack per waydroid
  `drivers.py`) returns EINVAL for every name on it - node
  allocation works ONLY on the primary mount = ONE global
  binder domain, handle 0 owned by the container's own SM.
  Proof: `waydroid status` RUNNING, `ls /dev/host_binder` ->
  exists, logcat `Waydroid: host-AIDL whitelisted:
  ICameraProvider` (PIDs 33/70/119/91), `service check
  .../internal/0` -> `not found`, `dumpsys media.camera` ->
  `Number of camera devices: 0` baseline. CLI pitfalls pinned:
  no `start` action (`session start` needs
  `XDG_RUNTIME_DIR=/run/user/1000 WAYLAND_DISPLAY=wayland-1`;
  default wayland-0 socket absent); `waydroid shell` REQUIRES
  root; `echo pass | sudo -S cmd </dev/null` - the trailing
  redirect kills the password pipe (nest `< /dev/null` inside
  `bash -c`). Verdict: ADR 0007 amended (the 4041 "owner
  host_binder Image" note is REVIVED - in-tree-binderfs boot
  Image needed for the host SM MVP). Agent-side path forward:
  hermetic Rust codec `services/waydroid-aidl/` (new Cargo
  workspace: `binder-core` hand-rolled Parcel/`BC_`/`BR_`/
  `BINDER_WRITE_READ` with `_IO`-formula-derived constants +
  5 passing offline tests, `waydroid-host-sm`/
  `waydroid-camera-provider` stubs, `device@1.0/internal/0..2`
  id table). Evidence
  `evidence/probes/20261215-0209-host-binder-mount-findings.md`.
- **0208 readout - configure-exit RDI setup words BYTE-IDENTICAL
  across CSID0 (PASS)/CSID1/CSID2: static RDI routing/mux axis
  CLOSED, and the C A/B loop PAUSES per ADR 0007 for the 0158
  Rust host-AIDL plan (2026-12-15, run 208, boot 123, series
  148, camss ko `d0ff6197`, lyt808 `f0bf06de`, imx581
  `8283fc41`):** ONE read-only `0208 rdi-setup rdi%u: 500=
  504= 508= 528= en_vc=` echo at the `camss_csid_hw_setup`
  exit (hunk `-576,4/+576,12`, zero offset). Every CSID logs
  the identical two-pass pair `500=0x882b2240 -> 0x082b2240`,
  `504=0`, `508=0x9000`, `528=0`, `en_vc=0x01` - the failing
  CSIDs' static RDI setup is indistinguishable from the
  PASSing CSID0's, so with 0207 (events never fire) the
  differentiator is dynamic (per-stream bit8 EN window,
  CSID1 clock during streaming, or cells written after this
  echo point). Launch-drift note: an ad-hoc verify step
  aborted the PREP chain (`repro-0208.sh` not yet in mini
  `/tmp/opencode`), skipping `git commit`+`waffle-build`; a
  later `waffle-wait` on the never-created status file read
  as "build stopped" - re-running the chain committed
  `694e6ac` + built `1797329703`. Gate (boot 123): ov64b
  `0 -> 2929`/201098240 B PASS, lyt808 `0 -> 37469 ->
  73749`/0 B, imx581 `0 -> 54457 -> 108819`/0 B, imx615
  `0 -> 1 -> 2` + `STREAMON -1`. Evidence
  `evidence/probes/20261215-0208-run208-rdi-setup-identical-findings.md`
  + `20261215-0208-run208-reargate.out`. **Pivot (ADR 0007,
  `docs/decisions/0007-pivot-rust-host-aidl-camera-provider.md`):
  owner ruling "pivot to moving the camera driver to rust now
  ... do the 0158 plan" - next probe 0209 = 0158 ranked step
  1 (bind-mount host `/dev/binder` as `/dev/host_binder` in
  `/var/lib/waydroid/lxc/waydroid/config`, restart, confirm
  `queryHostService` reaches handle 0), then Rust
  `waydroid-host-sm` + `waydroid-camera-provider`.**
- **0207 readout - per-RDI `0xEC` sampled PRE/POST the
  buf_done-ISR clear: CSID1 (lyt808) `0EC=0x00000000` at
  EVERY one of ~35k ISRs while CSID2 (imx581) latches
  `0x00000cc0` (BITS8-11) every ISR - the lyt808 break is
  localized UPSTREAM of the RDI event generators, not
  mask/commit/sensor (2026-12-15, run 207, boot 121,
  series 147, camss ko `f1ebe4e0`, lyt808 `f0bf06de`,
  imx581 `8283fc41`):** TWO read-only `0207 0538-live
  pre/post rdi%u: 538=... 0EC=...` echoes inside the
  per-port isr branch (hunks `-765,4/+765,9` +
  `-769,7/+774,12`, zero offset, no writel). CSID1 `538`
  re-read `0x48000008` pre AND post every ISR (0163's
  `0xEC=0x00e11ff8` was a configure-time value: during
  streaming the RDI0 bank raises ZERO events despite 34607
  global ISRs); CSID2's bank is ALIVE (`0x20711dd0` ->
  `0x00000cc0`, `538=0x08000019` with one `0x08000c19`
  sample) yet raw 0 B. Verdict = LOCALIZATION: not mask
  (0205/0206), not `0x094` commit-latch, not the sensor
  write path (0204) - the RDI routing/mux or RDI clock on
  CSID1 is the next axis. Hunk lessons (3 rejects, 1
  patch): two addition runs separated by context ending
  before a BLANK line rejected by git apply AND GNU patch
  with md5-identical context; the OLD side must be
  CONTIGUOUS (include the blank as a ` ` context line,
  never skip it); two hunks need DISJOINT ordered old
  ranges (hunk1 old 765-770 vs hunk2 start 768 OVERLAP ->
  `patch failed :768`). Gate (boot 121): ov64b `0 -> 2933
  -> 5891`/201098240 B PASS, lyt808 `0 -> 34724 ->
  69331`/0 B, imx581 `0 -> 57688 -> 115124`, imx615 `0 ->
  1 -> 2` + `STREAMON -1`. Evidence
  `evidence/probes/20261215-0207-run207-0538-live-isr-ec-zero-csid1-findings.md`
  + `20261215-0207-run207-reargate.out`. 0208 = read-only
  side-by-side `RDI_CTRL 0x504`/`RDI_CFG0 0x500`/en_vc-DT
  dump per port at configure (CSID1 vs CSID2 diff) before
  the next write axis.
- **0206 A/B - global `buf_done_irq_mask 0x90` write
  `0x3fffffff`: the WRITABLE cell lands (readback
  `0x0fffffff` = bits 31:28 reserved) yet `094=0` at
  configure and CSID1 `538` stays FROZEN `0x48000008` - the
  global buf_done ENABLE-mask axis is CLOSED (2026-12-15,
  run 206, boot 119, series 146, camss ko `9605b90e`,
  lyt808 `f0bf06de`, imx581 `8283fc41`):** ONE
  `writel(0x3fffffff, CSID_BUF_DONE_IRQ_MASK 0x90)` +
  `0206 buf-done-mask(0x90): read 0x... 094=...` echo at
  the configure site, hunk `-535,6/+535,13` anchored at a
  complete-statement boundary (0205 lesson: applied ZERO
  offset first try). Both IRQ enable masks now proven
  non-gating (per-RDI `0xF0` 0205, global `0x90` 0206).
  CSID2 note: `538` MOVES across its stream (`0x8000019` ->
  `0x48000a08`, raw 0) while CSID1 sits at the identical
  `0x48000008` across 0160-0206 - the sharpest open clue.
  Lessons: series file has 2 raw `#` lines (147 physical,
  146 entries) so `head -N` prefixes drift past the last
  entry - `repro-0206.sh` iterates the WHOLE series; an
  ad-hoc `--check` on the dirty stage tree gave a false
  `does not apply` (formal `apply_patches` reset =
  authority); ALWAYS run the swap script (`install` step)
  BEFORE the reboot - the first reboot loaded the old ko.
  Gate (boot 119): ov64b `0 -> 3367 -> 6822`/201098240 B
  PASS, lyt808 `0 -> 43223 -> 84664`/0 B, imx581 `0 ->
  69675 -> 139541`, imx615 `0 -> 1 -> 2` + `STREAMON -1`.
  Evidence
  `evidence/probes/20261215-0206-run206-buf-done-irq-mask-0x90-0x0fffffff-frozen-findings.md`
  + `20261215-0206-run206-reargate.out`. 0207 = read-only
  `debug_camif_1 0x538` sub-field DECODE echo (frozen CSID1
  `0x48000008` vs moving CSID2 `0x8000019`/`0x48000a08`)
  before another blind write.
- **0205 A/B - per-RDI `irq_mask 0xF0` write `0xffffffff`:
  the cell WRITES (readback `0x3fffffff` x6, every CSID both
  configures) but the store stays frozen (`538=0x48000008`,
  `520/524=0`, `0EC=0`) - the per-RDI IRQ ENABLE-mask axis
  is CLOSED by direct readout (2026-12-15, run 205, boot
  117, series 145, camss ko `75d22543`, lyt808 `f0bf06de`,
  imx581 `8283fc41`):** `#define CSID_CSI2_RDIN_IRQ_MASK
  (0xF0+0x10*rdi)` + ONE writel + `0205 rdi-irq-mask(0xF0)`
  echo at the configure site. Reset default `0xF0` =
  `0x3fffffff` (all named bits ALREADY enabled), so
  `0xEC=0x00e11ff8` RUP_DONE pending was never mask-blocked
  - the `0x094/0x07C` BIT13 non-latch is NOT an IRQ-mask
  problem. Hunk saga (7 rebuilds, 3 failure classes): an
  insertion AFTER a multi-line `dev_info`'s last arg line
  SPLIT the call - every `git apply` shape passed but the
  C compiler died at the NEXT statement (`:530 expected )`);
  on a failed compile grep the applied tree for the
  inserted line and read +-10 lines. Hand-edited `@@`
  counts after addition-list edits -> `corrupt patch at
  :20/:35`; counts must be mechanical (old = ctx runs, new
  = old + `grep -c '^+'`). `swap-camss-0205.sh` resolves
  ALL four i2c nodes live (0204 drift fix generalized).
  Gate (boot 117): ov64b `0 -> 3260 -> 7290`/201098240 B
  PASS, lyt808 `0 -> 42377 -> 82036`/0 B, imx581 `0 ->
  69725 -> 139855`, imx615 `0 -> 1 -> 2` + `STREAMON -1`.
  D27 trap re-confirmed: 0203-camss + 0204-lyt808 = 201098240
  B PASS (the combo flagged broken pre-0133/0139). Evidence
  `evidence/probes/20261215-0205-run205-rdi-irq-mask-0f0-03fffffff-frozen-findings.md`
  + `20261215-0205-run205-reargate.out`. 0206 = global
  `buf_done_irq_mask 0x90` write `0x3fffffff` + `094` echo
  (0163 read `0x90=0x004000` BIT14; never written).
- **0204 A/B - read-only lyt808 stream-on framing dump: the
  sensor answers EXACTLY the in-tree mode-table words
  (`0111=0x0003 0112=0x000a 0113=0x000a 0114=0x0002
  0136=0x0013 0137=0x0033`) — the sensor-side write path is
  faithful at the register level at the locked 300745614
  menu; HTS=778/VTS=2562/X_OUT=4915, and 0159 shows the same
  `0136/0137` at `datarate:685700000` (2026-12-15, run 204,
  boot 116, series 144, lyt808 ko `f0bf06de`, camss unchanged
  `e63d9ea2`, no reboot):** 8 `cci_read(CCI_REG8(...))` + one
  `0204 streamon:` label after `MODE_SELECT 0x01`; zero
  writel. Build `1797322592` exit 0 `applied: 0204` = 1; ko
  4-hop `f0bf06de`. Hunk saga (5 rebuilds): a leading context
  run STARTING on a blank line (1384) is rejected by BOTH
  `git apply` and `patch` at byte-identical context
  (`-1384,6`/`-1383,7` FAILED); accepted anchor INSIDE
  statements `usleep_range`(1386)+blank(1387) /
  `return 0;`(1388)+`}`(1389) = `-1386,4/+1386,31` BODY-OK +
  `REPRO-OK` (`repro-0204.sh` replays apply_patches reset
  9359fc748 + series 0001-0203 + check 0204 in a fresh
  container). Two zero sources caught: builder `printf`
  consuming a bare `%04llx` (literal `0x0000` in the
  `08:26:57` line, fixed `%%04llx`) and first-draft
  `CCI_REG16` vs the table's `CCI_REG8` map (fixed pre-
  build). Swap-script adapter drift live-fixed: hardcoded
  `5-001a` silently skipped unbind on a `4-001a` boot
  (rmmod "in use" -> OLD module stayed resident, no label);
  now `D=$(ls /sys/bus/i2c/drivers/lyt808/ | grep -oE
  '[0-9]+-001a')`. Gate (boot 116 continues): lyt808
  `166990 -> 208376` (+41386)/0 B, CSID1 `538=0x48000008`
  frozen; controls ov64b `+11`/201098240 B, imx581 `+1`,
  imx615 `+1` + `STREAMON -1`. Evidence
  `evidence/probes/20261215-0204-run204-lyt808-streamon-regs-faithful-findings.md`
  + `20261215-0204-run204-reargate.out`. 0205 = per-RDI
  `irq_mask 0xF0` (780.h :651-:679 names it; the fork
  defines 0xEC/0xF4/0xF8 but NEVER 0xF0; techpack `csid%d_
  buf_done` :7610) `writel(0xffffffff)` enable-all.
- **0203 A/B - per-RDI `debug_camif_1 0x538` write `0x59`:
  readback NEVER honors the injection (CSID1 `0x48000008` x2,
  CSID2 `0x48000008`/`0x48000a08`; CSID0's `0x59` is its own
  streaming word) - 0x538 is READ-ONLY, the CSID readout-cell
  axis (0x528-0x568 cluster) is CLOSED (2026-12-15, run 203,
  boot 116, series 143, camss ko `e63d9ea2`, lyt808
  `0f035c72`, imx581 `8283fc41`):** one writel + `0203
  camif1(0x538)` echo; hunk-build lessons - anchor 463-469 +
  trailing 470-472 landed INSIDE the following `/* 0193 */`
  comment (exit 2 `invalid type argument of unary '*'` at
  :487; use leading 461-467 ending at `));` + trailing
  468-470 = `-461,10/+461,27`), and a stale local
  `0203-body.patch` (assembled before the fixed container
  re-run) failed APPLY - ALWAYS scp the fresh body back
  first; build `1797318292` `applied: 0203` = 1; camss
  1045272 B `e63d9ea2` 4-hop. **Boot flake streak 113-115:**
  `i2c-qcom-cci ac16000.cci: master 0 queue 0 timeout` ->
  `ov64b failed to find sensor -110` on 3 fast consecutive
  reboots (all rears `Unable to parse link (22)`/0 B); a
  180 s pre-reboot cool-down cleared it (116 clean, ov64b
  `+11`/201098240 B) - cool down after rapid reboots, not a
  regression; `rmmod: Module in use` during re-pin is benign
  (scripts fall back to unbind/rebind, md5s verify). CSID1
  stays FROZEN `0x48000008` while healthy CSIDs evolve ->
  the CAMIF FSM never advances (no complete RDI line); next
  0204 = sensor stream-on side (lyt808 register-list readout
  A/B before writing a sensor word).
  `evidence/probes/20261215-0203-run203-rdi-0538-write-0x59-readonly-findings.md`
  + `20261215-0203-run203-reargate.out`.
- **0202 A/B - per-RDI `0x53C` write `0x4000`: readback `0`
  (W1C-like), `538` FROZEN `0x48000008` on CSID1 both
  configures, but healthy CSID0 `538` EVOLVES `0x40000088 ->
  0x000059` (CSID2 `0x48000008 -> 0x08000019`) - `debug_camif_1`
  is a DYNAMIC readout and CSID1 is the only frozen CSID
  (2026-12-15, run 202, boot 112, series 142, camss ko
  `86891173`, lyt808 `0f035c72`, imx581 `8283fc41`):** one
  writel + `0202 camif-cmd(0x53C)` echo; mechanical hunk build
  (anchor drift 445 -> 446 after the 0200 build: always
  re-grep the post-build tree; `-446,10/+446,25`); build
  `1797317694` `applied: 0202` = 1; camss 1044536 B
  `86891173` 4-hop + reboot 112 + re-pins; store `520/524=0
  568=0`, lyt808 `+39257`/0 B; controls ov64b `+11`/201098240
  B, imx581 `+1`, imx615 `+1`. 0203 = `writel(0x59, 0x538)`
  testing whether the readout cell is writeable at all.
  `evidence/probes/20261215-0202-run202-rdi-053c-0x4000-538-dynamic-findings.md`
  + `20261215-0202-run202-reargate.out`.
- **0200 A/B - global `CSID_CSI2_RX_IRQ_CLEAR 0xA4 = 0x1bfb800`
  (0131 own-mask word) at configure: write PROVEN (`read
  0x01bfb800`, `09C=0` at configure on all CSIDs) yet the
  store bank is STILL unmoved (`538=0x48000008` vs healthy
  `0x000059`) - the stuck global error bits were a symptom,
  not the gate (2026-12-15, run 201, boot 111, series 141,
  camss ko `87f33075`, lyt808 `0f035c72`, imx581
  `8283fc41`):** one writel + `0200 rx-irq-clear(0xA4)`
  readback echoing 09C; hunk mechanically built
  (build-0200-body.sh, `-431,10/+431,24` = 7+3 old/10+14
  new after 3 corrupt-at-:28 count iterations); build
  `1797317259` `applied: 0200` = 1 after a SIXTH rsync-lag
  miss (`1797317210` applied 0 - the series append lived only
  in the failed `cat`-aborted command, mirror 140; re-append
  + amend + rsync 141); camss `87f33075` 4-hop + reboot 111.
  CSID1 census unchanged (`rx=0x1000` x35436). 0x538 is
  780.h :667 `debug_camif_1` (READ-ONLY, no named bitfields
  anywhere in ver2; :679 `debug_halt_status 0x568 = 0` says
  no halt) and `0x53C` = :1273-class cell never written by
  any probe -> 0202 writes `0x4000` (the 0163 `090` buf_done
  mask bit) to RDI0 `0x53C` and watches 538.
  `evidence/probes/20261215-0200-run201-rx-irq-clear-0xa4-store-unmoved-findings.md`
  + `20261215-0201-run201-reargate.out`.
- **0199 A/B - `CSID_TOP_IRQ_MASK 0x80: 0x1 -> 0x2001` (healthy
  CSID0's word) PROVEN x6 + pending `07C=BIT2` cleared at
  configure, yet the store bank is UNMOVED (`520/524=0`,
  `538=0x48000008`, `568=0`) - the top-bank IRQ state was NOT
  the store blocker; CSID1 global status census = `rx=0x1000`
  x38704 (never healthy `0x00400077`) (2026-12-15, run 199,
  boot 110, series 140, camss ko `2f21c52d`, lyt808
  `0f035c72`, imx581 `8283fc41`):** one writel + `0199
  top-irq-mask(0x80)` readback at the 0174/0190 site; the
  patch-BUILD workflow changed (6 failed attempts: missing
  `diff --git/---/+++` header, context lines missing the
  leading space before tabs, and default `-C3` fuzz rejecting
  a hunk with ZERO trailing context while `-C1/-C2` masked it)
  -> `build-0199-body.sh` in-container extracts context
  mechanically from the post-series tree + 3 trailing lines
  (`@@ -420,9 +420,21 @@`) = BODY-OK/APPLY-OK; build
  `1797316538` `applied: 0199` = 1; camss 1043032 B
  `2f21c52d` 4-hop + reboot 110 + ko re-pins. Mechanism
  confirmed (ISR now writes `0A4=0x001000`) but 0 bytes.
  0200 = global `CSID_CSI2_RX_IRQ_CLEAR 0xA4` (780.h :1181,
  W1C, 0148 tried `0xFFFFFFF` at ENABLE) written the 0131
  own-mask `0x1bfb800` at CONFIGURE.
  `evidence/probes/20261215-0199-run199-top-irq-mask-0x2001-store-unmoved-findings.md`
  + `20261215-0199-run199-reargate.out`.
- **0197 A/B - CSIPHY2 `settle0c 0x2e -> 0x35` at the 0159 symbol
  word: readback PROVEN, CSID2 STILL SILENT (1 status ISR) -
  imx581's silence is upstream of CSID RX, not PHY timing; the
  same boot's 0163 top-bank dump exposes the NEXT named
  WRITABLE differential: healthy CSID0/CSID2 `top_irq_mask
  0x80=0x2001` vs broken CSID1 at the 0154 STOP word `0x1`
  (pending `07C=BIT2` masked, :627 ISR clear never runs)
  (2026-12-15, run 198, boot 109, series 139, camss ko
  `62d56ebf`, imx581 `8283fc41`, lyt808 `0f035c72`):** ONE
  constant at :1947 (`id==2 ? 0x2e -> 0x35`); patch-format
  lessons: printf hunks need the `diff --git/---/+++` header,
  a leading SPACE on EVERY context line (space+tab, `corrupt
  at :36`), exact counts (4,4 after 5,5 `corrupt at :41`);
  APPLY-OK; build `1797315606` `applied: 0197` = 1; camss
  `62d56ebf` 4-hop + reboot; post-boot re-pin both sensor kos.
  Journal `CSIPHY2 enable cphy-rate: ... settle0c=0x35` +
  `link_freq=1290728070` yet `csid2 irq 0 -> 1` (total 1 ISR,
  `rx=0 en_vc=1`); controls ov64b `+11`/201098240 B, lyt808
  `+41992`/0 B, imx615 `+1`. 0199 = `writel(0x2001,
  CSID_TOP_IRQ_MASK)` at the 0174/0190 configure site
  (mechanical hunk build: extract context from the post-series
  tree + 3 trailing context lines for default `-C3` fuzz -
  `-C1/-C2` had masked the missing trailing context).
  `evidence/probes/20261215-0197-run198-cphy2-settle-0x35-csid2-still-silent-findings.md`
  + `20261215-0198-run198-reargate.out`.
- **0194 A/B - THE `0159 datarate/2.28` TRANSFORM DOES NOT REVIVE
  CSID2: imx581 menu `1290728070` written + proven on the wire
  (`CSIPHY2 enable settle: link_freq=1290728070`) yet CSID2 stays
  SILENT (`csid2 irq 1 -> 2`, total 2 ISRs) - imx581's blocker is
  NOT the 0186-style rate guard (2942860000 was already in the old
  band); the next CSIPHY differential is the `0x2e` settle word
  (2026-12-15, run 196, boot 108, series 138, imx581 ko
  `8283fc41`, camss `129c503c`, lyt808 `0f035c72`):**
  `0194-*.patch` added `IMX581_LINK_FREQ_VENDOR 1290728070` for
  the intmenu (`:116`) while `IMX581_LINK_FREQ 1422400000` keeps
  the `:850` DT compare (lyt808 two-define pattern); APPLY-OK
  after header-count fixes (`+58,4`/`+116,3`), series 138 rsynced
  first, build `1797315276` `applied: 0194` = 1, imx581 43784 B
  `8283fc41` 4-hop + `swap-imx581-0194.sh` HOT-SWAP (no reboot;
  sed rename needed `imx581-0187.ko -> imx581-0194.ko` + `5-001a
  -> 4-001a` fixes). Journal: probe `id 0x0581`, `CSID2 0131
  RX_IRQ_MASK wrote 0x01bfb800`, `CSIPHY2 enable settle
  link_freq=1290728070` + `enable cphy-rate ... settle0c=0x2e`,
  CSID2 total 2 ISRs (no `rx=0x1000` stream at all). Controls
  ov64b `11 -> 22`/201098240 B, lyt808 `40734 -> 81000`/0 B,
  imx615 `1 -> 2`. 0197 queued: PHY2 settle `0x2e -> 0x35` (the
  0191-proven/CSIPHY0 word) at the locked `1290728070`.
  `evidence/probes/20261215-0194-run196-imx581-1290728070-csid2-silent-findings.md`
  + `20261215-0196-run196-reargate.out`.
- **0193 A/B - NAMED 780 PER-RDI CELLS NOW EXHAUSTED BOTH WAYS
  (WRITE + READ): `0x50C/0x518/0x51C=0`, `0x530/0x534=1` are
  IDENTICAL on healthy CSID0 (+11/201098240 B) and broken CSID1/2;
  `0214=0x20` baseline restored; clean-RX counts (10+4 vs 0+1 at
  the SAME words across boots) are a NOISY metric - the store
  layer's `520/524=0`/`538=0x48000008`/`568=0` invariant is the
  real signal (2026-12-15, run 195, boot 108, series 137, camss
  ko `129c503c`, lyt808 ko `0f035c72`):** `0193-*.patch` = 0192
  revert (`0214 0x09 -> 0x20` at :1789) + READ-ONLY labels for the
  5 never-read named cells (780.h :656/:659-:660/:665-:666).
  Patch-count drift caught pre-build (`+423,21 -> ,23 -> ,22` via
  an awk hunk-line map; corrupt-at-:61 twice); fifth rsync-lag
  miss (build `1797314491` `applied: 0193` = 0 - the repo mirror
  kept the pre-sed copy; re-rsync -> `1797314529` = 1); camss
  `129c503c` 4-hop + reboot. Boot 107 flake: `ov64b` ABSENT from
  the media graph (probe-order drift) -> gate's hardcoded
  `6-0010` link string `Unable to parse link (22/1)` + camss
  configure never ran (0 x `0190` labels) - NOT a 0193 regression;
  reboot 108 restored the normal graph and gate (`+11`/201098240
  B). Readback: `CSID[012] 0193 untried rdi0: 50C=0x000000
  518=0x000000 51C=0x000000 530=0x000001 534=0x000001` x6 -
  healthy/broken IDENTICAL, and `0214=0x20 settle0c=0x35` proven;
  lyt808 `+40734`/0 B with 0+1 clean words (vs 10+4 at 0191 with
  the SAME words: cross-boot noise, so treat clean-count as
  sampled, the store counters as invariant). All named 780
  per-RDI cells (write AND read) now at/matching vendor values -
  the store block (`538=0x48000008` vs healthy `0x000059`, no
  named bit decodes in ver2 headers) needs a NEW axis. 0194 =
  port the proven lyt808 rate transform to imx581: add
  `IMX581_LINK_FREQ_VENDOR 1290728070` (0159 datarate
  2942860000/2.28, inside the 0186 guard band) on the menu while
  `IMX581_LINK_FREQ 1422400000` keeps the `:850` DT compare;
  imx581.ko hot-swaps live (no reboot).
  `evidence/probes/20261215-0193-run195-revert-0214-untried-rdi-read-only-findings.md`
  + `20261215-0195-run195-reargate.out`.
- **0192 A/B - `0214 0x20 -> 0x9` (match both passing controls)
  COLLAPSES the clean-RX baseline (0+1 vs 10+4): the 0159
  `hwreg.h :533` row word `0x20` is the LOCKED PHY1 lane word at
  the true rate; best baseline = 300745614 + `0214=0x20` +
  `settle0c=0x35` (2026-12-15, run 194, boot 106, series 136,
  camss ko `dd998b97`, lyt808 ko `0f035c72`):** `0192-*.patch`
  changed ONE constant at `:1789`; APPLY-OK pre-commit, series 136
  rsynced FIRST, build `1797314078` `applied: 0192` = 1, camss
  1041224 B `dd998b97` 4-hop + reboot (boot 106, `06:56:02`),
  lyt808 re-pin. Proof `CSIPHY1 enable cphy-rate: ... 0214=0x9
  settle0c=0x35`; 41089 ISRs with **0 x `rx=0x00400077` + 1 x
  `0x00000000`** - mirroring the 0190 `0x8a` dip: at 300745614 the
  0159-named `0x20` is the good RX word and 0x9 degrades framing.
  `buf_done=0`/CAMIF `520/524=0`/`538=0x48000008` in EVERY word
  combo: the RDI store/CAMIF layer stays the sole rear blocker.
  Controls ov64b `0 -> 11`/201098240 B, imx581/imx615 `0 -> 1`.
  `evidence/probes/20261215-0192-run194-0214-0x9-rx-collapse-findings.md`
  + `20261215-0194-run194-reargate.out`. 0193 queued: revert to
  `0x20` + READ-ONLY labels for the last never-read named cells
  (`multi_vcdt_cfg0 0x50C`, `err_recovery_cfg1/2 0x518/0x51C`,
  `epoch0/1_subsample_ptrn 0x530/0x534`).
- **0191 A/B - SETTLE AXIS LOCKED AT THE PASSING CONTROL'S WORD:
  CSIPHY1 `0x020C 0x8a -> 0x35` reproduces the BEST-EVER clean-RX
  baseline (10 x `0x00400077` + 4 x `0x00000000`, = 0187) yet still
  0 frames; the readback exposes the LAST un-attributed per-PHY
  differential `0214=0x20` (PHY1) vs `0x9` (both passing controls)
  (2026-12-15, run 193, boot 105, series 135, camss ko
  `d259e531`, lyt808 ko `0f035c72`):** `0191-*.patch` changed ONE
  constant at the 0184-proven live site `:1946` (`id==1 ? 0x8a` ->
  `0x35`, the `<=1200M` bucket + CSIPHY0's own word); 0190's 0+1
  dip at the same locked word = 0x8a (138 ticks) being marginal at
  300.7 Msym/s. Patch-draft pitfalls caught pre-build: `@@ ,6` vs
  5-line body (corrupt at :46), `csidphy` typo, and an `nl -ba |
  sed` range DISPLAY indentation shift (real file = 2 tabs; verify
  via `git apply -v` search block + direct `sed|cat -A`, not the
  nl pipeline). Fourth rsync-lag variant: fix committed locally but
  the mini repo mirror kept the pre-fix copy -> build `1797306761`
  exit 1 `applied: 0191` = 0; re-rsync + `1797306780` = 1; camss
  `d259e531` 4-hop + reboot (boot 105) + lyt808 re-pin. Proof
  `CSIPHY1 enable cphy-rate: ... settle0c=0x35`; lyt808 `+42073`/0
  B, 10+4 clean words (best reproduction), `buf_done=0`/CAMIF
  `520/524=0`/`538=0x48000008`. Controls ov64b `0 -> 11`/
  201098240 B, imx581/imx615 `0 -> 1`. `0x35` = new locked PHY1
  word; 0192 = ONE constant `0214 0x20 -> 0x9` at `:1789` (0183's
  0159-BW-row pick under the old rate; match both controls).
  `evidence/probes/20261215-0191-run193-settle-0x35-clean-baseline-locked-findings.md`
  + `20261215-0193-run193-reargate.out`.
- **0190 A/B - NAMED-CELL EXHAUSTION EXTENDED TO THE STORE BANK:
  `err_recovery_cfg0 0x514=0x9` (vendor overflow ctrl) read back on
  all 3 CSIDs, still 0 frames; the remaining un-attributed delta is
  the CSIPHY settle cell at the locked word (2026-12-15, run 192,
  boot 104, series 134, camss ko `b85506e4`, lyt808 ko `0f035c72`
  restored at 300745614):** `3657549` added ONE `writel(0x9,
  0x514+0x100*rdi)` at the 0174 site (780.h :658 + :631-:632
  `overflow_ctrl_en=1|mode=0x8`, ver2.c :4096-:4098 writes it on
  EVERY RDI path; fork never touched 0x514). Patch-draft pitfall:
  first version `corrupt patch at :60` (hunk counts) - re-anchored
  from `nl -ba` (no blank between :408/:409). Third rsync-lag miss
  (`1797306076` `applied: 0190` = 0; re-rsync -> `1797306139` = 1);
  camss 1041208 B `b85506e4` 4-hop + reboot (boot 104), lyt808
  re-pinned to the 0187 ko `0f035c72` (no rebuild). Readback proof
  `0190 err-recovery-cfg0(0x514): read 0x00000009` x6; lyt808
  `+40297`/0 B with only 1 x `rx=0x00000000`, **0 x `0x00400077`**
  (0187: 10+4) - the write did not improve framing. Controls ov64b
  `0 -> 11`/201098240 B, imx581/imx615 `0 -> 1`. All named 780
  per-RDI WRITE cells now at vendor words (CFG0/CFG1/EPOCH/
  camif_frame/frm_drop/subsample/debug_clr/err_recovery). Clean-
  sample counts moving 10+4 -> 0+1 at the SAME word exposes
  marginal settle timing: 0191 = write the label-derived `0x3f` (or
  bucket `0x35`) to legacy `0x020C` for CSIPHY1 at 300745614
  instead of 0184's `0x8a`.
  `evidence/probes/20261215-0190-run192-err-recovery-0514-0x9-neg-findings.md`
  + `20261215-0192-run192-reargate.out`.
- **0189 A/B - CLEAN-RX PEAK IS A NARROW SPIKE AT EXACTLY
  300745614 = 685700000/2.28: rate-response curve CLOSED with 4
  samples; 300745614 ko restored as the locked baseline for the
  RDI-store probes (2026-12-15, run 191, boot 103, series 133,
  lyt808 ko `c8107751` tested, `0f035c72` live):** `0189-*.patch`
  set menu idx 1 to the named round `350000000` (fork `<=1200M ->
  0x35` bucket + 0159 `data_rate_settings_2_3_0` 350Msps row);
  APPLY-OK pre-commit, series 133 rsynced FIRST, build `1797305558`
  exit 0 `applied: 0189` = 1, hot-swap + 4-hop md5. Label
  `link_freq=350000000` + `+38748`/0 B; ~38748 ISRs: 33731 x
  `0x1000` but **0 x `0x00400077`, 1 x `0x00000000`** - 350M (16%
  above) already kills the clean words. Curve: 300745614 = 10+4
  (0187) / 350000000 = 0+1 (0189) / 685700000 = 0+0 (0186) /
  1058245614 = 0+1 (0188): the sensor's real symbol rate for
  `mode_4096x3072_regs` is ~300.7 Msym/s (0159 datarate / 2.28
  EXACTLY), ruling out round 350M and DT 2412800000. `buf_done=0`/
  CAMIF `520/524=0` at the locked word => the RDI store layer is
  the ONLY remaining rear blocker on a framed link. Controls ov64b
  `44 -> 55`/201098240 B, imx581/imx615 `4 -> 5`. Baseline re-swap
  to `lyt808-0187.ko` `0f035c72` (no rebuild; `sed f > f`
  self-truncation pitfall cost one botched swap - write to /tmp
  then mv).
  `evidence/probes/20261215-0189-run191-lyt808-350000000-clean-spike-at-300745614-findings.md`
  + `20261215-0191-run191-reargate.out`. Next: single-variable RDI
  store cells on the clean-framing CSID1 (0x508-adjacent, legacy
  0x020C settle 0x3f vs 0184's 0x8a at this word).
- **0188 A/B - NEG WITH A RATE-RESPONSE PEAK: clean-RX samples peak
  at 300745614 (10 x rx=0x00400077), vanish at 1058245614 (0 x) -
  the sensor's real wire rate is ~300 Msym/s, contradicting the
  4096x3072@30 bandwidth math (2026-12-15, run 190, boot 103,
  series 132, lyt808 ko `2bbf8eda`, camss unchanged `94904bc9`):**
  `0188-*.patch` set menu idx 1 to DT `2412800000/2.28 =
  1058245614` (7.24 Gb/s, the ov64b-consistent derivation); APPLY-OK
  pre-commit, series rsynced FIRST (132 both sides - avoiding the
  0187 rsync-lag miss), build `1797305054` exit 0 `applied: 0188` =
  1, hot-swap `ff0c9be0` no reboot, 4-hop md5. Label
  `link_freq=1058245614` + `+39613`/0 B; 39204 ISRs: 35101 x
  `0x1000`, but **0 x `0x00400077`, 1 x `0x00000000`** vs 10 x + 4 x
  at 300745614 and 0 x at 685700000 (0186) - the clean-RX response
  has an INTERIOR MAXIMUM near 300 Msym/s for the reg list this
  driver drives, so the sensor's actual lane rate is ~300 Msym/s
  (the `pclk 2189761920` comment is a target, not the achieved wire
  rate). `buf_done=0` at both under-rate and over-rate words.
  Controls ov64b `33 -> 44`/201098240 B, imx581/imx615 `3 -> 4`.
  `evidence/probes/20261215-0188-run190-lyt808-1058245614-clean-peak-lost-findings.md`
  + `20261215-0190-run190-reargate.out`. Next: keep 300745614 (the
  locked word) and attack the RDI store cells on a clean-framing
  CSID1 (0x508 neighbors, 0x514/0x518 subsample-style, 0x020C
  settle), or compute the sensor's true PLL bit-rate from the OEM
  `mode_4096x3072_regs` cells.
- **0187 A/B - FIRST ERROR-FREE RX WORDS ON A REAR CSID AT SYMBOL
  RATE 300745614, STILL 0 FRAMES; BANDWIDTH MATH POINTS TO
  1058245614 (2026-12-15, run 189, boot 103, series 131, lyt808 ko
  `0f035c72`, camss unchanged `94904bc9`):** `c500f20` set lyt808
  menu idx 1 to `685700000/2.28 = 300745614` (C-PHY 2.28 bits/symbol;
  control proof: passing `OV64B_LINK_FREQ 1050000000 ~= 0159
  datarate 2400000000/2.28 = 1052631579` - the fork's link_freq
  semantic IS symbol rate). Series-rsync gate caught the first build
  (`1797304444` `applied: 0187` = 0, mini mirror lag); `rsync` +
  `1797304560` exit 0 `applied: 0187` = 1; sensor-ko hot-swap
  (unbind 5-001a, no reboot, `swap-lyt808-0187.sh` `52f60171`), 4-hop
  md5 to `/lib/modules`. Write-path label `CSIPHY1 enable settle:
  link_freq=300745614` + lyt808 `+40004`/0 B. **NEW: 78411 ISRs
  decompose to 10 x `rx=0x00400077` (DL0-2 SOT+EOT + WARNING_ECC,
  zero in-mask error bits - the healthy-ov64b word family) + 4 x
  `rx=0x00000000`** beside 36005 x `0x1000` (BIT12 SOT err) - the
  SOT flood is no longer 100%, wire speed in the right ballpark;
  `buf_done=0`/`rdi0-status=0`/CAMIF `520/524=0` persist. Controls
  ov64b `22 -> 33`/201098240 B, imx581/imx615 `2 -> 3`. Re-analysis:
  the fork's `mode_4096x3072_regs` @30fps RAW10 needs >=1102
  Msym/s, so 300745614 (2.06 Gb/s) is UNDER the payload rate -
  no frame can ever end. 0188 = DT word/2.28 = `1058245614`
  (7.24 Gb/s, guard-passing, same derivation as the PASSING ov64b).
  `evidence/probes/20261215-0189-run189-lyt808-300745614-symbol-clean-rx-findings.md`
  + `20261215-0189-run189-reargate.out`.
- **0186 A/B - NEG FOR FRAMES, RATE LAYER NOW FULLY MIRRORED AT THE EXACT
  0159 WORD; RDI STORE PATH = SOLE REMAINING REAR BLOCKER (2026-12-15,
  run 188, boot 103, series 130, camss `94904bc9`, lyt808 `224ae288`):**
  `cda6cc6` lowered the silent C-PHY band-guard floor
  (`csiphy_stream_on_legacy :455`, 0069 lineage) `700000000 -> 300000000`
  (upper 1.5G + 1.8G-2.5G band untouched) and set lyt808 menu idx 1 back
  to the exact 0159-named `685700000` (0185 v1's word, now guard-passing).
  Build `1797302962` exit 0 `applied: 0186` = 1; both kos 4-hop md5
  chained, camss swap + agent-side reboot (boot 103), post-boot md5
  re-verified. Write-path proof `CSIPHY1 enable settle:
  link_freq=685700000` (03:52:21) + reproducible lyt808 RX-live
  (`0 -> 18980`, `18980 -> 38407`, 18981 ISRs `top=0x4 rx=0x1000`,
  identical to 0185 v2). Controls: ov64b `11 -> 22`/201098240 B (1050e6
  inside both bands - pre-registered control logic held), imx581/imx615
  `1 -> 2`. The failing layer is now ISOLATED to the CSID RDI store
  path: RX decodes (0x9C BIT12 inside rx-mask) but `buf_done=0`,
  `rdi0-status=0`, CAMIF `520/524=0` - the 0163/0164 frame-end stall
  with a streaming-but-0-byte CSID1 baseline.
  `evidence/probes/20261215-0186-run188-guard-floor-685700000-rx-live-findings.md`
  + `20261215-0186-run188-reargate.out`. Next single-variable candidates:
  RDI store cells on a live RX (`0x508` cntr-arm neighbor, 0x514/0x518
  subsample-style per custom_csid480 0x314/0x318), legacy `0x020C`
  settle `0x3f` at the v1 word, or imx581 menu `2400000000` (already
  inside the 1.8G-2.5G band, no camss change needed).**
- **0185 A/B - FIRST POSITIVE MOVEMENT ON A REAR: lyt808 CSID1 goes RX-live
  (+22722 irqs) after mirroring the driver-menu rate past the fork's silent
  C-PHY guard band (2026-12-15, run 187, boot 102, series 129,
  lyt808.ko `87d2c62b`, camss `f29898bf` untouched):**
  Forensics corrected the 0111 premise: the `link_freq=` labels trace to the
  sensor drivers' own `V4L2_CID_LINK_FREQ` int-menu constants (`lyt808.c :59`
  `2412800000` etc., read via `camss.c :4561 v4l2_get_link_freq`) - NOT a DT
  cell (the DT `link-frequencies` cell only gates probe, `check_hwcfg
  :1508-1513`), so the mirror point is agent-side in the sensor ko.
  v1 (`4b3843c`, menu idx1 = 0159-named `685700000`) returned a NEW
  signature: `VIDIOC STREAMON -1 (Invalid argument)` with NO dev_err and NO
  `enable settle:` label - root cause `csiphy_stream_on_legacy :454-457`
  (0069 lineage) SILENTLY rejects C-PHY link_freq outside `(700M,1.5G]` or
  `(1.8G,2.5G]`; the vendor's named 350Msps-row word sits BELOW that
  fork-invented floor (`20261215-0185v1-…-guard-einval-findings.md`).
  v2 (`a14e483`, rename to guard-passing `705000000`, both modes'
  `link_freq_idx = 1`, `LYT808_LINK_FREQ` kept for the hwcfg DT compare):
  build `1797302298` exit 0 `applied: 0185` = 1, 4-hop ko md5 chain,
  sensor-ko hot-swap works without reboot (`swap-lyt808-0185.sh cf1697f5`,
  unbind+rmmod+modprobe - unlike camss, sensor kos are rmmod-able).
  Result: `CSIPHY1 enable settle: link_freq=705000000` write-path proof,
  **lyt808 csid1 delta 22722** (vs `+1` on every run 0160-0184) with
  `top=0x4 rx=0x1000` (0x9C BIT12, inside `rx-mask=0x01bfb800`; healthy
  ov64b's `0x400077` never asserts an in-mask bit) - the C-PHY link now
  trains and RX decodes, but `buf_done=0`, `rdi0-status=0`, CAMIF
  `520/524=0` bytes: the RDI store layer remains the 0163/0164 stall,
  now downstream of a live RX. Control `+11`/201098240 B, imx581/imx615
  `+1` (drivers untouched).
  `evidence/probes/20261215-0185v2-run187-lyt808-link-freq-705000000-rx-live-findings.md`
  + `-rx-live.out`. **Next (0186): relax the `:455-457` guard floor in
  qcom-camss.ko + mirror the exact 0159-named 685700000; then attack the
  RDI store layer with a streaming-but-0-byte CSID1 as the new baseline.**
- **0184 A/B - CONCLUSIVE NEG WITH CELL-LEVEL WRITE PROOF; 0179/0180 settle
  closure REOPENED then RESTORED with proof (2026-12-15, run 186, boot 102,
  series 128, ko `f29898bf`/`d02e5fed7258`):
  the forensic re-read found 0179 (`1064856`)/0180 (`a7afc1e`) per-PHY
  `settle_cnt` overrides at `csiphy_lanes_enable :1918` were DEAD ON ARRIVAL
  for C-PHY - the `if (c->is_cphy)` re-derivation at :1931-1937 overwrites
  settle_cnt with the bucket word (0x35/0x22/0x2e) AFTER the override and
  BEFORE `0x020C` is written (val = settle_cnt :1775, call :2185); boot-101
  `enabled: settle_cnt= 53/34/46` labels prove it on every healthy boot
  (same confounder class as 0178 wrong-file). 0184 wrote the 0159 BW-walk
  named words (data_rate_settings_2_3_0, cam_csiphy_2_3_0_hwreg.h: 350Msps
  0x8A lyt808, 1p2Gsps 0x35 ov64b, 1p5Gsps 0x2e imx581) AT THE LIVE SITE
  (`31944a2`, hunk `@@ -1928,13 +1928,24 @@` APPLY-OK). Readback gate PASSED:
  `CSIPHY1 enabled: settle_cnt=138` + `enable cphy-rate: settle0c=0x8a`
  (24 post-write samples) - the override reached the cell this time.
  Result: lyt808/imx581 stay `+1`/0 B, control `+11`/201098240 B, reargate
  `21a7d2265302f295b51654b268b1d991` byte-identical to the healthy family.
  The named C-PHY settle axis is now closed WITH cell proof (0179/0180
  conclusions stand, but their evidence was confounded). Build notes: first
  launch `1797300643` VOID (rsync-mirror pitfall again, `applied: 0184` = 0,
  exit 0 - always re-rsync before waffle-build); `1797300749` exit 0
  `applied: 0184` = 1; ko from pinned `out-waffle-full` artifact; the
  in-place swap's `modprobe` is a no-op on a loaded module (run-24 no-rmmod
  rule), so the new ko required an agent-side reboot (boot 102) - the
  pre-reboot label readback (`settle_cnt=34`, not 138) caught it.
  `evidence/probes/20261215-0184-run186-cphy-settle-0x8a-findings.md`
  + `-run186-cphy-settle-0x8a.out`. Next agent-side candidate unchanged:
  fork rear `drivers/media/i2c` `pixel_rate` mode menus (0184-b lineage,
  feed `camss_get_link_freq` :150) re-derived from 0159 named datarates,
  else owner-gated 0111 DT mirror.**
- **0183 A/B - CONCLUSIVE NEG, NAMED 3ph C-PHY CELL MAP NOW EXHAUSTED
  (2026-12-14, run 182, boot 101, series 127, ko `4bd005e7`/`2893bcc23dea`):
  the cell-by-cell diff named `0214` as the only C-PHY cell never written
  with its vendor value on a rear (0159 rows: `0x20` PHY1/`0x09` PHY0/2,
  hwreg.h :533/:909/:956); 0183 wrote them at the live rate_regs loop -
  readback `0214=0x9/0x20/0x9` (`7160f76f`), rears +1/0 B, control
  `+11`/201098240 B with reargate `7b0aa69b` byte-identical to the
  0178/0180 healthy captures. **Named-cell exhaustion complete on BOTH
  sides of the C-PHY link on a healthy live path: CSID map (0160-0177) +
  settle x3 (0179/0180) + rate cells (fork buckets + vendor drate, 0181)
  + lane 0214 (0183). No agent-side named register axis remains; the
  remaining delta points at the DT inputs themselves (0111 link-freq/
  settle mirror, owner boot-Image flash) or outside camss (Waydroid
  host-AIDL, owner host_binder Image).**
  `evidence/probes/20261214-0183-run182-perphy-0214-lane-findings.md`
- **0182 heal - CONTROL RE-HEALED, VERBATIM REVERT PROVEN BY ko md5 IDENTITY
  (2026-12-14, run 178, boot 100, series 126, ko `e8455d70`/`8650d62ab040`):
  0182 deletes 0181's keyed rate_regs block verbatim; the rebuilt ko md5 came
  back byte-identical to 0180's `e8455d70` (boot sha `8650d62ab040`) - the
  strongest revert gate (md5 identity proves the source tree was restored
  bit-for-bit). reargate `0584d47a`: ov64b `+11`/201098240 B (start irq 0,
  healthy family), rears back to `+1`/0 B baseline; 0181's irq-flood
  regression fully undone and the reference gate is valid again.
  `evidence/probes/20261214-0182-run178-revert-heal-findings.md`
- **0181 A/B - NEG + CONTROL REGRESSION: vendor drate C-PHY cells break ov64b
  under the fork's DT link_freq mirror (2026-12-14, run 174, boot 99, series
  125, ko `1b8deeaf`/`1a7d5bf543a0`): the 0159 BW-walk-selected
  `data_rate_settings_2_3_0` rows (lyt808 `datarate_230_350Msps`, ov64b
  `_1p2Gsps`, imx581 `_1p5Gsps`) landed live on the 3ph rate_regs write
  (readback `026c=0x1c 0278=0x3c 028c=0x42 0294=0x4` PHY0/2, `0x08/0x01/0x0a`
  PHY1, `92ccd01f`): rears still +1/0 B AND the ov64b control REGRESSED to an
  irq flood with ZERO payload (`+257`/`+243`, raw 0 B, reargate `2168ce95`) -
  the higher-symbol-rate tuning words are incompatible with the fork's DT
  link_freq mirror (PHY0 1050 MHz). Strongest agent-side evidence yet for the
  0111 owner-gated DT link-freq axis. 0182 = REVERT 0181 to re-heal the
  control before any further rear probe.
  `evidence/probes/20261214-0181-run174-vendor-drate-cphy-findings.md`
- **0180 A/B - CONCLUSIVE NEG, PER-PHY settle CLOSED WITH THE NAMED VENDOR FORMULA
  (2026-12-14, run 170, boot 98, series 124, ko `e8455d70`/`8650d62ab040`):
  0179's guessed base replaced by the techpack's NAMED derivation
  (`cam_csiphy_core.c :1261-1263` `settle_time/200000000`) on the same
  0159 per-lens settle_times: live readback `0x24` PHY0 / `0x3f` PHY1 /
  `0x18` PHY2 (`1829b5f6`) - control +11/201098240 B, rears +1/0
  (reargate `7b0aa69b` = 0178 capture byte-identical). **C-PHY settle
  dimension CLOSED on the live 3ph path across THREE value families
  (fork 0x1d/0x1c, guessed 0x03/0x06/0x02, vendor /2e8 0x24/0x3f/0x18).**
  Next 0181 = vendor `drate_reg_array` C-PHY rate cells at the live
  :1760-1769 bucket write (fork: PHY0 1200-table, PHY1 2500-table
  `>1800000000`, PHY2 1500-table).
  `evidence/probes/20261214-0180-run170-perphy-settle-vendor-formula-findings.md`
- **0179 A/B - CONCLUSIVE NEG, PER-PHY C-PHY settle CLOSED ON THE LIVE 3ph PATH
  (2026-12-14, run 166, boot 97, series 123, ko `c450bc6e`/`9b848f6e32b9`):
  0178's wrong-file confounder fixed - override at `camss-csiphy-3ph-1-0.c`
  :1892 landed on the live `enable settle:` path (`CSIPHY0 0x3 CSIPHY1 0x6
  CSIPHY2 0x2`, `dc836831`, the 0159 rear ceil(ps/2500) words) with the
  ov64b control +11/201098240 B and rears still +1/0 (reargate `21a7d226`
  byte-identical to the healthy family). **C-PHY settle CLOSED on both
  sides: formula 0x1d/0x1c AND vendor per-lens words.** Two process
  catches: the first build pass showed `applied: 0179` = 0 + ko md5
  identical to 0178 (PREP rsync'd the patch but not `series` - the
  `applied: NNNN` gate caught it); hunk ending on `+` lines with NO
  trailing context failed `git apply` a 3rd time (deleted-line-first +
  1 trailing context applied). Next 0180 = per-PHY CPHY rate-tuning
  words (0268/0278/0288/0294, live via `enable cphy-rate:`).
  `evidence/probes/20261214-0179-run166-perphy-cphy-settle-findings.md`
- **0178 A/B - INCONCLUSIVE WRONG-FILE CONFOUNDER (2026-12-14, run 162, boot 96,
  series 122, ko `a5f949c5`/`0d0d62cb11ee`): 0178 keyed `settle_cnt` in
  `camss-csiphy-2ph-1-0.c`, but the rear links are C-PHY served by
  `camss-csiphy-3ph-1-0.c` - the live `enable settle:` label (3ph :1901)
  logs PHY0 `0x1d` PHY1/2 `0x1c` (3ph formula :1268) every boot and the
  2ph 0136/0138 labels NEVER fired: the 2ph named-cell blocks are DEAD
  CODE on SM8650, so 0136-0138's settle closures only ever applied to a
  path the rears never run and 0178 changed nothing live (control
  +11/201098240 `7b0aa69b`, rears +1/0). **Lesson: prove the target
  function is LIVE via an existing per-boot dev_info label before an
  A/B - file-level guesses (2ph vs 3ph) are a confounder class.**
  0179 (e863560, series 123) = same variable on the LIVE 3ph :1892
  (0x03/0x06/0x02 per 0159 rear table). Boot 95 hit the `ov64b -110`
  fluke again (boots 76-77, 81, 86, 88, 91, 95) - plain reboot.
  `evidence/probes/20261214-0178-run162-perphy-settle-findings.md`
- **0177 A/B - CONCLUSIVE NEG, PER-LENS epoch_cfg CLOSED ON THE HEALED STACK
  (2026-12-14, run 157, boot 94, series 121, ko `887e3d2c`/`a0c6aa274e3e`):
  0173's per-lens test was INVALID (port-keyed ternary + 0172-broken
  stack); re-run keyed on `csid->id` read back the 0159 rows exactly
  (`CSID0 0x06bf0000 CSID1 0x02e70000 CSID2 0x05db0000`, `f1453e86`) with
  the ov64b control SURVIVING +11/201098240 B on its own row - reargate
  `3002ee92` BYTE-IDENTICAL to the 0176 healthy capture (3 gates),
  rears still +1/0. **EPOCH per-lens CLOSED for real; the named
  CSID+CSIPHY register route is now EXHAUSTED on a healthy stack with
  zero movement.** Remaining axes are owner-gated (DT link-freq mirror
  0111 / Waydroid host-AIDL both need a boot-Image flash) or sensor-side;
  0178 = CSIPHY settle window with the 0159 REAR CPHY values (0119-0152
  wrote front-derived words to every PHY instance - the VALUES, not the
  indices, are the untested axis). Patch quirk re-pinned HARD: `git apply`
  (fuzz 0) rejected a byte-identical block with ONLY leading context 3x
  (GNU patch fuzz 1 accepted); deleted-line-FIRST + trailing context
  (`@@ -387,3 +387,3 @@`) applied first try; re-anchor after every series
  bump (0174's +10 lines moved the 0175 writel 377 -> 387).
  `evidence/probes/20261214-0177-run157-perlens-epoch-retest-findings.md`
- **0176 A/B - CONCLUSIVE NEG + CONTROL HEALED (2026-12-14, run 152, boot 93,
  series 120, ko `075615f5`/`2446b6c31f80`): reverting 0172's enable site
  to `val |= RDI_CFG0_EN` RESTORED ov64b +11/201098240 B on 3 gates
  (`3002ee92`, irq-base 0/11/22 so md5 is new but the signature matches
  the `21a7d226` family) - 0175's re-attribution CONFIRMED: 0172's
  verbatim word lost the fork's enable (readback 0x082b2240) and starved
  every RDI. Readback shows the healthy word alternating `0x882b2240`/
  `0x082b2240` across configure passes (enable bit self-clears between
  stream states). **Stack HEALED with 0169-0175 live; 0172 CFG0-EN axis
  CLOSED by revert.** 0173's per-lens epoch rows rode the broken stack
  and MUST be re-tested on this healed base (0177, keyed on `csid->id`
  not `port`: CSID0 0x6bf0000/CSID1 0x2e70000/CSID2 0x5db0000). Patch
  quirk: a 2-line hunk with ONLY leading context failed `git apply`;
  the same lines with the `-` line FIRST + trailing context
  (`@@ -454,2 +454,2`) applied - prefer deleted-line-first reverts.
  `evidence/probes/20261214-0176-run152-cfg0-en-revert-findings.md`
- **0175 A/B - CONTROL NOT HEALED: STACK BREAKER RE-ATTRIBUTED TO 0172's
  CFG0-EN (2026-12-14, run 148, boot 92, series 119, ko `c79f031e`/
  `151fc938435f`): reverting EPOCH_IRQ_CFG to the 0166 constant read back
  `0x02e70000` on CSID0/1/2 (`db6431d9`) yet the ov64b control stayed
  +1/0 B (`8fe1d77f`, 2 gates, byte-identical to 0172/0173/0174) - the
  stack breaker since series 116 is **0172's verbatim CFG0|EN: the fork's
  healthy enable word 0x802b2240 (BIT31|0x2b2240) vs 0x082b2240 - the
  fork's BIT31 enable is LOST, no RDI ever enables**. CORRECTION: 0173
  (5a9c3f2) and 0174 (2d481c0) rode the same 0172-broken stack - their
  +1/0 outcomes were INHERITED, so the per-lens epoch rows (0x6bf/0x5db)
  were NEVER tested on a healthy control: EPOCH per-lens RE-OPENED.
  0176 = revert 0172 at csid_enable_rdi (`val |= RDI_CFG0_EN`, restoring
  0161's 0x802b2240) as the one-variable control re-heal, expect reargate
  back to `21a7d226` (+11/201098240 B); 0177 = re-test per-lens epoch on
  the healed stack. Boot 91 -110 fluke -> plain reboot (0166 lesson).
  `evidence/probes/20261214-0175-run148-epoch-revert-findings.md`
- **0174 A/B - INCONCLUSIVE (STACK-INHERITED CONTROL), NAMED CSID+CSIPHY WRITE
  MAP COMPLETE (2026-12-14, run 145, boot 90, series 118, ko `ee30c4e9`/
  `88ca0fa236db`): explicit `writel(0)` to the LAST never-written NAMED
  per-RDI cells `frm_drop0/1 (0x540/0x544)` (cam_ife_csid780.h :673-:674)
  read back `0x00000000/0x00000000` x2 on CSID0/1/2 (`5125f519`), but the
  ov64b control shows +1/0 B (`b9919239`, 3 gates) because series 118
  STILL CARRIES 0173's `0x6bf0000` epoch - the regression is INHERITED
  from the stack, not caused by 0174's reset-value write. With this
  readback every NAMED CSID+CSIPHY write cell (non-zero AND zero-valued)
  is A/B'd = named map COMPLETE. 0175 = revert the epoch cell to
  `EPOCH_CFG_REFSTACK` (0x2e7<<16) keeping 0174 live - the one-variable
  control re-heal, expect ov64b +11/201098240 B restored; then re-rank
  to owner-gated DT link-freq mirror (0111) / Waydroid host-AIDL (owner
  Image). Patch pitfalls: hunk-2 old side must be CONTIGUOUS - re-anchor
  AFTER the 0171 block (`@@ -383,10 +393,17`, first context = `/* 0171:`
  comment, not the 0173 writel: off-by-one `patch failed :377`); new
  budget counts closing `*/`+blank (4+10=14, `corrupt :43`).
  `evidence/probes/20261214-0174-run145-frmdrop-findings.md`
- **0173 A/B - CONTROL REGRESSION, PER-LENS epoch_cfg REJECTED (2026-12-14,
  run 141, boot 89, series 117, ko `f1e5198f`/`8f09ce9fc57d`): the 0159
  per-lens `epoch_cfg` rows (0x6bf/0x2e7/0x5db) written per CSID
  (0x52C+0x100*rdi) read back `0x06bf0000` on ALL THREE (`4e5a2e2a`) -
  the `PERLENS(port)` ternary keyed on the RDI loop var (always 0),
  so CSID0 got the tele row 0x6bf0000 and the ov64b control
  REGRESSED +11/201098240 B -> +1/0 B all-four (`8fe1d77f`, same
  capture as 0172; 2 gates; boot 88 -110 fluke -> plain reboot).
  **Third control regression (0169/0172/0173): EPOCH_IRQ_CFG
  tolerates ONLY 0x2e70000 on this fork - the 0159 0x5db/0x6bf rows
  belong to the vendor's logical multi-cam sub-sessions, not
  physical CSID units; cell CLOSED.** Every named CSID+CSIPHY cell
  with a NON-ZERO reference value is now A/B'd; 0174 = last
  zero-valued named family `frm_drop 0x540/0x544` for completeness,
  then re-rank to owner-gated DT link-freq mirror (0111) / Waydroid
  host-AIDL (owner Image). Build pitfall: a bash parse error can
  abort the rsync chain and burn a build on the stale patch (first
  attempt exit 1 `fragment without header` - re-rsync after fixes).
  `evidence/probes/20261214-0173-run141-perlens-epoch-findings.md`
- **0172 A/B - CONTROL REGRESSION, VERBATIM CFG0|EN REJECTED (2026-12-14,
  run 136, boot 87, series 116, ko `f7f4827d`/`b1708d9757ff`): writing
  the 0159 reference `0x2b2240|BIT31 = 0x82b2240` to RDI_CFG0
  (0x504+0x100*rdi) at stream enable read back **`0x082b2240` - bit31
  does NOT latch** on this fork lineage's CFG0 (`0dfdbe67`), and the
  ov64b control REGRESSED +11/201098240 B -> +1/0 B all-four
  (`8fe1d77f`, 2 gates, readbacks present = not the -110 fluke; boot
  86 hit the known -110 fluke, plain reboot per 0166 lesson). Second
  control regression after 0169: **verbatim reference WORDS are the
  wrong transplant unit - CSID780(ver2) bit positions differ from the
  fork gen3 macros in BOTH CFG0 (EN bit31) and CFG1 (crop-EN 12/13 vs
  7/8); only the pre-EN field decomposition (0161 0x2b2240) ever
  matched.** CFG0-EN axis CLOSED. 0173 = CSIPHY window
  0x1084/0x0EA0/0x0E30/0xE20 on the REAR PHY1/PHY2 (0119-0130
  covered the same cells on front PHY4). Patch pitfalls: `-` deleted
  line counts in OLD budget (3+1+2=6), missing `+` on comment
  opener/closer, trailing context re-anchor after 0171 block insert.
  `evidence/probes/20261214-0172-run136-cfg0-en-findings.md`
- **0171 A/B - CONCLUSIVE NEG, CSID NAMED PER-RDI WRITE MAP EXHAUSTED
  (2026-12-14, run 133, boot 85, series 115, ko `70dcce0c`/`6a612eaaf46d`):
  explicit `writel(0x0)` to vendor `camif_frame_cfg` (0x528+0x100*rdi,
  `cam_ife_csid780.h :663`) - the LAST untouched named per-RDI write
  cell - readback `read 0x00000000` x2 on CSID0/1/2 (`39ed36d1`),
  ov64b control intact +11/201098240 B, lyt808/imx581 `+1`/0 B,
  reargate `21a7d226` BYTE-IDENTICAL (9th zero-movement). **RDI_CFG0
  (0160-0162) + RDI_CFG1 x3 (0165/0169/0170) + EPOCH_IRQ_CFG (0166) +
  camif_frame_cfg (0171) = EVERY named per-RDI write cell of the
  :651-:683 table A/B'd - CSID-side named route EXHAUSTED.**
  `multi_vcdt_cfg0 0x50C` pre-checked offline (ver2 :3835-3859 writes
  it ONLY when multi-VC group 1 is valid; 0159 logs no vcdt line for
  rears -> reset-0 weak class, skip). 0172 = CSIPHY window
  0x1084/0x0EA0/0x0E30/0xE20. Ko-string gate 1 (new label); pitfall:
  hunk 2 cited a blank context line the tree lacks (`patch failed
  :348`) - diff context vs `nl -ba` before shipping.
  `evidence/probes/20261214-0171-run133-camif-frame-cfg-findings.md`
- **0170 A/B - CONCLUSIVE NEG, NAMED RDI_CFG1 AXIS CLOSED (2026-12-14,
  run 131, boot 84, series 114, ko `8c5f8313`/`640b52297f0d`):
  RDI_CFG1 = `0x9000` = PACKING(BIT15)|BIT12|BIT13 (the 0169
  re-decoded CSID780 `crop_h_en_shift 12/crop_v_en_shift 13` grafted
  onto the fork's mandatory PACKING bit) - readback `wrote crop read
  0x00009000` on CSID0/1/2 (`eb1fa850`), ov64b control SURVIVES +11/
  201098240 B (proves BIT15 was 0169's regression cause), lyt808/
  imx581 `+1`/0 B unmoved, reargate `21a7d226` BYTE-IDENTICAL (8th
  zero-movement). **CFG1 A/B'd with 3 compositions: 0x8580 (0165
  upstream), 0x17000 (0169 verbatim, control regression), 0x9000
  (0170 hybrid) - named CFG1 cell CLOSED for this fork lineage.**
  Next 0171: `camif_frame_cfg 0x528` (last untouched NAMED per-RDI
  write; re-decode 0159 `frame_cfg 0x0` vs header shift names
  first), then `multi_vcdt_cfg0 0x50C`, then CSIPHY window
  0x1084/0x0EA0/0x0E30/0xE20.
  `evidence/probes/20261214-0170-run131-cfg1-0x9000-findings.md`
- **0169 A/B - CONTROL REGRESSION, RAW 0x17000 REJECTED (2026-12-14,
  run 129, boot 83, series 113, ko `11ba609f`/`3012af531870`): writing
  the EXACT 0159 vendor `cfg1 0x17000` to RDI_CFG1 (0x510+0x100*rdi)
  reproduced readback `0x00017000` on CSID0/1/2 (`ab1da39e`) but
  broke the ov64b PASS CONTROL: `+11`/201098240 B -> `+1`/0 B, ALL
  FOUR sensors `+1`/0 (`c1ae1d96`, 2 gates confirm - readbacks
  present, so not an ov64b -110 fluke). First probe to regress the
  control: the fork needs `RDI_CFG1_PACKING_FORMAT_MIPI` (BIT15),
  absent from the verbatim vendor word. **Surviving re-decode:
  `cam_ife_csid780.h :625-:626` name CSID780 `crop_h_en_shift_val
  12/crop_v_en_shift_val 13` -> the reference's crop-enables are
  BIT12|BIT13, NOT the 0165 upstream GEN3 BIT7|BIT8 (fork macros)**.
  0170 = ONE cell `0x9000` = PACKING(BIT15)|BIT12|BIT13: keeps the
  control alive + tests the vendor shift numbering; if BIT12
  collides with fork PIX_STORE and CSID0 regresses again, the
  named CFG1 axis closes. Ko-string gate N/A note: 0169 adds no
  new dev_info literal (reuses the 0165 label) so
  `strings | grep -c 0169` = 0 is expected - the readback value is
  the code-path proof; old-side budget also counts trailing
  context (declared 4 for 3+3 read `patch fragment without header
  :47`).
  `evidence/probes/20261214-0169-run129-cfg1-refstack-findings.md`
- **0168 A/B - INCONCLUSIVE, BYTE-CNTR DISCRIMINATOR CLOSED (2026-12-14,
  run 127, boot 82, series 112, ko `d2669863`/`a37d749207ba`):** armed
  the vendor CAMIF ping-pong byte counters per the techpack
  (`cam_ife_csid780.h :655 debug_clr_cmd 0x508` x `:736
  debug_byte_cntr_rst_shift_val 2` -> `writel(BIT(2), 0x508+0x100*rdi)`
  at configure; readback `cntr-arm rdi0: 508=0x000004` on CSID0/1/2
  proves the bit landed) - yet `0x520 = 0x524 = 0` at configure AND
  every ISR **even on the PASSing CSID0 delivering 201098240 B**
  (`120c14b6`): the CSID0 PASS baseline is INVALID (rst bit !=
  enable, or an unnamed test_bus/debug-mode gate), so the CSID1/2
  zeros decide nothing about "no bytes reach CAMIF" vs "frame-end
  never latches"; no regression, reargate `21a7d226` BYTE-IDENTICAL
  (7th zero-movement). The 0168 first boot (81) hit the 0166-pinned
  transient `ov64b -110` all-sensor fluke again; per lesson plain
  reboot, no ko condemned. Patch pitfall re-pinned: the NEW-side
  budget MUST count leading + added + TRAILING context (declaring 13
  for 3+10+3 read `corrupt patch :46` AT THE NEXT HEADER).
  **0169 = hcrop/vcrop 0x550/0x554 FULL-WINDOW values paired with the
  0165 CROP_H_EN|CROP_V_EN** - 0165 enabled crop without programming
  any window; a zero window + crop-EN plausibly zeroes the RDI line
  counter feeding the frame-end latch on CSID1/2 (strongest surviving
  mechanistic hypothesis on the named map; `frame_cfg 0x0` at 0x528
  stays a weak reset-value last cell, 0159 logs `frame_cfg 0x0`
  always).
  `evidence/probes/20261214-0168-run127-byte-cntr-findings.md`
- **0167 read-only A/B - HALT HYPOTHESIS REFUTED (2026-12-14, run 125,
  boot 80, series 111, ko `b5fca6bf`/`51c964a5e505`): first sample of
  the vendor techpack READ-ONLY per-RDI debug cells (`cam_ife_csid780.h
  :651-:683`: `debug_byte_cntr_ping/pong 0x520/0x524`, `debug_camif_1/0
  0x538/0x53C`, `debug_halt_status 0x568`) at configure + per-ISR
  (`0c25edbf`): `0x568 = 0` on PASS AND FAIL - the CAMIF/RDI block is
  NOT halted, so the 094/07C-BIT13/0xEC stall is not a named halt
  state; byte counters read 0 even on the PASSing CSID0 (inert until
  armed via `debug_clr_cmd 0x508` BIT2 = `debug_byte_cntr_rst_shift_val
  2` :736); `debug_camif_1 0x538` raw word identical 0x48000008 at
  stream start on CSID0(PASS) vs CSID1/2(FAIL), CSID0 mid-stream
  0x40000a48/post-stop 0x000059 vs CSID1/2 2nd-configure 0x48000a08
  (vendor never bit-decodes; observation only). reargate `21a7d226`
  BYTE-IDENTICAL (6th zero-movement). **0168 = ARM the byte counters:
  writel(BIT(2), 0x508+0x100*rdi) at configure + dump 0x520/0x524 at
  configure/ISR** - the CSID0 PASS baseline makes the CSID1/2 reading
  decisive for "no bytes reach CAMIF" vs "bytes flow, frame-end never
  latches" (last fork in the 0163 evidence).
  `evidence/probes/20261214-0167-run125-debug-cells-findings.md`
- **0166 A/B - CONCLUSIVE NEG, EPOCH_IRQ_CFG axis CLOSED (2026-12-14,
  run 124, boot 79, series 110, ko `4dd7a3c1`/`e598ee4e80aa`): FIRST
  downstream-only named cell cracked from the offline techpack mirror
  - CSID780 `epoch_irq_cfg_addr 0x52C+0x100*rdi` written
  `0x2e70000` (0159 `epoch_cfg 0x2e7` << `epoch0_shift_val(16)` per
  `cam_ife_csid_hw_ver2.c :4394`) at configure, readback
  `0166 epoch-irq-cfg(0x52C): read 0x02e70000` on CSID0/1/2
  (journal `0dff17a4`) - rear `+1`/0 B UNMOVED, `reargate.out` md5
  `21a7d226` BYTE-IDENTICAL to 0163/0164 (5th zero-movement capture).
  FALSE-ALARM regression pinned (boots 76-77, `2ec2acdb`): first two
  0166 boots died on `ov64b reg 0x300b -110` at early probe ->
  Broken-pipe STREAMON on ALL FOUR sensors with ZERO 0166 readbacks
  (configure never ran); revert-A/B to 0165 ko fixed it, re-swap of
  the SAME 0166 ko passed - transient i2c flakiness, NOT code.
  Lesson: probe-stage -110 + all-sensor Broken-pipe can mimic a ko
  regression; check readback count + revert-A/B + same-ko retest
  before condemning. Patch-format trio re-pinned: new-budget
  undercount (`corrupt patch :54`), tree SUBSAMPLE macros are the
  0061-era `0x348/0x34C+0x100*rdi` 7-tab form (not pre-patch
  `0x3094/0x200` 6-tab), sed dropping the leading context space
  (`corrupt patch :36`). Next 0167 (same `cam_ife_csid780.h
  :651-:663` table): READ-ONLY dump of `debug_halt_status 0x568` +
  `debug_camif_1/0 0x538/0x53C` + `debug_clr_cmd 0x508` to NAME the
  stuck CAMIF/RDI sub-stage; `camif_frame_cfg 0x528` remains the
  last untouched named per-RDI write.
  `evidence/probes/20261214-0166-run124-epoch-irq-cfg-findings.md`
- **0165 A/B - CONCLUSIVE NEG, RDI_CFG1 crop axis CLOSED (2026-12-14,
  run 121, boot 75, series 109, ko `f3163b77`/`f10cb393475d`):
  RDI_CFG1(0x510) written to the upstream "Fix RDI streaming for CSID
  GEN3" value `0x8580` (PACKING|PIX_STORE|DROP_H|DROP_V|CROP_H_EN|
  CROP_V_EN, NO crop windows) - readback `0165 RDI_CFG1(0x510): wrote
  crop read 0x00008580` on CSID0/1/2 (journal `e7cc5ad6`) - rear `+1`/
  0 B UNMOVED; gate lines byte-identical to 0164 except the
  `/dev/videoN` enumeration-order line (4th consecutive zero-movement,
  ov64b control +11/201098240 B). **All NAMED upstream-side CSID cells
  now A/B'd: RDI_CFG0 bit8/bit9/DT_ID (0160-0162), top-bank static
  (0163), RUP_AUP_CMD (0164), RDI_CFG1 crop (0165)** - the 094/07C-
  BIT13/0xEC frame-end stall must live in a downstream-only cell.
  Offline techpack mirror cracked it: `cam_ife_csid780.h :651-:663`
  names the CSID780 per-RDI map (irq_status 0xEC/cfg0 0x500/cfg1
  0x510 = fork-identical; `camif_frame_cfg 0x528`/`epoch_irq_cfg
  0x52C` NEVER touched by the fork; `cam_ife_csid_hw_ver2.c :4394`
  writes `epoch_cfg << epoch0_shift_val(16)` pre-stream, 0159 logs
  `epoch_cfg 0x2e7`) => **0166 = write 0x2e70000 to 0x52C+0x100*rdi**
  (patch committed, series 110). Patch-format pitfalls re-pinned:
  tree SUBSAMPLE_PATTERN/PERIOD macros read `(0x348 + 0x100*(rdi))`
  with 7-tab continuation (earlier 0061-era patch changed them -
  never quote pre-patch `0x3094/0x200` 6-tab form); recount BOTH
  budgets after every edit (`-113,6 +113,18` mis-drafts read
  `corrupt patch :54`).
  `evidence/probes/20261214-0165-run121-rdi-cfg1-crop-findings.md`
- **0164 A/B - CONCLUSIVE NEG, RUP_AUP_CMD axis CLOSED (2026-12-14,
  run 120, boot 74, series 108, ko `85f57190`/`72b1f08bd48e`): the
  last NAMED CSID cell with a vendor delta per 0163's localization -
  `CSID_RUP_AUP_RDI(rdi)` `(BIT(4)|BIT(20))<<rdi` ->
  `(BIT(0)|BIT(4)|BIT(20))<<rdi` so an RDI0 commit = the 0159
  vendor `rup_aup_mup 0x110011` form (readback `0164 rup-aup(0x18):
  wrote 0x00100011`, journal `cf26dd0a`) - rear `+1`/0 B UNMOVED;
  `reargate.out` md5 `21a7d226` BYTE-IDENTICAL to the 0163 gate
  (3rd consecutive zero-movement capture, ov64b control +11/
  201098240 B). Named CSID axes now ALL closed: RDI_CFG0 bit8/
  bit9/DT_ID (0160-0162), top-bank static (0163), RUP_AUP_CMD
  (0164) - the dynamic 094/07C-BIT13/0xEC stall needs a
  frame-bound cell: **0165 = RDI_CFG1(0x510) add CROP_H_EN|
  CROP_V_EN (BIT7|BIT8) grounded by upstream "Fix RDI streaming
  for CSID GEN3" (O'Donoghue 2026-04-07, Fixes d96fe1808dcc, Cc
  stable): upstream commits 0x8560 with NO crop windows written,
  fork writes 0x8400; fork already matches the post-fix port/VC
  lineage verbatim (VC/port split, dt_id=port) - research pinned
  `20261214-0165-research-upstream-rdi-cfg1-crop-findings.md`.
  Patch-format pitfall re-pinned: a -/+ macro swap changes the
  OLD budget - recount both after structural edits (`-30,5`
  mis-draft read `patch fragment without header :46`).
  `evidence/probes/20261214-0164-run120-rup-aup-bit0-findings.md`
- **0163 READ-ONLY top-bank dump - BLOCKER NARROWED TO THE RDI
  frame-end/BUF_DONE commit stage (2026-12-14, run 119, boot 73,
  series 107, ko `0ba655a3`/`58782c78289f`): dumping the whole
  CSID top bank 0x07C-0x0B0 at configure + inside every ISR shows
  EVERY static cell IDENTICAL between PASS CSID0 and FAIL CSID1/2
  (080=0x2001, 090=0x4000, 0A0=0x1bfb800, 088/098/0A8/0B0=0) and
  the failing instances reach the EXACT vendor-style RX packet
  status `09C=0x400077` at the post-stream configure - the
  CSIPHY->CSID wire + C-PHY decode WORK; only 094 BUF_DONE,
  07C BIT13 and RDIN_IRQ_STATUS(0) 0xEC (RUP_DONE BIT23) stay 0
  (CSID0 0xEC=0x00e11ff8). Zero-regression gate confirmed (
  `reargate.out` md5 `21a7d226`: ov64b +11/201098240 B, others
  +1/0 B; journal `2b01df0c`). Register map resolved from fork
  #defines :30-:105 (094=BUF_DONE_CLEAR not status, 09C=CSI2_RX
  status, 0xA8=RX_SET). **Ranked #1 next A/B 0164: NAMED
  RUP_AUP_CMD(0x18) cell - the 0159 vendor logs `rup_aup_mup
  0x110011` (RDI0 BIT(0)|BIT(4)|BIT(20)) vs the fork's
  `(BIT(4)|BIT(20))<<rdi` = 0x10010 MISSING BIT(0)**; forced-DT
  0x34 DEMOTED (0159 imx581 RDI_0 = 0x2b2240 RAW10 in the shared
  session). ko-extraction pitfall re-pinned: `sh -c "ls; cat" >
  ko` with a failing earlier sub-command leaves a stale-sized
  file - use a dedicated `podman run ... cat` (first pull
  9c36266f/1032837 B was wrong; clean cat = container md5
  0ba655a3/1032600 B at all 4 hops). CSID4 lite 090=0x2 pinned.
  `evidence/probes/20261214-0163-run119-top-bank-findings.md`
- **0162 A/B - CONCLUSIVE NEG, RDI_CFG0 EXONERATED for lyt808
  (2026-12-14, run 118, boot 72, series 106, ko `afc6f0a1`/
  `96683c7a409d`): forcing the NAMED `RDI_CFG0_DT_ID` bits
  [28:27] = 1 (`dt_id = 1` at :196) on the 0160+0161 base
  (readback `cleared read cfg0=0x082b2240` + `stream=1 rdi0
  cfg0=0x882b2240`, BIT(27) on CSID0/1/2) leaves the rear
  `+1`/0 B signature unmoved** - `reargate.out` md5
  `65dd9c54` byte-identical to the 0161 run (zero movement
  on any lens; ov64b control `+11`/201098240 B; journal
  `16a5c1c9`). **Verified full field table** (EN31/DT_ID
  28:27/VC 26:22/DT 21:16/dec 12/STB 8/TS 6): vendor
  lyt808+imx615 `0x02b2240` = DT_ID 0, VC 0, DT 0x2b, dec
  2, low 0x240 = **BYTE-IDENTICAL to our 0161 configure
  `0x002b2240`** -> RDI_CFG0 fully exonerated for lyt808;
  imx581 row delta = DT 0x34 (RAW12 data_type), ov64b tele
  delta = VC 0x06 (both format/route properties, not free
  cells). LATCH: DT_ID axis closed; **next ranked #1 =
  CSID top-IRQ bank (0x09C/0x0A8 unnamed, top-mask 0x2001)
  + CSIPHY1 cells for lyt808/csid1**; 0163 forced-DT
  low priority. CSID-instance DT cells verified CLEAN
  (csid0 acb8000/601, csid1 acba000/603, csid2 acbc000/605
  vs `csid_res_sm8650`; csid3/4 = `csid_lite0/1` - front
  imx615 runs on a LITE CSID the vendor never uses).
  Patch-format pitfall re-pinned: `@@ -193,8 +193,20 @@` -
  old budget = leading+trailing context (5+3=8), new =
  5+12+3; a 6 miscount reads `corrupt patch at :31`;
  `apply --check` on the current container tree gates it.
  `evidence/probes/20261214-0162-run118-cfg0-dt-id-1-findings.md`
- **0161 A/B - CONCLUSIVE NEG, axis CLOSED (2026-12-14, run
  117, boot 71, series 105, ko `935ff525`/`f578bc798cd9`):
  setting the UNNAMED `RDI_CFG0` bit9 (`val |= BIT(9)`) on
  the 0160 bit8=0 base reproduces the EXACT vendor
  bits[11:8]=0x2 pair - readback `CSID0/1/2 ... cleared read
  cfg0=0x002b2240` + `stream=1 rdi0 cfg0=0x802b2240` - and
  the rear `+1`/0 B signature STILL does not move** (ov64b/
  csid0 control byte-identical `+11`/201098240 B; lyt808/
  csid1 + imx581/csid2 + imx615/csid4 `+1`/0 B, `reargate.out`
  `65dd9c54`, journal `1b00cbf4`). LATCH: RDI_CFG0 bits[11:8]
  BOTH halves (bit8 named 0160 + bit9 unnamed 0161) = NOT
  the blocker; axis closed. Next ranked #1 = **CSID-instance
  axis** (0159: every working session ran on CSID[2]; diff
  our DT reg-base/irq/clock cells for csid1/csid4 vs csid0/
  csid2 - a wrong csid1 resource cell fits `+1`/no-BUF_DONE
  exactly). Patch-format pitfalls: hand-written hunk needs
  exact `@@ -old,5 +new,17 @@` budgets (miscount = `corrupt
  patch at :NN`; offsets shift +11 from the 0160 comment -
  `apply --check` on the current container tree catches it);
  `check-spdx.sh` gates tracked `.out` captures too (0160
  `.out` files amended). `evidence/probes/20261214-0161-run117-cfg0-bit9-findings.md`
- **0160 A/B - CONCLUSIVE NEG (2026-12-14, run 116, boot 70,
  series 104, ko `0a94beaf`/`f7cc9ac33ef5`): clearing the
  NAMED `RDI_CFG0_TIMESTAMP_STB_SEL` (bit8) in
  `__csid_configure_rdi_stream` (0159 split #1 of the
  working `cfg0 0x2b2240` delta) does NOT change the rear
  `+1`/0 B signature** - readback `CSID0/1/2 0160
  CFG0_STB_SEL(0x8): cleared read cfg0=0x002b2040` +
  `stream=1 rdi0 cfg0=0x802b2040` (only bit8 vs baseline
  0x802b2140); ov64b/csid0 control byte-identical PASS
  `+11`/201098240 B, lyt808/csid1 + imx581/csid2 (+
  imx615/csid4) unchanged `+1`/0 B (`reargate.out`
  `676b970d`, journal `a88bb518`). LATCH: bit8 NOT
  required, NOT the blocker; vendor bits[11:8]=0x2 stands
  as the PAIR bit8=0+bit9=1 -> **0161 `val |= BIT(9)` on
  the 0160 base = exact vendor 0x802b2240** ranked #1,
  CSID-instance axis #2. NEW pitfalls: `waffle-build
  kernel` stage does NOT refresh `parts/*.tar.gz`,
  BUILDINFO or boot_b/ (those are `images`-stage; the
  Dec 13 tarball yielded a stale `4441000a` ko, `strings`
  count 0, one wasted cycle - extract
  `/work/out-waffle-full/drivers/.../qcom-camss.ko` via
  `podman run cat` + `strings | grep` gate); swap-without-
  rmmod needs the agent `reboot` before journal reflects
  new code (verified `up 0 min` + ko md5); boot 70
  `fap-home contains a file system with errors` ->
  `nofail` left /home unmounted (empty /home/phone stub)
  - `e2fsck -y /dev/disk/by-label/fap-home` + `mount
  LABEL=fap-home /home` fixed non-destructively. `evidence/
  probes/20261214-0160-run116-cfg0-stb-sel-0-findings.md`
- **0159 OBSERVATIONAL - POSITIVE (2026-12-14, owner
  booted slot `_a` reference stack, no fap change, no
  flash): the WORKING techpack streams front `imx615` on
  CSID[2] with named values differing from our failing
  CSID4 session in exactly two RDI cfg0 bit-fields**.
  Slot `_a` identity: stock-style fingerprint
  (`U.R4T3`, user build, `ro.debuggable=0`) but `uname -r`
  = `6.1.173-g84220fe763ed` = our exact common-kernel
  mirror pin + LineageOS Aperture app -> owner's
  "lineageOS on boot_a" confirmed (vendor-style
  fingerprint). Root via `adb root` (adbd `u:r:su:s0`);
  gates `debug_mdl=0xC028 debug_type=0xF` live
  (`/sys/module/camera/parameters/`). `dumpsys
  media.camera`: 6 devices `device@1.1/vendor_qti/0..5`.
  DECISIVE (raw `590def7f`, 376k lines): after flip tap,
  `Sensor Power up success for imx615 sensor_id:0x615` ->
  `CSID[2] enable_core clk_rate 95805136` -> `start cmd:
  0x1 res: IPP/RDI_0` -> `CAM_START_DEV Success` ->
  **1435 SOF/EOF events = frames flow on CSID2**, with
  CSIPHY4 DPHY `lane_cnt:0x4 assign:0x3210
  lane_enable:0xd5 settle:5600000000 datarate:716300000`.
  Named-value diff vs our `+1`/0 B CSID4 anchor:
  `RDI_0 cfg0 = 0x002b2240` (vendor) vs `0x802b2140`
  (ours) = bit31 cleared + bits[11:8]=2; `cfg1 0x17000`,
  `epoch_cfg 0x4cf`, `rup_aup_mup 0x110011` IDENTICAL.
  rear-phases (raw `d84b3ce8`, 1.0M lines, 64,574 CSID):
  lyt808 CPHY PHY1 `datarate:685700000`, imx581/
  ov64b40_tele/ov32c each START_DEV Success; per-lens
  re-capture (raw `20467a34`, force-stop+relaunch per
  lens - a live-session lens tap does NOT restart the
  sensor): ALL rear sessions on CSID[2] (only instance
  ever active): lyt808 PHY1 settle 12600000000 datarate
  685700000, imx581 PHY2 4800000000/2942860000 + RDI_1
  cfg0 0x8342240 epoch 0x5db, ov64b40_tele PHY0
  7200000000/2400000000 + RDI_1 cfg0 0x9ab2240 epoch
  0x6bf; CSIPHY indices match our DT (0/1/2/4) - ONLY
  the CSID instance differs; RDI_1 `...2240` repeats
  bits[11:8]=2 across RDI/sensors (strengthens the
  0x802b2240 candidate); NEW value `rup_aup_mup
  0x350035` in 2-sensor logical sessions only;
  epoch_cfg per-sensor (2e7/5db/6bf/4cf), frame_cfg 0
  always; 6 devices `device@1.1/vendor_qti/0..5`. Ranked A/B:
  0160 `RDI_0 cfg0=0x002b2240` on CSID4 then split pair
  (`0x802b2240`/`0x002b2140`); instance-parity dig
  csid4-vs-csid0 resources. UI pitfalls: Aperture lens
  bar = 4 REAR lenses (537/659/781/903 @2359); front =
  `flipCameraButton` (1223,2673) - neighbor at (1216,2359)
  is FLASH (wasted capture `08297fff`); `monkey` can't
  launch fishfood (no LAUNCHER) -> `am start -n
  org.lineageos.aperture/.CameraLauncher`; techpack
  `dump_imp_regs` only fires on reset-TIMEOUT -> success
  values come from `enable_core/init_hw/enable_path/
  parse_lane_info` CAM_DBG lines. Raw gz: rear `d84b3ce8`
  front `590def7f` front-miss `08297fff`. `evidence/
  probes/20261214-0159-refstack-imx615-csid2-findings.md`
- **0158 PREP - POSITIVE grounding (2026-12-14, boot 69,
  no phone change): the host-AIDL camera route is verified
  end-to-end on the INSTALLED image; Rust from-scratch
  daemon = a TRUE option (owner's Asahi-style ask)**.
  Container half ALREADY RUNS: our lineage-20 image ships
  `base-patches-33/frameworks/native/0015-libbinder-
  Support-host-AIDL-services-via-dev-host-binder.patch`
  (TheKit 2026-05-16, 1074 lines, ref copy `5b1d0048`) -
  hunk-by-hunk: `loadHostAidlsLocked()` whitelist (exact +
  prefix-`/` match), `queryHostService()` =
  `ProcessState::self(isHost)` -> **/dev/host_binder**
  handle 0 -> `android.os.IServiceManager.checkService`,
  ALREADY calls `host->startThreadPool()` (the felix/0024
  `ICameraProviderCallback` fix is IN our patch set),
  `checkService` local-null retry, `waitForService`
  short-circuit, `isDeclared` FORCED true for whitelisted
  names (no container VINTF edit needed). LIVE proof:
  `logcat` `Waydroid: host-AIDL whitelisted:
  android.hardware.camera.provider.ICameraProvider` in
  container PIDs 70/94/105. The ONLY container gap:
  upstream lxc.py does NOT bind-mount host `/dev/binder`
  (host HAS it: `/dev/binder -> /dev/binderfs/binder`,
  boot 69) -> `ls /dev/host_binder` = missing; 0159 adds
  `lxc.mount.entry = /dev/binder dev/host_binder none
  bind,rw,create=file 0 0` to the container config
  (agent-side, reversible). Host half to BUILD in Rust
  (Asahi-style, nothing AIDL-binder exists on Fedora
  today): `waydroid-host-sm` (minimal IServiceManager on
  handle 0) + `waydroid-camera-provider` (ICameraProvider
  `/internal/0` enumerating lyt808/ov64b/imx581, ids
  `device@1.0/internal/N`, 0=main back per AIDL doc);
  AIDL surface decoded+archived (ICameraProvider 307 L,
  ICameraDevice 347, ICameraDeviceSession 579,
  ICameraDeviceCallback 202, ICameraProviderCallback 85;
  `evidence/research/20261214-0158-host-aidl-surface/`,
  8 Apache-2.0 files) - MVP = enumeration via
  `getCameraIdList` + hand-serialized `camera_metadata_
  table_t` static blob -> `Number of camera devices: 3`,
  session/streaming (579-L surface) second; Rust via AOSP
  `binder` crate + `aidl --lang rust`, or hand-rolled
  Parcel/BC_/BR_ (both true). Prior art (ADR 0006):
  giuliac-ut stage8 (2026-12-09, UBPorts) PROVES camera
  over `/dev/host_binder` on Pixel Fold felix ("the
  camera works ... since a libbinder fix"; felix's
  switching-service precedent for CSID contention);
  pOS/UBPorts Halium HIDL host halves = same architecture.
  Pitfalls: `waydroid shell` rejects leading-dash args ->
  flag-free + `timeout N ... | grep -m K` for `logcat`;
  double binderfs mount coexists fine. `evidence/research/
  20261214-0158-host-aidl-protocol-grounding.md`
- **0157 OBSERVATIONAL - POSITIVE (2026-12-14, boot 69,
  no run): owner re-scope + the image names the host-AIDL
  camera route; upstream OTA axis capped today**. OWNER
  RULING: "just make the rear cameras work with waydroid"
  + "all three rear cameras ... the standard, telephoto,
  and ultrawide" -> active goal = `lyt808` (standard,
  CSID1) + `ov64b` (telephoto, CSID0, native C5 PASS) +
  `imx581` (ultrawide, CSID2) inside the Waydroid
  container; the front-imx615 ko-swap loop rests where
  0156 left it (named-cell axis FULLY CLOSED). Grounding
  (raw `2f2947cace13b52febf40db51d2cc76e`):
  `/system/etc/hostaidls.conf` verbatim = "Host AIDL
  services to pass through from the Halium host into the
  Waydroid container (analogous to hosthals.xml for
  HIDL) ... Consumed by frameworks/native libbinder
  (host-AIDL passthrough patch)" listing
  `android.hardware.camera.provider.ICameraProvider` +
  `graphics.allocator.IAllocator` => the 0077/0080
  host-AIDL route is the image's OWN named channel;
  missing piece = a Fedora-host daemon (0158 PREP
  ranked #1). Vendor VINTF DECLARES HIDL
  `@2.7::ICameraProvider/external/0` but
  `/vendor/bin/hw | grep camera` EMPTY + no init rc
  (0077 image gap re-pinned on boot 69); baseline
  `v4l2`/prop-empty/`Number of camera devices: 0`.
  OTA axis capped: BOTH `waydroid_arm64_only` and
  `waydroid_arm64` MAINLINE channels top out at
  `lineage-20.0-20261022` (datetime 1792665099/
  1792664309) = the installed build -> 0081 re-test
  stays blocked by upstream cadence. Pitfalls:
  non-interactive `lxc-attach` HANGS from piped ssh
  (exit 124, per-call timeout 40 ineffective) -> use
  `waydroid shell </dev/null`; `waydroid shell`
  argparse REJECTS leading-dash args (`sh -c`,
  `grep -B1`) -> flag-free calls + host-side grep on
  `cat` output. pmOS/Nura comparison (ADR 0006 inbound):
  FP4 all-3-rear mainline enablement (6.17.6, MR !7281)
  + same external-HAL container model, with #519's
  CAMSS `<ignore><id>0..13</id>` + `<Orientation
  degree="90"/>` config precedent informing our
  node-mapping + C6 rotation. `evidence/probes/
  20261214-0157-waydroid-hostaidls-grounding.md`
- **0156 named-cell A/B - NEGATIVE (2026-12-14, boot 69,
  run 115, qcom-camss `051e735e`)**: CSID4 gen3 STOP-path
  `CSID_BUF_DONE_IRQ_MASK (0x90) = 0x0` "Disable buf
  done" (`cam_ife_csid_hw_ver2.c:5857-5859`, 0155-ranked
  #1, the LAST never-written source-named value in the
  CSID4 ver2/cmn IRQ bank; patch `2928b4d0`, series
  `7a1344f3` 103 entries, build `1797258343`
  `applied: 0156` 103/103) - `CSID4 0156
  STOP_BUF_MASK(0x90): wrote 0x0 read 0x0` at every
  teardown in the EXACT vendor order `0155 0xA0=0x0`
  (:5844) -> `0156 0x90=0x0` (:5857) -> `0154 0x80=0x1`
  (:5861), 0074 site corroborates `stream=0 rx-mask=0x0
  buf-mask=0x0 top-mask=0x1` (all CONCLUSIVE) = 23rd
  LATCH family; next-visit signature UNCHANGED (`top=1
  rx=0 buf_done=0`, `stream=1 buf-mask=0x2` re-armed,
  `+1`, raw 0 B). CLOSURE: every source-named cell in the
  `cam_ife_csid_lite_780_csi2_reg_info`+cmn banks the
  fork exposes is now executed at BOTH start AND stop
  values (0131/0074/0148/0150/0154/0155/0156; 0x9C/0xA8
  demoted 0153) => CSID4 IRQ/reset named-value axis
  FULLY CLOSED; live axes = owner flash batch (0106/0111)
  + ADR 0005 pivots. Controls: cold boot clean (both
  ids), ko gate `crop:(0,608)/6560x3712`, rear
  `+11`/201098240 B (`5e0be0ee`), stream `e8aa9120`;
  revert head `qcom-camss-0155-live e5bb8f6e`.
  `evidence/probes/20261214-0156-run115-csid4-stop-buf-mask-0x0-findings.md`
- **0155 named-cell A/B - NEGATIVE (2026-12-14, boot 68,
  run 114, qcom-camss `e5bb8f6e`)**: CSID4 gen3 STOP-path
  `CSID_CSI2_RX_IRQ_MASK (0xA0) = 0x0` "Disable rx"
  (0154 run-113 OBSERVED gap: `stream=0` kept
  `rx-mask=0x01bfb800`; `cam_ife_csid_hw_ver2.c:5840-5845`,
  `cam_ife_csid_lite780.h:490`; patch `7b6d853d`, series
  `dd69548c` 102 entries, build `1797257974`
  `applied: 0155` 102/102) - `CSID4 0155 STOP_RX_MASK(0xA0):
  wrote 0x0 read 0x0` before the 0154 `0x80=0x1` line
  (vendor order rx :5844 -> top :5861) + the 0074 read
  site corroborates `stream=0 rx-mask=0x00000000` = 22nd
  LATCH family at the CONCLUSIVE 0x0-vs-0x1bfb800 class;
  next-visit signature UNCHANGED (`top=1 rx=0 buf_done=0`,
  `top-mask=0x2001` re-armed, `+1`, raw 0 B) => 0xA0
  closed at BOTH source-named values. Remaining ver2-bank
  gap: `buf-mask=0x00000002` at stop -> 0156. Controls:
  cold boot clean (both ids), ko gate `crop:(0,608)/6560x3712`,
  rear `+11`/201098240 B (`5e0be0ee` video2 back after
  113's `16f5b5cc`, racy selector both ways), stream
  `f8b5fbb4`; revert head `qcom-camss-0154-live 9d1af9f0`.
  `evidence/probes/20261214-0155-run114-csid4-stop-rx-mask-0x0-findings.md`
- **0154 named-cell A/B - NEGATIVE (2026-12-14, boot 67,
  run 113, qcom-camss `9d1af9f0`)**: CSID4 gen3 STOP-path
  `CSID_TOP_IRQ_MASK (0x80) = 0x1` re-arm at `stream=0` -
  the verbatim "Disable top except rst_done" step of
  `cam_ife_csid_ver2_stop` (`cam_ife_csid_hw_ver2.c:5861-5863`,
  `cam_ife_csid_lite780.h:477-479 top_reset_irq_mask`,
  0153 OBS re-ranked #1; patch `318088db`, series
  `2a9dd6e7` 101 entries, build `1797257459`
  `applied: 0154` 101/101) - `CSID4 0154 STOP_TOP(0x80):
  wrote 0x1 read 0x1` every teardown + `stream=0
  top-mask=0x00000001` from the pre-existing 0074 read
  site = 21st LATCH family at the RARE CONCLUSIVE
  0x1-vs-0x2001 class; next-visit signature UNCHANGED
  (`top=1 rx=0 buf_done=0`, `top-mask=0x2001` re-armed,
  `+1`, raw 0 B). SECONDARY PIN confirmed: fork stop
  leaves `rx-mask=0x01bfb800 buf-mask=0x2` non-zero (the
  vendor's :5844/:5857 `0x0` writes missing) -> next
  candidate 0155. Controls: cold-boot ov64b `-110` RACE
  8th sighting (103/105/108/111/113) -> recover
  `id 0x6442` 15:13:10; ko gate `crop:(0,608)/6560x3712`;
  rear `+11`/201098240 B (`16f5b5cc` video0 variant -
  the `5e0be0ee` 12-sighting streak broke, both gate
  equally); stream `3f615eac`; revert head
  `qcom-camss-0152-live 05ae717d`.
  `evidence/probes/20261214-0154-run113-csid4-stop-top-mask-0x1-findings.md`
- **0153 OBSERVATIONAL (2026-12-14): 0149-ranked
  `0xA8 irq_set`/`0x9C irq_status` DEMOTED - no run 113**:
  source recon (offline d87faa4443) shows `0xA8` written
  ONLY by the debug `cam_ife_csid_ver2_irq_inject`
  entry point (`cam_ife_csid_hw_ver2.c:7004-7080`, value
  = caller's argument: NO source-named value to A/B) and
  `0x9C` is a read-only status the fork ISR ALREADY reads
  every visit (`CSID4 ISR rx=0x0`); same-bank `0x20C
  rst_strobes` (`:1259-1264` debug-gated) and `0x208
  capture_ctrl` (`:4756` packet-capture path) also
  debug/feature-gated. A named-value A/B would be
  unfalsifiable-by-construction; ranked list re-anchored
  on the stop-path `top_reset_irq_mask 0x1` cell (0154,
  run 113). `evidence/probes/20261214-0153-obs-csid4-0xa8-0x9c-debug-only-findings.md`
- **0152 timing A/B - NEGATIVE (2026-12-14, boot 66,
  run 112, qcom-camss `05ae717d`)**: CSIPHY4 2ph
  DELAY-column VERBATIM REPLAY - the techpack's own
  `usleep_range(209,214)` after the `0x0094=0x07`
  family-A row (h30 delay 0xD1) + `usleep_range(1,6)`
  after RESET_ENTER `0x1000=0x01` (delay 0x01), same
  cells/values/order as 0141/0128 (0149 OBS correction 1
  ranked #3; patch `afbdb640`, series `2eae115c` 100
  entries, build `1797256812` `applied: 0152` 100/100) -
  `0152 RESET_ENTER-D: read 0x1` + `0152 FAMILY-A-D:
  0x0094=0x7 0x00A0=0x0 0x0090=0xf 0x0098=0x8` identical
  readbacks to 0141/0128 = 20th LATCH family; EVIDENCE
  LIMIT pinned: journal second-granularity hides the
  209-us sleep, the label lines prove the path ran, no
  crash proves benign scheduling. SIGNATURE UNCHANGED
  (`top=1 rx=0 buf_done=0`, `+1`, raw 0 B) => the 0149
  OBS table-execution dig is CLOSED at all three ranked
  dimensions (#1 cutoff 0150, #2 SKEW values 0151, #3
  DELAY pacing 0152). Controls: cold boot clean (both
  ids, no `-110`), ko gate `crop:(0,608)/6560x3712`, rear
  `+11`/201098240 B (`5e0be0ee` 12th sighting), stream
  `311b8582`; revert head `qcom-camss-0151-live
  13cdba8f`.
  `evidence/probes/20261214-0152-run112-csiphy4-delay-replay-findings.md`
- **0151 named-value A/B - NEGATIVE (2026-12-14, boot 65,
  run 111, qcom-camss `13cdba8f`)**: CSIPHY4 2ph
  SKEW_CAL DISABLED-PATH value set `0x00` to all SIXTEEN
  cells (0xXX94/0xXX5C/0xXX60/0xXX64 x4, the verbatim
  else-branch of `cam_csiphy_core.c:1585-1591`
  `skew_cal_enable ? reg_data : 0x00`, 0149 OBS ranked
  #2; patch `2f414d0a`, series `754627e1` 99 entries,
  build `1797256461` `applied: 0151` 99/99) -
  `0151 SKEW0/SKEW0b: all 16 cells = 0x0` (weakest
  0x0-vs-0 readback class, no-bus-abort proves landing) =
  19th LATCH family. SIGNATURE UNCHANGED (`top=1 rx=0
  buf_done=0`, `+1`, raw 0 B): BOTH source-named SKEW
  value sets (0147 enabled 0xD7/0x00/0xBD/0x7F, 0151
  disabled all-0x00) now executed with zero movement =>
  SKEW_CAL value dimension CLOSED. Controls: cold-boot
  ov64b `-110` RACE 7th sighting (runs 103/105/108/111)
  -> recover -> `id 0x6442` 14:56:27; ko gate
  `crop:(0,608)/6560x3712`; rear `+11`/201098240 B
  (`5e0be0ee` 11th sighting); stream `3704dfc7`; revert
  head `qcom-camss-0150-live 4c0290c4`.
  `evidence/probes/20261214-0151-run111-csiphy4-skew-disabled-0x00-findings.md`
- **0150 named-cell A/B - NEGATIVE (2026-12-14, boot 64,
  run 110, qcom-camss `4c0290c4`)**: CSID4-side gen3
  pre-reset INPUT CUTOFF `0x200=0x00` + `0x204=0x00`
  immediately before `RST_CFG/RST_CMD` (0149 OBS ranked
  #1: the techpack's "Input cut off prior to SW reset"
  `cam_ife_csid_hw_ver2.c:2716-2719`, cells
  OTA-binary-named by the 0148 OBS
  `cam_ife_csid_lite_780_csi2_reg_info` dump; patch
  `bce863ab`, series `b3fdfc93` 98 entries, build
  `1797256059` `applied: 0150` 98/98) -
  `CSID4 0150 CUTOFF(0x200/0x204): wrote 0x0/0x0 read
  0x0/0x0` on every instance = 18th LATCH family at the
  WEAKEST readback class (0x0-vs-0 inconclusive by
  construction; no-bus-abort proves landing inside the
  0x1000 wrapper reg). SIGNATURE UNCHANGED (`top=1 rx=0
  buf_done=0`, `rx-mask=0x01bfb800 top-mask=0x2001`,
  csid4 `+1`, raw 0 B): mid-reset RX-decode blanking
  changed no surviving latched state. CSID4 csi2
  CFG-bank pre-reset named dimension CLOSED. Controls:
  cold boot clean (both ids, no `-110`), ko gate
  `crop:(0,608)/6560x3712`, rear `+11`/201098240 B
  (`5e0be0ee` video2 variant, 10th sighting), stream
  `f0329c54`; revert head `qcom-camss-0148-live
  54e9f1a0`.
  `evidence/probes/20261214-0150-run110-csid4-0x200-0x204-reset-cutoff-findings.md`
- **0149 OBSERVATIONAL (2026-12-14): HOW the OTA executes
  the tables - two decoding corrections + three
  never-executed value/timing dimensions**
  (`evidence/probes/20261214-0149-obs-ota-table-execution-findings.md)`**.
  The unlinked `camera.ko` disassembles with RELA
  placeholder branches (unfollowable), so the proven-parity
  same-commit source is the authoritative "how".
  Correction 1: `csiphy_reg_t` col 3 = **delay us**
  (`cam_csiphy_dev.h:220-225`; every walker does
  `usleep_range(delay, delay+5)` per row) - the 0148 OBS
  "mask" label superseded: `0x0094=0x07`+209us,
  `0x1054`+100us, ENTER `0x1000=0x01`+1us, dead 3PH exit
  row 3048us; the fork wrote all cells back-to-back with
  ZERO delays. Correction 2: `csiphy_param_type` is a
  BITFIELD (h:44-58: 16=2PH, 32=3PH, 128=2PH_COMBO gates,
  4=SETTLE_LOWER, 64=SKEW_CAL) - the 0148 OBS "type
  16/32/128 phases" reading superseded, which
  retro-explains 0128's `RESET_EXIT=0x02` (2PH-gated) and
  marks `0x1000=0x0E` a dead C-PHY row; mask-RMW
  hypothesis REFUTED (plain `cam_io_w_mb` in every case of
  every walker, C:414-434/1305-1345/1568-1598); the static
  settle `0x19` is a placeholder overwritten by computed
  `settle_time/200000000` (0136+0138 already bracketed).
  New ranked single-variable candidates: (1) CSID4
  pre-reset INPUT CUTOFF `0x200=0x00`+`0x204=0x00` before
  the reset write (`cam_ife_csid_hw_ver2.c:2716-2719`,
  OTA-binary-named cells, never in the LATCH map - inside
  the ranked-#1 CSID4 reset/IRQ dimension); (2) SKEW_CAL
  DISABLED-path `0x0060=0x00`/`0x0064=0x00` (+lane twins,
  C:1585-1591 `mipi_flags` gate, never-written values);
  (3) DELAY-column verbatim replay (209us/1us
  inter-row sleeps). Named-cell closure (ADR 0005) stands:
  all candidates are values/timings on already-named cells.
- **0148 named-cell A/B - NEGATIVE (2026-12-14, boot 63,
  run 109, qcom-camss `54e9f1a0`)**: CSID4-side gen3
  `0xA4 = 0xFFFFFFF` RX-irq CLEAR-ALL (the executed
  "0131b" refinement, PREP `28f8219`, patch
  `831c2566`, build `1797253957` `applied: 0148` 97/97,
  series `26d48131` 97 entries) - LATCH YES with a
  PREP self-correction: the predicted W1C
  "inconclusive-by-construction" readback is REFUTED,
  `CSID4 0148 RX_IRQ_CLEAR(0xA4): wrote 0xFFFFFFF
  read 0xfffffff` on EVERY CSID instance (0xA4 RETAINS
  the written value = 17th LATCH family; the
  inconclusive list drops 0xA4 and the 0x0030/0x0E30
  W1C precedent is queued for re-examination).
  SIGNATURE UNCHANGED (`top=0x00000001 rx=0 buf_done=0
  en_vc=0x1`, `rx-mask=0x01bfb800 top-mask=0x2001`,
  csid4 delta `+1`, raw 0 B): the blanket clear-all at
  reset flushed no hidden latched RX error. The value
  is the OTA-binary-named `irq_mask_all` (0148 OBS).
  CSID4 CLEAR-bank named dimension CLOSED. Controls:
  ko gate `crop:(0,608)/6560x3712` first, rear gate
  `+11`/201098240 B (md5 `16f5b5cc` `video0` variant,
  3rd sighting), cold boot clean (no `-110`), stream
  `b1ab8113`; live chain head `qcom-camss-0147-live
  bdb773de`.
  `evidence/probes/20261214-0148-run109-csid4-0xa4-clear-all-findings.md`
- **0148 OBSERVATIONAL (2026-12-14): the Oneplus 12 OTA's
  OWN camera driver re-extracted and cross-checked -
  ZERO table drift**
  (`evidence/probes/20261214-0148-obs-ota-camera-ko-table-parity-findings.md)`**.
  Provenance re-pinned against `/tmp/opencode` decay: M9
  `~/Develop/fap-backups/super.img` sha256 `ec05dcc9...`
  (exact 0110 match) -> surviving `m9-parts/vendor_dlkm_a.img`
  (EROFS) -> `fsck.erofs 1.9.4` RPM unpacked root-less
  (+`intel-qpl libqpl.so.1`) -> `camera.ko` md5
  **`83f36d51` = byte-identical to 0110's live slot-a
  pull**, ELF NOT stripped. Direct symbol dumps:
  `csiphy_2ph_v2_3_0_reg` value/mask-for-value == the
  d87faa4443 header (all 16 LATCH families' cells +
  settle-0x19 type-4 rows + SKEW 0xD7/0xBD/0x7F;
  ordering note: the compiled array groups
  DEFAULT->SKEW->DEFAULT-repeat, same cells);
  `csiphy_common_reg_2_3_0` rows 1-4 verbatim
  (`0x1084/0x108C mask 0x01/0x101C=0x7A/0x1018=0x01`);
  `cam_ife_csid_lite_780_csi2_reg_info` = CSID4's bank:
  `irq_clear[0]=0xA4`, `irq_mask_all=0xFFFFFFF`,
  `cfg0=0x200/cfg1=0x204`, `rst_done_shift=27` - the
  **0148 patch's `0xA4=0xFFFFFFF` is now OTA-binary-named,
  not merely source-named**. Verdict: no NEW unexecuted
  named cell exists in the shipping driver (strengthens
  the ADR 0005 stop-rule reading: static tables fully
  reproduced => remaining suspects are non-table
  dimensions). Red herring pinned: `oppo_decrypt/extract/
  super.img` = 2020 OxygenOS 10.5 NORD (bengal/SM4350),
  no camera.ko - not the Oneplus 12 OTA. Binary not
  committed (17 MB, sha256/md5 pins + re-pull recipe).
- **0147 named-cell A/B - NEGATIVE (2026-12-14, boot 62,
  run 108): the techpack 2ph `csiphy_2ph_v2_3_0_reg[]`
  SKEW_CAL section rows `:149-:164` (0147 PREP `e657221`
  placement: same vendor array after DEFAULT_PARAMS,
  inserted after the 0146 LANE0 block, before
  RESET_EXIT) ALL LATCH (`0147 SKEW: 0x0094=0xd7
  0x005C=0x0 0x0060=0xbd 0x0064=0x7f 0x0494=0xd7
  0x045C=0x0 0x0460=0xbd 0x0464=0x7f` + `SKEWb:
  0x0894=0xd7 0x085C=0x0 0x0860=0xbd 0x0864=0x7f
  0x0C94=0xd7 0x0C5C=0x0 0x0C60=0xbd 0x0C64=0x7f` -
  16th LATCH family; the `0xXX94` rewrite 0x07 -> 0xd7
  is table-faithful last-write) yet CSID4 stays starved
  (`evidence/probes/20261214-0147-run108-skew-cal-rows-findings.md)`**.
  Same-visit chain intact (0134 -> ... -> 0146 LANE0 ->
  **0147 SKEW/SKEWb** -> RESET_EXIT 0x02); signature
  identical `top=1 rx=0 buf_done=0`, `+1`, `raw 0 B`.
  **`cam_csiphy_2_3_0_hwreg.h`'s 2ph table NOW EXHAUSTED
  ROW-BY-ROW** (DEFAULT_PARAMS 0134/0139/0140/0141/
  0143-0146 + SETTLE 0136-0138 + SKEW_CAL 0147 = 16
  LATCH families, zero movement): the CSIPHY named-cell
  axis is CLOSED. Next: CSID4-side named cells (0xA4
  clear-all refinement, 0131b) then the CSID4 IRQ-model
  dimension; owner flash batch (0106/0111) and ADR 0005
  pivot remain queued. Self-reboot delegation; cold-boot
  ov64b `-110` race FIRED (6th sighting) -> `/tmp/
  ov64b-recover.sh` -> id 0x6442 at 14:02:47 (pitfall
  10); ko gate `crop:(0,608)/6560x3712` first try; rear
  control reargate `5e0be0ee` **9th byte-identical
  occurrence** (98-101 + 103-104 + 106-108); head-30
  pitfall honored. Raw stream `18a254bd`/reargate
  `5e0be0ee`; live qcom-camss `bdb773de`, imx615
  `7a91d59e` (unchanged), ov64b `e82325d0`, series
  `5910de28` = 96 entries, revert chain head
  `qcom-camss-0146-live 570e1e3b`. No reboot pending.
- **0146 named-cell A/B - NEGATIVE (2026-12-14, boot 61,
  run 107): the techpack 2ph `csiphy_2ph_v2_3_0_reg[]`
  lane-0 block rows `:101-:110 + :112` - the LAST gap in
  the DEFAULT_PARAMS section per the 0143 PREP full map
  - ALL LATCH (`0146 LANE0: 0x0030=0x0 0x0000=0x8e
  0x0038=0xfe 0x002C=0x1 0x0034=0xf 0x001C=0xa
  0x0014=0x60 0x003C=0xb8 0x0004=0xc 0x0020=0x0
  0x0010=0x52` - 15th LATCH family) yet CSID4 stays
  starved
  (`evidence/probes/20261214-0146-run107-lane0-rows-findings.md)`**.
  Same-visit chain intact (0134 -> ... -> 0145 LANE3 ->
  **0146 LANE0** -> RESET_EXIT 0x02); signature
  identical `top=1 rx=0 buf_done=0`, `+1`, `raw 0 B`.
  **DEFAULT_PARAMS SECTION NOW FULLY CLOSED VERBATIM**
  (0x0E00 0134/0139/0140 + 0x0000 0141/0146 + 0x0400
  0143 + 0x0800 0144 + 0x0C00 0145 + every SETTLE row,
  15 LATCH families, zero movement); the only remaining
  named-cell dimension in `cam_csiphy_2_3_0_hwreg.h`'s
  2ph table is the SKEW_CAL section (`0x0094=0xD7`
  `:149-:152` + stride siblings - a distinct vendor
  calib context, placement needs 0147 PREP). **Side
  finding: the 0124-pinned "0x004-class RAZ/WI" entry
  (`LNn_CFG2 = 0x004+0x40*n`) is REFUTED at `0x0004`
  (`0x0004=0xc` LATCH; the 0126 `0x0C4` LATCH already
  contradicted the class note - the 0135 map entry is
  corrected here).** Self-reboot delegation; cold boot
  clean (both ids, no `-110`); ko gate `crop:(0,608)/
  6560x3712` first try; rear control reargate `5e0be0ee`
  **8th byte-identical occurrence** (98-101 + 103-104 +
  106-107); head-30 pitfall honored. Raw stream
  `9443f10b`/reargate `5e0be0ee`; live qcom-camss
  `570e1e3b`, imx615 `7a91d59e` (unchanged), ov64b
  `e82325d0`, series `7200aeee` = 95 entries, revert
  chain head `qcom-camss-0145-live b7786c9a`. No reboot
  pending.
- **0145 named-cell A/B - NEGATIVE (2026-12-14, boot 60,
  run 106): the techpack 2ph `csiphy_2ph_v2_3_0_reg[]`
  lane-3 block (`:82-:86` + `:137-:148` in table order,
  `:147 0x0C08` skipped as 0137/0138-covered) ALL 16
  cells LATCH (`0145 LANE3: 0x0C94=0x7 0x0CA0=0x0
  0x0C90=0xf 0x0C98=0x8 0x0C30=0x0 0x0C00=0x8e
  0x0C38=0xfe 0x0C2C=0x1` + `LANE3b: 0x0C34=0xf
  0x0C1C=0xa 0x0C14=0x60 0x0C3C=0xb8 0x0C04=0xc
  0x0C20=0x0 0x0C10=0x52` - 14th LATCH family) yet CSID4
  stays starved
  (`evidence/probes/20261214-0145-run106-lane3-0x0c00-block-findings.md)`**.
  Same-visit chain intact (0134 -> ... -> 0144 LANE2 ->
  **0145 LANE3/LANE3b** -> RESET_EXIT 0x02); signature
  identical `top=1 rx=0 buf_done=0`, `+1`, `raw 0 B`.
  **Lane-3 0x0C00 block CLOSED - all three data-lane
  mirror blocks (0143/0144/0145) + the 0x0E00 clock
  block (0134/0139/0140) now reproduced verbatim; the
  only remaining named-cell dimensions in this table are
  0146 = the 0x0000 lane-0 block's `:101-:110 + :112`
  rows (`0x0030/0x0000=0x8E/0x0038=0xFE/0x002C/0x0034/
  0x001C/0x0014=0x60/0x003C=0xB8/0x0004/0x0020/0x0010`,
  `:111 0x0008` already covered) and the SKEW_CAL
  section (`0xXX94=0xD7`, `0xXX5C/0x60=0xBD/0x64=0x7F`);
  ko-swap only throughout.** Self-reboot delegation;
  cold boot clean (both ids, no `-110`, 4th clean in the
  last 6 runs); ko gate `crop:(0,608)/6560x3712` first
  try; rear control `+11`/201098240 B with reargate
  `16f5b5cc` = the known `V0=/dev/video0` racy variant
  (run 102 sighting; only the node line differs from the
  `5e0be0ee` streak); head-30 pitfall honored. Raw
  stream `ff94c19c`/reargate `16f5b5cc`; live
  qcom-camss `b7786c9a`, imx615 `7a91d59e` (unchanged),
  ov64b `e82325d0`, series `25bd88de` = 94 entries,
  revert chain head `qcom-camss-0144-live 657a28d1`.
  No reboot pending.
- **0144 named-cell A/B - NEGATIVE (2026-12-14, boot 59,
  run 105): the techpack 2ph `csiphy_2ph_v2_3_0_reg[]`
  lane-2 block (`:77-:81` + `:125-:136` in table order,
  `:135 0x0808` skipped as 0137/0138-covered) ALL 16
  cells LATCH (`0144 LANE2: 0x0894=0x7 0x08A0=0x0
  0x0890=0xf 0x0898=0x8 0x0830=0x0 0x0800=0x8e
  0x0838=0xfe 0x082C=0x1` + `LANE2b: 0x0834=0xf
  0x081C=0xa 0x0814=0x60 0x083C=0xb8 0x0804=0xc
  0x0820=0x0 0x0810=0x52` - 13th LATCH family) yet CSID4
  stays starved
  (`evidence/probes/20261214-0144-run105-lane2-0x0800-block-findings.md)`**.
  Same-visit chain intact (0134 -> ... -> 0143 LANE1 ->
  **0144 LANE2/LANE2b** -> RESET_EXIT 0x02); signature
  identical `top=1 rx=0 buf_done=0`, `+1`, `raw 0 B`.
  **Lane-2 0x0800 block CLOSED -> remaining verbatim
  DEFAULT_PARAMS cells: 0145 = 0x0C00 lane-3 block
  (`:82-:86` + `:137-:148`) - the LAST unexecuted set -
  then SKEW_CAL section (`0xXX94=0xD7`,
  `0xXX5C/0x60=0xBD/0x64=0x7F`) as a separate named
  dimension; ko-swap only throughout.** Self-reboot
  delegation; cold-boot ov64b `-110` race FIRED (5th
  sighting) -> `/tmp/ov64b-recover.sh` -> id 0x6442 at
  13:37:33 (pitfall 10 holds); ko gate `crop:(0,608)/
  6560x3712` first try; rear control reargate `5e0be0ee`
  **7th byte-identical occurrence** (98-101 + 103-105);
  head-30 pitfall honored. Raw stream `37ca2f58`/
  reargate `5e0be0ee`; live qcom-camss `657a28d1`,
  imx615 `7a91d59e` (unchanged), ov64b `e82325d0`,
  series `2ae61a9a` = 93 entries, revert chain head
  `qcom-camss-0143-live 7e2bbb1d`. No reboot pending.
- **0143 named-cell A/B - NEGATIVE (2026-12-14, boot 58,
  run 104): the techpack 2ph `csiphy_2ph_v2_3_0_reg[]`
  lane-1 block (`:72-:76` + `:113-:124` in table order,
  `:123 0x0408` skipped as 0137/0138-covered) ALL 16
  cells LATCH (`0143 LANE1: 0x0494=0x7 0x04A0=0x0
  0x0490=0xf 0x0498=0x8 0x0430=0x0 0x0400=0x8e
  0x0438=0xfe 0x042C=0x1` + `LANE1b: 0x0434=0xf
  0x041C=0xa 0x0414=0x60 0x043C=0xb8 0x0404=0xc
  0x0420=0x0 0x0410=0x52` - 12th LATCH family) yet CSID4
  stays starved
  (`evidence/probes/20261214-0143-run104-lane1-0x0400-block-findings.md)`**.
  Same-visit chain intact (0134 -> ... -> 0141 FAMILY-A
  -> **0143 LANE1/LANE1b** -> RESET_EXIT 0x02);
  signature identical `top=1 rx=0 buf_done=0`, `+1`,
  `raw 0 B`. **Lane-1 0x0400 block CLOSED -> remaining
  verbatim DEFAULT_PARAMS cells: 0144 = 0x0800 lane-2
  block (`:77-:81` + `:125-:136`), 0145 = 0x0C00 lane-3
  (`:82-:86` + `:137-:148`), then SKEW_CAL section
  (`0xXX94=0xD7`, `0xXX5C/0x60=0xBD/0x64=0x7F`) as a
  separate named dimension; ko-swap only throughout.**
  Self-reboot delegation; cold boot clean (both ids, no
  `-110`, 3rd clean in a row); ko gate `crop:(0,608)/
  6560x3712` first try; rear control reargate `5e0be0ee`
  **6th byte-identical occurrence** (98-101 + 103 +
  104); head-30 pitfall honored. Raw stream `e792e862`/
  reargate `5e0be0ee`; live qcom-camss `7e2bbb1d`,
  imx615 `7a91d59e` (unchanged), ov64b `e82325d0`,
  series `b463f72e` = 92 entries, revert chain head
  `qcom-camss-0141-live 3d82c084`. No reboot pending.
- **0143 PREP 2026-12-14: techpack 2ph DEFAULT_PARAMS
  table FULL MAP (`f1744dc`,
  `evidence/probes/20261214-0143-prep-techpack-2ph-block-map-findings.md`)**:
  `csiphy_2ph_v2_3_0_reg[]` names FOUR complete
  0x400-stride 14-row blocks (0x0E00 clock +
  0x0000/0x0400/0x0800/0x0C00 lanes); the ledger had
  reproduced only the 0x0E00 block (0134/0139/0140) +
  the 0xXX90-0x00A0 sub-families (0141), so the
  `0xXX00=0x8E/0xXX38=0xFE/0xXX14=0x60/0xXX3C=0xB8`
  cells at the three data-lane strides are UNEXECUTED
  verbatim non-default named cells (latch-conclusive
  per 0133; 0x00-class writability proven by 0126/
  0137/0138) - the "low-value completion" ranking
  (0141 findings) is corrected. Row-by-row parity
  pinned (incl. a self-correction: 0139 wrote
  `:90 0x0E0C=0xFF` verbatim after all - the draft
  "define map lacks 0x0E0C" claim retracted against
  patch 0139's `writel_relaxed(0xFF, ... + 0x0E0C)`).
- **0142 sensor-side A/B - NEGATIVE (2026-12-14, boot 57,
  run 103): the ONE table cell the 0142 re-audit found
  never written by any probe - vendor `imx615_init_setting`
  LEADING `0x0100,0x00` standby pair (mtk `:752`) prepended
  as `imx615_init_regs[0]` (`0142-media-imx615-init-leading-
  0x0100-standby-A-B.patch`) - lands with the 0057
  readback `streamed: readback 0x0100=0x01 (ret 0)` ACK
  intact and CSID4 keeping the identical starvation
  signature (`top=1 rx=0 buf_done=0`, `+1`, `raw 0 B`)
  (`evidence/probes/20261214-0142-run103-init-leading-0x0100-findings.md)`**.
  **SENSOR-SIDE TABLE DIMENSION NOW CLOSED VERBATIM: init
  239/239 pairs, 1856 row = normal_video + 0070 cells,
  2448 = preview - no untested transcription delta left**
  (0142 PREP `4f01949` mechanical ordered-pair diffs vs
  the recovered vendor copy, now committed as
  `evidence/sources/imx615-mtk-mt6893-development-8f020d7b.c`).
  Ranked next: (1) techpack lane-1..3 siblings
  `0x0494/0x0894/0x0C94` families (low-value completion),
  (2) CSID4-side `0xA4` clear-all refinement (0131b
  recorded), (3) owner flash batch (0106/0111), (4) ADR
  0005 pivot. Cold-boot ov64b `-110` race fired (4th
  sighting) -> `/tmp/ov64b-recover.sh` -> `id 0x6442`
  (pitfall 10 holds); self-reboot delegation practice
  (boot 57 `up 0 min` + RTC + disk ko `7a91d59e`); ko
  gate `crop:(0,608)/6560x3712` first try; rear control
  reargate `5e0be0ee` **byte-identical 5th sighting**
  (runs 98-101 + 103; run 102 = known `video0` variant)
  `+11`/201098240 B; head-30 pitfall honored.
  Raw stream `97262bf6`/reargate `5e0be0ee`; live imx615
  `7a91d59e`, qcom-camss `3d82c084` (single-variable
  intact), ov64b `e82325d0`, series `6e70169d` = 91
  entries, revert `imx615-0141-live 7e9c998c`. No reboot
  pending.
- **0142 PREP 2026-12-14: sensor-side imx615 table-parity
  RE-AUDIT (`4f01949`,
  `evidence/probes/20261214-0142-prep-imx615-table-parity-findings.md`)**:
  recovered the 3415-line vendor MTK `imx615mipiraw_
  Sensor.c` (mini-vm `/tmp` copy, md5 `8f020d7b` - the
  20261212 mode-table + 0100 init audits' source, no
  fetch URL was ever pinned: gap acknowledged, copy now
  committed verbatim under `evidence/sources/`);
  ordered-pair parses (`0142-init-diff.py`/
  `0142-mode-diff.py`) prove the fork's built tables
  are values+order verbatim on ALL 238 init + 72/72
  mode pairs, every value delta ledger-covered (0020/
  0058/0070/0113/0114/0115...), the 239-vs-238 init
  delta = the leading standby pair alone -> 0142.
- **0141 named-cell A/B - NEGATIVE (2026-12-14, boot 56,
  run 102; FIRST SELF-REBOOTED RUN under the new owner
  delegation): the techpack `csiphy_2ph_v2_3_0_reg[]`
  `:66-:70` family-A rows VERBATIM (`0x0094=0x00`,
  `0x00A0=0x00`, `0x0090=0x0F`, `0x0098=0x08`, second
  `0x0094=0x07` mask-0xD1 row as plain writel) ALL
  LATCH (`0141 FAMILY-A: 0x0094=0x7 0x00A0=0x0
  0x0090=0xf 0x0098=0x8` - 11th LATCH family) yet CSID4
  stays starved
  (`evidence/probes/20261214-0141-run102-family-a-0x0090-findings.md`)**.
  Same-visit chain intact (0134 -> 0136 0x31 -> 0137
  0x31x4 -> 0138 0x19x5 -> 0139 0x0EBLK -> 0140
  0x0EBLK2 -> **0141 FAMILY-A** -> RESET_EXIT 0x02);
  signature identical `top=1 rx=0 buf_done=0`, `+1`,
  `raw 0 B`. **Family-A 0x00-block CLOSED: both source
  tables' clock block + lane-0 families are now fully
  reproduced -> ranked next: (1) sensor-side imx615
  streaming-state re-audit (mode rows/0x0305 gaps/
  vendor init ordering - highest-value unexplored,
  ko-swap only), (2) techpack lane-1..3 sibling cells
  `0x0494/0x0894/0x0C94` families (same rows at stride
  0x400, low-value completion), (3) 0131b recorded;
  0132 wrapper stays CLOSED per the `3bae3fd` mispin
  correction (no flash retest exists).** Delegation
  practice verified: agent `sudo reboot` -> boot 56
  `up 0 min` + RTC synced at first query + disk ko
  `3d82c084` checklist; cold boot clean (both ids, no
  `-110`); ko gate `crop:(0,608)/6560x3712` first try;
  rear ov64b `+11`/201098240 B (reargate `16f5b5cc` =
  known `V0=/dev/video0` variant, values identical to
  the 98-101 streak); head-30 pitfall honored. Raw
  stream `4ec87f5c`/reargate `16f5b5cc`; live
  qcom-camss `3d82c084`, imx615 `7e9c998c`, ov64b
  `e82325d0`, series `424de169` = 90 entries, revert
  chain head `qcom-camss-0140-live 8de77584`. No
  reboot pending.
- **0141 PREP 2026-12-14: 0132 MISPIN CORRECTION +
  OWNER DELEGATION (`3bae3fd`,
  `evidence/probes/20261214-0141-prep-0132-mispin-correction-findings.md`)**:
  the fork's OWN volume-tree DT (`9359fc74`
  `sm8650.dtsi :5450`) names `csid_wrapper 0xacb6000`
  size **`0x1000`**, NOT `0xC` (the `0xC` = downstream
  6.1 mirror + techpack 3-slot table number; 0132
  :61-65 + 0135 :55-59/:96-101 mispinned it as
  "volume tree") -> the 0132 `wrapper+0x10` write was
  INSIDE the DT-named mapping and its abort was a
  PHYSICAL decode failure: the "0132 retest needs an
  owner DT reg-size change (Image flash)" framing
  (0139/0140 rankings) is **WITHDRAWN**, IO_PATH_CFG0-
  for-lite upgraded to **refuted at the only
  extrapolatable address**. **NEW DELEGATION: agent may
  reboot the phone autonomously and keep the A/B loop
  running until the front camera streams** (fastboot
  flash/erase/set-back/slot flips stay owner-only);
  crash class now self-recoverable. 0140 decision
  point resolved: option (a) collapsed to this
  correction -> 0141 = option (b) family-A.
- **0140 named-cell A/B - NEGATIVE, CSIPHY NAMED-CELL
  SPACE EXHAUSTED (2026-12-14, boot 55, run 101): the
  REMAINING never-written cells of the upstream-TESTED
  `0x0E00` clock-lane block ALL LATCH (`0140 0x0EBLK2:
  0x0E04=0xc 0x0E10=0x52 0x0E28=0x4 0x0E2C=0x1
  0x0E34=0xf 0x0E1C=0xa 0x0E3C=0xb8` + write-0
  `0x0E30/0x0E20=0x0` - 10th LATCH family) - the ENTIRE
  block is now reproduced, yet CSID4 stays starved
  (`evidence/probes/20261214-0140-run101-0e00-block-completion-findings.md`)**.
  Values exactly as in mainline's hardware-tested
  `lane_regs_sm8650[]`; same-visit chain verified
  (0134 COMBO -> 0136 0x31 -> 0137 0x31x4 -> 0138
  0x19x5 -> 0139 0x0EBLK -> **0140 0x0EBLK2** ->
  RESET_EXIT 0x02); signature identical: ISR `top=1
  rx=0 buf_done=0 en_vc=1`, `stream=1 cfg0=0x802b2140
  top-mask=0x2001`, csid4 `+1`, `raw 0 B`. **Block
  closure: 0x0E90/94/98/EA0 (0134) + 0x0E08 (0136/0138)
  + 0x0E00/0C/14/38 (0139) + the 9 cells here = every
  cell of the upstream-tested clock-lane block written
  and latching; the CSIPHY-side named-cell space from
  BOTH source families (mainline `lane_regs_sm8650[]` +
  techpack `csiphy_2ph_v2_3_0_reg[]`) is EXHAUSTED for
  the executed 2ph path -> OWNER DECISION POINT on the
  next dimension: (a) CSID4 wrapper/CMU retest (0132
  class) needs an owner DT `reg` size change -
  Image-waffle flash, highest-value unexplored side;
  (b) family-A data-lane block `0x0094/0x00A0/0x0090/
  0x0098` (techpack :66-70) - last CSIPHY-adjacent
  named batch, ko-swap-only, no flash; (c) sensor-side
  imx615 streaming-state re-audit. 0131b recorded.**
  Controls green: ko gate `crop:(0,608)/6560x3712` first
  try; rear ov64b `+11`/201098240 B, reargate `5e0be0ee`
  byte-identical to runs 98+99+100 (**four-run
  known-good control streak**); boot `up 0 min` + RTC
  synced + disk ko `8de77584`; cold-boot ov64b `-110`
  RACE fired (known pitfall 10) -> `/tmp/ov64b-recover.sh`
  re-scped (md5 `3064cce0`, tmpfs hygiene) + run ->
  `id 0x6442` at 12:44:51, imx615 cold clean, no crash
  lines; head-30 pitfall honored (direct journal grep).
  Raw stream `5923d6c6`/reargate `5e0be0ee`; live
  qcom-camss `8de77584`, imx615 `7e9c998c`, ov64b
  `e82325d0`, series `5cd56e98` = 89 entries, revert
  chain head `qcom-camss-0139-live bd33850e`. No reboot
  pending.
- **0140 BUILT+STAGED 2026-12-14: 0x0E00-block COMPLETION
  A/B - the REMAINING never-written cells of the
  upstream-TESTED `lane_regs_sm8650[]` clock-lane block
  `0x0E04=0x0C 0x0E10=0x52 0x0E28=0x04 0x0E2C=0x01
  0x0E34=0x0F 0x0E1C=0x0A 0x0E3C=0xB8` + write-0 pair
  `0x0E30/0x0E20`, inserted right after the 0139 0x0EBLK
  block, inline `0140 0x0EBLK2:` readback
  (`kernels/qcom-sm8650/patches/
  0140-media-camss-csiphy-2ph-0x0e04-0x0e20-block-completion-A-B.patch`,
  commit `ca7daa0`, md5 `96d4a4d6f1c5a4e6637ca9895f3dfd54`;
  series `5cd56e9867e737dd76ad359103553ef7` = **89
  entries**, md5-verified both sides; forward `git apply
  --check` APPLY-OK on the 0139 tip `b1484284d`; build
  `1797248473` exit 0, `applied: 0140` line 89/89,
  volume ko `qcom-camss.ko 8de77584172c8264ecd3716278a580ea`
  hop-verified workstation -> `/home/phone/qcom-camss-0140.ko`
  -> installed path, all `8de77584`; imx615 `7e9c998c`/
  ov64b `e82325d0` UNTOUCHED).** After this run the
  ENTIRE 0x0E00 block from mainline's hardware-tested
  table is reproduced in the executed 2ph path
  (0x0E90/94/98/EA0 per 0134, 0x0E08 per 0136/0138,
  0x0E00/0C/14/38 per 0139, rest here) and the CSIPHY
  named-cell space from BOTH source families (mainline
  `lane_regs_sm8650[]` + techpack
  `csiphy_2ph_v2_3_0_reg[]`) is EXHAUSTED for the
  executed path. The 7 non-zero cells carry the latch
  proof; the two write-0 cells are inconclusive-by-
  construction but complete the block. One block family
  = one variable (0134/0139 precedent): 9 writels + 9
  readbacks. Revert: `qcom-camss-0139-live.ko
  bd33850edab7efe2328a847b17ef65f9` (backup pre-install)
  + chain 0138 `6bb051a6`/0137 `06f8dbaf`/0136
  `c6ed4d96`/0134 `d8d5f150`/0133 `75b49059`/0132
  `0f34f106`/0131 `6e54adc9`/0130 `83973fa4`/0128
  `a4fe9798`/0127 `2eb31de2`/0126 `5147b6e5`/0125
  `067d4bed`/0124 `c9ab2714`/0123 `eff1b677`/0122
  `514d4bfe`/0121 `8e1bec8b`/0120 `54250b8e`/0119
  `12647141`/0118 `08c1b5c7` + imx615 chain. **Owner
  reboot pending -> boot 55 run 101: verify `up 0 min` +
  RTC + disk ko `8de77584`; ko gate `--get-format
  3280x1856`; rear gate (control); 0113 stream + DIRECT
  journal grep `0140 0x0EBLK2` (head-30 pitfall).
  Verdict: 7 non-zero readbacks == written = block
  family fully latched (10th family); csid4 `+N>1`/
  `rx!=0`/raw `>0` = **POSITIVE**; `+1`/0 B = the 0x0E00
  block is FULLY reproduced and the CSIPHY named-cell
  space EXHAUSTED -> next dimension decision with the
  owner: (a) CSID4 wrapper/CMU retest needs an owner DT
  `reg` size change (Image flash), (b) family-A
  0x00-class block 0x0094/0x00A0/0x0090/0x0098 (queued,
  testable without flash), (c) sensor streaming-state
  re-audit; 0131b recorded.**
- **0139 named-cell A/B - NEGATIVE (2026-12-14, boot 54,
  run 100): the four NON-DEFAULT never-written cells of
  the upstream-TESTED `0x0E00` clock-lane block ALL LATCH
  (`0139 0x0EBLK: 0x0E00=0x80 0x0E0C=0xff 0x0E14=0x60
  0x0E38=0x1f` - 9th LATCH family) but CSID4 stays
  starved
  (`evidence/probes/20261214-0139-run100-0e00-block-nondefault-findings.md`)**.
  Values exactly as in mainline's hardware-tested
  `lane_regs_sm8650[]` (non-default => latch readback
  conclusive per 0133 lesson); same-visit chain intact
  (0134 COMBO -> 0136 0x31 -> 0137 0x31x4 -> 0138 0x19x5
  -> **0139 0x0EBLK** -> RESET_EXIT 0x02); signature
  identical: ISR `top=1 rx=0 buf_done=0 en_vc=1`,
  `stream=1 cfg0=0x802b2140 top-mask=0x2001`, csid4
  `+1`, `raw 0 B`. Controls green: ko gate
  `crop:(0,608)/6560x3712` first try; rear ov64b
  `+11`/201098240 B, reargate `5e0be0ee` byte-identical
  to runs 98+99 (three-run known-good control streak);
  boot `up 2 min` + RTC synced + disk ko `bd33850e`;
  head-30 pitfall honored (direct journal grep).
  **Non-default 0x0E00 batch CLOSED -> 0140 = the
  remaining 0x0E00-block cells `0x0E04=0x0C 0x0E10=0x52
  0x0E28=0x04 0x0E2C=0x01 0x0E34=0x0F 0x0E1C=0x0A
  0x0E3C=0xB8` (+ write-0 pair 0x0E30/0x0E20 completing
  the block) - after that the CSIPHY named-cell space
  from BOTH source families (mainline lane_regs_sm8650[]
  + techpack csiphy_2ph_v2_3_0_reg[]) is EXHAUSTED for
  the 2ph executed path -> next dimensions: (a) CSID4
  wrapper/CMU (0132 retest needs owner DT reg-size
  change), (b) family-A 0x00-class block
  0x0094/0x00A0/0x0090/0x0098 (queued), (c) sensor
  streaming-state re-audit; 0131b recorded.** Raw stream
  `82bbcffd`/reargate `5e0be0ee`; live qcom-camss
  `bd33850e`, imx615 `7e9c998c`, ov64b `e82325d0`,
  series `2a431b5f` = 88 entries, revert chain head
  `qcom-camss-0138-live 6bb051a6`. No reboot pending.
- **0139 BUILT+STAGED 2026-12-14: 0x0E00-block remainder
  A/B - the four NON-DEFAULT never-written cells of the
  upstream-TESTED `lane_regs_sm8650[]` clock-lane block
  `0x0E00=0x80 0x0E0C=0xFF 0x0E14=0x60 0x0E38=0x1F`,
  inserted right after the 0138 SETTLE-0x19 block, inline
  `0139 0x0EBLK:` readback
  (`kernels/qcom-sm8650/patches/
  0139-media-camss-csiphy-2ph-0x0e00-0x0e38-block-cells-A-B.patch`,
  commit `617b7e3`, md5 `8f3978cb2f49701d75c9436d974ddc8b`;
  series `2a431b5f964b450aa83c837ce7d45f52` = **88
  entries**, md5-verified both sides; forward `git apply
  --check` APPLY-OK on the 0138 tip `715dee871`; build
  `1797247897` exit 0, `applied: 0139` line 88/88,
  volume ko `qcom-camss.ko bd33850edab7efe2328a847b17ef65f9`
  hop-verified workstation -> `/home/phone/qcom-camss-0139.ko`
  -> installed path, all `bd33850e`; imx615 `7e9c998c`/
  ov64b `e82325d0` UNTOUCHED).** Ranking from 0138 run 99
  (`f842ee7`): settle dimension CLOSED; the 0x0E block is
  the best-evidenced live family (0x0E90/0x0E94/0x0E98/
  0x0EA0/0x0E08 LATCH per 0134/0136/0138 - no
  extrapolation); non-default-first per the 0133 lesson.
  One block family = one variable (0134 precedent): 4
  writels + 4 readbacks. Script hygiene note: the
  fix.py header comment had one un-`#`-prefixed line
  (pitfall 8 class) caught by `python3 -c compile()`
  before scp - SYNTAX-OK pinned. Revert:
  `qcom-camss-0138-live.ko
  6bb051a642f3bc6e997c27a60bb9897b` (backup pre-install)
  + chain 0137 `06f8dbaf`/0136 `c6ed4d96`/0134
  `d8d5f150`/0133 `75b49059`/0132 `0f34f106`/0131
  `6e54adc9`/0130 `83973fa4`/0128 `a4fe9798`/0127
  `2eb31de2`/0126 `5147b6e5`/0125 `067d4bed`/0124
  `c9ab2714`/0123 `eff1b677`/0122 `514d4bfe`/0121
  `8e1bec8b`/0120 `54250b8e`/0119 `12647141`/0118
  `08c1b5c7` + imx615 chain. **Owner reboot pending ->
  boot 54 run 100: verify `up 0 min` + RTC + disk ko
  `bd33850e`; ko gate `--get-format 3280x1856`; rear
  gate (control); 0113 stream + DIRECT journal grep
  `0139 0x0EBLK` (head-30 pitfall). Verdict:
  `0x0E00=0x80 0x0E0C=0xff 0x0E14=0x60 0x0E38=0x1f` =
  block-family latch (9th family); csid4 `+N>1`/`rx!=0`/
  raw `>0` = **POSITIVE**; `+1`/0 B = non-default 0x0E00
  batch CLOSED -> 0140 = remaining 0x0E00-block cells
  (0x0E04=0x0C 0x0E10=0x52 0x0E28=0x04 0x0E2C=0x01
  0x0E34=0x0F 0x0E1C=0x0A 0x0E3C=0xB8 + write-0
  0x0E30/0x0E20), then CSIPHY named-cell space is
  EXHAUSTED -> wrapper/CMU (needs owner DT reg-size
  change) or sensor streaming-state re-audit.**
- **0138 named-VALUE A/B - NEGATIVE (2026-12-14, boot 53,
  run 99): static vendor/mainline `0x19` overwrites the
  computed `0x31` in ALL FIVE live settle cells, CSID4
  stays starved - the ENTIRE settle dimension is CLOSED
  (`evidence/probes/20261214-0138-run99-settle-value-0x19-findings.md`)**.
  Journal-verified same-visit chain: `0136 SETTLE(0x0E08)
  0x31` -> `0137 SETTLE-DL 0x31x4` -> **`0138 SETTLE-0x19:
  0x0E08=0x19 0x0008=0x19 0x0408=0x19 0x0808=0x19
  0x0C08=0x19`** -> `RESET_EXIT 0x02`, yet ISR still
  `top=1 rx=0 buf_done=0 en_vc=1`, `stream=1
  cfg0=0x802b2140 top-mask=0x2001`, csid4 `+1`, `raw 0 B`.
  **The 0135 HS-settle starvation hypothesis is refuted at
  BOTH levels: wrong-offset (0136/0137 live-cell latch)
  AND wrong-value (both source-named candidates: fork
  0x31 @ 0112 400 MHz + vendor techpack `:99-:147` 0x19 +
  mainline-tested 0x19). No source-named settle variable
  remains** (techpack dynamic `settle_time/2e8` from camx
  unobtainable on this stack, 0138 PREP `d747ae8`).
  Controls green: ko gate `crop:(0,608)/6560x3712` first
  try; rear ov64b `+11`/201098240 B (reargate `5e0be0ee`
  byte-identical to run 98); boot `up 0 min` + RTC synced
  at first query + disk ko `6bb051a6`; no crash lines.
  **Next 0139 = remaining upstream-TESTED 0x0E00-block
  cells `0x0E00=0x80 0x0E04=0x0C 0x0E0C=0xFF 0x0E10=0x52
  0x0E14=0x60 0x0E1C=0x0A 0x0E20=0x00 0x0E28=0x04
  0x0E2C=0x01 0x0E30=0x00 0x0E34=0x0F 0x0E38=0x1F
  0x0E3C=0xB8`, non-default-first spot-latch batch
  (0x0E00/0x0E0C/0x0E14/0x0E38, one block family = one
  variable); family-A 0x00-class queued; 0131b recorded;
  if the 0x0E00 set runs out silent, the CSIPHY named-cell
  space is exhausted -> next dimension = CSID4
  wrapper/CMU (0132 needs owner DT reg-size change to
  retest) or sensor streaming-state re-audit.** Raw
  stream `81e853d8`/reargate `5e0be0ee`; live qcom-camss
  `6bb051a6`, imx615 `7e9c998c`, ov64b `e82325d0`, series
  `ce06a71b` = 87 entries, revert chain head
  `qcom-camss-0137-live 06f8dbaf`. No reboot pending.
- **0138 BUILT+STAGED 2026-12-14: settle VALUE A/B -
  static `0x19` (vendor techpack table + mainline-tested
  value per 0138 PREP `d747ae8`) written to the five LIVE
  settle cells `0x0E08/0x0008/0x0408/0x0808/0x0C08`,
  inserted right after the 0137 SETTLE-DL block
  (overwrites the 0136/0137 computed `0x31` in the same
  enable visit, before RESET_EXIT), inline `0138
  SETTLE-0x19:` readback
  (`kernels/qcom-sm8650/patches/
  0138-media-camss-csiphy-2ph-0x19-settle-value-A-B.patch`,
  commit `a7be295`, md5 `4fc047f234864d27aa57b5255335e334`;
  series `ce06a71b67a767f11f203e5346c88496` = **87
  entries**, md5-verified both sides; forward `git apply
  --check` APPLY-OK on the 0137 tip `ae297c856`; build
  `1797247439` exit 0, `applied: 0138` line 87/87,
  volume ko `qcom-camss.ko 6bb051a642f3bc6e997c27a60bb9897b`
  hop-verified workstation -> `/home/phone/qcom-camss-0138.ko`
  -> installed path, all `6bb051a6`; imx615 `7e9c998c`/
  ov64b `e82325d0` UNTOUCHED).** Single variable = the
  VALUE (offsets + latch behavior already proven by
  0136/0137; both candidate values source-named: 0x31
  fork-computed at 0112 400 MHz vs 0x19 vendor
  `csiphy_2ph_v2_3_0_reg[]` :99-:147 + mainline
  `lane_regs_sm8650[]`). Revert: `qcom-camss-0137-live.ko
  06f8dbaf02d931bad44455dd2aa7411f` (backup pre-install)
  + chain 0136 `c6ed4d96`/0134 `d8d5f150`/0133
  `75b49059`/0132 `0f34f106`/0131 `6e54adc9`/0130
  `83973fa4`/0128 `a4fe9798`/0127 `2eb31de2`/0126
  `5147b6e5`/0125 `067d4bed`/0124 `c9ab2714`/0123
  `eff1b677`/0122 `514d4bfe`/0121 `8e1bec8b`/0120
  `54250b8e`/0119 `12647141`/0118 `08c1b5c7` + imx615
  chain. **Owner reboot pending -> boot 53 run 99: verify
  `up 0 min` + RTC + disk ko `6bb051a6`; ko gate
  `--get-format 3280x1856`; rear gate (control); 0113
  stream + DIRECT journal grep `0138 SETTLE-0x19` (head-30
  pitfall). Verdict: `0x0E08=0x19 0x0008=0x19 ...` =
  value latches (expected, 0136/0137 proved); csid4
  `+N>1`/`rx!=0`/raw `>0` = **POSITIVE, the fork's
  settle FORMULA (0112 400 MHz assumption) is the bug**;
  `+1`/0 B = the ENTIRE settle dimension (live offsets +
  BOTH source-named values) CLOSED -> 0139 = remaining
  upstream-TESTED 0x0E00-block cells (0x0E00=0x80
  0x0E0C=0xFF 0x0E14=0x60 0x0E38=0x1F..., non-default-
  first), family-A 0x00-class queued, 0131b recorded.**
- **0138 PREP 2026-12-14: TECHPACK SETTLE READOUT (offline,
  no phone run) - the 0137 open sub-question answered:
  the vendor's own 6.1 techpack table ships static
  `0x19` for all five settle cells
  (`evidence/probes/20261214-0138-prep-techpack-settle-readout-findings.md`)**.
  `cam_csiphy_2_3_0_hwreg.h` `csiphy_2ph_v2_3_0_reg[]`
  (:61, the exact array `cam_csiphy_core.c:1541-1546`
  "2PHASE Non combo mode reg array selected" picks for
  SM8650 D-PHY - the 0134 write point) rows :99/:111/
  :123/:135/:147 = `{0x0E08/0x0008/0x0408/0x0808/0x0C08,
  0x19, CSIPHY_SETTLE_CNT_LOWER_BYTE}` - agreeing with
  mainline's tested `lane_regs_sm8650[]` 0x19 (two
  independent source-named numbers). The techpack's
  DYNAMIC override (`cam_csiphy_core.c:1563-1565`
  `settle_time/200000000` from the camx HAL via
  CAM_SENSOR_INIT, :829/:868/:1721; logged :938-943) is
  NOT obtainable here: slot a's Fedora 6.1 stack loads
  `camera.ko` (0118) but nothing issues CAM_SENSOR_INIT,
  and neither offline mirror carries `sm8650-camera.dtsi`
  (`find -name '*camera*.dts*'` empty); stock-OxygenOS
  logcat = heavy owner route, unnecessary. **Updated
  ranking: 0138 = settle VALUE A/B static 0x19 -> the 5
  live settle cells (single VALUE variable; offsets/
  latch proven by 0136/0137; if silent, the ENTIRE settle
  dimension - offsets AND both source-named values - is
  closed); 0139+ = 0x0E00-block remainder
  (non-default-first); family-A queued; 0131b
  recorded.** No ko/series change: live `06f8dbaf`/
  `7e9c998c`/`e82325d0`, series `65ebebe2` = 86, revert
  head `qcom-camss-0136-live c6ed4d96`.
- **0137 named-cell A/B - NEGATIVE (2026-12-14, boot 52,
  run 98): the COMPUTED `settle_cnt` LATCHES on ALL FOUR
  live DATA-lane settle cells `0x0008/0x0408/0x0808/
  0x0C08` but CSID4 stays starved
  (`evidence/probes/20261214-0137-run98-data-lane-settle-cells-findings.md`)**.
  `0137 SETTLE-DL: 0x0008=0x31 0x0408=0x31 0x0808=0x31
  0x0C08=0x31` (direct journal grep per the 0136 head-30
  pitfall) - the same computed T_HS_SETTLE stores in every
  live settle cell of the stride-0x400 family - yet the
  signature is identical: ISR `top=1 rx=0 buf_done=0
  en_vc=0x1`, `stream=1 cfg0=0x802b2140 top-mask=0x2001`,
  csid4 `+1`, `raw 0 B`; full sequence intact (ENTER ->
  0124/0125/0133/0134 COMBO -> 0136 SETTLE 0x31 -> **0137
  SETTLE-DL 0x31x4** -> EXIT 0x02). **The ENTIRE settle
  cell family (0x0E08 clock 0136 + 4 data lanes 0137) is
  CLOSED with the computed value at live offsets - the
  0135 HS-settle starvation hypothesis is REFUTED as
  stated** (remaining sub-question: whether 0x31 is the
  right VALUE vs the techpack's programmed settle - a
  VALUE A/B would need techpack readout evidence, not
  another offset). Controls green: ko gate
  `crop:(0,608)/6560x3712` first try, rear ov64b
  `+11`/201098240 B known-good streak (V0=video2 racy
  variant), boot `up 0 min` + RTC already synced at first
  query + disk ko `06f8dbaf`, no crash lines. **Settle
  family CLOSED -> 0138 = remaining upstream-TESTED
  0x0E00-block cells `0x0E00=0x80 0x0E04=0x0C 0x0E0C=
  0xFF 0x0E10=0x52 0x0E14=0x60 0x0E1C=0x0A 0x0E20=0x00
  0x0E28=0x04 0x0E2C=0x01 0x0E30=0x00 0x0E34=0x0F
  0x0E38=0x1F 0x0E3C=0xB8`, non-default-first (0x0E00/
  0x0E0C/0x0E14/0x0E38 first per 0133 lesson);
  family-A 0x00-class queued behind (0x0E-block
  writability evidence favors 0x0E first); 0131b
  recorded.** Raw stream `741c4746`/reargate `5e0be0ee`;
  live qcom-camss `06f8dbaf`, imx615 `7e9c998c`, ov64b
  `e82325d0`, series `65ebebe2` = 86 entries, revert
  chain head `qcom-camss-0136-live c6ed4d96`. No reboot
  pending.
- **0137 BUILT+STAGED 2026-12-14: data-lane settle cells
  A/B - the fork's COMPUTED `settle_cnt` written to the
  four LIVE data-lane settle cells `0x0008/0x0408/0x0808/
  0x0C08` (upstream tested `lane_regs_sm8650[]` rows,
  `CSIPHY_SETTLE_CNT_LOWER_BYTE`), inserted right after
  the 0136 `SETTLE(0x0E08)` block, inline `0137
  SETTLE-DL:` readback
  (`kernels/qcom-sm8650/patches/
  0137-media-camss-csiphy-2ph-0x0008-0x0c08-data-lane-settle-cnt-A-B.patch`,
  commit `6f2de35`, md5 `0193c9a8c2430ab62ba4f7f92e39cc7d`;
  series `65ebebe29a5e59e240f1fd6c0d295ae8` = **86
  entries**, md5-verified both sides; forward `git apply
  --check` APPLY-OK on the 0136 tip `1fea5960b`; build
  `1797246454` exit 0, `applied: 0137` line 86/86,
  volume ko `qcom-camss.ko 06f8dbaf02d931bad44455dd2aa7411f`
  hop-verified workstation -> `/home/phone/qcom-camss-0137.ko`
  -> installed path, all `06f8dbaf`; imx615 `7e9c998c`/
  ov64b `e82325d0` UNTOUCHED).** Mechanism (0135 PREP
  `67794e4`, clock-lane half closed NEG by 0136 `dc5ff40`):
  the four data-lane siblings are the ONLY settle cells
  never written with the computed value; the stride-0x400
  family's lane-3 cells 0x0C04/0x0C08 LATCH (0126) and
  the clock-lane 0x0E08 latched 0x31 (0136) - no
  extrapolation. Without live HS-settle timing on the
  DATA lanes the D-PHY RX state machines never declare HS
  validity -> CSID4 captures no SOT/EOT (ver2 bits 0-12)
  -> `rx=0`/`+1`/0 B starvation. One cell family = one
  variable (0134 precedent): 4 writels of the SAME
  computed value + 4 readbacks. Revert:
  `qcom-camss-0136-live.ko
  c6ed4d968175f44fcb80fa19d48d2e46` (backup pre-install)
  + chain 0134 `d8d5f150`/0133 `75b49059`/0132
  `0f34f106`/0131 `6e54adc9`/0130 `83973fa4`/0128
  `a4fe9798`/0127 `2eb31de2`/0126 `5147b6e5`/0125
  `067d4bed`/0124 `c9ab2714`/0123 `eff1b677`/0122
  `514d4bfe`/0121 `8e1bec8b`/0120 `54250b8e`/0119
  `12647141`/0118 `08c1b5c7` + imx615 chain. **Owner
  reboot pending -> boot 52 run 98: verify `up 0 min` +
  RTC + disk ko `06f8dbaf`; ko gate `--get-format
  3280x1856`; rear gate (control); 0113 stream + DIRECT
  journal grep `0137 SETTLE-DL` (0136 pitfall: the 0113
  head-30 window may clip the line). Verdict: `0x0008=
  0x31 0x0408=0x31 0x0808=0x31 0x0C08=0x31` (computed
  value) = data-lane settle cells latch; csid4 `+N>1`/
  `rx!=0`/raw `>0` = **POSITIVE FIX, the 0135 data-lane
  starvation mechanism confirmed**; `+1`/0 B = data-lane
  settle CLOSED -> 0138 = upstream-TESTED 0x0E00-block
  remainder (0x0E00=0x80 0x0E0C=0xFF 0x0E14=0x60
  0x0E38=0x1F..., non-default-first), family-A 0x00-class
  queued, 0131b recorded.**
- **0136 named-cell A/B - NEGATIVE (2026-12-14, boot 51,
  run 97): the fork's COMPUTED `settle_cnt` on the LIVE
  clock-lane settle cell `0x0E08` LATCHES but does not
  wake CSID4
  (`evidence/probes/20261214-0136-run97-live-settle-clocklane-findings.md`)**.
  `0136 SETTLE(0x0E08): wrote 0x31 read 0x31` - the
  computed T_HS_SETTLE (0112 400 MHz timer; 49*2.5 ns =
  122.5 ns, inside D-PHY spec window; mainline QRD row
  0x19 for another link freq) stores in the live 0x0E
  block cell upstream names `CSIPHY_SETTLE_CNT_LOWER_BYTE`
  - but CSID4 keeps the exact starvation signature: ISR
  `top=0x00000001 rx=0 buf_done=0 en_vc=0x1`,
  `configure-rx cfg0=0x00532103`, `stream=1
  cfg0=0x802b2140 top-mask=0x2001`, csid4 `+1`, `raw 0
  B`; sequence intact (0128 ENTER -> 0124s -> 0125 ->
  0133 -> 0134 COMBO -> **0136 SETTLE** -> 0128 EXIT
  0x02). Controls green: ko gate `crop:(0,608)/6560x3712`
  first try, rear ov64b `+11`/201098240 B known-good
  streak, V0=video0; boot `up 0 min` + RTC `Dec 14
  12:00` + disk ko `c6ed4d96`; no crash lines (rear-gate
  front `STREAMON -1 (Broken pipe)` = usual +1-timeout
  artifact). **Clock-lane 0x0E08 settle CLOSED -> 0137 =
  DATA-lane settle cells 0x0008/0x0408/0x0808/0x0C08
  with the computed value** (0126 proved the 0x0C04/
  0x0C08 block siblings LATCH; upstream
  lane_regs_sm8650[] rows), then 0138+ = upstream-TESTED
  0x0E00-block remainder (0x0E00=0x80 0x0E0C=0xFF
  0x0E14=0x60 0x0E38=0x1F..., non-default-first),
  family-A 0x00-class queued, 0131b recorded. NEW
  PITFALL pinned: the 0113 script's journal grep is
  head-capped at 30 lines - with many inserted readbacks
  the window ends at `0133 COMMON` and 0134/0136/
  RESET_EXIT lines look "skipped" in the .out; ALWAYS
  cross-check `journalctl -b 0 | grep -E '0136|COMBO'`
  before concluding a write was missed. Raw stream
  `b8fa7ea6`/reargate `16f5b5cc`; live qcom-camss
  `c6ed4d96`, imx615 `7e9c998c`, ov64b `e82325d0`,
  series `002d297a` = 85 entries, revert chain head
  `qcom-camss-0134-live d8d5f150`. No reboot pending.
- **0135 PREP 2026-12-14: CSID4 DEEP DIVE (offline +
  online, no phone run) - strongest CSID4-silence
  mechanism found so far
  (`evidence/probes/20261214-0135-prep-csid4-deep-dive-findings.md`)**.
  Decisive ONLINE source: upstream's OWN tested "media:
  qcom: camss: Add Qualcomm SM8650 CAMSS support" v3
  (Zapolskiy, kernelthread.org
  20251017031131.2232687-1, Tested-by Neil Armstrong on
  SM8650-QRD + SM5JN1 sensor, v6.18-rc1) - patch 3/4
  `lane_regs_sm8650[]` is the authoritative D-PHY table:
  clock-lane block `0x0E94/0x0EA0/0x0E90/0x0E98/0x0E30/
  0x0E28/0x0E00=0x80/0x0E0C/0x0E38/0x0E2C/0x0E34/0x0E1C/
  0x0E14/0x0E3C/0x0E04/0x0E20/`**`0x0E08=0x19
  CSIPHY_SETTLE_CNT_LOWER_BYTE`**`/0x0E10`, then the same
  19-cell blocks at 0x0000/0x0400/0x0800/0x0C00 (data
  lanes, differing values 0x0000=0x8e, 0x0038=0xfe).
  Patch 2/4 `csid_res_sm8650[]` uses the SAME
  `csid_ops_gen3` as the fork (re-confirms 0129: no
  0124-class wrong CSID map; techpack 780 offsets
  re-verified cell-by-cell in this dive: 0x7C/0x80,
  0x9C/0xA0, 0xEC+0x10*i, 0x200, 0x500/0x504/0x510,
  vc 26:22, dt 0x10, rup_aup 0x200020).
  **Mechanism (new):** the fork's base 2ph file computes
  T_HS_SETTLE (`csiphy_settle_cnt_calc :73-94`) but
  writes it ONLY into the 0124-proven RAZ/WI offsets
  `LNn_CFG2/3 = 0x004/0x008 + 0x40*n` (0x004/0x044/0x084/
  0x0C4 + 0x008/...); the LIVE SM8650 settle cells are
  the stride-0x400 block cells **0x0008/0x0408/0x0808/
  0x0C08 + clock-lane 0x0E08** - NEVER written with the
  computed value. Without live HS-settle timing the PHY
  lane RX never declares HS validity -> CSID4 captures no
  SOT/EOT packets (ver2 bits 0-12) -> `rx=0`, no SOF ->
  no RUP/buf_done -> only the reset-done `+1`, 0 B:
  fits BOTH halves of the signature (why 0125-0134
  latches didn't help AND why the CSID is silent, not
  just unmasked - 0131 proved the mask itself latches).
  Bonus online note: upstream DT sizes `csid_wrapper` at
  **0x1000** (would cover 0x10) - context for the 0132
  closure, but DT lives in the Image => owner-flash-
  blocked, stays closed for ko hot-swap. CSID-980
  upstream series confirms the gen3 interrupt model
  (buf_done/RUP/SOF from CSID).
  **Ranked 0136+: (1) write the fork's computed
  `settle_cnt` to live `0x0E08` (clock lane, mainline
  0x19), then data-lane `0x0008/0x0408/0x0808/0x0C08`;
  (2) remaining upstream-TESTED 0x0E00-block cells
  `0x0E00=0x80 0x0E04=0x0C 0x0E0C=0xFF 0x0E10=0x52
  0x0E14=0x60 0x0E1C=0x0A 0x0E20=0x00 0x0E28=0x04
  0x0E2C=0x01 0x0E30=0x00 0x0E34=0x0F 0x0E38=0x1F
  0x0E3C=0xB8` (non-default-first per 0133 lesson);
  family-A 0x00-class stays queued; 0131b `0xA4=
  0xFFFFFFF` stays recorded.** No ko/series change:
  live qcom-camss `d8d5f150`, imx615 `7e9c998c`, ov64b
  `e82325d0`, series `ce125bf7` = 84 entries, revert
  chain head `qcom-camss-0133-live 75b49059`.
- **0134 named-cell A/B - SPLIT VERDICT (2026-12-14, boot
  50, run 96): POSITIVE as instrumentation, NEGATIVE for
  streaming - `0x0E94/0x0EA0/0x0E90/0x0E98` combo block
  CLOSED; next 0135 = family-A `0x0094/0x00A0/0x0090/
  0x0098` (`evidence/probes/20261214-0134-run96-combo-block-findings.md`,
  raw `c8890e8c`, gate `0584d47a` - byte-identical to the
  0133 known-good streak). Boot 50 fresh (`up 3 min` +
  RTC 11:38:04), cold boot clean. `CSIPHY4 0134 COMBO:
  0x0E94=0x7 0x0E90=0xf 0x0E98=0x8 0x0EA0=0x0` = all
  three NON-DEFAULT cells latch at source-named 0x0E-class
  offsets, incl. the in-array two-pass `0x0E94 0x00 ->
  [0xD1 usleep] -> 0x07` final value - **7th validated
  cell family**, the re-map model is 7-for-7 on families.
  `0x0EA0 read 0x0` inconclusive-by-construction (write
  == default, 0133 lesson re-applied). Signature
  UNCHANGED: csid4 `+1`/0 B, `en_vc=0x1`/`rx=0`,
  `rx-mask=0x01bfb800` (0131 stays); no crash (0132 out
  of the series holds). Cumulative LATCH map: 0x1000
  enter/exit (0128), 0x1014 (0125), 0x0C04/0x0C08 (0126),
  0x1018/0x101C (0127), 0x102c..0x1054+0x1058 (0130),
  0x108C (0133), 0x0E90/0x0E94/0x0E98 (0134);
  inconclusive: 0x1084, 0x0EA0; RAZ/WI: 0x140/0x144/
  0x1EC/0x1F4/0x0C4/0x0C8/0x1ac+/0x1cc+; crash-class:
  wrapper-at-id4 0x10 (0132, outside reg size 0xC). Next
  0135 = family-A `0x0094=0x00 0x00A0=0x00 0x0090=0x0F
  0x0098=0x08 [0xD1] 0x0094=0x07` (:66-70, the
  0x0000-stride sibling - non-default cells = valid
  spot-checks), then `0x0E00/0x0E0C/0x0E28/0x0E2C/0x0E14/
  0x0E1C/0x0E30/0x0E34/0x0E38` (:86-94); 0131b
  `0xA4=0xFFFFFFF` refinement stays recorded. Live kos:
  qcom-camss `d8d5f150`, imx615 `7e9c998c`, ov64b
  `e82325d0`; revert `qcom-camss-0133-live 75b49059` +
  chain.**
- **0134 BUILT+STAGED 2026-12-14: PHY never-written cell
  A/B #2 - the `0x0E` combo block of techpack 2.3.0
  `csiphy_2ph_v2_3_0_reg[]`
  (`include/cam_csiphy_2_3_0_hwreg.h:61-65`, column-1
  D-PHY): `0x0E94=0x00, 0x0EA0=0x00, 0x0E90=0x0F,
  0x0E98=0x08, usleep_range(0xD1=209us), 0x0E94=0x07` -
  inserted between the 0130 INT_BANK and the 0128
  reset_exit, inline `0134 COMBO:` readback of all four
  cells (`kernels/qcom-sm8650/patches/
  0134-media-camss-csiphy-2ph-0x0e90-0x0e98-combo-block-A-B.patch`,
  commit `5c00d2f`, md5 `ba05882c04d4f050186c6cb669047998`;
  series `ce125bf739e3003b9c75b3a5cad05e0d` = **84
  entries**, md5-verified both sides; forward `git apply
  --check` APPLY-OK on the 0133 tip `dd9b91a40`; build
  `1797244217` exit 0, `applied: 0134` line 84/84, no
  `applied: 0132` line (removal persists), volume ko
  `qcom-camss.ko d8d5f150be2b0a5f82338475da9ec867`
  hop-verified workstation -> `/home/phone/qcom-camss-0134.ko`
  -> installed path, all `d8d5f150`; imx615 `7e9c998c`/
  ov64b `e82325d0` UNTOUCHED).** Write-point evidence:
  `cam_csiphy_core.c:1545` selects `csiphy_2ph_reg` for
  the front's D-PHY NON-combo case ('2PHASE Non combo
  mode reg array selected' - matches live `configure-rx
  cphy=0`) and the :1570+ `CSIPHY_DEFAULT_PARAMS` loop
  writes the array rows IN ORDER with per-row delay;
  the 0125-0130 precedent models that array inside the
  fork's legacy `lanes_enable`, so the hunk preserves the
  row order incl. the `0x0E94` `0x00->0x07` two-pass +
  `usleep_range(209, 214)` (fork file already has
  `linux/delay.h:14` + `usleep_range:60`). 0133 lesson
  applied: `0x0E90=0x0F/0x0E98=0x08/0x0E94=0x07`
  non-default = valid latch spot-checks;
  `0x0E94=0x00/0x0EA0=0x00` inconclusive-by-construction.
  Source-named offsets, no id-scaled extrapolation.
  Revert: `qcom-camss-0133-live.ko
  75b4905991cba2b12e38fa6f9a37f5c3` (backup pre-install)
  + chain 0132 `0f34f106`/0131 `6e54adc9`/0130
  `83973fa4`/0128 `a4fe9798`/0127 `2eb31de2`/0126
  `5147b6e5`/0125 `067d4bed`/0124 `c9ab2714`/0123
  `eff1b677`/0122 `514d4bfe`/0121 `8e1bec8b`/0120
  `54250b8e`/0119 `12647141`/0118 `08c1b5c7` + imx615
  chain. **Owner reboot pending -> boot 50 run 96:
  verify `up 0 min` + RTC + disk ko `d8d5f150`; ko gate
  `--get-format 3280x1856`; rear gate (control); 0113
  stream + journal grep `0134`. Verdict: `COMBO:
  0x0E94=0x7 0x0E90=0xf 0x0E98=0x8 0x0EA0=0x0` = the
  non-default cells latch (7th family); csid4 `+N>1`/raw
  `>0` = FIRST POSITIVE fix; `+1`/0 B = 0x0E combo block
  CLOSED -> 0135 = family-A `0x0094/0x00A0/0x0090/0x0098`
  (:66-70) or the `0x0E00/0x0E0C/0x0E28/...` set
  (:86-94); `0x0E90=0x0` = block RAZ/WI at 0x0E-class
  offsets -> re-rank.**
- **0133 named-cell A/B - SPLIT VERDICT (2026-12-14, boot
  49, run 95): POSITIVE as instrumentation, NEGATIVE for
  streaming - `0x1084/0x108C CLOSED`; next 0134 =
  `0x0E94/0x0EA0/0x0E90/0x0E98` 2ph combo block
  (`evidence/probes/20261214-0133-run95-common-cells-findings.md`,
  raw `55d1d060`, gate `0584d47a` - back ON the known-good
  streak). Boot 49 fresh (`up 0 min` + RTC 11:24:10), cold
  boot clean. `CSIPHY4 0133 COMMON(0x108C): wrote 0x01
  read 0x1` = **0x108C LATCHES at a source-named common
  offset - 6th validated cell family**, the 0125 PREP
  re-map model keeps predicting correctly.
  `COMMON(0x1084): wrote 0x00 read 0x0` =
  **inconclusive-by-construction** (written value == HW
  default, cannot distinguish latch from RAZ/WI) - pinned.
  Signature UNCHANGED: csid4 `+1`/0 B, `en_vc=0x1`/`rx=0`,
  `rx-mask=0x01bfb800` (0131 stays). **The 0132 series
  removal is CONFIRMED as the crash fix: the front 0113
  stream completed normally (no hard reset), live ko back
  in a safe state**; rear control held `+11`/201098240 B.
  Cumulative LATCH map: 0x1000 enter/exit (0128), 0x1014
  (0125), 0x0C04/0x0C08 (0126), 0x1018/0x101C (0127),
  0x102c..0x1054+0x1058 (0130), 0x108C (0133);
  inconclusive: 0x1084; RAZ/WI: 0x140/0x144/0x1EC/0x1F4/
  0x0C4/0x0C8/0x1ac+/0x1cc+; crash-class: wrapper-at-id4
  0x10 (0132, outside reg size 0xC). Next 0134 =
  `csiphy_2ph_v2_3_0_reg[]` :60+ `0x0E94=0x00 0x0EA0=
  0x00 0x0E90=0x0F 0x0E98=0x08` (+ the second
  `0x0E94=0x07` delay-0xD1 row - decide at PREP whether
  to model the usleep), then family-A `0x0094/0x00A0/
  0x0090/0x0098`; 0131b `0xA4=0xFFFFFFF` refinement
  stays recorded. Live kos: qcom-camss `75b49059`,
  imx615 `7e9c998c`, ov64b `e82325d0`; revert
  `qcom-camss-0132-live 0f34f106` + chain.**
- **0133 BUILT+STAGED 2026-12-14: PHY never-written cell
  A/B #1 (top of the re-ranked list after 0130 EXHAUSTED
  the source-named executed-path cells and 0132 CRASHED
  the CSID-wrapper extrapolation) - techpack 2.3.0
  `csiphy_common_reg_2_3_0[]`
  (`include/cam_csiphy_2_3_0_hwreg.h:29-30`) column-1
  D-PHY `0x1084 = 0x00` + `0x108C = 0x01` written in
  `csiphy_lanes_enable` AFTER the 0125 `LANE_ENABLE`
  (techpack order `cam_csiphy_core.c:2812-2833`:
  `enable_hw`/lane-selection -> common regs ->
  `config_dev`; `__csiphy_prgm_common_data:394-435`
  `CSIPHY_DEFAULT_PARAMS` :415 writes `reg_data` as-is on
  enable), inline `0133 COMMON(0x1084/0x108C):` readbacks
  (`kernels/qcom-sm8650/patches/
  0133-media-camss-csiphy-2ph-0x1084-0x108c-common-A-B.patch`,
  commit `ee8cdf6`, md5 `401af27ac8d8e289a5c67127aefbca08`).
  **Series hygiene: 0132 REMOVED from `series`** (its
  CSID4 `IO_PATH_CFG0`-at-`0x10` bus-abort would
  hard-crash every front stream of every future build;
  the patch FILE stays tracked as pinned evidence, same
  convention as 0119) - series `eee1906c12f1e87a259cfc34d1fe4afb`
  = **83 entries** (82 pre-0132 + 0133), md5-verified
  both sides; forward `git apply --check` APPLY-OK on the
  0132-free 0131 tip `5b73ffc15`; build `1797243709`
  exit 0, `applied: 0133` line 83/83 and **NO
  `applied: 0132` line** (removal confirmed in the
  build log), volume ko `qcom-camss.ko
  75b4905991cba2b12e38fa6f9a37f5c3` hop-verified
  workstation -> `/home/phone/qcom-camss-0133.ko` ->
  installed path, all `75b49059`; imx615 `7e9c998c`/
  ov64b `e82325d0` UNTOUCHED.** Offsets source-named -
  no id-scaled extrapolation (0132 pitfall respected);
  2ph file front-executed only (0121), rear C5 gate =
  control. Replay note pinned: the first hunk-generation
  replay ran on the un-rsynced 0132-tip mirror
  (`REPLAYED 83`, tip `62e56efc6`) - 0133 hunks touch
  only `camss-csiphy-2ph-1-0.c` (which 0132 does not),
  so the diff is content-identical to the 0131-tip base,
  verified by APPLY-OK on the 0132-free tip. Revert:
  `qcom-camss-0132-live.ko 0f34f1065ef48fddf5991cfda9cc3955`
  (backup pre-install) + chain 0131 `6e54adc9`/0130
  `83973fa4`/0128 `a4fe9798`/0127 `2eb31de2`/0126
  `5147b6e5`/0125 `067d4bed`/0124 `c9ab2714`/0123
  `eff1b677`/0122 `514d4bfe`/0121 `8e1bec8b`/0120
  `54250b8e`/0119 `12647141`/0118 `08c1b5c7` + imx615
  chain. **Owner reboot pending -> boot 49 run 95:
  verify `up 0 min` + RTC + disk ko `75b49059`; ko gate
  `--get-format 3280x1856`; rear gate (control: must stay
  +11/201098240 B); 0113 stream + journal grep `0133`.
  Verdict: `0133 COMMON(0x1084): wrote 0x00 read 0x0` =
  RAZ/WI or `read 0x0` default-latch check; `read 0x1`
  on 0x108C = cell latches; csid4 `+N>1`/raw `>0` =
  FIRST POSITIVE fix; `+1`/0 B = 0x1084/0x108C CLOSED ->
  0134 = `0x0E94/0x0EA0/0x0E90/0x0E98` 2ph combo block
  (`csiphy_2ph_v2_3_0_reg[]` :60+) or family-A
  `0x0094/0x00A0/0x0090/0x0098`.**
- **0132 named-cell A/B - HARD CRASH, hypothesis
  UNTESTABLE (2026-12-14, boot 47, run 94): the first
  in-loop kernel hard reset of the A/B series -
  `evidence/probes/20261214-0132-run94-io-path-cfg0-findings.md`
  (stream `2b48595c` truncated at 188 B, journal `1d8c4f5e`,
  gate `fd8f2027`). Boot 47 fresh, ko gate PASSED, rear
  C5 control PASSED with 0132 live (`+11`/201098240 B,
  `fd8f2027` variant); then during the 0113 front stream
  the journal shows `CSID0 IO_PATH_CFG0(0x0)` +
  `CSID1 IO_PATH_CFG0(0x4)`: `wrote 0x101 read 0x101` x2
  each but **NO `CSID4 (0x10)` line EVER** - hard stop
  11:12:09 mid-CSIPHY1-disable, NO panic/Oops line,
  EMPTY pstore, RTC-at-epoch self-reboot to boot 48 =
  synchronous bus abort on an UNMAPPED offset.
  **Root cause pinned offline**: `sm8650.dtsi:5453`
  `csid_wrapper` reg `0xacb6000` **size 0xC** = only ids
  0-2 (0x0/0x4/0x8) mapped; the fork's `0x4*id` formula
  extrapolates to `0x10` OUTSIDE the devm region. Both
  references agree: mainline `is_lite` return + techpack
  full-780/880 `io_path_cfg0_addr = {0x0,0x4,0x8}` (no
  id-3+ entry in ANY table) + lite780 `.need_top_cfg = 0`
  (`cam_ife_csid_hw_ver2.c:4973` 'top not supported') -
  the skips are CORRECT for SM8650. **IO_PATH_CFG0-for-
  lite CLOSED as untestable-with-sources** (not
  falsified: no source names an id-4 addr; extending the
  DT reg size = unsourced guess + owner-flash-blocked).
  NEW PITFALL pinned: before writing ANY wrapper/global
  reg at an id-scaled offset, check the DT reg SIZE -
  a bus abort gives NO panic line, NO pstore, only a
  silent reset + RTC-at-epoch. Live ko stays `0f34f106`
  (revert `qcom-camss-0131-live 6e54adc9` ready): the
  **front 0113 stream is UNSAFE until 0133 supersedes
  it**; ko gate + rear gate are safe with this ko; boot
  48 clean, no owner flash needed. Next 0133 = PHY
  never-written cells at source-named offsets
  (`0x1084/0x108C` common first), 0131b `0xA4=0xFFFFFFF`
  refinement stays recorded.**
- **0132 BUILT+STAGED 2026-12-14: CSID-side named-cell A/B
  #2 (0129 PREP candidate 2 - the BIGGEST live-vs-dead
  asymmetry) - drop the `is_lite` early return in
  `__csid_configure_wrapper` (`camss-csid-gen3.c:164`) so
  CSID4-lite writes `CSID_IO_PATH_CFG0` =
  `OUTPUT_IFE_EN|INTERNAL_CSID` (`0x101`) at
  `csid_wrapper_base + 0x4*id` (`:18-20`), inline `0132
  IO_PATH_CFG0(0x10):` readback
  (`kernels/qcom-sm8650/patches/
  0132-media-camss-csid-gen3-io-path-cfg0-lite-A-B.patch`,
  commit `ff17b3a`, md5 `59f43f458ce6aa3b6c6836573858ce0a`;
  series `f736587d656f5c85f4d2fe60894018b7` = **83
  entries**, md5-verified both sides; forward `git apply
  --check` APPLY-OK on the 0131 tip `6d277aab0`; build
  `1797242877` exit 0 (HEAD reset `9359fc74` first - no
  offline trap), `applied: 0132` line 83/83, volume ko
  `qcom-camss.ko 0f34f1065ef48fddf5991cfda9cc3955`
  hop-verified workstation -> `/home/phone/qcom-camss-0132.ko`
  -> installed path, all `0f34f106`; imx615 `7e9c998c`/
  ov64b `e82325d0` UNTOUCHED).** NEW PREP evidence
  pinned this round: **BOTH references skip the wrapper
  for lite** - mainline via the fork's `is_lite` return
  AND techpack 6.1 via `.need_top_cfg = 0`
  (`cam_ife_csid_lite780.h:1054`) short-circuiting
  `cam_ife_csid_ver2_program_top()`
  (`cam_ife_csid_hw_ver2.c:4973-4977` 'top not
  supported') - so this A/B tests whether SM8650's
  `csid_lite1` actually needs the `OUTPUT_IFE_EN`
  path-enable despite both skips. Cell identity
  cross-checked vs the full-780 table:
  `io_path_cfg0_addr = {0x0,0x4,0x8}`
  (`cam_ife_csid780.h:1386`; fork `CSID_IO_PATH_CFG0
  (csid)=0x4*csid` matches), `out_ife_en_shift_val = 8`
  (`:1398` = fork `OUTPUT_IFE_EN 0x100`),
  `io_path_cfg_rst_val = 1` (`:1405` = fork
  `INTERNAL_CSID 1`); `csid->id=4` -> offset `0x10` (only
  known addr for id 4, no source contradiction).
  Crash-safety: `csid_wrapper_base` is the GLOBAL camss-DT
  reg (`camss.c:4929-4937`), already non-NULL - rear
  csid0 writes through it every run; the write is a no-op
  on csid0/1/2 (same `0x101`), rear C5 gate = explicit
  control. Revert: `qcom-camss-0131-live.ko
  6e54adc96d6e50cca2fd5d6d8acac7b1` (backup pre-install) +
  chain 0130 `83973fa4`/0128 `a4fe9798`/0127 `2eb31de2`/
  0126 `5147b6e5`/0125 `067d4bed`/0124 `c9ab2714`/0123
  `eff1b677`/0122 `514d4bfe`/0121 `8e1bec8b`/0120
  `54250b8e`/0119 `12647141`/0118 `08c1b5c7` + imx615
  chain. **Owner reboot pending -> boot 47 run 94: verify
  `up 0 min` + RTC + disk ko `0f34f106`; ko gate
  `--get-format 3280x1856`; rear gate (control: must stay
  +11/201098240 B); 0113 stream + journal grep `0132`.
  Verdict: `0132 IO_PATH_CFG0(0x10): wrote 0x101 read
  0x101` on CSID4 = lite wrapper cell latches; csid4
  `+N>1`/raw `>0` = FIRST POSITIVE fix (lite output path
  enable); `+1`/0 B = IO_PATH_CFG0-at-0x10 CLOSED ->
  0133+ = PHY never-written cells (`0x1084/0x108C`
  common, `0x0E94/0x0EA0/0x0E90/0x0E98` combo,
  `0x0094/0x00A0/0x0090/0x0098` family A) or the
  recorded `0xA4=0xFFFFFFF` clear-all refinement (0131b);
  read `0x0` = wrapper offset wrong for lite4 -> re-check
  `csid_wrapper_base` reg mapping in DT.**
- **0131 named-cell A/B - SPLIT VERDICT (2026-12-14, boot
  46, run 93): POSITIVE as instrumentation, NEGATIVE for
  streaming - `0xA0-at-0x01bfb800 CLOSED`; next 0132 = the
  `is_lite`-skipped `CSID_IO_PATH_CFG0` wrapper write
  (`evidence/probes/20261214-0131-run93-rx-irq-mask-findings.md`,
  raw `a086c753`, gate `fd8f2027`). Boot 46 fresh (`up 0
  min` + RTC 10:57:59), cold boot clean. **`CSID4 0131
  RX_IRQ_MASK(0xA0): wrote 0x01bfb800 read 0x1bfb800`** -
  the never-written CSID-side cell LATCHES on the lite
  core (not RAZ/WI) and on all four CSIDs of the shared
  gen3 ops; 0110 `rx-mask` readback moved from
  `0x00000000` (HW default) to `0x01bfb800` - first
  non-zero in any run. Signature UNCHANGED: csid4 `+1`/0
  B, `en_vc=0x1`/`rx=0` (`rx=0` in ISR is consistent with
  no packets arriving upstream). **Live-path control
  HELD**: rear +11/201098240 B; gate md5 `fd8f2027` is
  byte-identical to the known run-88 `V0=[/dev/video0]`
  variant (racy enumeration line + fresh-boot `0 -> 11`
  counters, diff-pinned vs run-92 `543d0b35`, no
  behavioral change). Next 0132: un-skip the `is_lite`
  early return in `__csid_configure_wrapper` (:164) and
  write `CSID_IO_PATH_CFG0` (OUTPUT_IFE_EN |
  INTERNAL_CSID) at `csid_wrapper_base` for CSID4 - the
  working rear csid0 DOES write it (biggest live-vs-dead
  asymmetry per 0129); recorded refinement variant:
  techpack `0xA4 = 0xFFFFFFF` clear-all at enable
  (`cam_ife_csid_hw_ver2.c:5207`) as a 0131b value if a
  re-rank needs it. Live kos: qcom-camss `6e54adc9`,
  imx615 `7e9c998c`, ov64b `e82325d0`; revert
  `qcom-camss-0130-live 83973fa4` + chain 0128
  `a4fe9798`/0127 `2eb31de2`/0126 `5147b6e5`/0125
  `067d4bed`/0124 `c9ab2714`/0123 `eff1b677`/0122
  `514d4bfe`/0121 `8e1bec8b`/0120 `54250b8e`/0119
  `12647141`/0118 `08c1b5c7` + imx615 chain.**
- **0131 BUILT+STAGED 2026-12-14: FIRST CSID-side named-cell
  A/B (0129 PREP candidate 1, top of the re-ranked
  never-written list after 0130 EXHAUSTED the executed-path
  PHY re-map cells) - `CSID_CSI2_RX_IRQ_MASK` (fork
  `camss-csid-gen3.c:45` = `0xA0`) written `0x01bfb800` in
  `csid_reset()` after the `CSID_TOP_IRQ_MASK` write,
  inline `0131 RX_IRQ_MASK(0xA0):` readback
  (`kernels/qcom-sm8650/patches/
  0131-media-camss-csid-gen3-0xa0-rx-irq-mask-A-B.patch`,
  commit `de56626`, md5 `939add46ab74f08716cb894f9972bb9a`;
  series `18ce1169689efd2456fa0bf72c21489b` = **82
  entries**, md5-verified both sides; forward `git apply
  --check` APPLY-OK on the 0130 tip `70da01903`; build
  `1797241878` exit 0, `applied: 0131` line 82/82, volume
  ko `qcom-camss.ko 6e54adc96d6e50cca2fd5d6d8acac7b1`
  hop-verified workstation -> `/home/phone/qcom-camss-0131.ko`
  -> installed path, all `6e54adc9`; imx615 `7e9c998c`/
  ov64b `e82325d0` UNTOUCHED).** Value source pinned:
  upstream's own NAMED write `CSI2_RX_IRQ_ERROR_MASK =
  0x01bfb800` (sa8775p `[PATCH 33/45]`, 0129 online
  corroboration) - the only source-named non-zero value
  for 0xA0. NEW PREP-read nuance pinned: techpack 6.1
  itself writes `irq_mask_all = 0xFFFFFFF` to
  `irq_clear_addr = 0xA4` at CSID enable
  (`cam_ife_csid_hw_ver2.c:5207`; addresses
  `cam_ife_csid_lite780.h:490-493`, value `:523`) and the
  ONLY 0xA0 write is `0x0` at stop (`:5845`) - so techpack
  leaves 0xA0 at HW default too; the `0xA4` clear-all is
  a candidate refinement if 0131 is NEGATIVE, but 0xA0 +
  0x01bfb800 is the source-named cell for this A/B.
  Placement rationale: `csid_reset()` is where techpack
  touches the RX irq bank at enable; `CSID_TOP_IRQ_MASK`
  stays `0x2001` (no rx bit) so the enabled error bits
  cannot storm the top IRQ. **Control note (new for CSID
  patches): gen3 is SHARED by the working rear csid0 -
  the rear C5 gate (+11/201098240 B) is the explicit
  control for regression on the live path; 0110 stream
  log will also show `rx-mask=0x01bfb800` on csid0/1/2.**
  Revert: `qcom-camss-0130-live.ko 83973fa40eb269498e8b3cb
  7111b6a21` (backup pre-install) + chain 0128 `a4fe9798`/
  0127 `2eb31de2`/0126 `5147b6e5`/0125 `067d4bed`/0124
  `c9ab2714`/0123 `eff1b677`/0122 `514d4bfe`/0121
  `8e1bec8b`/0120 `54250b8e`/0119 `12647141`/0118
  `08c1b5c7` + imx615 chain. **Owner reboot pending ->
  boot 46 run 93: verify `up 0 min` + RTC + disk ko
  `6e54adc9`; ko gate `--get-format 3280x1856`; rear gate
  (control: must stay +11/201098240 B); 0113 stream +
  journal grep `0131`. Verdict: `0131 RX_IRQ_MASK(0xA0):
  wrote 0x01bfb800 read 0x1bfb800` = cell latches; csid4
  `+N>1`/raw `>0` = FIRST POSITIVE since the re-map
  (RX-error gating); `+1`/0 B = 0xA0-at-0x01bfb800 CLOSED
  -> 0132 = un-skip `is_lite` + `CSID_IO_PATH_CFG0`
  wrapper write (biggest live-vs-dead asymmetry per
  0129), with the techpack `0xA4=0xFFFFFFF` clear-all as
  the alternate value for a 0131b if latching fails or
  partial read `0x0` = 0xA0 RAZ/WI on lite.**
- **0130 named-cell A/B - SPLIT VERDICT (2026-12-14, boot
  45, run 92): POSITIVE as offset proof, NEGATIVE for
  streaming - INT-bank-at-0x102c+ CLOSED and the 0125 PREP
  executed-path source-named re-map list is now **EXHAUSTED**
  (`evidence/probes/20261214-0130-run92-int-bank-findings.md`,
  raw `143c628f`, gate `543d0b35`). Boot 45 fresh (`up 2 min`
  + RTC 10:42:39), cold boot clean, imx615 back on the usual
  `3-0010` (run 91's `4-0010` was the racy renumber).
  `CSIPHY4 0130 INT_BANK: 0x102c=0xff 0x1034=0xfb
  0x1048=0xef 0x1054=0xff status(0x10B0)=0xff` - all four
  spot-checked bank cells LATCH: FIFTH and LAST
  source-named re-map family validated (0x1000 0128,
  0x1014 0125, 0x0C04/0x0C08 0126, 0x1018/0x101C 0127,
  0x102c-0x1054+0x1058 0130). Techpack order confirmed in
  the log (RESET_ENTER -> config -> LANE_ENABLE -> LN3 ->
  T_INIT/T_WAKEUP -> INT_BANK -> RESET_EXIT). NEW
  observation pinned: `status(0x10B0)=0xff` survives the
  W1C clear (re-latch or default - not actionable without
  the PHY irq line). Signature UNCHANGED: csid4 `+1`/0 B,
  `en_vc=0x1`/`rx=0`, all 0124-0128 readbacks identical.
  **Every cell the fork's 2ph file writes AND techpack
  names has now been A/B'ed - the fork-in-the-road from
  the 0128 findings arrived: remaining suspects are cells
  the fork NEVER writes.** Re-ranked: 0131 = CSID
  `CSID_CSI2_RX_IRQ_MASK=0xA0` write (upstream-named
  `CSI2_RX_IRQ_ERROR_MASK 0x01bfb800`), 0132 = un-skip the
  `is_lite` early return + write `CSID_IO_PATH_CFG0`
  (working rear csid0 DOES - biggest live-vs-dead
  asymmetry), 0133+ = PHY never-written cells
  (`0x1084/0x108C` common, `0x0E94/0x0EA0/0x0E90/0x0E98`
  combo, `0x0094/0x00A0/0x0090/0x0098` family A), one per
  A/B. Gate md5 `543d0b35` break vs `0584d47a` = ORDERING
  artifact pinned honestly (a plain `rear-verify.sh` call
  without the S_FMT fix ran first, raising `before` counters
  `0 -> 11` to `1 -> 12` - DELTAS +11/201098240 B and raw
  bytes identical, no behavioral change). Build gotcha
  pinned: `f096e87` `FAP_OFFLINE=1` default + volume HEAD
  != `9359fc74` after replay = 3 VOID exit-128 builds
  before `reset --hard` fixed it. Live kos: qcom-camss
  `83973fa4`, imx615 `7e9c998c`, ov64b `e82325d0`; revert
  `qcom-camss-0128-live a4fe9798` + chain.**
- **0130 BUILT+STAGED 2026-12-14: 0125 PREP candidate 5 -
  the LAST source-named cell on the executed-path re-map
  list - INT bank `csiphy_irq_reg_2_3_0[]` :48-58
  (`0x102c..0x1054`, column-1 D-PHY values
  ff,ff,fb,ff,7f,ff,ff,ef,ff,ff,ff; 0x64 @0x1054 is the
  cphy column) + W1C clear `0x1058`
  read-modify-write (`cam_csiphy_soc.c:126-141`), inserted
  in `csiphy_lanes_enable` BETWEEN the 0127 readbacks and
  the 0128 reset_exit - exactly techpack's order
  (`cam_csiphy_cphy_irq_config()` `cam_csiphy_core.c:1150-1170`
  writes the bank right before the config EXIT :1600);
  inline `0130 INT_BANK:` dev_info proves 0x102c/0x1034/
  0x1048/0x1054 latch + status `0x10B0`
  (`cam_csiphy_2_3_0_hwreg.h:2174-2175`)
  (`kernels/qcom-sm8650/patches/
  0130-media-camss-csiphy-2ph-0x102c-0x1054-int-bank-A-B.patch`,
  commit `adbb1c0`, md5 `cdd8bd082bfc9c7408dfc334dd52b56b`;
  series `1d2f85fb2e2bd3f2766a3d99c6afe285` = **81
  entries**, md5-verified workstation+mini-vm mirror both
  sides; forward `git apply --check` APPLY-OK on the
  0128-tip tree `dbe0620e0`). Hunk generation: clean
  replay `REPLAYED 80` on `9359fc74` (volume tree),
  `0130-fix.py` anchor insert, `git diff HEAD~1 HEAD`
  2158 bytes. **Build gotcha pinned: `f096e87` made
  `fap-waffle-build.sh` default `FAP_OFFLINE=1`
  (`--network=none`), and `fetch_tree` (:215-222) hits
  github ONLY if volume HEAD != `$WAFFLE_COMMIT` - the
  replay/apply-check left HEAD at `dbe0620e0`, so three
  builds died exit 128 `Could not resolve host` at log
  line 1; `git reset --hard 9359fc74 && git clean -fdq`
  before `atlh waffle-build --detach` fixed it (build
  `1797240671` exit 0, `applied: 0130` line 81/81,
  `applied:` total 81).** Volume ko
  `qcom-camss.ko 83973fa40eb269498e8b3cb7111b6a21`
  hop-verified workstation `/tmp/opencode` -> phone
  `/home/phone/qcom-camss-0130.ko` -> installed disk path
  (all three `83973fa4`); imx615 `7e9c998c`/ov64b
  `e82325d0` UNTOUCHED (single variable; fresh-build
  ov64b `d4d39664` noted but not staged - 0130 diff
  touches no ov64b source). Revert: `qcom-camss-0128-live
  .ko a4fe979847ff9c7580b30c6b273885f3` (backup taken
  pre-install) + chain 0127 `2eb31de2`/0126 `5147b6e5`/
  0125 `067d4bed`/0124 `c9ab2714`/0123 `eff1b677`/0122
  `514d4bfe`/0121 `8e1bec8b`/0120 `54250b8e`/0119
  `12647141`/0118 `08c1b5c7` + imx615 chain. **Owner
  reboot pending -> boot 45 run 92: verify `up 0 min` +
  RTC + disk ko `83973fa4`; ko gate `--get-format 3280x1856`;
  rear gate; 0113 stream + journal grep `0130`. Verdict:
  `INT_BANK: 0x102c=0xff 0x1034=0xfb 0x1048=0xef
  0x1054=0xff` LATCH = 5th re-map family validated; csid4
  `+N>1`/raw `>0` = FIRST POSITIVE fix (PHY IRQ masking
  gated delivery); `+1`/0 B = INT bank CLOSED - the
  executed-path source-named re-map list is then
  EXHAUSTED (0x1000/0x1014/0x0C04-0x0C08/0x1018-0x101C/
  0x102c-0x1054) - re-rank to never-written cells
  (family A 0x0090-class, 0x1084/0x108C common, 0x0E00
  combo blocks per 0130 diff context) + the 0129 CSID-side
  candidates (0131: `CSID_CSI2_RX_IRQ_MASK=0xA0`, 0132:
  lite-skipped `CSID_IO_PATH_CFG0`).**
- **0129 PREP - OFFLINE CSID4-LITE AUDIT (2026-12-14, source
  diff + online mainline corroboration, no run): the
  CSID-block answer to "what are we missing"
  (`evidence/probes/20261214-0129-prep-csid4-lite-audit-
  findings.md`). RENUMBER: 0129 = this audit, the queued
  PHY INT-bank A/B becomes **0130**. Facts: `csid_res_
  sm8650[]` (camss.c:3426) binds CSID4 = `csid_lite1`
  (0xacd0000) `.is_lite = true` `.hw_ops = csid_ops_gen3`
  - ALL CSID instrumentation (0074/0110/ISR) is in the
  EXECUTED gen3 file (no 0121-style dead-file VOID on the
  CSID side). `configure-rx cfg0=0x00532103` DECODED
  bit-exact: lanes 3 | assign 0x3210<<4 | PHY_NUM_SEL
  (4+base_idx 1)=5 <<20 | D-PHY. Techpack 780 `:1356
  phy_sel_base_idx = 1` + `lite780.h:494 cfg0_addr 0x200/
  cfg1 0x204` = IDENTICAL encodings/offsets to the fork -
  CSID offsets are NOT a 0124-class wrong map. `top=0x1`
  = TOP_IRQ_STATUS_RESET_DONE (BIT(0)) - CSID4's reset
  strobe COMPLETES; `en_vc=0x1` is the SOFTWARE shadow
  (camss-csid.c:1300), not HW. `is_lite` deltas in the
  executed file: wrapper `CSID_IO_PATH_CFG0` write
  SKIPPED (:164 early return - rear's working csid0 DOES
  write it) + buf_done offset 1 vs 14; RDI offsets same
  (not 690). CAMCC has NO `ife_lite_csid_src` mux - the
  PHY->CSID data-path binding is ONLY the PHY_NUM_SEL
  field. Online: mainline gen3 also never writes
  CSID_CSI2_RX_IRQ_MASK (rx-mask=0 = mainline behavior)
  but upstream IS adding it (`CSI2_RX_IRQ_ERROR_MASK
  0x01bfb800`, sa8775p PATCH 33/45) with the same
  PHY_NUM_SEL formula (SM8750 v8). Closed: binding,
  offsets, PHY_NUM_SEL value, reset-done, rx-mask parity.
  Remaining ranked CSID candidates (0131+): (1) write
  `CSID_CSI2_RX_IRQ_MASK=0xA0` (upstream-named 0x01bfb800)
  on the executed gen3 file; (2) the lite-skipped
  `CSID_IO_PATH_CFG0` wrapper write (untested vs SM8650);
  (3) sensor-side 0111 unchanged. Live kos: qcom-camss
  `a4fe9798`, imx615 `7e9c998c`, ov64b `e82325d0`.**
- **0128 named-cell A/B - SPLIT VERDICT (2026-12-14, boot
  44, run 91): POSITIVE as offset proof, NEGATIVE for
  streaming - RESET-at-0x1000 CLOSED (`evidence/probes/
  20261214-0128-run91-0x1000-reset-findings.md`, raw
  `75a3b732`, gate `f877fd98`). Boot 44 fresh (`up 0 min`
  + RTC 10:06:27), cold boot clean - imx615 on racy bus
  `4-0010` this boot (scripts auto-detect). `CSIPHY4 0128
  RESET_ENTER(0x1000): wrote 0x01 read 0x1` + `RESET_EXIT
  (0x1000): wrote 0x02 read 0x2` - 0x1000 LATCHES at both
  points: 4th 0125 PREP re-map family validated (0x1014,
  0x0C04/0x0C08, 0x1018/0x101C, 0x1000). Fork's own
  `post-RESET(0x140): 0x0` stays dead alongside
  (dual-map). Signature UNCHANGED: csid4 `+1`/0 B,
  `en_vc=0x1`/`rx=0`, all other readbacks identical.
  Cumulative map: LATCH = 0x1000/0x1014/0x0C04-0x0C08/
  0x1018-0x101C; RAZ/WI = 0x140/0x144/0x1EC/0x1F4/0x0C4/
  0x0C8/0x1ac+/0x1cc+. Gate md5 `f877fd98` break vs
  `0584d47a` = ONLY the two `Unable to parse link (22)`
  lines from the `4-0010` entity rename (diff pinned, no
  numeric change). ONLY remaining source-named re-map on
  the executed-path list: INT bank 0x102c..0x1054 +
  clear 0x1058 + status 0x10B0 (candidate 5); if 0129
  also NEGATIVE, remaining suspects shift to cells the
  fork NEVER writes (family A 0x0090-class, 0x1084/
  0x108C, 0x0E00 combo blocks) - PREP re-ranking, not
  another same-shape A/B. **Next 0129 = irq bank
  0x102c..0x1054 (values ff,ff,fb,ff,7f,ff,ff,ef,ff,ff,
  64 @:48-58) + 0x1058 clear + 0x10B0 status reads,
  inline proof + 0113 gate.** Live kos: qcom-camss
  `a4fe9798`, imx615 `7e9c998c`, ov64b `e82325d0`;
  revert chain 0127 `2eb31de2`/0126 `5147b6e5`/0125
  `067d4bed`/0124 `c9ab2714`/0123 `eff1b677`/0122
  `514d4bfe`/0121 `8e1bec8b`/0120 `54250b8e`/0119
  `12647141`/0118 `08c1b5c7` + imx615 chain.**
- **0128 BUILT+STAGED 2026-12-14: PREP candidate 4 named-cell
  A/B (re-ranked by 0125-0127 elimination) - the RESET cell
  at the techpack 2.3.0 offset: `0x1000 = 0x01`
  (`csiphy_reset_enter_reg_2_3_0[]` :38) BEFORE the config
  writes at function start, `0x1000 = 0x02`
  (`csiphy_reset_exit_reg_2_3_0[]` :42, 2PH exit) AFTER all
  config + lane_enable writes at function end - matching
  techpack's own order (reset_enter -> config ->
  lane_enable -> reset_exit). `0x1000` has NEVER been
  written by any prior patch and gates the PHY block's
  reset state; the fork's proven-dead 0x140 stays. Inline
  `0128 RESET_ENTER/RESET_EXIT(0x1000): wrote 0x.. read
  0x..` = latch proof at both points; 0122-0127
  instrumentation retained.** Patch `06b0605` md5
  `e70cd2e6`, series `1e729556` 80 entries; hunk
  diff-generated on the 79-patch replayed volume tree
  (parent `1a05a77b0` = 0127, blob `654f87c1f..45077b94a`,
  diff md5 `a9cd49ec`, reverse apply-check OK). Build
  `1797239066` exit 0, `applied: 0128` line **80/80**,
  writes @117/@251 in built source; volume `qcom-camss.ko
  a4fe979847ff9c7580b30c6b273885f3`, `imx615 7e9c998c`
  identical. Hop-verified staging; on-disk `qcom-camss
  a4fe9798`, NEW revert `qcom-camss-0127-live.ko
  2eb31de2` (chain: 0126 `5147b6e5`, 0125 `067d4bed`,
  0124 `c9ab2714`, 0123 `eff1b677`, 0122 `514d4bfe`,
  0121 `8e1bec8b`, 0120 `54250b8e`, 0119 `12647141`,
  0118 `08c1b5c7`); `ov64b e82325d0` unchanged.
  Pre-build volume `reset --hard 9359fc74 + clean -fdq`
  as pinned. **OWNER REBOOT PENDING -> boot 44 run 91:
  verify disk `qcom-camss a4fe9798` + `up 0 min`, re-scp
  tmpfs helpers, cold-boot `-110` check, ko gate FIRST,
  rear gate C5 FIRST, then 0113 stream + `journalctl |
  grep -E '0128|0127|0126|0125|0124|0122'` SEPARATELY.
  Verdict rule: `RESET_ENTER ... read 0x1` + `RESET_EXIT
  ... read 0x2` = 0x1000 real per re-map; `+N>1`/raw
  `>0` alongside = FIRST POSITIVE fix (reset state was
  gating every other cell's writes); `+1`/0 B alongside
  = RESET CLOSED, leaving only PREP candidate 5 (INT
  bank 0x102c..0x1054 + clear 0x1058) on the executed-
  path list; ENTER read 0x0 = 0x1000 RAZ/WI too - re-
  check re-map.**
- **0127 named-cell A/B - SPLIT VERDICT (2026-12-14, boot
  43, run 90): POSITIVE as offset proof, NEGATIVE for
  streaming - T_INIT/T_WAKEUP CLOSED as sole missing cells
  (`evidence/probes/20261214-0127-run90-0x1018-0x101c-
  findings.md`, raw `f0bc7db3`, gate `0584d47a` - C5
  streak byte-identical). Boot 43 fresh (`up 0 min` + RTC
  09:59:00), cold boot clean, ko gate FIRST. `CSIPHY4 0127
  T_INIT/T_WAKEUP(0x1018/0x101C): wrote 0x01/0x7a read
  0x1/0x7a` - both techpack common-timing cells LATCH:
  the 0125 PREP re-map now validated for THREE families
  (0125 global 0x1014, 0126 per-lane 0x0C04/0x0C08, 0127
  common 0x1018/0x101C). The fork's own `post-T_INIT(0x1EC):
  0x0`/`post-T_WAKEUP(0x1F4): 0x0` stay dead alongside
  (dual-map pattern re-confirmed). Signature UNCHANGED:
  csid4 `+1`/0 B, `en_vc=0x1`/`rx=0`, all other readbacks
  identical. Cumulative map pinned: LATCH = 0x1014,
  0x0C04/0x0C08, 0x1018/0x101C; RAZ/WI = 0x140/0x144/
  0x1EC/0x1F4/0x0C4/0x0C8/0x1ac+/0x1cc+. Remaining
  source-named re-maps: RESET 0x140->0x1000 (enter 0x01
  @:38, exit 0x02 @:42) and INT bank 0x1ac+/0x1cc+->
  0x102c..0x1054+0x1058. Ordering caveat re-pinned: the
  pair lands at END of lanes_enable after the dead 0x140
  write; since 0x1000 is still never written, RESET is now
  the HIGHEST-ranked remaining candidate (it gates the
  block's reset state). **Next 0128 = `0x1000=0x01`
  reset-enter before config + `0x1000=0x02` reset-exit at
  end, inline proof + 0113 gate; INT bank stays
  candidate 5.** Live kos: qcom-camss `2eb31de2`, imx615
  `7e9c998c`, ov64b `e82325d0`; revert chain 0126
  `5147b6e5`/0125 `067d4bed`/0124 `c9ab2714`/0123
  `eff1b677`/0122 `514d4bfe`/0121 `8e1bec8b`/0120
  `54250b8e`/0119 `12647141`/0118 `08c1b5c7` + imx615
  chain.**
- **0127 BUILT+STAGED 2026-12-14: PREP candidate 3 named-cell
  A/B - techpack 2.3.0 `csiphy_common_reg_2_3_0` timing
  offsets **`0x1018` (T_INIT class, `0x01`) + `0x101C`
  (T_WAKEUP class, `0x7A`)** appended at the end of
  `csiphy_lanes_enable` on the executed 2ph path - the
  cells the CSID `en_vc=0x1`/`rx=0` signature most
  directly implicates (0124 proved the fork's 0x1EC/0x1F4
  RAZ/WI; 0126 closed lane3). The fork's dead writes
  stay; single new variable = the 0x1018/0x101C pair.
  Inline `0127 T_INIT/T_WAKEUP(0x1018/0x101C): wrote
  0x01/0x7a read 0x%x/0x%x` = latch proof; 0122-0126
  instrumentation retained.** Patch `6e6a281` md5
  `21b17754`, series `db122099` 79 entries; hunk
  diff-generated on the 78-patch replayed volume tree
  (parent `2c1ec710a` = 0126, blob `66edb70d7..654f87c1f`,
  diff md5 `d2a3a7d3`, reverse apply-check OK). Build
  `1797238635` exit 0, `applied: 0127` line **79/79**,
  writes @226 in built source; volume `qcom-camss.ko
  2eb31de2cb375973b32345226ce7671f`, `imx615 7e9c998c`
  identical. Hop-verified staging; on-disk `qcom-camss
  2eb31de2`, NEW revert `qcom-camss-0126-live.ko
  5147b6e5` (chain: 0125 `067d4bed`, 0124 `c9ab2714`,
  0123 `eff1b677`, 0122 `514d4bfe`, 0121 `8e1bec8b`,
  0120 `54250b8e`, 0119 `12647141`, 0118 `08c1b5c7`);
  `ov64b e82325d0` unchanged. Pre-build volume
  `reset --hard 9359fc74 + clean -fdq` as pinned. **OWNER
  REBOOT PENDING -> boot 43 run 90: verify disk
  `qcom-camss 2eb31de2` + `up 0 min`, re-scp tmpfs
  helpers, cold-boot `-110` check, ko gate FIRST, rear
  gate C5 FIRST, then 0113 stream + `journalctl | grep
  -E '0127|0126|0125|0x124|0122'` SEPARATELY. Verdict
  rule: `read 0x1/0x7a` = T_INIT/T_WAKEUP offsets real
  per the re-map; `+N>1`/raw `>0` alongside = FIRST
  POSITIVE fix (timing cells were the hole); `+1`/0 B
  alongside = T_INIT/T_WAKEUP CLOSED as sole missing
  cells, remaining dead-cell re-maps: RESET 0x140->
  0x1000 (enter 0x01/exit 0x02) then INT bank
  0x1ac+->0x102c..0x1054; `read 0x0/0x0` = 0x1018/0x101C
  wrong, re-check PREP table.**
- **0126 named-cell A/B - SPLIT VERDICT (2026-12-14, boot
  42, run 89): POSITIVE as per-lane offset proof, NEGATIVE
  for streaming - lane3 CLOSED as sole missing cell
  (`evidence/probes/20261214-0126-run89-lane3-0x0c04-
  findings.md`, raw `3246c4f1`, gate `0584d47a` - the
  byte-identical C5 streak RESUMES after 0125's racy
  `V0=[/dev/video0]` break). Boot 42 fresh (`up 0 min` +
  RTC 09:51:55), cold boot clean, ko gate FIRST. `CSIPHY4
  0126 LN3(0x0C04/0x0C08): wrote 0x10/0x31 read 0x10/0x31`
  - family-B per-lane stride (lane3 base 0x0C00+0x04/0x08)
  LATCHES: the 0125 PREP re-map is now validated for BOTH
  0x1000-family globals (0125: 0x1014) AND 0x400-stride
  per-lane families. The fork's own 0x0C4/0x0C8 readbacks
  stay 0x0 alongside (both maps coexist: 0x40-stride
  RAZ/WI, 0x400-stride live). Signature UNCHANGED: csid4
  `+1`/0 B, `en_vc=0x1`/`rx=0`, all other 0124/0125
  readbacks identical. Cumulative live-cell map pinned:
  0x1014 + 0x0C04/0x0C08 LATCH; 0x140/0x144/0x1EC/0x1F4/
  0x0C4/0x0C8/0x1ac+/0x1cc+ RAZ/WI. Remaining dead cells
  to re-map: T_INIT 0x1EC->0x1018, T_WAKEUP
  0x1F4->0x101C, RESET 0x140->0x1000, INT bank
  0x1ac+->0x102c..0x1054. **Next 0127 = PREP candidate 3:
  `0x1018` (T_INIT, techpack 0x01) + `0x101C` (T_WAKEUP,
  0x7A), inline proof + 0113 gate.** Live kos: qcom-camss
  `5147b6e5`, imx615 `7e9c998c`, ov64b `e82325d0`;
  revert chain 0125 `067d4bed`/0124 `c9ab2714`/0123
  `eff1b677`/0122 `514d4bfe`/0121 `8e1bec8b`/0120
  `54250b8e`/0119 `12647141`/0118 `08c1b5c7` + imx615
  chain.**
- **0126 BUILT+STAGED 2026-12-14: PREP candidate 2 named-cell
  A/B - lane3 `CFG2/CFG3`-class cells at the techpack 2.3.0
  family-B stride: `0x0C04` (lane base 0x0C00+0x04) = 0x10
  and `0x0C08` (+0x08, `CSIPHY_SETTLE_CNT_LOWER_BYTE`
  class) = `settle_cnt` - the SAME values the fork loop
  computes, so the single new variable is the CORRECT
  STRIDE (0124 proved 0x0C4/0x0C8 RAZ/WI). Inline `0126
  LN3(0x0C04/0x0C08): wrote 0x10/0x%x read 0x%x/0x%x` =
  latch proof; 0122-0125 instrumentation retained.** Patch
  `2721c0e` md5 `de013759`, series `85f2a95f` 78 entries;
  hunk diff-generated on the 77-patch replayed volume tree
  (parent `dd28614a5` = 0125, blob `874d95c55..66edb70d7`,
  diff md5 `c700c993`, reverse apply-check OK). Build
  `1797238172` exit 0, `applied: 0126` line **78/78**,
  writes @208 in built source; volume `qcom-camss.ko
  5147b6e5912949d780bb7f08f0f4fb73`, `imx615 7e9c998c`
  identical. Hop-verified staging; on-disk `qcom-camss
  5147b6e5`, NEW revert `qcom-camss-0125-live.ko
  067d4bed` (chain: 0124 `c9ab2714`, 0123 `eff1b677`,
  0122 `514d4bfe`, 0121 `8e1bec8b`, 0120 `54250b8e`, 0119
  `12647141`, 0118 `08c1b5c7`); `ov64b e82325d0`
  unchanged. Pre-build volume `reset --hard 9359fc74 +
  clean -fdq` as pinned. **OWNER REBOOT PENDING -> boot
  42 run 89: verify disk `qcom-camss 5147b6e5` +
  `up 0 min`, re-scp tmpfs helpers, cold-boot `-110`
  check, ko gate FIRST, rear gate C5 FIRST, then 0113
  stream + `journalctl | grep -E '0126|0125|0124|0122'`
  SEPARATELY. Verdict rule: `CSIPHY4 0126 LN3(0x0C04/
  0x0C08): wrote 0x10/0x31 read 0x10/0x31` = lane3 cells
  EXIST at the family-B stride (re-map validated per-lane)
  - if csid4 still `+1`/0 B, lane3 is CLOSED as the sole
  missing cell and candidate 3 (`0x1018/0x101C` T_INIT/
  T_WAKEUP) is next; `read 0x0/0x0` = family-B lane3
  offset wrong too (re-check 0x0C00 base); `+N>1`/raw
  `>0` = FIRST POSITIVE.**
- **0125 named-cell A/B - SPLIT VERDICT (2026-12-14, boot
  41, run 88): POSITIVE as offset proof, NEGATIVE for
  streaming (`evidence/probes/20261214-0125-run88-0x1014-
  lane-enable-findings.md`, raw `9479e628`, gate
  `fd8f2027`). Boot 41 fresh (`up 0 min` + RTC 09:44:17),
  cold boot clean, ko gate FIRST. `CSIPHY4 0125
  LANE_ENABLE(0x1014): wrote 0xd5 read 0xd5` - the
  techpack 2.3.0 `0x1014` offset **LATCHES** on CSIPHY4:
  the 0125 PREP re-map's 0x1000-family global offsets are
  VALIDATED as the real 2.3.0 register space (first
  techpack-offset write to survive the 0124 RAZ/WI
  screen). But the `0xd5` write ALONE does not move the
  signature: csid4 `+1`/0 B, `en_vc=0x1`/`rx=0`, all
  0124/0122 readbacks unchanged alongside. Rear gate C5
  numbers byte-identical; md5 differs from the `0584d47a`
  streak ONLY via the known racy `V0=[/dev/video2]->[0]`
  enumeration line (diff pinned in findings). Sequence
  unknown pinned: fork writes 0x1014 BEFORE the
  (RAZ/WI) 0x140/0x1EC/0x1F4; techpack's own order is
  reset-enter 0x1000=0x01 -> config -> lane_enable ->
  reset_exit 0x1000=0x02. **Next 0126 = PREP candidate 2:
  per-lane family B at the RIGHT stride - `LN3_CFG2=0x0C04`
  / `LN3_CFG3=0x0C08` (lane3 base 0x0C00+0x04/0x08, the
  cells 0124 proved dead at 0x0C4/0x0C8), same inline
  proof + 0113 gate.** Live kos: qcom-camss `067d4bed`,
  imx615 `7e9c998c`, ov64b `e82325d0`; revert chain 0124
  `c9ab2714`/0123 `eff1b677`/0122 `514d4bfe`/0121
  `8e1bec8b`/0120 `54250b8e`/0119 `12647141`/0118
  `08c1b5c7` + imx615 chain.**
- **0125 BUILT+STAGED 2026-12-14: FIRST techpack named-cell
  write A/B on the executed 2ph front path (0125 PREP
  candidate 1) - adds the techpack 2.3.0
  `csiphy_lane_en_reg_2_3_0` offset **`0x1014`
  CSIPHY_LANE_ENABLE** with the techpack encoding
  `BIT7 | BIT(pos*2)` per enabled lane (data pos 0..3 +
  LN_CLK=1 -> **0xd5**, matching the live 6.1 techpack rear
  log 0xd5 from 0118); the fork's proven-dead `0x144`
  GLBL_PWR_CFG write stays untouched (single new
  variable). Inline `0125 LANE_ENABLE(0x1014): wrote 0x%x
  read 0x%x` dev_info = latch proof; 0122/0123/0124
  instrumentation retained.** Patch `c68b369` md5
  `f60fbe2c`, series `f6529819` 77 entries; hunk
  diff-generated on the 76-patch replayed volume tree
  (parent `26220d2f0` = 0124, blob `a19dfde29..874d95c55`,
  diff md5 `5cc9d4ef`, reverse apply-check OK). Build
  `1797237460` exit 0, `applied: 0125` line **77/77**,
  write @154 in built source; volume `qcom-camss.ko
  067d4bed50f39122bdd9e4ef9eb1c474`, `imx615 7e9c998c`
  identical. Hop-verified staging; on-disk `qcom-camss
  067d4bed`, NEW revert `qcom-camss-0124-live.ko
  c9ab2714` (chain: 0123 `eff1b677`, 0122 `514d4bfe`,
  0121 `8e1bec8b`, 0120 `54250b8e`, 0119 `12647141`, 0118
  `08c1b5c7`); `ov64b e82325d0` unchanged. Pre-build
  volume `reset --hard 9359fc74 + clean -fdq` as pinned.
  **OWNER REBOOT PENDING -> boot 41 run 88: verify disk
  `qcom-camss 067d4bed` + `up 0 min`, re-scp tmpfs
  helpers, cold-boot `-110` check, ko gate FIRST, rear
  gate C5 FIRST, then 0113 stream + `journalctl | grep
  -E '0125|0124|0122'` SEPARATELY. Verdict rule: `CSIPHY4
  0125 LANE_ENABLE(0x1014): wrote 0xd5 read 0xd5` (latch =
  offset confirmed real) + streaming `+1`/0 B unchanged =
  NEGATIVE for the cell VALUE but PROOF the 0x1014 offset
  exists; `read 0xd5` + csid4 `+N>1`/raw `>0` = FIRST
  POSITIVE fix candidate on the executed path; `read 0x0`
  = 0x1014 ALSO RAZ/WI (re-map offset wrong - check
  0x1014 against 0125 PREP again). Streaming is the
  SUBJECT variable this time, not inert.**
- **0125 PREP - offline techpack->fork 2ph OFFSET RE-MAP
  pinned (2026-12-14, source diff, no run): the
  0124-demanded table (`evidence/probes/20261214-0125-
  techpack-2ph-offset-remap-findings.md`). Techpack
  `cam_csiphy_2_3_0_hwreg.h:2177` **`size_offset_betn_lanes
  = 0x400`** (SAME in 2.1.0:906 and 2.2.0:2186 - the
  0x400/0x1000 layout is constant across techpack gens,
  so mainline's `2ph-1-0` v1.0 map matches NO techpack
  generation) and globals live at 0x1000-family:
  `0x1014 LANE_ENABLE` (techpack value 0xd5), `0x1018=0x01`/
  `0x101C=0x7A` (T_INIT/T_WAKEUP candidates), `0x1000`
  reset (enter 0x01/exit 0x02 @:38/:42), irq bank
  `0x102c..0x1054` (@:48-58), clear0 `0x1058`, status0
  `0x10B0`, glbl_irq_cmd `0x1028` (@:2174-2176); per-lane
  family B (timing) `0x0000/0x0400/0x0800/0x0C00/0x0E00`
  +0x04 (CFG2-equiv, 0x0C) +0x08 (`SETTLE_CNT_LOWER_BYTE`,
  CFG3-equiv) - lane3 = **0x0C04/0x0C08**, NOT the fork's
  0x0C4/0x0C8. Maps every 0124-confirmed RAZ/WI cell to a
  source-named techpack offset. OPEN (pinned, not
  resolved): lanes0-2 latch at 0x044/0x084 INSIDE the
  lane0 0x400-block range while lane3 0x0C4 reads 0 -
  partial-decode vs aliasing undiscriminated, don't build
  on it. **0125 candidates (ranked, one/run on the
  executed 2ph file): (1) `0x1014=0xd5` LANE_ENABLE (fork's
  0x144/0x1F proven dead), (2) lane3 `0x0C04=0x10/0x0C08=
  settle`, (3) `0x1018`/`0x101C` T_INIT/T_WAKEUP, (4)
  `0x108C bit0` - the 0119 cell NOW on the executed file,
  (5) `0x102c..0x1054` irq bank; each with 0122-style
  inline readback proof.** Live kos unchanged: qcom-camss
  `c9ab2714`, imx615 `7e9c998c`, ov64b `e82325d0`.**
- **0124 OBSERVATIONAL - POSITIVE, DECISIVE (2026-12-14,
  boot 40, run 87): class (a) self-clearing REFUTED, class
  (b) UNIMPLEMENTED OFFSET (RAZ/WI) CONFIRMED on the
  executed front path (`evidence/probes/20261214-0124-
  run87-inline-readbacks-findings.md`, raw `b560df6a`, gate
  `0584d47a` - **6th byte-identical rear C5**). Boot 40
  fresh (`up 0 min` + RTC 09:11:44), cold boot clean, ko
  gate FIRST. The inline `0124 post-*` reads AT THE WRITE
  SITE (same timestamp, immediately after each writel):
  `post-T_INIT(0x1EC): 0x0`, `post-T_WAKEUP(0x1F4): 0x0`,
  `post-PWR_CFG(0x144): wrote 0x1f read 0x0` (smoking gun),
  `post-CFG2/CFG3(lane3 0x0C4/0x0C8): 0x0`, `post-
  INT_MASK/CLEAR(lane0..3 0x1ac+/0x1cc+): 0x0` - NO
  transient latch at any of 8 sites kills (a); lanes0-2
  `CFG2 0x004../CFG3 0x008..` latch `0x10/0x31` and
  `GLBL_RESET 0x140` exists, so the fork `csiphy_ops_
  2ph_1_0` define map is WRONG for SM8650 CSIPHY4 at the
  named cells (fits `HW Version = 0x00`). Mechanistic
  candidate for the `en_vc=0x1`/`rx=0` signature: the
  enable never programs wake/init timings, lane3, or PHY
  interrupts. 0118 axis RE-MAPPED: techpack
  `cam_csiphy_2_3_0_hwreg.h` (0x1000-family) offsets are
  now the authoritative comparison. **Next 0125: offline
  exact offset table techpack-vs-fork restricted to the
  CONFIRMED-RAZ/WI cells, then write-side A/B programming
  the techpack offsets on the executed path (one named
  cell per run) - first true fix candidate.** Live kos:
  qcom-camss `c9ab2714`, imx615 `7e9c998c`, ov64b
  `e82325d0`; revert chain 0123 `eff1b677`/0122
  `514d4bfe`/0121 `8e1bec8b`/0120 `54250b8e`/0119
  `12647141`/0118 `08c1b5c7` + imx615 chain.**
- **0124 BUILT+STAGED 2026-12-14: (a)-vs-(b) discriminator -
  keeps the 0123 ladder but CAPTURES each post-write `readl`
  into `u32 rd` and `dev_info`s it IMMEDIATELY after the
  write (8 `0124 post-` sites: T_INIT 0x1EC, T_WAKEUP 0x1F4,
  PWR_CFG 0x144 wrote-vs-read, RESET 0x140 wrote-vs-read,
  per-lane CFG2/CFG3/INT_MASK/INT_CLEAR); the 0122
  end-of-function dev_info stays as the second observation
  point. No write changes.** Patch `b8b732e` md5
  `b100a0f4`, series `d04ed940` 76 entries; hunk
  diff-generated on the 75-patch replayed volume tree
  (parent `f126ed16b` = 0123, diff md5 `4c9088e0`, reverse
  apply-check OK; first attempt assert-failed - `int i = 0;`
  also exists in `lanes_disable`, anchored on the
  lanes_enable declaration pair). Build `1797235791` exit
  0, `applied: 0124` line **76/76**, 8 inline sites in
  built source; volume `qcom-camss.ko
  c9ab271478c1ccafb310aa24b8b11afd`, `imx615 7e9c998c`
  identical. Hop-verified staging; on-disk `qcom-camss
  c9ab2714`, NEW revert `qcom-camss-0123-live.ko eff1b677`
  (chain: 0122 `514d4bfe`, 0121 `8e1bec8b`, 0120
  `54250b8e`, 0119 `12647141`, 0118 `08c1b5c7`); `ov64b
  e82325d0` unchanged. Pre-build volume `reset --hard
  9359fc74 + clean -fdq` as pinned. **OWNER REBOOT
  PENDING -> boot 40 run 87: verify disk `qcom-camss
  c9ab2714` + `up 0 min`, re-scp tmpfs helpers, cold-boot
  `-110` check, ko gate FIRST, rear gate C5 FIRST, then
  0113 stream + `journalctl | grep 0124` AND `grep 0122`
  SEPARATELY. Verdict rule: CSIPHY4 `0124 post-*` inline
  reads NON-ZERO (e.g. T_INIT=0x1, PWR_CFG=0x1F,
  CFG2=0x10, CFG3=0x31, INT=0x3f, lane3 included) while
  the 0122 end-of-function line reads 0x0 = (a)
  self-clearing CONFIRMED; inline reads ALREADY 0x0 =
  (b) unimplemented offset/RAZ-WI - the 0118 techpack
  `cam_csiphy_2_3_0_hwreg.h` offset re-map becomes the
  fix direction. Streaming expected unchanged +1/0 B
  (observational).**
- **0123 OBSERVATIONAL - hypothesis (c) posted-write ordering
  REFUTED (2026-12-14, boot 39, run 86): the 0048-style
  `readl`-after-every-`writel` ladder (14 sites) in the
  executed 2ph `csiphy_lanes_enable` produced
  BYTE-IDENTICAL 0122 readouts - globals `reset=0x0
  pwr=0x0 tinit=0x0 twake=0x0`, lane3 `cfg2/3=0x0`, whole
  INTERRUPT bank `0x0`, lanes0-2 `0x10/0x31` (journal
  09:05:03 vs run-85 08:55:27 value-for-value). Same-offset
  readl forces the flush, so ordering is NOT the class;
  0122's (a) self-clearing vs (b) unimplemented/unclocked
  offset remain - the lane3-at-0x0C4-zero-while-lanes0-2-
  latch pattern fits RAZ/WI on offsets this CSIPHY4
  revision does not implement (also fits `HW Version =
  0x00`). `evidence/probes/20261214-0123-run86-readl-ladder-
  findings.md`, raw `d76b83f0`, gate `0584d47a` - **5th
  byte-identical rear C5**. Boot 39 fresh (`up 0 min` +
  RTC 09:03:14), cold boot clean, ko gate FIRST; streaming
  signature UNCHANGED (`cfg0=0x00532103`/`en_vc=0x1`/`rx=0`/
  `+1`/0 B, window `09:05:03..09:05:18`). **Proposed 0124:
  LOG each ladder readl's return INLINE (dev_info per
  write) - transient latch then 0 = (a) self-clearing;
  already-0 inline = (b) wrong offsets, making the 0118
  techpack `cam_csiphy_2_3_0_hwreg.h` offset RE-MAP the
  fix direction.** Live kos: qcom-camss `eff1b677`,
  imx615 `7e9c998c`, ov64b `e82325d0`; revert chain 0122
  `514d4bfe`/0121 `8e1bec8b`/0120 `54250b8e`/0119
  `12647141`/0118 `08c1b5c7` + imx615 chain.**
- **0123 BUILT+STAGED 2026-12-14: 0048-style posted-write
  ladder INSIDE the executed 2ph `csiphy_lanes_enable` -
  one `readl_relaxed` (same offset) after EVERY
  `writel_relaxed` (globals T_INIT 0x1EC/T_WAKEUP 0x1F4/
  PWR_CFG 0x144/RESET 0x140 + per-lane CFG2/CFG3/
  INTERRUPT_MASKn/CLEARn; 14 readl sites in the built
  source). Tests 0122 hypothesis (c) ordering; the 0122
  end-of-function `0122 2ph` dev_info is the readout -
  readl has no hardware side effect.** Patch `1001a80`
  md5 `ae74964f`, series `fd3d4a70` 75 entries; hunk
  diff-generated on the 74-patch replayed volume tree
  (parent `318635a26` = 0122, blob `ff58c703d..5902bc0c4`,
  diff md5 `fe122c8f`, reverse apply-check OK; first
  attempt assert-failed on two-tab indentation -
  function-body writes are single-tab). Build
  `1797235261` exit 0, `applied: 0123` line **75/75**;
  volume `qcom-camss.ko eff1b6773da3126caf4c184e1d591ba7`,
  `imx615 7e9c998c` identical. Hop-verified staging;
  on-disk `qcom-camss eff1b677`, NEW revert
  `qcom-camss-0122-live.ko 514d4bfe` (chain: 0121
  `8e1bec8b`, 0120 `54250b8e`, 0119 `12647141`, 0118
  `08c1b5c7`); `ov64b e82325d0` unchanged. Pre-build
  volume `reset --hard 9359fc74 + clean -fdq` as pinned.
  **OWNER REBOOT PENDING -> boot 39 run 86: verify disk
  `qcom-camss eff1b677` + `up 0 min`, re-scp tmpfs
  helpers, cold-boot `-110` check, ko gate FIRST, rear
  gate C5 FIRST, then 0113 stream + `journalctl | grep
  0122` SEPARATELY. Verdict rule: `CSIPHY4 0122 2ph`
  globals + `lane3` + INT bank NON-ZERO with the ladder =
  hypothesis (c) ordering CONFIRMED (fix class trivial:
  add ordering to the real write path); still 0x0 = (c)
  REFUTED, (a) self-clearing / (b) unclocked sub-bank
  remain. Streaming expected unchanged +1/0 B
  (observational).**
- **0122 OBSERVATIONAL - POSITIVE as instrumentation
  (2026-12-14, boot 38, run 85): first live readbacks INSIDE
  the executed front enable file + NEW source-named anomaly
  (`evidence/probes/20261214-0122-run85-2ph-readbacks-
  findings.md`, raw `aff17dda`, gate `0584d47a` - 4th
  byte-identical rear C5). Boot 38 fresh (`up 0 min` +
  fresh RTC 08:53:48), cold boot clean, ko gate FIRST.
  CSIPHY4 `0122 2ph` at the stream window start: ALL FOUR
  GLOBALS read ZERO right after their own writes
  (`reset=0x0 pwr=0x0 tinit=0x0 twake=0x0` vs written
  T_INIT=1/T_WAKEUP=1/PWR_CFG=0x1F (lane_mask 0xF),
  GLBL_RESET=0 expected); per-lane (data pos 0,1,2,3 +
  CLK=1): lanes0-2 `cfg2=0x10 cfg3=0x31` LATCH, **lane3
  (0x0C4/0x0C8) reads 0x0**, clock-lane write lands on
  lane1 again, and the whole `INTERRUPT_MASKn/CLEARn`
  bank (0x1ac+/0x1cc+) reads 0x0 despite `writel(0x3f)`;
  `HW Version = 0x00`. Streaming signature UNCHANGED
  (read-only): `cfg0=0x00532103`/`en_vc=0x1`/`rx=0`/`+1`/
  0 B. Hypotheses for 0123 to discriminate (not facts):
  (a) self-clearing/write-strobe regs (partial pattern
  argues against a uniform rule); (b) unclocked CSIPHY4
  sub-bank at lanes_enable (consistent with HW Version
  0x00); (c) posted-write ordering - 2ph file has NO
  readl-after-writel ladder (the 3ph 0048 sites do).
  **Proposed 0123: 0048-style per-write `readl` ladder
  inside the 2ph `csiphy_lanes_enable` (observational) -
  if lane3/globals latch with the ladder, class (c);
  else (a)/(b) remain.** Live kos: qcom-camss `514d4bfe`,
  imx615 `7e9c998c`, ov64b `e82325d0`; revert chain
  0121 `8e1bec8b`/0120 `54250b8e`/0119 `12647141`/
  0118 `08c1b5c7` + imx615 chain.**
- **0122 BUILT+STAGED 2026-12-14: first instrumentation INSIDE
  the EXECUTED front enable file `camss-csiphy-2ph-1-0.c`
  (0121 binding correction) - read-only `0122 2ph` dev_info
  of globals `GLBL_RESET(0x140)/GLBL_PWR_CFG(0x144)/
  T_INIT_CFG0(0x1EC)/T_WAKEUP_CFG0(0x1F4)` + per-lane
  `LNn_CFG2/CFG3/INTERRUPT_MASKn/CLEARn` after
  `csiphy_lanes_enable`'s write loop; no register writes
  change. `#include "camss.h"` added (build `1797234623`
  exit 2 - the 2ph file lacked the complete `struct camss`
  the 3ph file gets; compile-only fix).** Patch `b344751`
  md5 `8edb1882`, series `a4e5e6b5` 74 entries; hunk
  diff-generated on the 73-patch replayed volume tree
  (parent `452793b49` = 0121, blob `9d67e7fa6..ff58c703d`,
  diff md5 `7111724a`, reverse apply-check OK). Build
  `1797234705` exit 0, `applied: 0122` line **74/74**,
  dev_info @144; volume `qcom-camss.ko
  514d4bfe49f2a548ec70ec60a3ef3ba3`, `imx615 7e9c998c`
  identical. Hop-verified staging; on-disk `qcom-camss
  514d4bfe`, NEW revert `qcom-camss-0121-live.ko 8e1bec8b`
  + 0120 `54250b8e` + 0119 `12647141` + 0118 `08c1b5c7`;
  `ov64b e82325d0` unchanged. Pre-build volume `reset
  --hard 9359fc74 + clean -fdq` as pinned. **OWNER REBOOT
  PENDING -> boot 38 run 85: verify disk `qcom-camss
  514d4bfe` + `imx615 7e9c998c` + `up 0 min`, re-scp tmpfs
  helpers, cold-boot `-110` check, ko gate FIRST, rear gate
  C5 FIRST, then `0113-stream-3280-row-cells.sh` +
  `journalctl | grep '0122'` SEPARATELY (script filter
  lacks the tag). Readout: `CSIPHY4 0122 2ph: reset= pwr=
  tinit= twake=` + `CSIPHY4 0122 laneN: cfg2= cfg3= mask=
  clear=` (lanes 0..3 + clk=4) - the live 2-phase values
  the 0118 techpack re-map must target; expect CSIPHY0/1/2
  silent (3ph file, no 0122 hunks). Streaming should equal
  the `+1`/0 B baseline (read-only).**
- **0121 CLOSED VOID-front #2 (2026-12-14, boot 37, run 84):
  the DEEPER correction - SM8650 `csiphy_res_sm8650` binds
  **CSIPHY4 to `csiphy_ops_2ph_1_0`** (`camss-csiphy-2ph-
  1-0.c:97` lanes_enable, a file with NO 0048/0119/0120/0121
  hunks), NOT `csiphy_ops_3ph_1_0` as 0118 claimed at
  `camss.c:3321` (that line is another PHY's entry). 0119
  AND 0121 both patched the dead 3ph file for the front;
  0120's "CSIPHY4 takes the gen1 else-branch" reading is
  also SUPERSEDED (the absent gen2 dev_info just reflects
  the other file). `evidence/probes/20261214-0121-run84-
  2ph-binding-findings.md`, raw `998f6f52`, gate `0584d47a`
  (3rd byte-identical C5 run: ko healthy for the 3ph PHYs).
  Boot 37 fresh (`up 0 min` + fresh RTC 08:39:49), cold boot
  clean, ko gate FIRST; site census: 61 `site-34..45/
  up-pwrdn` hits ALL CSIPHY0/1/2 (08:40:46), CSIPHY4 ZERO -
  only core anchors (`set_power_legacy` 1-5,
  `stream_on_legacy` pre/site-10..12, `b0=0xff`); `0121
  gen1 cells`: no kernel line for any PHY; streaming `+1`/
  0 B baseline (inert). The ACTUAL front enable writes
  (2ph file :108-:136): `T_INIT_CFG0(0x1EC)=1`,
  `T_WAKEUP_CFG0(0x1F4)=1`, `GLBL_PWR_CFG(0x144)=0x1|
  lane_mask<<1`, `GLBL_RESET(0x140)=combo<<4`, per-lane
  `CFG2=0x10 CFG3=settle INTERRUPT_MASKn=0x3f CLEARn=0x3f`;
  0118's techpack-vs-fork cell inventory must be RE-MAPPED
  against this file (mainline 2ph map 0x140/0x144/0x1EC/
  0x1F4 vs techpack 0x1000/0x1014/0x108C). `0x108C` stays
  OPEN-untested on the executed path. Next 0122: readback
  instrumentation INSIDE `camss-csiphy-2ph-1-0.c` + fresh
  techpack `cam_csiphy_2_3_0_hwreg.h` diff vs the CORRECT
  file. Live kos: qcom-camss `8e1bec8b` (live for CSIPHY0/
  1/2/3/5, inert for CSIPHY4), imx615 `7e9c998c`, ov64b
  `e82325d0`; revert `qcom-camss-0120-live.ko 54250b8e` +
  0119 `12647141` + 0118 `08c1b5c7`.**
- **0121 BUILT+STAGED 2026-12-14: 0119's named cell MOVED to
  the EXECUTED gen1 branch - `csiphy_lanes_enable` else-side
  `writel_relaxed(0x01, ... + 0x8c)` after
  `csiphy_gen1_config_lanes` (0120 proved CSIPHY4 runs the
  gen1 branch; 0119's gen2 write was dead for the front),
  plus read-only `0121 gen1 cells` dev_info of
  ctrl0/ctrl4(0x1010)/ctrl5(0x1014)/ctrl6/ctrl7/0x108C -
  names the still-missing live gen1 values for 0118's open
  `0x1014` candidate.** Patch `b52e648` md5 `7394e3b7`,
  series `1c314e4a` 73 entries; hunk diff-generated on the
  72-patch replayed volume tree (parent `23b1bff7d` = 0120,
  blob `6b77f4686..eab56b65c`, diff md5 `47326014`, reverse
  apply-check OK). Build `1797233863` exit 0, `applied: 0121`
  line **73/73**, source dev_info @2288 + 2x `0x8c=0x01`
  writes (gen2 branch 0119 + gen1 branch 0121); volume
  `qcom-camss.ko 8e1bec8b0bccbf196ab0d6619aba7489`, `imx615
  7e9c998c` identical. Hop-verified staging; on-disk
  `qcom-camss 8e1bec8b`, NEW revert `qcom-camss-0120-live.ko
  54250b8e` + `qcom-camss-0119-live.ko 12647141` +
  `qcom-camss-0118-live.ko 08c1b5c7`; `ov64b e82325d0`
  unchanged. Front A/B vs run 83 = exactly ONE executed
  write (+ readbacks); the gen2 0119 write stays live on
  CSIPHY0/1/2 - rear C5 validated on it twice (runs 82+83
  byte-identical `0584d47a`). Pre-build volume `reset --hard
  9359fc74 + clean -fdq` as pinned. **OWNER REBOOT PENDING
  -> boot 37 run 84: verify disk `qcom-camss 8e1bec8b` +
  `imx615 7e9c998c` + `up 0 min`, re-scp tmpfs helpers
  (`/tmp/ov64b-recover.sh 3064cce0`, `/tmp/0116-gate.sh
  06d6b374`), cold-boot `-110` check, ko gate FIRST
  (`3280x1856 crop:(0,608)/6560x3712`), rear gate C5 FIRST,
  then `0113-stream-3280-row-cells.sh` (`d59dfe8a`) +
  `journalctl | grep '0121 gen1 cells'` (the 0113 script's
  filter does NOT include the new tag - grep separately, as
  run 83 showed). Readout: `CSIPHY4 0121 gen1 cells:
  ctrl0= ctrl4= ctrl5= ctrl6= ctrl7= c8c=` - if `ctrl5`
  already equals techpack `0xd5` the 0x1014 candidate is
  falsified; else the delta names the 0122 forcing A/B.
  Streaming verdict vs `+1`/0 B closes 0x108C on the live
  branch or POSITIVES it.**
- **0120 OBSERVATIONAL - POSITIVE as instrumentation, and
  it CORRECTS the ledger: CSIPHY4 never logs the gen2-cell
  `dev_info`; it executes the `csiphy_lanes_enable` gen1
  (3ph) else-branch [SUPERSEDED by 0121: CSIPHY4 never
  calls the 3ph lanes_enable at all - it is bound to
  `csiphy_ops_2ph_1_0`, a different file], so 0119's
  `0x108C=0x01` (gen2 branch
  only) was DEAD CODE for the front - 0119 NEGATIVE is
  SUPERSEDED (VOID-front, 4th phantom-build-class event;
  the ko itself was authentic - rear C5 exact on it).**
  `evidence/probes/20261214-0120-run83-gen2-cells-diag-
  findings.md`, raw `92e5bd8c`, gate `0584d47a` (run-83 rear
  gate BYTE-IDENTICAL to run 82's - deterministic script).
  Boot 36 (`up 0 min`, RTC stale at boot as usual), cold
  boot clean, disk ko `54250b8e` hop-verified, ko gate
  FIRST. Live gen2 cells: CSIPHY0/1/2 all `ctrl0=0x1
  ctrl5=0x2a ctrl6=0x1 ctrl7=0x7a c84=0x0 c8c=0x1` -
  `ctrl5=0x2a` matches the techpack WORKING rear log exactly
  (0110 `lineage-dmesg.txt:1641`), validating the fork's
  gen2 lane_enable computation on the path that uses it
  (c8c=0x1 = 0119's write in effect on the rear, C5 still
  exact). CSIPHY4's 0048 sites 10-12 prove `lanes_enable`
  ran, but the 0120 line is absent = gen1 else-branch
  (`ctrl6 PWRDN_B`/`ctrl7 0x02`/`ctrl0 0x00`/
  `csiphy_gen1_config_lanes`, then `for i=11..21 writel(0,
  CTRLn(i))` = the 0x102C..0x1054 zeroing 0118 named).
  Consequences: `0x108C` cell RE-OPENED for the gen1 path;
  the `0x1014` candidate still has NO live CSIPHY4 value;
  0118 comparisons must target the gen1 branch (`CTRLn` =
  `offset + 0x4*n`). Live kos: qcom-camss `54250b8e`,
  imx615 `7e9c998c`, ov64b `e82325d0`; revert
  `qcom-camss-0119-live.ko 12647141` + `qcom-camss-0118-
  live.ko 08c1b5c7`.**
- **0119 CLOSED NEGATIVE (2026-12-14, boot 35, run 82):
  [SUPERSEDED by 0120: the write lived in the gen2 branch
  CSIPHY4 never enters - VOID-front, cell re-opened]**
  CSIPHY4 gen2 enable `0x108C 0x00 -> 0x01` (techpack 2.3.0
  `csiphy_common_reg_2_3_0` named cell, first host-ko A/B of
  the hunt) keeps the identical signature (`evidence/probes/
  20261214-0119-run82-0x108c-0x01-findings.md`, raw
  `4293eca0`, gate `0584d47a`). Boot 35 fresh (`up 0 min` +
  fresh RTC 08:20:39), cold boot clean (`3-0010`/`6-0010`),
  disk ko `qcom-camss 1264714141` (hop-verified) + imx615
  `7e9c998c` + ov64b `e82325d0`; ko gate `3280x1856
  crop:(0,608)/6560x3712` FIRST; rear gate exact C5 `+11`/
  201098240 B - doubles as host-ko validation (same ko
  serves ov64b/lyt808/imx581, all baselines match);
  readout full 15 s window, all power/enable sites
  `b0=0xff` (0x10B0 latch unchanged by the cell),
  `configure-rx cfg0=0x00532103`, `en_vc=0x1`/
  `rx=0x00000000`, `+1`/0 B. 0118 axis: lane grid (a) +
  `0x108C` (b) closed; OPEN named cells: `0x1014`
  lane_enable value (techpack `0xd5`; fork needs a live
  ctrl5 readback probe or direct-forcing A/B) and
  `0x102c..0x1054` irq-mask bank; techpack CSID
  `cam_ife_csid_hw_ver2.c` diff still queued. Revert:
  `qcom-camss-0118-live.ko 08c1b5c7` (NEW). Live kos:
  qcom-camss `12647141`, imx615 `7e9c998c`, ov64b
  `e82325d0`.**
- **0119 BUILT+STAGED 2026-12-14: FIRST A/B touching
  `qcom-camss.ko` since the cell hunt resumed - gen2 enable-path
  CSIPHY cell `0x108C 0x00 -> 0x01` (techpack 2.3.0
  `csiphy_common_reg_2_3_0 {0x108C, 0x01, mask 0x01}`, named by
  the 0118 source diff, `camss-csiphy-3ph-1-0.c`
  `csiphy_lanes_enable`; the 0x84=0 write kept = single cell).**
  Patch `22d4952` md5 `75a02f72`, series `ac2ace25` 71 entries;
  hunk diff-generated on the 70-patch replayed volume tree
  (parent `13e22cbac` = 0117, blob `b3f72d738..17c9ddb2d`, diff
  md5 `84ab99fe`, `git apply --check --reverse` APPLY-CHECK-OK;
  hunk lands after the 0048 `0x10B0` dev_info anchor at
  line ~2111). Build `1797232615` exit 0, `applied: 0119` line
  **71/71**, source shows `writel_relaxed(0x01, ... + 0x8c)` @
  2115; volume `qcom-camss.ko 126471414085abf7691943e6f0733f4d`,
  `imx615 7e9c998c` (identical to live - untouched), `ov64b
  d4d39664` (never-staged precedent). Fetched hop-verified
  (volume -> mini-vm -> host -> phone, md5 match all hops) and
  staged: on-disk `qcom-camss.ko 12647141`, revert
  `/home/phone/qcom-camss-0118-live.ko 08c1b5c7` (NEW revert
  file - first host-ko change of the hunt), live `imx615
  7e9c998c` + `ov64b e82325d0` unchanged. Pre-build volume
  `reset --hard 9359fc74 + clean -fdq` applied as pinned.
  **OWNER REBOOT PENDING -> boot 35 run 82: verify disk kos
  `qcom-camss 12647141` + `imx615 7e9c998c` + `ov64b e82325d0`
  + fresh boot (`up 0 min`), re-scp bus-agnostic
  `/tmp/ov64b-recover.sh` + `/tmp/0116-gate.sh` (tmpfs),
  cold-boot `-110` check, ko-authenticity gate FIRST
  (`3280x1856 crop:(0,608)/6560x3712`), rear gate C5 FIRST -
  extra-critical this run: the NEW qcom-camss ko serves ALL
  sensors, so the rear `+11`/201098240 B exact gate validates
  the host ko itself, then `0113-stream-3280-row-cells.sh`
  (`d59dfe8a`); readout = CSIPHY4 `0x10B0` site logs + CSID4
  `cfg0`/`en_vc`/`rx` + raw vs the `+1`/0 B signature. If
  NEGATIVE, the `0x108C` cell closes; remaining named 0118
  candidates: `0x1014 lane_enable` value (needs a live ctrl5
  readback probe first) and the `0x102c..0x1054` irq-mask
  bank; techpack CSID `cam_ife_csid_hw_ver2.c` diff still
  queued.**
- **0118 OBSERVATIONAL - 6.1 source diff CORRECTS an assumption
  and RE-OPENS the host axis (`evidence/probes/20261214-0118-
  techpack-source-diff-findings.md`): [fork-side file targeting
  CORRECTED by 0121 - SM8650 `csiphy_res_sm8650` binds CSIPHY4
  to `csiphy_ops_2ph_1_0`, not `csiphy_ops_3ph_1_0`
  (`camss.c:3321` misread); the `lane_regs_sm8650`@3ph-1-0.c
  grid match and the `0x108C`/`0x1014`/`0x102c..0x1054`
  enable-path cells were drawn from the file CSIPHY4 does NOT
  execute - techpack-side values stand, fork side must be
  re-mapped against `camss-csiphy-2ph-1-0.c`:]** the running
  slot-a 6.1
  stack is the DOWNSTREAM Qualcomm techpack (`camera.ko` md5
  `83f36d51`, `cam_csiphy_core_cfg`/`msm_csid2` naming), not
  the mainline `qcom/camss` also present in the common kernel
  (commit `84220fe763ed`, verified). Mainline-vs-mainline file
  diff = zero named cells (2ph-1-0 delta is only the
  `csiphy_init` stub). Techpack `lineage-22.2` HEAD
  `d87faa4443` vs fork: the CSIPHY4 per-lane grid
  (`csiphy_2ph_v2_3_0_reg` vs `lane_regs_sm8650` @3ph-1-0.c:713)
  is BYTE-IDENTICAL (lane-cell axis negative), BUT three NEW
  global cells are source-NAMED on the enable path -
  **`0x108C bit0: techpack 0x01 vs fork 0x00`** (cheapest A/B,
  `csiphy_lanes_enable` writes `0x1084=0, 0x108C=0`),
  `0x1014 lane_enable` value (techpack log `0xd5` @dmesg:1820
  vs fork BIT7|BIT(pos*2) computation - live ctrl5 readback
  not in the current series log), and the `0x102c..0x1054`
  irq-mask bank (techpack `ff,ff,fb,ff,7f,ff,ff,ef,ff,ff,ff`
  vs fork all-zero). Reset enter/exit `0x1000=0x01->0x02` and
  `0x101C=0x7A/0x1018=0x01` MATCH. These satisfy the ADR 0005
  re-opening bar (new evidence naming a changed condition,
  per ADR 0006 no D20 caveat needed). Next: 0119 A/B
  `0x108C 0x00->0x01` on CSIPHY4; techpack CSID
  `cam_ife_csid_hw_ver2.c` (7829 L) diff still queued.
  Offline only - no phone time used.
- **GOVERNANCE: D20 source blockage RESCINDED (owner ruling
  2026-12-14, ADR `docs/decisions/0006-d20-source-blockage-
  rescinded.md`):** the inbound knowledge/code blockage on
  the Nura/postmarketOS codebase (incl. the ATL repository
  itself) is scrapped - browse, cite and use it as a fix
  source without per-file legality hedges; the 2026-12-13
  "ATL repository only" scope clause is superseded.
  Outbound courtesy rules STAND: no upstream PRs/issues/
  push targets/suggesting upstreaming. Historical evidence
  keeps its original D20 wording; new files drop the hedge.
  This unblocks the 0118 source-diff axis (LineageOS 6.1
  `techpack/camera` @ `84220fe763ed`, verified in
  `LineageOS/android_kernel_oneplus_sm8650`) and any future
  ATL/Nura tree reading.
- **0104 map CORRECTED by a same-day re-mine (2026-12-13,
  zero build): `evidence/probes/20261213-0105-research-
  i2c-address-findings.md`.** 'Vendor-named space exhausted'
  covered values/transactions/timings — the file ALSO names
  the bus **address** (`i2c_addr_table = {0x20, 0xff}` `:224`,
  comment 'sensor have two i2c address 0x34 & 0x20' `:1976`,
  `i2c_write_id = 0x20` `:246`) and bus **speed**
  (`i2c_speed = 1000` kHz `:228`), never A/B'ed: fap binds
  the DT `0x10` (`imx615 3-0010`; probe ID-read proves the
  sensor ACKs there too) and the host CCI runs 400 kHz.
  All 0092/0102/0103 write anomalies happened behind the
  `0x10` alias — the address dimension is un-probed ground.
  **0105 = `client->addr 0x10 → 0x20` (single imx615.ko
  variable; the ID read at `0x20` is itself the gate: failure
  = named negative that the alias is absent; success +
  faithful 0093 readbacks + `+1`/0 B closes the address
  axis).** `i2c_speed` 1000 kHz stays a deferred HOST-side
  candidate (would be the first `qcom-camss`/DT variable).
  Rejected as MTK-only: `mipi_data_lp2hs_settle_dc = 85`
  (all scenarios `:67-:184`), `SettleDelayMode = 0` `:219`,
  `SensorResetDelayCount = 5` 'not use' `:2481`.
- **0102 CLOSED NEGATIVE-INFORMATIVE — one UNBOUNDED 714 B
  burst per table gives `+1`/0 B AND breaks readback fidelity:
  the vendor's 255 B cap is a SENSOR FIFO limit; the
  transaction-atomicity axis stays OPEN until the
  vendor-faithful chunked form runs (2026-12-13, run 67,
  boot 17): `evidence/probes/20261213-0102-burst-unbounded-findings.md`
  + `-run67-burst-unbounded.out`.** 58-patch build
  `1797177833` (ko `87676a38`, `qcom-camss ad85b9d5`
  byte-identical); cold-boot ov64b `-110` re-confirmed the
  bind-only recovery, rear gate FIRST exact C5 on the second
  pass. First ledger readback DISAGREEMENT: `0x0303=0x06`
  (written `0x04`) at mode-write/ctrls, then `0x02` at
  streamed, `0x0100=0x02` (written `0x01`) — the sensor ACKed
  the stream but mis-parsed triples beyond its FIFO
  (`i2c_master_send` returned `len*3`, no `-EIO`), proving
  `imx615-mtk.c :675 I2C_BUFFER_LEN=255 /* trans# max is 255,
  each 3 bytes */` is HARDWARE, not style. Reads stayed
  faithful to the sensor's real (garbage) state — extra
  support for 0098. **0103 = vendor-faithful ≤255 B chunking
  (init 238 cells → 255+255+204 B; mode row 72 pairs → one
  216 B atomic burst); if readbacks return faithful and still
  `+1`/0 B, the transaction axis CLOSES, leaving only
  power-on/standby TIMING.**
  **EBUSY pitfall:** 0097 left `csiphy4→csid2` enabled;
  `csiphy_link_setup` (`camss-csiphy.c :1183-1186`) returns
  `-EBUSY` on `[1]` while ANY cross-link from `csiphy4` is
  enabled — routing scripts must clear `csiphy4→csid0..4`
  explicitly (fixed script `139b87bd`).
- **Mainline Sony imx* research re-grounds the register semantics
  (2026-12-13): `evidence/probes/20261213-sony-imx-mainline-regmap-research.md`.**
  D20 scope clause allows the kernel's `imx*` drivers as a knowledge
  source for the sensor ko. `imx355.c :30/:861` names `0x0114` the
  lane-count register (`num_lanes-1`) — the vendor MTK imx615 writes
  `0x0114=0x03` in EVERY row (`imx615-mtk.c :1003/:1089/:1174`) and
  the fap tree already matches (`:415/:501`); `0x0301/0x0303` are
  `PLL_IVT_PCK_DIV`/`PLL_IVT_SYSCK_DIV` (`:36/:37`; mainline's
  constant 5 at `:39` matches fap's `{0x0301,0x05}`) — so "0x0303 =
  sensor lane count" (0058/0092 framing) is RETIRED terminology,
  though 0092 stays a valid vendor-value PLL-divider A/B. Top
  remaining sensor-side divergence: the `0x0305` (audit `:58`
  tree=MISSING ven=0x04) / `0x0307` (`:60` `0xf9` vs `0x24`) /
  `0x030d`/`0x030e` PLL family that sets the actual lane bit-rate —
  next single-variable probe after 0093 (0094 candidate); CSID2
  routing stays separate. `imx412.c :48/:454/:462` confirms `0x0104`
  hold/commit semantics for hypothesis (c).
- **Boot-7 incident — fap-home corruption MATERIALIZED (owner
  decision open):** owner reboot 13:16 → black screen ~2 min:
  `systemd-fsck@fap-home` exit **4** in a retry loop (`Directory
  inode 14417975 … directory corrupted`) spawned a unit storm →
  `pam_systemd … UnitAllocationFailed` delayed the sddm session;
  it self-recovered (session 74/tty1, DSI-1 connected). **fap-home
  did NOT mount**: `/home/phone` is the empty root-fs scaffold —
  all /home/phone scripts/kos invisible (data intact on disk;
  run scripts re-pushed to /tmp, `rear-verify-sfmt.sh` restored
  byte-exact `b5500c47` from `~/Develop/fap-backups/
  20261212-phone-home/`). This is the named c1-alignment risk
  (`64039788` = 81,920 B off a 256-LBA boundary) REALIZED. Agent
  did NOT fsck (disk write = owner call): **RESOLVED by 0089
  (same day, owner said "write the disk") — `evidence/probes/
  20261213-0089-fap-home-fsck-repair.md`: `e2fsck -f -y` exit 1
  repaired directory inode 14417975 (a
  `/phone/.cache/mesa_shader_cache/84` cache dir; one orphan to
  lost+found, no data loss), `/home` (sda15) remounted live,
  all 120 /home/phone scripts/kos byte-exact (rear-verify
  `b5500c47`, 0079-live `fccb8c3e`, 0087 `dd4cc426`). Named
  pitfall: the retrying `activating (start)` `systemd-fsck@…`
  unit itself holds the device **EBUSY** (lsof/findmnt/namespace
  scans all idle) — `systemctl stop` it first; `/dev/block/sda15`
  doesn't exist on this image (ENOENT). Boot 8 expected clean.**
- **C6 opened - rear quality/behavior features from the dump
  (2026-12-12, plan §5 C6 + `evidence/dt/
  20261212-vendor-dt-rear-features.md`):** the vendor rear stack
  is far richer than our graph — three rear modules (main cell 0
  →CSIPHY1, ultrawide 1→CSIPHY2, tele 2→CSIPHY0/cci1), per-module
  `qcom,actuator*` VCMs (cam_vaf 2.8-3.0 V → our fixed-focus
  gap), `qcom,eeprom*` factory calibration (:540/:632/:362 →
  nothing consumed today), `qcom,camera-flash1/2/3`
  (flash/torch-source phandles → no torch/strobe),
  `sensor-position-yaw 0xb4/roll 0x5a` orientation metadata, and
  exact `rgltr-load-current` per rail. Follow-up capture flagged:
  rpmh regulator + LED device nodes sit outside the archived
  subtrees (cheap second adb dump when slot a is next up).
- **50/50 c1 split window CLOSED (2026-12-12, `evidence/
  20261212-c1-split-execution.md`):**
  owner switched to slot b (`qbootctl -s a` earlier; the agent's
  `fastboot --set-active=b` job timed out waiting because the
  owner had already flipped it - no agent flash/erase in the
  window); Fedora booted with new `fap_home` (sda15 ext4
  LABEL=fap-home, `home.mount`/`var-lib-flatpak.mount` unmasked). Black screen
  root cause: fresh `fap_home` lacked `/home/phone`, so
  `sddm-helper` died on chdir — `mkdir -p /home/phone && chown
  1000:1000` + sddm restart restored the greeter (DSI
  `card1-DSI-1: connected` confirmed healthy). Caveats pinned:
  `partprobe` absent on the phone; `fap_home` start 64039788 is
  81920 B off a 256-LBA boundary (mkfs.ext4 warning), differing
  from the dry-run's predicted alignment (stays with Next-steps
  item 3); `fap_root` still exactly 8 GiB (resize follow-up
  open). Restore: pass 1 (phone-user) 30,880 files + 11
  top-level `Permission denied` + broken pipe (255); pass 2 with
  the documented root wrapper `--rsync-path=/home/phone/
  sudo-rsync.sh` 538,518; pass 3 fixed the 4 mode-0200
  (no-read-bit) `atl-root/etc/{shadow,shadow-,gshadow,gshadow-}`
  copies — final `find /home -type f` = **538,522, exact
  manifest match** (hashes `ecb9096f`/`088746e4`/`9941f7ff`/
  `d8ceecf1` match the backup), 63 G used / 150 G free (30 %),
  `is-system-running` = running. Consequence: Next-steps 3a
  (full live vendor-DT tree dump) unblocked for the next
  slot-a boot.

- Build note (reproducible, not a rule): `atl-mini-vm:~/Develop/fedora-atomic-phone`
  is a **plain copy, not a git checkout**, so a workstation edit only reaches
  the build after `scp`ing the file; `cmd_dtb` writes `stage/<name>.dtb` in the
  build volume, not `OUT/parts/` (that is `images`).

### Installed `main` on the phone (2026-12-02, owner flashed): typec live, `stop trying` not reproduced

Owner flashed `boot_b` with the gated snapshot (`snapshots/20261202-main/fap-boot_b.img`,
`3e312b3c…`); `fastboot getvar current-slot` = `b`, `is-userspace: no` were read
before reboot. Read-only measurement
(`evidence/20261202-kernel21-installed-boot.txt`):

- **Build identity proves the gate**: `uname -v` = `#1 SMP PREEMPT_DYNAMIC Wed
  Dec  2 13:01:40 UTC 2026`, `/proc/version` shows `root@8cc6a8ff3335` — the
  container of the clean-room `--full` build.
- **`/sys/class/typec` now exists on the installed build**: `port0` +
  `port0-partner` under `pmic-glink/pmic_glink.ucsi.0/typec/`,
  `data_role=host [device]`, `power_role=source [sink]`, both S2a buses up
  (`typec-mux@e` → `wcd939x-usbss`, `typec-mux@1c` → `nb7vpq904m`),
  `a600000.usb-role-switch=device`, `dr_mode=otg`, `devices_deferred` empty,
  gadget `configured`, the six dependency-cycle pairs resolved — i.e. the
  installed state now equals the RAM-measured S2b record.
- **S3 item 3: the failure did not reproduce.** At uptime 265.8 s (past the
  `#20` timestamps 226.56/226.71/228.46 s) `journalctl -b | grep -iE 'ucsi|PPM'`
  prints nothing: no `stop trying`, and also **no `PPM init succeeded after N
  attempts`**, which per `ucsi_glink.c` means the PPM answered on attempt 0 —
  the ADSP service was ready when `ucsi_register()` ran. A second reboot
  (`boot_id 932ed8a7…`, captured at uptime 266.6 s) repeats the clean result:
  **2/2 installed boots of `main` clean, vs 3/3 failing on `#20`**. Still not a
  rate for the opposite direction (a rare late-`pd_running` boot is not ruled
  out), and the installed-vs-RAM delta still spans the build, initramfs and
  cmdline.
- **Replug test (owner's hands, same boot `932ed8a7…`): no UCSI line after a
  cable cycle.** Unplug dated at monotonic **433.50 s** (`dwc3-qcom a600000.usb:
  request … was not queued to ep1in`, `serial-getty@ttyGS0` deactivates), getty
  restarts at 434.18 s; the whole 420–470 s window
  (`evidence/probes/20261202-journal-replug-window.txt`, 251 lines) matches
  `ucsi|ppm|pmic_glink|typec|connector|role.switch|altmode` **0 times**, and
  afterwards `port0` is back to `host`/`source`, udc `configured`,
  `usb/online=1`, `status=Charging`, 0 failed units. Limit: without `dyndbg` the
  UCSI stack logs nothing on a normal connector change, so this shows no
  *failure* line rather than positively dating a PD DOWN→UP — consistent with
  `ucsi_glink.c`, whose retry loop only runs inside `ucsi_register()`.
- **Rule 2 re-captured**: `20261202-kernel21-installed-modules-ko.txt` (5230,
  `cmp`-identical to `#20`) and `-modules.builtin.txt` (539, `fd87ccfa…` ==
  `#20` == the clean build). Root file dates are still `#20`-era — `flash
  boot_b` writes no module tree, which is precisely why the pre-flash gate was
  mandatory. `/usr/lib/modules/<kver>/config` remains absent, so the build's
  `.config` stays pinned as `parts/kernel.config` `12ff8ef7…`.
- **No regression**: 0 `gnu.linkonce.this_module` refusals, 0 failed units,
  modem/adsp/cdsp running, sound card 2, battery/usb telemetry on the known
  baseline (capacity 100, `usb/online=1`, `current_max 1500000`).
- **What this flash deliberately did *not* carry**: `/proc/cmdline` has no
  `dyndbg=+p` (the clean `6caebaf` artifact), so the `#20` `-EAGAIN`'s errno is
  still unnamed, and `installroot/…/fap-waffle.conf` needs a separate
  `installroot` build + `fastboot flash fap_root` (not done).

### Clean rebuild of merged `main` gated for install (2026-12-02): flash-ready, awaiting the owner

The rule-5 caveat ("the compile was incremental") is closed. On `atl-mini-vm`,
`/work/out-waffle-full` (3.7 G of S2b objects) was deleted and merged `main` @
`6caebaf` rebuilt from scratch — `helpers kernel --full dtb initramfs images`,
`OUT=~/Develop/fap-build/waffle-full-main`, ~20 min, log
`~/Develop/fap-build/logs/build-full-main-20261202-1100.log`. Result
(`evidence/20261202-main-clean-rebuild-gate.txt`):

- **all four DTBs byte-identical to the RAM-measured S2b vehicle** — install
  `fcf86bd2…` (151 517 B), plain `01273ab7…`, netroot `53648680…`, lptest
  `9605d449…` — and `kernel.config` `12ff8ef7…` identical;
- `modules.builtin` 539 lines, sha `fd87ccfa…` identical; the tarball's 5231
  `.ko` paths `cmp`-identical to the vehicle's; **0 of the 5230 installed `.ko`
  missing** (FATAL 0), same single build-only `imx615.ko`;
- 7/7 `series` patches apply, `fragment check: ok`.
- `Image`/`initramfs`/`modules.tar.gz`/`boot_b`/`ramboot` shas *do* differ
  (`3e312b3c…` / `0ba91567…`): `uname -v` carries the build date and the
  container hostname (`root@8cc6a8ff3335` vs `root@ff53af1bded3`), and gzip/tar
  carry mtimes. Same release `7.4.0-rc3-fap-waffle+`, same gcc 16.2.1/ld 2.47,
  same `waffle-voice 9359fc74`, same uniLoader `0bd1dd1b`.

**Rollback snapshot taken first (evidence rule 6):** since `images` recreates
`OUT/boot_b` on the next run, the gated artifacts now sit in a dated path no
build touches — `~/Develop/fap-build/snapshots/20261202-main/` on both the mini
and the workstation (`sha256sum -c` clean on each end): `fap-boot_b.img`
`3e312b3c…`, `waffle-uniloader-v4-install.img` `0ba91567…`, install DTB
`fcf86bd2…`. That is the image to flash, and the state to fall back to is the
stock `5bc8c79d…` (see the rollback inventory above).

Not done: the two diagnostics (installroot `fap-waffle.conf`, install-DT
`dyndbg` bootargs) are *not* in this artifact — they land as separate commits
with a second, incremental build so rule 4 can show each DTB hunk. Flash remains
the owner's hands; after it, rule 2 says re-capture the installed `.ko`/
`modules.builtin`/`.config` as `2026120x-kernel21-*`.

### The two diagnostics built: which artifact each one lands in (2026-12-02)

`490e056` (installroot `etc/modules-load.d/fap-waffle.conf`) and `491feed`
(install-DT `dyndbg` bootargs) were rebuilt incrementally on top of the gated
`6caebaf` tree — `out-waffle-full` kept, `OUT=~/Develop/fap-build/waffle-full-main-dbg`,
~3 min, log `build-full-main-dbg-20261202-0820.log`.

Rule 4 (diff the built DTBs of adjacent builds, decoded with `dtc` on the
workstation — `dtc` is **not** installed on `atl-mini-vm`, and an empty output
from a failed `dtc` once produced a false "no diff"):

    chosen/bootargs:
      -  ... deferred_probe_timeout=30
      +  ... deferred_probe_timeout=30 typec_ucsi.dyndbg=+p ucsi_glink.dyndbg=+p pmic_glink.dyndbg=+p

    exactly one hunk; the other three DTBs are byte-identical to the gated build
      plain    01273ab7fab5f8f9829431eebf83e01cff52afb28af8fecdec46600de727fe21  (unchanged)
      netroot  536486806fb47b108532d32e40210dfd00eea0b1c93b33dac57523a849a0b729  (unchanged)
      lptest   9605d44956e0d3b1f08966847c46b52edea242388e50c37555a5ffcd7a2ff641  (unchanged)
      install  0d524bf6f39564b4279fd058c83e03ec4b793cc678c5263fc5b949c4b06d86c0  (new)
    kernel.config 12ff8ef7... unchanged; modules.builtin 539 lines fd87ccfa... unchanged;
    the vehicle's 5231 .ko paths equal the gated build's; 0 installed .ko missing.

**Which partition carries which diagnostic** — easy to get wrong, so it is
spelled out: the `dyndbg` flags live in the install DTB, i.e. in
`ramboot/waffle-uniloader-v4-install.img` = `boot_b/fap-boot_b.img`
(`fap-waffle-build.sh:556-560` pads it to `BOOT_B_SIZE`). The `qrtr`/
`qcom_pd_mapper` force-load file lives in `installroot/`, which is applied by
`cp -a "$DEV/installroot/." "$R/"` (`:633`) inside the **`installroot` command**
only — it produces `OUT/install-images/fap-root.img` for fastbootd's
`flash fap_root` and needs `INSTALLROOT_SRC=<netroot tarball>`. That command
was **not** in this build line, so neither OUT has `install-images/`, and
flashing `boot_b` alone will *not* put `fap-waffle.conf` on the installed root.
Two separate flashes, two separate measurements: `boot_b` gives the errno,
`fap_root` gives the timestamp.

## Update 2026-11-23 (later, same day): RAM-boot image built and checked; blocked on root on the phone

The S2a branch tip is now `461dd0b` (the branch was rebased on `main`'s docs
commits). **Still nothing written to the phone**: no flash, no partition
touched; the device reads stayed in the owner-granted read-only exception.

Built, not just compiled: the full `helpers kernel dtb initramfs images` run was
done on `atl-mini-vm` (aarch64, its `waffle-build` volume bootstrapped online for
the first time) from the rsynced S2a tree, and `~/Develop/fap-build/waffle` on
this workstation now holds that OUT folder (384 MB, `shasum -a 256 -c SHA256SUMS`
clean after the rsync). Pre-flight on the artifact that would actually boot:
the DTB inside `ramboot/waffle-uniloader-v4-install.img` (uniLoader payload
offset `0x21cf000`) is **byte-identical** to
`parts/sm8650-oneplus-waffle-fap-install.dtb` and decompiles with `i2c@a8c000` /
`i2c@a98000` = `status = "okay"`, both mux nodes present, `dr_mode =
"peripheral"` unchanged (`/tmp/opencode/preflight/`).

Added `devices/oneplus-waffle/typec-check.sh`: read-only before/after check for
S2a (buses, mux devices, deferred-probe list, battery block, gadget, remoteproc,
failed units). Its "before" state on the current kernel: no `i2c-3`/`i2c-6`
adapters, no `3-000e`/`6-001c`, `/sys/class/typec` empty,
`devices_deferred = pmic_glink.altmode.0 aux_bridge.aux_bridge.0`.

New findings, written into `docs/hardware/`:
- Charging through a **PC** port works and is reported: `usb/online = 1`,
  4.94 V × 0.8–0.9 A, `input_current_limit = current_max = 1.5 A`,
  `bat/status = Charging` with `charge_counter` climbing (2.1 §2.1). So the
  broken thing is the health figure and the Type-C features, not the signal.
- `power_supply qcom-battmgr-usb: driver reporting unavailable enum value 17`
  (40×/boot) = the ADSP reports a connector type beyond this tree's
  `power_supply_usb_type` (max 11), so psy core warns and the read returns
  `-EINVAL`. Cosmetic, and unrelated to UCSI (separate glink client).
- **Correction to the safety notes**: "no charge knob is writable" was wrong.
  The compatible `oneplus,waffle-pmic-glink` sets `oplus_otg_control`
  (`qcom_battmgr.c:2935-2937`), which makes
  `qcom-battmgr-usb/{voltage_now,current_now}` root-writable and creates
  `/sys/kernel/debug/qcom-battmgr` with **write-only** `direct_charge`,
  `charge_current_uA`, `input_current_limit_uA`, `fixed_voltage_mV` (0200) next
  to readable `pps`, `charger`, `thermal`, `mos_state`, `direct_state` (0400).
  The four writable ones are now on the "never write" list; the readable ones are
  the missing window for the charge-ceiling question (needs root).

Two blockers for the S2a boot, both measured, neither about knowledge:
`atl-oneplus12` ssh is the unprivileged `phone` user (no passwordless sudo, root
ssh refuses the key), so `systemctl reboot --reboot-argument=bootloader` failed
with `Failed to write reboot parameter file: Permission denied` — **the phone did
not reboot**, and `try-kernel.sh` cannot run at all (it `scp`s to `root@$FAP_PHONE`
first). And the workstation link is flaky: the phone's gadget enumerated as
`fedora-atomic-phone / ramboot debug shell` on bus 3 port 1 (onboard xhci
`0000:c5:00.0`) and then threw `error -71` repeatedly with no netdev on the host —
change cable/port (not the dock) before blaming the phone.

Environment trap, correcting the paragraph below: the SELinux label option must
follow a **second** colon. `-v "$OUT:/out,z"` is parsed as "mount at the
directory named `/out,z`" (verified: `mount` shows `tmpfs on /out,z`), so the
build looks fine and `cmd_images` dies at `cp: target '/out/'`. Use
`-v "$OUT:/out:z"`.

Known repo-wide breakage, not mine and not fixed here (the SPDX part was fixed
later, see the correction below): `tools/check-spdx.sh` exits 1 on three
pre-existing files under `kernels/qcom-sm8650/patches/`
(`0011-…patch`, `0012-…patch`, `0099-DEBUG-…patch`), so CI's lint step is red on
`main`; the fix is either exempting `*.patch` in that script or tagging the
spdx line inside the `git am` message body — owner's call.
**Correction 2026-12-01, branch `s0-hygiene-20261201`:** fixed by the second
option — those three patches now carry `SPDX-License-Identifier: GPL-2.0-only` as
line 1, like the other patches, and `tools/check-spdx.sh` is green again (patch
bodies untouched; all seven `series` patches still reverse-apply against the
pinned tree).
**Still red, found 2026-12-01, unfixed:** CI's `shellcheck -S warning` step fails
on two pre-existing scripts — `installroot/usr/libexec/fap-waydroid-omx-fix:20`
(SC2010, `ls | grep`) and `typec-check.sh:98` (SC2046, unquoted `$(ls …)` inside a
path). Both are S0 one-liners, but they are outside the task that found them.

## Update 2026-11-23: USB-C / charging diagnosis written up; S2a prepared, not booted

Four docs commits on `main` (`2ba293d`, `1b0a081`, `03a8ada`, plus the health
chain and build notes below), and one **DT commit on the branch
`oneplus12-typec-s2a`** (`2ea9564`), deliberately not merged to `main` and
**never booted**. Nothing on the phone changed: **no flash, no partition
written**, its `boot_b` still runs the same kernel as before. Device reads were an
explicit owner-granted read-only exception to hard rule 1 of
`docs/agent-tasks/safety-audit.md` (`cat`/`ls`/`find`/`journalctl`/`upower`/
`gdbus`/sysfs attribute reads only, nothing written).

Written down in `docs/hardware/`:
- `waffle-usb-typec-plan.md` — root causes + an S0-S6 staged plan (risk,
  verification and rollback per step), a precedent appendix (mainline
  sm8650-hdk/mtp/qrd, the binding, LKML threads on this exact
  `PPM init failed, stop trying`), and a battery-safety analysis.
- `waffle-charging-usb.md` — measurements, the unplugged baseline, the three
  userspace defects, and the corrected charge-ceiling picture.

What is established (all `file:line` in the phone's pinned tree, cross-checked
against mainline v6.18):
- Altmode defer: our own DT — `&i2c3`/`&i2c6` are `disabled`
  (fap.dtsi:172-173) while the mux children under them stay graph-connected.
  Re-enabling affects exactly 2 devices, and the two mux .ko files are already
  installed, so it is a DTB-only change.
- `PPM init failed, stop trying` is `-EAGAIN` (the `-EPROBE_DEFER` variant is
  excluded by our DT plus the log), i.e. the ADSP's PPM side, not the muxes and
  not our glink patch 0011.
- VBUS control exists only in `ucsi_glink.c`; `pmic_glink*` contain no
  regulator/power_supply code, so S1/S2a cannot change port power.
- "0 % health": the widget is `kcm_mobile_power` ("Health" row prints
  `Number(battery.capacity)` ← UPower `Capacity`, measured `0.0` while
  `Percentage = 20.0`); its QML is a zstd qrc **inside** the plugin `.so`, which
  is why file searches found nothing. `charge_full*` is `-ENODATA` because the
  ADSP reports **mWh** and `sm8550_bat_props` has no `ENERGY_*` entry — the
  smallest fix is that property list. The kernel's real `state_of_health = 100`
  has no route to the UI: no `state_of_health` string in `upowerd` or
  `libupower-glib`.
- The DT we boot has **no charger nodes at all**; the only charge parameter
  reachable from Linux is `qcom_battmgr`'s `charge_control_start/end_threshold`
  pair, which both docs declare off limits.

Owner decisions this session: boot vehicle for S1-S3 = **RAM boot** through
`devices/oneplus-waffle/try-kernel.sh` (nothing written to any partition, reboot
is the rollback); bootstrap the DTB build now, no flash; the 0 % figure is the
**plasma-settings battery page** (that closed the last open diagnosis question).

Still blocked on the owner / on hardware, not on knowledge: (1) one USB-C cable
to the workstation — `try-kernel.sh` needs `fastboot boot` plus `FAP_SERIAL`, so
no DTB step can be tested without the phone physically attached; (2) permission
for one diagnostic boot with
`dyndbg="file drivers/usb/typec/ucsi/ucsi.c +p"` in our DT's bootargs, to say
which of the two `-EAGAIN` producers `PPM init failed, stop trying` is; (3) a
5 V PD/PPS brick for the charge check, a cable to a PC for the gadget check, a
USB3 stick for S4.

Build state after bootstrapping: `localhost/fap-waffle-build` built here, the
`waffle-build` podman volume now holds the pinned vendor tree
(DaDDevil/linux `9359fc74`) and all four DTBs, and the S2a change is
**compile-verified**: decompiled before/after with `dtc -I dtb -O dts`, the diff
is exactly two `status = "disabled"` → `"okay"` properties (in `i2c@a8c000` and
`i2c@a98000`), bootargs and `dr_mode = "peripheral"` unchanged
(`/tmp/opencode/dtb-base`, `/tmp/opencode/dtb-s2a`). Two environment traps to
remember: the outer `podman run` mounts in `fap-waffle-build.sh` had no SELinux
label, so on this SELinux-Enforcing host the inner run dies with
`bash /repo/…: Permission denied` (interim workaround was to run the inner
command by hand with `-v "$REPO:/repo:ro,z" -v "$OUT:/out:z"` — the SELinux option
needs the **second** colon; `-v "$OUT:/out,z"` silently mounts at `/out,z`, see the
trap above. **Fixed 2026-12-01** on branch `s0-hygiene-20261201`: the script now
adds `:z`/`:ro,z` itself when `getenforce` says Enforcing/Permissive); and
`try-kernel.sh` needs the **`images`**
output (`ramboot/…-install.img`
+ `parts/modules-<kver>.tar.gz`), which needs an aarch64 host — the container has
no cross-compiler — so the RAM-boot image has to be built on `atl-mini-vm`
(done 2026-11-23, its `waffle-build` volume bootstrapped online) and then
copied to whatever machine holds the cable.

## Update 2026-11-21 (day): merged to main, phone state

`oneplus12-camera` (= dualboot + speakers + camera groundwork) is merged
into main. The phone (boot_b) runs kernel #20 = `install-suspend1`
(oneplus12-speakers b7af6a7). Rollback images in
`~/Develop/OnePlus12/backup/boot_b-20261121-*`. Logs and research:
`~/Develop/OnePlus12/log/2026-11-21-*.md` (read these first).

Done and on the phone:
- GLINK refcount fix (0011): no shutdown oops; rmtfs no longer stops the
  modem (modem stop resets the SoC, not root-caused).
- pm_clk_resume fix (0012): an ADSP crash/restart no longer resets the
  phone (sound card is gone until reboot afterwards).
- Speakers (TFA9874, both): SD1 data line, MFC topology (topology .bin
  override in /usr/lib/firmware on the phone), driver slot fix, UCM
  speaker device (-12 dB cap), WirePlumber software-dsp protection
  (HPF 400/300 Hz, limiter, RMS compressor, raw sink hidden).
- ModemManager ignores the GLINK AT ports (udev rule; stops the re-probe loop).
- Cleanup: no fap-audio modules-load list, BlueDevil launchState=enable,
  mics as stock (Mic1 bottom, Mic2 top, Mic3 both; ADC_ULP bug avoided).
- Suspend: s2idle via logind (sleep.conf.d/50-fap-waffle-sleep.conf), RTC
  and power-key wake OK, screen stays on. Boot args: no *_ignore_unused,
  fw_devlink.sync_state=timeout deferred_probe_timeout=30; QCE disabled.
  DDR self-refresh works; CX collapse (cxsd) still blocked by the PCIe0
  CESTA vote (patch attempt resets the SoC; archived in the log folder).
  Owner set Plasma auto-suspend to "never" for testing.

Next: camera stage 1 (front IMX615; branch commit aa182d4, not built yet:
plan now in `docs/hardware/waffle-camera-plan.md` (the referenced
`research-cameras.md` never existed in git; stale pointer fixed 2026-12-02);
libcamera not yet installed on the phone). Open decisions: sensors, bootc
migration (D1-D7), speaker
protection stages 1+, PCIe CESTA, call/SMS wake, lockfile regeneration.

## Headline
**Fedora (Plasma Mobile, GPU-accelerated) is installed on the OnePlus 12
(waffle) and boots from storage**, with Waydroid. LineageOS's system is
still on slot a, but its data was given up for Fedora (owner's choice):

| What | Where |
|---|---|
| Fedora kernel (uniLoader boot image; **full Fedora config + power patches** since 2026-11-21, sha `dde4b84b…`, `install-full-power/`) | `boot_b` — **installed 2026-12-02 with `3e312b3cd0494210df06d51c0d4739da947cb8fc6ced75ab0a31417717d963ea`** (`fap-build/snapshots/20261202-main/fap-boot_b.img`, the clean-room gated `main` @ `6caebaf`; running `#1 SMP … Wed Dec 2 13:01:40 UTC 2026`, read-back hash of the partition not yet taken). Earlier shas (`d01416bd…`, `7feeffad…`, `c30a7be6…`, `f870e95f…`) name no surviving file — see `evidence/20261202-bootb-rollback-inventory.txt`. Module backups in `/root/modules-*` on the phone. |
| Fedora root (ext4, label `fap-root`, 8 GiB) | logical partition `fap_root` in `super` (raw sha256 `cd29c50f…`) |
| Fedora `/home` + Waydroid images (`/home/.waydroid-images`) | ext4 `fap-home` on the former **userdata** (`/dev/sda14`, 447 GiB), fstab `nofail` |
| LineageOS 23.2 (rooted: Magisk + KernelSU) | slot a system unchanged; **its userdata is gone** |
| Active slot | **b** |

Install log with every command and hash: `~/Develop/OnePlus12/log/install-20261120/`.
Runbook and design: `devices/oneplus-waffle/INSTALL.md` (branch
`oneplus12-install`), `~/Develop/fap-build/waffle/install/INSTALL-RUNBOOK.md`.
LineageOS's Updater app is disabled (`pm disable-user`), because an OTA would
rewrite slot b. Re-enable: `adb shell pm enable org.lineageos.updater`.

**Never accept LineageOS recovery's "factory reset / format data" prompt**
(shown if the phone ever boots slot a now): it reformats userdata = Fedora's
`/home` and Waydroid data.

### Switching / recovery
- To LineageOS: bootloader (`Power + Vol Down` or `fastboot`), then
  `fastboot --set-active=a && fastboot reboot`. Back: `--set-active=b`.
- The boot menu (3 s, volume keys) and `fap-switch-os` exist but `qbootctl`
  writes (`-s a`, `-m b`) are **untested** (W6 in the runbook).
- `fap-boot-ok.service` marks slot b successful ~60 s after a healthy boot
  (verified twice). Flashing boot_b resets the flag until the next healthy boot.
- Previous kernel: `fastboot flash boot_b ~/Develop/fap-build/waffle/install/boot_b/fap-boot_b.img`
  plus the old modules (`/root/modules-7.4.0-rc3-fap-waffle+.old-20261120` →
  `/usr/lib/modules/7.4.0-rc3-fap-waffle+`; same release string). **Stale
  (2026-12-02): that path is gone** — `images` recreates `OUT/boot_b` on every
  run, so no surviving build output matches the installed `boot_b`. The only
   pinned image on disk is the stock `5bc8c79d…` (next bullet); the
   kernel #20-era copies are `~/Develop/OnePlus12/backup/boot_b-20261121-*`
   (owner's directory, hashes unconfirmed by us). See
   `devices/oneplus-waffle/evidence/20261202-bootb-rollback-inventory.txt` and
   evidence rule 6: snapshot the gated image to a dated path before flashing.
- Undo the whole install: `fastboot --set-active=a`; `fastboot flash boot_b
  ~/Develop/OnePlus12/backup/partitions-20261120/boot_b.img` (sha `5bc8c79d…`);
  in fastbootd (`adb reboot fastboot`) `fastboot delete-logical-partition fap_root`.

## OnePlus 12 feature status
| Feature | Status |
|---|---|
| Display (msm DSI, BOE AA545), touch, GPU (Adreno 750, freedreno) | works |
| Plasma Mobile on the GPU | works, "smooth and excellent". **Black screen after the 2026-12-13 run-51 reboot, root-caused + fixed same day:** the Dec-8 partial `dnf upgrade` left a split KF6 stack (**63 pkgs at 6.32.0, 37 at 6.33.0-2**; `libKF6CoreAddons.so.6.32.0` dated Nov 8 vs `libKF6KIOWidgets.so.6.33.0` Dec 8). The pre-existing session kept running across the ko swap, but the reboot exec'd new Plasma binaries: `plasmashell: symbol lookup error: /lib64/libKF6KIOWidgets.so.6: undefined symbol: _ZNK7KFormat14formatByteSizeEdi...ByteSizeFormatOptionEE` (KIO 6.33 calls the KFormat overload that only kcoreaddons >= 6.33 exports) -> SIGABRT storm (`kded6`, `kwin_wayland`, `ksplash`, `powerdevil`) -> `plasma-plasmashell.service: start-limit-hit` -> black screen (`pgrep plasmashell` empty while kwin + `card1-DSI-1 status=connected dpms=On` + backlight 615 were healthy; zero failed system units, `imx615/ov64b/qcom-camss` probed normally - NOT the ko swap). Fix: `dnf -y upgrade kf6-kcoreaddons` then `dnf -y distro-sync` (**100 kf6 pkgs all 6.33.0-2**, 244 rpm transactions) + `systemctl --user reset-failed` + restart of `plasma-kwin_wayland/ksmserver/plasmashell/kded6`; the screen came on ~09:20. **Second pitfall pinned:** restarting `plasma-plasmashell.service` by hand puts the **desktop** shell on screen - `startplasmamobile` exports `PLASMA_PLATFORM=phone:handset` + `PLASMA_DEFAULT_SHELL=org.kde.plasma.mobileshell` (:17/:32) only into the session's generated units, and `loginctl terminate-session` does NOT tear down the persistent user manager (session 2 pid 950) holding the old desktop plasmashell. Correct recovery: `loginctl terminate-user phone` -> sddm autologin re-runs `startplasmamobile` with a fresh user manager (verified `/proc/<pid>/environ` shows `mobileshell`/`phone:handset`, 0 failed user units). Residual: `ksplashqml` exit 127 (cosmetic); helpers log a benign `From 6.5.0, xcb-cursor0...` hint (`xcb-util-cursor-0.1.6-3` present; transient xcb probe). Lesson: check `rpm -qa 'kf6-*'` version histogram before rebooting after any partial dnf run. |
| 15 GB RAM, battery %, cpufreq | works |
| Wi‑Fi (ath12k WCN7850), Bluetooth, warm reboot keeps Wi‑Fi | works (RAM boot); join Wi‑Fi in Settings |
| Iris video, haptics, microphones | works (RAM boot) |
| Modem + ModemManager (QRTR), EFS served from RAM copies | **starts at boot on the installed system** (fap-rmtfs etc.); no SIM to test SMS/data |
| Brightness, screen off/on, flash LED, CPU thermal throttling at 90 °C | **installed** (owner tested brightness + screen off/on); suspend still disabled on purpose |
| USB gadget (SSH over USB) on the installed boot | works since `qcom,select-utmi-as-pipe-clk` (same hidden dependency as the N100) |
| Wi‑Fi on the installed boot | works; Plasma's connection-details page stays blank (cosmetic) |
| Speakers/earpiece (TFA9874) | first test 2026-11-20 (owner's OK, -40 dBFS, bottom): amp on/off fine, **TDMERR** → silent; OVERTEMP/UNDERVOLTAGE already latched while off. v9 (oneplus12-hw 0b8c7c2) runs SECONDARY_MI2S at 2x32 bit as OnePlus does → **phone hard-reset during the first tone** (no pstore; likely ADSP fatal). Next: A/B with `waffle_sec_mi2s_bits=16`, add a format converter to the topology graph, watch remoteproc crash reason. Flags OTDS/UVDS are OK-flags (old decoding was wrong) |
| Sensors (SSC via hexagonrpcd/libssc) | **starting them reset the phone**; debug with dmesg -w over Wi‑Fi, then pstore |
| Cameras, USB‑C headset | built in `oneplus12-hw`, untested |
| GPS | `qmicli --loc-start` → QMI GeneralError; untested via ModemManager |
| SMS, data, calls | need a SIM; call audio + VoLTE missing; never rely on it for emergency calls |
| Waydroid | **runs, with internet**; density 480 (`waydroid_base.prop`); "Stop Waydroid" launcher. **Bootloop fixed 2026-12-13:** after the c1 `fap_home` migration the restore kept Android-uid **dir** ownership but flattened **files** to `phone`, so keystore2 (uid 1017) hit `open(/data/misc/keystore/persistent.sqlite) errno 13` (`[SQLITE3] 14 os_unix.c:43467`) → Rust `unwrap()` panic → `LockSettingsService AssertionError: 4` killed `system_server` (113 keystore2 cores in `coredumpctl`) → container re-launched every ~4 min (`Starting up container` at 07:46:32/07:50:37). Fix: `chown 1017:1017` on that one 0600 file + `systemctl restart waydroid-container` (07:56:46) — `boot_completed=1`, zero new cores. Latent sibling: `misc/vpn/vpnprofilestore.sqlite` (`phone:phone 0600` under `phone:1016 0770`); 1458 `phone`-owned files vs 132 numeric under `data/` show the migration flattened ownership generally. | Android storage **fixed** (waydroid#2453, OMX HAL removed via the vendor overlay, `fap-waydroid-omx-fix` before each container start, b1b1dac). History: (MediaProvider's ExternalStorageService times out in StorageUserConnection; browser downloads crash, Files hangs). Tried: session/container restarts (worked once briefly), `persist.sys.fuse=false` (Android 13 ignores it), `persist.sys.fuse.passthrough.enable=false` (no change). Next: MediaProvider/FuseDaemon logcat with `-v threadtime` from session start, compare FUSE ioctls (Android passthrough vs mainline backing-file API), try the Waydroid image's newer build. Earlier: (Rust binder; policy routing + legacy xtables for netd, oneplus12-dualboot 1616cdb; boot_b sha `d01416bd…` from `fap-build/waffle/install-waydroid-net/`) |
| Suspend | disabled on purpose (`AllowSuspend=no`); staged test plan in POWER.md |
| Alert slider | needs a new driver (MXM1120 hall sensors), plan in POWER.md |
| Spontaneous resets | 2 tonight (sensors test; telephony build idle), cause unknown |

## Branches (2026-11-21: dualboot/speakers/camera merged to main; the rest as below)
1. `minimal-layers`: layered images (decision 0003), phone-essentials apps,
   `layers/apps-extra`, `fap-wifi`, libglvnd-gles fix. Lockfiles need regenerating.
2. `oneplus12-build` → `oneplus12-install` (INSTALL.md) → `oneplus12-dualboot`
   (fap-lpmap, boot menu, installroot, `fap.root=lp:`, Waydroid config attempt).
3. `oneplus12-power`, `oneplus12-tel`, `oneplus12-hw`: each adds
   `FAP_WAFFLE_VOLUME` to `fap-waffle-build.sh` (same name, expect trivial
   conflicts) plus their feature work; per-feature test docs are
   `POWER.md` / `TEL.md` / `HW.md` in `~/Develop/fap-build/waffle/{power,tel,hw}/`.
4. `pixel8-research`: Pixel 8 build paused by the owner; research continues.

Build outputs (local only, several are SENSITIVE: they contain the phone's
EFS/IMEI copies and OEM firmware; never commit or upload):
`~/Develop/fap-build/waffle/{bisect,plasma-netroot-gpu,hw,power,tel,install}/`.

## Research notes for the next session (2026-11-21, desk research, nothing proven on the phone)
- `devices/oneplus-waffle/SPEAKERS-RESEARCH.md` (branch `oneplus12-hw`, 147305b):
  the SECONDARY_MI2S device graph has **no MFC/converter** (`logger -> i2s_rx`),
  so v9 fed 16-bit PCM into a 32-bit I2S endpoint → likely ADSP fatal → reset.
  Proper fix: build a topology from audioreach-topology m4 with
  `LOG -> MFC -> I2S_RX` at S32_LE (replaces the binary patcher). Staged plan
  starts with logging (ramoops check, netconsole) and an ADSP-only crash test.
- `devices/oneplus-waffle/SENSORS-RESEARCH.md` (`oneplus12-hw`, 399c633): sensors
  run in the ADSP's sensor PD (same DSP as charging/USB‑C); likely the DSP
  chokes on our served config (no socinfo, read-only registry). Staged plan.
- `devices/oneplus-waffle/RESETS-GPS-RESEARCH.md` (`oneplus12-dualboot`, c0c834e):
  why pstore was always empty (LineageOS reuses the ramoops RAM; no
  record-size in the DT); reset suspects (DSP fatal escalated by TZ, Gunyah
  watchdog, PCIe); GPS: engine lock / standalone mode via QMI LOC, no SIM needed
  for plain GNSS.
- Common first step for all three: make crashes visible (ramoops record-size,
  `panic=5 oops=panic`, netconsole, remoteproc recovery + coredump) and stream
  `dmesg -w` over Wi‑Fi during every risky test.

## Next steps, in order
0. **Done 2026-11-21: the installed kernel uses Fedora's full config**
   (`--full`, 17 min build, image_size 65 of 78 MiB; boot_b sha `7feeffad…`).
   Kernels sharing a release string share one module tree, so
   `fap-modules-guard` (early boot) swaps in the tree whose `.fap-kver` matches
   `uname -v`; `devices/oneplus-waffle/try-kernel.sh` RAM-tests a candidate
   with a 9-point feature check (oneplus12-dualboot e0d7956). Slim kernel
   rollback: flash `install-waydroid-net/boot_b/fap-boot_b.img` — **stale as of
   2026-12-02**, that directory no longer exists (see the 2026-12-02 rollback
   inventory evidence); the shas quoted above (`d01416bd…`, `7feeffad…`) name
   no file we still hold.
0a. **Done 2026-12-02: merged `main` @ `6caebaf` was built, gated, snapshotted
    and flashed by the owner** (`evidence/20261202-kernel21-installed-boot.txt`):
    the phone runs `#1 SMP … Wed Dec  2 13:01:40 UTC 2026` from
    `snapshots/20261202-main/fap-boot_b.img` (`3e312b3c…`), `/sys/class/typec/port0`
    is live on the installed build, rule-2 lists re-captured, 0 refusals,
    0 failed units. The `PPM init failed, stop trying` line did **not**
    reproduce (and no `succeeded after N attempts`, i.e. attempt 0).
    Still open: the errno needs the `waffle-full-main-dbg` `boot_b`, and
    `fap-waffle.conf` needs a separate `installroot` + `flash fap_root`.
1. Done 2026-11-21: `oneplus12-power` merged into `oneplus12-dualboot` and installed;
   clock save/restore (`fap-clock`), modem at boot (from `oneplus12-tel`).
   Still to merge: `oneplus12-hw` (speakers/sensors/cameras) and the branches into main.
2. **Waydroid polish**: first-run checks, `fap-waydroid-init`, network (nftables NAT), GPU in the container.
    **Goal addition 2026-12-13 (owner): get the cameras working under
    Waydroid as a point of comparison before pushing camera apps
    through Andrun/ATL.** Current state probed same day: waydroid
    1.6.3-2.fc45 installed, `waydroid-container.service` active,
    `vendor_type = MAINLINE` (upstream-friendly generic HAL stack),
    binderfs live (`/dev/binder|/dev/hwbinder|/dev/vndbinder`
    symlinks from the waffle kernel's built-in binder), lxc 7.0.0.
    Session start from ssh needs `XDG_RUNTIME_DIR=/run/user/1000
    WAYLAND_DISPLAY=wayland-1` (this boot's compositor exposes
    wayland-1, not wayland-0; without it `waydroid session start`
    says "Wayland socket ... doesn't exist" and stays STOPPED).
    Open: camera HAL inside the MAINLINE vendor image (V4L2
    passthrough of the camss `msm_vfe0_video0` nodes vs the
    Android camera provider), `waydroid shell` query blocked until
    the session runs.
    **Waydroid camera baseline measured 2026-12-13 (`evidence/
    probes/20261213-0077-waydroid-mainline-camera-baseline.out`):**
    session kept RUNNING across ssh teardown via `loginctl
    enable-linger phone` + `setsid nohup waydroid session start`
    (with `WAYLAND_DISPLAY=wayland-1`); root access inside is
    `sudo lxc-attach -P /var/lib/waydroid/lxc -n waydroid`
    (default lxcpath says "Failed to get init pid"; `waydroid
    shell` needs root). Android 13 container, `ro.hardware.camera
    = v4l2`, host camss `/dev/video0-17` passed through verbatim,
    SELinux `Disabled`, `cameraserver` live — but `dumpsys
    media.camera` = **Number of camera devices: 0** and lshal
    lists no `android.hardware.camera.provider` instance (only
    `ICameraService` 2.0/2.1/2.2). So the stock MAINLINE stack
    hits the same bottom from above: nothing enumerates, because
    the generic v4l2 HAL discovers cameras through the
    media-controller sensor->funnel->VFE topology that our DT
    doesn't self-describe. Next named steps: (a) ground the
    missing provider (image VINTF/manifest; upstream waydroid
    #519 documents the v4l2 + provider@2.7-external-service
    pattern), (b) make the camss media topology self-describing
    — the same prerequisite ATL/Andrun camera apps will need.
    **Research 0080 (`evidence/research/
    20261213-waydroid-camera-integration-paths.md`) + probe 0081
    (`evidence/probes/20261213-0081-waydroid-external-prop-ab.
    out`, VOID):** the documented MAINLINE recipe is the
    External Camera HAL (`USE_CAMERA_V4L2_HAL := true` ->
    `provider@2.7-external-service` + `camera.v4l2`,
    `persist.vendor.camera.external.enabled=1` ->
    `init.svc.vendor.camera-provider-2-7-ext=running`) — but
    upstream issue **#2365 (2026-07, OPEN)** reproduces our
    exact `Number of camera devices: 0` on a plain desktop with
    a verified-working webcam, so our baseline is
    upstream-consistent, not fork breakage. 0081: appending the
    documented prop to `/var/lib/waydroid/waydroid.prop`
    (md5 `666440bc`->`084e2579`) + session restart left it
    ABSENT from the property table and devices at 0 — the
    binding constraint is the image gap (this 2026-10-22 vendor
    build ships no provider binary), so re-test when a newer
    MAINLINE OTA carries it. Other named routes: host-AIDL
    `ICameraProvider` per `/system/etc/hostaidls.conf` (0077;
    Fedora has no such daemon — only `waydroid-helper`), and
    v4l2loopback recipes (#519/hardening Phase 3) need the
    out-of-tree module, absent from the 7.4.0-rc3 tree.
    Watch upstream #2365/#2339 (gbm gralloc YUV layout patch).
3. userdata alignment (mkfs warned 80 KiB offset): measure I/O; repartitioning only with a plan.
3a. **Full live vendor-DT dump — DONE 2026-12-12** (`evidence/dt/
    20261212-vendor-dt-full-slotA.md`): one read-only `adb exec-out
    tar` of `/sys/firmware/devicetree/base` (32,525 entries; raw
    `dc080681…` kept OFF-repo at `~/Develop/fap-backups/
    20261212-phone-dt-full/` because `/chosen/bootargs` carries
    `oplusboot.serialno`, sanitized `69c029d9…` in git — GitHub-safety
    rule in `evidence/dt/README.md`). First inventory: 585 vendor
    `/soc` children vs our 85; audio `wsa*`/spf, sensors
    `oplus_sensor`/`qmi_sensor`/`ssc_interactive`, `fingerprint_dev`,
    `qupv3_*` banks. Per-property mining (TDM cells, IMU i2c/IRQ,
    rpmh ids) is the follow-up work.
4. Plasma Wi‑Fi details page blank; lm_sensors.service fails (harmless).
6. Fixed on the phone and in `oneplus12-dualboot` (installroot overlay):
   no sound card (soundwire-qcom + LPASS macros never loaded →
   `etc/modules-load.d/fap-audio.conf`, 2326ce6) and Bluetooth unusable
   (WCN7850 "unconfigured": no local-bd-address in our DT → `fap-bt-addr.service`,
   2fb4fbc). Speakers still need the TFA9874 driver (oneplus12-hw) + owner's OK.
7. p11-kit-server was missing (Flatpak CA trust; fixed, dualboot 7329700).
5. Clock: PMIC RTC reads 1970 (not writable for us; Android keeps an offset), so
   time starts ~1 month behind until chrony syncs → TLS errors in Firefox right
   after boot. Fix: keep `/var/lib/systemd/timesync/clock` fresh (PID 1 uses its
   mtime as the minimum time), or the rtc-pm8xxx offset from nvmem/SDAM.
5. Sensors reset, speakers (with OK), cameras, headset, GPS, alert slider.

## Safety rules (summary; full list in the notebooks' AGENTS.md)
- Never write identity partitions (modemst1/2, fsg, fsc, persist, oplus
  reserve/calibration), the boot chain (xbl*, abl, tz, hyp, …), any `_a`
  partition, vbmeta*, or `super` as a whole. Never relock. Never flash older
  firmware (anti-rollback fuse is set).
- Before any write: verified backup + restore command + ask the owner.
- One actor on the phone; always `adb -s` / `fastboot -s 74f53f80`.
- **USB 2.0 cable for bootloader fastboot** (USB3/Thunderbolt crashes ABL into 900E).
- Serve netroots only on the USB link (`--bind 172.16.42.2`), never 0.0.0.0.
- Never use battmgr debugfs charge controls; no speaker tests without OK;
  never PCI remove/rescan the Wi‑Fi chip.
- No passwords in files, the repo or memory.
