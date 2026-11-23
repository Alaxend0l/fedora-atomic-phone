<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
# Handoff: state of the project (2026-11-23)

Read this first, then `AGENTS.md` and `docs/status.md`. The phone-side lab
notebooks (not in git; contain unit data) are `~/Develop/OnePlus12/`
(`AGENTS.md` = safety rules, `log/2026-11-20-recon.md` = everything tested),
`~/Develop/Pixel8/` and `~/Develop/UBports-N100/`.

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
remember: the outer `podman run` mounts in `fap-waffle-build.sh` have no `,z`,
so on this SELinux-Enforcing host the inner run dies with
`bash /repo/…: Permission denied` (workaround: run the inner command by hand with
`-v "$REPO:/repo:ro,z" -v "$OUT:/out,z"` — worth a real fix, not in a Type-C
step); and `try-kernel.sh` needs the **`images`** output (`ramboot/…-install.img`
+ `parts/modules-<kver>.tar.gz`), which needs an aarch64 host — the container has
no cross-compiler — so the RAM-boot image has to be built on `atl-mini-vm`
(whose own `waffle-build` volume still needs its first online run) and then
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
plan in research-cameras.md section 7; libcamera not yet installed on the
phone). Open decisions: sensors, bootc migration (D1-D7), speaker
protection stages 1+, PCIe CESTA, call/SMS wake, lockfile regeneration.

## Headline
**Fedora (Plasma Mobile, GPU-accelerated) is installed on the OnePlus 12
(waffle) and boots from storage**, with Waydroid. LineageOS's system is
still on slot a, but its data was given up for Fedora (owner's choice):

| What | Where |
|---|---|
| Fedora kernel (uniLoader boot image; **full Fedora config + power patches** since 2026-11-21, sha `dde4b84b…`, `install-full-power/`) | `boot_b` (sha256 `d01416bd…`, `fap-build/waffle/install-waydroid-net/boot_b/`; before: `c30a7be6…` `install-waydroid/`, `f870e95f…` `install/`; module backups in `/root/modules-*` on the phone) |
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
  `/usr/lib/modules/7.4.0-rc3-fap-waffle+`; same release string).
- Undo the whole install: `fastboot --set-active=a`; `fastboot flash boot_b
  ~/Develop/OnePlus12/backup/partitions-20261120/boot_b.img` (sha `5bc8c79d…`);
  in fastbootd (`adb reboot fastboot`) `fastboot delete-logical-partition fap_root`.

## OnePlus 12 feature status
| Feature | Status |
|---|---|
| Display (msm DSI, BOE AA545), touch, GPU (Adreno 750, freedreno) | works |
| Plasma Mobile on the GPU | works, "smooth and excellent" |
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
| Waydroid | **runs, with internet**; density 480 (`waydroid_base.prop`); "Stop Waydroid" launcher. Android storage **fixed** (waydroid#2453, OMX HAL removed via the vendor overlay, `fap-waydroid-omx-fix` before each container start, b1b1dac). History: (MediaProvider's ExternalStorageService times out in StorageUserConnection; browser downloads crash, Files hangs). Tried: session/container restarts (worked once briefly), `persist.sys.fuse=false` (Android 13 ignores it), `persist.sys.fuse.passthrough.enable=false` (no change). Next: MediaProvider/FuseDaemon logcat with `-v threadtime` from session start, compare FUSE ioctls (Android passthrough vs mainline backing-file API), try the Waydroid image's newer build. Earlier: (Rust binder; policy routing + legacy xtables for netd, oneplus12-dualboot 1616cdb; boot_b sha `d01416bd…` from `fap-build/waffle/install-waydroid-net/`) |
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
   rollback: flash `install-waydroid-net/boot_b/fap-boot_b.img`.
1. Done 2026-11-21: `oneplus12-power` merged into `oneplus12-dualboot` and installed;
   clock save/restore (`fap-clock`), modem at boot (from `oneplus12-tel`).
   Still to merge: `oneplus12-hw` (speakers/sensors/cameras) and the branches into main.
2. **Waydroid polish**: first-run checks, `fap-waydroid-init`, network (nftables NAT), GPU in the container.
3. userdata alignment (mkfs warned 80 KiB offset): measure I/O; repartitioning only with a plan.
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
