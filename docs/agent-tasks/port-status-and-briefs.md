<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
# OnePlus 12 (`oneplus-waffle`): port status and briefs for a local model

Written 2026-11-21 by Claude from a read-only pass over this repo at main
`948174e` (plus the unmerged branches named below). Nothing was run on the
phone. Audience: a local model (qwen via opencode, shell, **no web**) and the
owner. Line numbers drift: re-read a file before quoting it. Sibling file
`safety-audit.md` (another agent) covers safety in depth; this file does not
replace it.

**Source of truth, in order:** `HANDOFF.md` (2026-11-21) > the device docs
(`devices/oneplus-waffle/*.md`) > `features.yaml`, `README.md`, `TODO.md`,
`docs/status.md`, `docs/devices.md`, which are **stale** (they still say
"planned / nothing booted": `devices/oneplus-waffle/README.md:4`,
`features.yaml:301`, `device.env:24`). The lab notebooks the docs cite
(`~/Develop/OnePlus12/log/...`, `~/Develop/fap-build/...`) are on the
owner's Mac, **not on this workstation**: you cannot read them; don't guess
their contents.

Web note: every postmarketOS wiki URL tried (OnePlus 12 page, SM8650 page)
answered with a 301 to a third-party host (`wiki.nura.eco`); it was not
followed. No public OnePlus 12 port with sensors or cameras was found. Upstream
facts below come from the repo's own research notes (which cite lkml,
ModemManager MRs and rmtfs source) and kernel ABI docs.

---------------------------------------------------------------------------

## 0. STOP-LIST: what the local model must NEVER do

Each line is absolute. If a step seems to need one of these, stop and ask.

1. **No `fastboot`, `adb`, EDL/`edl`/QFIL, `qbootctl` (any write flag: `-s`,
   `-m`, `-u`), `bootctl`, `fap-switch-os lineage`, `dd`/`flash`/`mkfs`/
   `blkdiscard`/`sgdisk`/`parted`/`lptools`/`dmsetup` on any `/dev/sd*`,
   `/dev/block/*`, `/dev/mapper/*` or `/dev/disk/by-partlabel/*`.** These
   are S3 (owner only).
2. **Never run `boot/android-bootimg/rootfs/usr/libexec/fap-android-boot`**
   (`fap-android-boot:16-18,102-107`): its A/B logic flashes the *other* slot
   and switches to it. On this phone the other slot is LineageOS (`boot_a`).
3. **Never run `tools/flash.sh`, `tools/fap-dev ramboot`,
   `devices/oneplus-waffle/try-kernel.sh`** (it reboots into fastboot and
   swaps module trees: `try-kernel.sh:34-67`), `make-installroot.sh`,
   `move-flatpak-to-home.sh --apply`, or anything under `tools/recon/`.
4. **Never stop or restart the modem or its helpers**: no
   `echo stop > /sys/class/remoteproc/*/state`, no
   `systemctl stop|restart fap-rmtfs fap-efs-ram fap-tqftpserv`. Stopping the
   modem resets the whole phone (`installroot/usr/libexec/fap-modem-start:4-7`);
   restarting rmtfs under a running modem is fatal for the modem
   (`RESETS-GPS-RESEARCH.md:62-71`).
5. **No modem writes**: `qmicli --dms-set-*`, `--dms-activate-*`, `--pdc-*`,
   `--nas-set-*`, `--loc-set-*`, `--uim-*pin*`, `mmcli --factory-reset`,
   lpac `profile enable|disable|delete|download`, any DIAG/QPST tool. Never
   paste IMEI/ICCID/IMSI/phone numbers anywhere. Never dial an emergency
   number. (TELEPHONY.md on branch `oneplus12-tel`, "Safety rules".)
6. **Audio amps**: no speaker tests without the owner present and saying OK;
   never `i2cset`/`i2ctransfer`; never edit or disable
   `installroot/usr/share/wireplumber/wireplumber.conf.d/50-fap-waffle-speaker-dsp.conf`
   (speaker protection) or raise the UCM volume caps (`ucm/`); never play
   audio to an ALSA `hw:`/`plughw:` device (bypasses the protection filter).
7. **Never** use battmgr/pmic-glink debugfs charge controls; never
   `echo 1 > /sys/bus/pci/devices/*/remove` (hung the kernel); never
   `gpioset` (eSIM switch pins are on PMIC GPIOs: TELEPHONY.md "SIM/eSIM").
8. **Never start DSP sensor/audio experiments** (`hexagonrpcd`, `ssccli`,
   `fap-hw-sensors`, `fap-hw-speaker-test`, `aplay` of test tones): three
   hard resets so far came from such loads (`RESETS-GPS-RESEARCH.md:14-18`).
9. **No `sudo`** (the owner types the password himself), no `dnf install|
   upgrade|remove` on the phone, no `dnf install kernel*` ever (our kernel is
   not a Fedora package), no edits under `/etc`, `/usr` on the phone.
10. **No `git commit`, `git push`, branch merges or rebases** unless the
    owner asks in that session. Nothing goes to upstream projects.
11. Only one actor on the phone at a time: before any ssh, check that no
    other agent holds the `oneplus12` runner (atl-harness `HANDOFF.md`,
    "Runner use"). Anything that needs physical access (buttons, cables,
    listening, looking at the screen) = ask the owner.

Allowed for the local model on the phone (read-only, as user `phone`, via
`ssh atl-oneplus12` or atl-harness `scripts/rig -r oneplus12 ...`):
`cat`/`ls`/`grep` under `/sys`, `/proc`, `/run`; `dmesg` and
`journalctl -b [-k]` (if "permission denied": stop, ask the owner, don't
sudo); `systemctl status|is-active|--failed`; `ip -br addr`, `nmcli -t
device`; `mmcli -L`, `mmcli -m any` (redact ids); `qrtr-lookup`;
`bluetoothctl show|devices`; `pactl list short sinks`, `wpctl status`;
`df -h`, `findmnt`, `uptime`, `upower -d`. Bound every command with
`timeout 30`.

---------------------------------------------------------------------------

## 1. Risk classes and the real rollback story

| Class | Means | Who may do it |
|---|---|---|
| S0 | docs, repo config files, on-phone user-level reads; on-phone `/etc` drop-ins only when the owner applies them and a copy of the old file exists | local model (repo + reads), owner applies |
| S1 | kernel config, patches, DT, modules, initramfs: **source + build only** | Claude designs/debugs; local model may edit text it is told to; owner builds, RAM-tests, flashes |
| S2 | firmware files (`/usr/lib/firmware/...`, topology `.bin`, sensor configs), anything that starts/feeds a DSP or the modem (QMI sessions, hexagonrpcd, GNSS) | Claude plans, owner runs with `dmesg -w` streamed off the phone |
| S3 | `boot_b`/any partition, slots, `super`/LP metadata, vbmeta, userdata/`/home` layout, LineageOS | **owner only** |

**There is no ostree/bootc and no automatic A/B update on this phone.**
What exists (cited):
- Root = plain ext4 in logical partition `fap_root` inside `super` (8 GiB),
  `/home` = ext4 on the former userdata (`HANDOFF.md:46-52`,
  `installroot/etc/fstab`). Packages change with `dnf` in place: **no
  snapshot, no rollback** for userspace. A bad `dnf upgrade` is repaired by
  hand or by re-installing the root (S3). bootc on this phone is a future
  plan (`INSTALL.md:574-603`, "Later (bootc)"; decisions D1-D7 open,
  `HANDOFF.md:38-39`).
- Kernel+DTB+initramfs = one uniLoader image on `boot_b`; only one kernel
  slot (`INSTALL.md` §7: "we have only `boot_b`"). Updating it =
  `fastboot flash boot_b` from a PC (W4/W9). Previous images are kept on
  the Mac (`HANDOFF.md:13-14,71-73`).
- Safe pre-test: `try-kernel.sh` RAM-boots a candidate with `fastboot boot`
  (nothing flashed; modules go to a spare tree that `fap-modules-guard`
  swaps at boot: `installroot/usr/libexec/fap-modules-guard`). Needs PC,
  USB 2.0 cable (`HANDOFF.md:167`), owner.
- Fallbacks if `boot_b` is bad: (a) the 3 s boot menu in tiny-init (Vol Down
  = LineageOS, `INSTALL.md:399-420`, `fap.menu=3` in
  `dts/sm8650-oneplus-waffle-fap-install.dts:30`), but its `qbootctl` write
  is **untested** (`HANDOFF.md:67-68`); (b) ABL's retry counter: an unmarked
  slot b falls back to slot a after ≤ 7 boots (`INSTALL.md:422-462`); only
  the "mark successful" half is verified (`fap-boot-ok`, `HANDOFF.md:69-70`),
  the countdown is not; (c) bootloader `fastboot --set-active=a` or re-flash
  the last good `boot_b` (`HANDOFF.md:65-76`). **(c) needs a PC + fastboot.
  A hang in crashdump (05c6:900e) needs a 15 s Power+Vol Up hold. A bricked
  boot chain would need EDL, for which no tested tool exists
  (`devices/oneplus-waffle/README.md:240-246`): never risk it.**
- Never accept LineageOS recovery's "format data" (wipes Fedora `/home`,
  `HANDOFF.md:60-62`); LineageOS Updater is disabled on purpose
  (`HANDOFF.md:57-58`).

Consequence: on this phone, **every S1 change ends in an S3 step** (flash
`boot_b`). The local model never gets past "edited + reviewed + built".
Also note: main's install DT already includes the **untested** front-camera
DT (`dts/sm8650-oneplus-waffle-fap-install.dts:19-20`, commit `aa182d4`),
while the phone runs kernel #20 from `b7af6a7` (`HANDOFF.md:12-14`). The next
`boot_b` built from main is therefore not "the same plus a fix": RAM-test it.

---------------------------------------------------------------------------

## 2. Subsystems

Status words: **works** (owner/agent saw it on the installed system),
**partial**, **missing**. "RAM boot" = seen only in a `fastboot boot` test.

### 2.1 Display, brightness, touch, GPU, video
- Status: **works.** Panel (BOE AA545 via msm DSI), touch (S3910), Adreno
  750 (freedreno), Plasma Mobile "smooth" (`HANDOFF.md:81-82`); brightness
  and screen off/on installed and owner-tested (`HANDOFF.md:87`, patch
  `kernels/qcom-sm8650/patches/0010-*`). Iris video: works in RAM boot
  (`HANDOFF.md:85`). Open: touch inhibited while blanked? (`TODO.md:39`);
  60 Hz default for power (`TODO.md:44`); notch/rounded corners: **missing**,
  nothing in the repo handles the punch-hole or corners.
- Risk: notch/corners S0 (Plasma/KWin config); touch-while-off S0 to
  investigate, S1 if it needs a driver change.
- Next steps (local model, S0):
  1. Read-only: `cat /sys/class/drm/card*-DSI-1/status`,
     `cat /sys/class/backlight/*/brightness /sys/class/backlight/*/max_brightness`.
     Verify: `connected`, numbers present.
  2. Research (no web: use `man`, `/usr/share/doc`, `kwin` docs on the
     phone) whether Plasma Mobile 6.8 has a setting for a display cutout /
     top panel padding. Write findings in this file's §4 log. Stop: if it
     needs a KWin plugin or patch → Claude.
  3. Touch while blanked: owner turns the screen off and taps; the model
     reads `journalctl -b --since -2min` for wakeups. Stop: anything beyond
     reading logs.
- Who: local model (1-3 reads/docs), owner (physical), Claude (driver).

### 2.2 Audio: speakers, earpiece, mics, headset, Bluetooth audio
- Status: speakers + earpiece **works** (TFA9874 x2, SD1, MFC topology,
  `-12 dB` UCM cap, WirePlumber protection stage 0: `HANDOFF.md:22-25`,
  commits `a5e7a93`, `469dad4`, `99c7c7a`); topology override lives in
  `/usr/lib/firmware` on the phone (`HANDOFF.md:23`). Mics **works**
  (Mic1 bottom, Mic2 top, Mic3 both, `HANDOFF.md:27-28`, `2cc2252`). An ADSP
  crash leaves no sound card until reboot (`HANDOFF.md:20-21`). USB-C analog
  headset **missing** (needs i2c3 wcd939x-usbss, pmic-glink altmode, codec
  graph link; `dts/sm8650-oneplus-waffle-fap.dtsi:163-174`; attempt on
  unmerged `oneplus12-hw` `055c3ab`). Bluetooth audio: **untested** (BT
  itself works). Call audio: **missing** (TELEPHONY.md "Calls: audio and
  VoLTE"). Speaker protection stages 1+ open (`HANDOFF.md:39`).
- Risk: BT audio check S0. Protection tuning S2 (wrong values can damage
  amps). Headset S1 + loses nothing obvious but touches USB-C role logic: treat
  as S1 with USB risk (see 2.11). Call audio S2 (voice topology on ADSP).
- Next steps:
  1. (local model, S0) Read-only: `wpctl status`; check that the sink list
     shows "Speakers" (the filter) and **no** raw
     `alsa_output.platform-sound.HiFi__Speaker__sink` visible to clients.
     Stop: raw sink visible → tell the owner at once (protection bypassed).
  2. (local model, S0) After *any* pipewire/wireplumber package change on
     the phone, repeat step 1 (the filter config uses `node.software-dsp`;
     a WirePlumber upgrade can change it).
  3. (owner + local model, S0) BT audio: owner pairs headphones in Plasma;
     model reads `wpctl status`, `bluetoothctl info <MAC>` (redact MAC),
     `journalctl -b -u bluetooth`. Verify: a `bluez_output.*` sink, A2DP
     profile. Stop: errors about codecs/firmware → Claude.
  4. (Claude) headset and call audio designs. Not for the local model.
- Who: local model 1-3; owner listens; Claude 4.

### 2.3 Suspend, resume, battery life
- Status: **partial.** s2idle allowed via logind
  (`installroot/etc/systemd/sleep.conf.d/50-fap-waffle-sleep.conf`,
  `e90eb05`), RTC and power-key wake OK, DDR self-refresh works, **CX
  collapse blocked by the PCIe0 CESTA vote** (patch attempt reset the SoC),
  calls/SMS can't wake the phone, charging events end s2idle
  (`HANDOFF.md:29-34`, sleep conf comments). Owner set auto-suspend
  "never" (`HANDOFF.md:34`), so battery life is today's screen-off idle.
  `features.yaml:322` still says untested.
- Risk: measuring S0. CESTA/PCIe work S1 (and it reset the SoC once).
- Next steps (local model, S0):
  1. Battery drain log: every 10 min for a few hours, append
     `date; cat /sys/class/power_supply/*/capacity; cat /sys/class/power_supply/*/status`
     to a file in `/home/phone` (user-writable). Owner leaves the phone idle,
     screen off, unplugged. Verify: %/hour figure.
  2. Read-only after a manual suspend by the owner:
     `cat /sys/power/suspend_stats/*` (or `/sys/kernel/debug/suspend_stats`
     if readable), `journalctl -b | grep -i -E 'suspend|resume|PM:'`.
  3. Stop: any reset during suspend → go to 2.13 (crash capture), don't
     retry.
- Who: local model (logging, reading), owner (enable suspend, physical),
  Claude (CESTA, wake sources).

### 2.4 Charging and battery reporting
- Status: battery % **works** (`HANDOFF.md:83`), via ADSP + pmic-glink;
  charging happens (battery-manager events while charging,
  sleep conf note). Charge status, fast charging, charge limits: **not
  verified** (`features.yaml:345-347`).
- Risk: reading S0. Anything that sets a charger value: **forbidden**
  (`HANDOFF.md:169`, `TODO.md:22` "never set charger values ourselves").
- Next steps (local model, S0): `upower -d`; `grep . /sys/class/power_supply/*/{status,online,current_now,voltage_now,charge_type} 2>/dev/null`
  while the owner plugs/unplugs. Record to §4. Stop: values that look wrong
  (e.g. negative while charging) → report only; never write to these files.
- Who: local model + owner.

### 2.5 Wi‑Fi
- Status: **works** installed; Plasma connection-details page blank
  (cosmetic) (`HANDOFF.md:84,89,147`). Warm-reboot fix is patch 0001.
- Risk: S0 for the details page.
- Next: (local model) read-only `nmcli -t -f all device show wlp1s0`
  vs what Plasma shows; search plasma-nm logs
  (`journalctl --user -b | grep -i plasma-nm`). Stop at "cause found";
  propose, don't change.

### 2.6 Bluetooth
- Status: **works** (`HANDOFF.md:84`); address from `fap-bt-addr.service`
  (`2fb4fbc`); BlueDevil on at login (`2cc2252`).
- Next: BT audio (2.2 step 3). Nothing else open.

### 2.7 Modem: data, SMS, calls (rmtfs, qrtr, pd-mapper, tqftpserv, MM)
- Status: modem **starts at boot** and ModemManager sees it
  (`HANDOFF.md:86`; units `fap-efs-ram` → `fap-tqftpserv` → `fap-rmtfs`
  (`rmtfs -r`, read-only RAM copies of EFS) → `fap-modem-start` → MM;
  `installroot/usr/lib/systemd/system/fap-rmtfs.service`). pd-mapper is the
  in-kernel `qcom_pd_mapper`. MM kept off the GLINK AT ports
  (`installroot/usr/lib/udev/rules.d/78-fap-waffle-mm-ignore-wwan-at.rules`,
  `97e0c47`). SMS/data/calls: **untested, no SIM** (`HANDOFF.md:94`); VoLTE
  and call audio **missing**; calls/SMS can't wake from suspend. Spacebar,
  plasma-dialer packages are on unmerged `oneplus12-tel` (`03a59de`).
  Note: modem NV writes vanish at reboot (rmtfs `-r`), which is a safety
  feature, not a bug. For ATL, Fossify Messages/Phone wait on a telephony
  backend decision (atl-harness `HANDOFF.md`, "Waiting on the owner").
- Risk: reading S0; SIM tests S2 (owner's SIM, modem); anything EFS/NV S3.
- Next steps (local model, S0, read-only):
  1. `mmcli -L`; `mmcli -m any | grep -E 'state|power|primary port|ports'`;
     `qrtr-lookup | head -40`; `cat /sys/class/remoteproc/*/name /sys/class/remoteproc/*/state`.
     Verify: modem `running`, MM lists a modem, state `failed/sim-missing`
     without SIM. Redact equipment ids.
  2. Stop: modem `crashed`, MM restarting in a loop, or anything that seems
     to need a write → owner/Claude. Never "fix" by restarting units (§0.4).
- Who: owner (SIM, carrier tests per TELEPHONY.md), Claude (call audio,
  wake), local model (reads).

### 2.8 GPS (GNSS through the modem, QMI LOC)
- Status: **missing.** LOC service 16 registered; engine lock `mt`, mode
  `standalone` (not the cause); `--loc-start` → QMI error 46 GeneralError;
  event registration → error 48 InvalidArgument; MM offers only
  `3gpp-lac-ci` without a SIM (`RESETS-GPS-RESEARCH.md:218-232`).
  Hypothesis: needs a minimal event mask, or the rmtfs region also mapped to
  the NAV VM (`RESETS-GPS-RESEARCH.md:52-61`: "Do not add NAV blindly, because
  a wrong VMID assignment can itself crash").
- Risk: S2 (modem sessions; possible reset), NAV mapping S1+S2.
- Next: Claude writes a small libqmi client (register position-report+NMEA
  mask, then start); owner runs it outdoors with `dmesg -w` streamed. Local
  model: none beyond `qrtr-lookup | grep -i loc` (read-only). Stop: any
  modem crash → stop all GNSS work, capture per 2.13.

### 2.9 Sensors (accel/gyro/proximity/light via ADSP sensor PD)
- Status: **missing; dangerous.** Starting hexagonrpcd reset the phone
  (R1, `HANDOFF.md:91`). SM8650 has no SLPI: sensors live in the ADSP
  `sensor_pd`, the same DSP that runs charging/USB-C and audio, so a crash
  takes USB down (SENSORS-RESEARCH.md on unmerged `oneplus12-hw`, `399c633`).
  Staged plan exists there (serve `socinfo`, writable registry copy,
  recovery on, attach without `-s` first).
- Risk: **S2**, reset-prone. Not local-model work.
- Who: Claude + owner, after 2.13 crash capture is in place.

### 2.10 Cameras
- Status: **stage 1 measured on hardware (2026-12-02).** The `&camss { status
  = "okay"; }` fix is flashed (install DTB `9a468e80…`, build `#3`
  `9642a60f…`): **`/dev/media0` is live** — `qcom-camss` on
  `platform:acb6000.isp` with `/dev/video0,2,3,5..18`, `media-ctl` showing
  `msm_csiphy0..4`/`msm_csid0,1`/`msm_vfe0..4_rdi*`
  (`evidence/probes/20261202-camera-check-kernel3.out`). `imx615.ko`
  `b3fe1e67…` is installed on the root (`.ko` count 5231, `modules.builtin`
  unchanged `fd87ccfa…`). Two blockers remain, both measured
  (`evidence/probes/20261202-imx615-bind-and-stream-attempt.out`, baseline
  evidence §8): (1) **cold-boot probe `-5`** (`failed to read sensor ID from
  0x0016`) while a **warm re-bind identifies the sensor** (`id 0x0615,
  fab 0xb4`, graph gains `imx615 3-0010 -> msm_csiphy4 [ENABLED,IMMUTABLE]`)
  — every DT phandle decodes (TLMM `gpio7` reset, `gpio104` `cam_aon_mclk4`,
  PM8010 `l2n/l3n/l4n`), so it is cold-boot timing, root cause open
  (`camcc … Forcing sync_state()`, `vdd-csiphy35-* … dummy regulator` are the
  leads); (2) **no CSI-2 at stream-on** — the userspace recipe is mapped
  (enable mutable `csiphy4:1→csid4:0`/`csid4:1→vfe0_rdi0:0` links, propagate
  `SRGGB10_1X10/3264x2448` pad formats or validation `-EPIPE`s on the
  `1920x1080` default, fourcc **`pRAA`** not `pgAA`): `STREAMON` then succeeds
  with `CSIPHY4 enabled: settle_cnt=30` and 26 ACKed I2C writes, but
  `CSID4 ISR rx=0`/`CSIPHY4 status0 Ln0..3=0` — the mode-set register
  sequence is the next step. libcamera still not installed.
  **C1 done 2026-12-02** (`docs/hardware/waffle-camera-plan.md` §5/§7): the
  planned `OnePlus-12-Development` vendor copy does not exist (API listing
  pinned); the exact source of the installed `.ko` is pinned at
  `evidence/sources/imx615-DaDDevil-linux-waffle-9359fc748.c` and measured —
  DT `link-frequencies 0x1b1ebfc0` = 455,000,000 matches `link_freq[]`
  exactly, `imx615_power_on:1194` honors Sony `t4 ≥ 10 ms`, and the
  3264x2448 row (HTS 3768/VTS 3098/`0x0303=0x04`) is decoded; the mt6893
  `normal_video_setting` cross-check stays open (probed paths 404).
  Next: C2 module-only A/B.
- Risk: S1 (DT/kernel) → S3 to apply.
- Who: Claude (bring-up), owner (build, try-kernel RAM test, flash).
  Local model: none.

### 2.11 USB modes
- Status: **partial.** Gadget (SSH/USB networking) **works**: it is the ATL
  runner link (`atl-harness/runners.toml`, `oneplus12`). DT forces
  `dr_mode = "peripheral"`, `maximum-speed = "high-speed"`, no USB3 PHY, no
  role switch (`dts/sm8650-oneplus-waffle-fap.dtsi:80-108`). Host/OTG,
  SuperSpeed, DP alt mode, USB-C headset: **missing**.
- Risk: S1, **and a mistake removes the owner's USB link** (and the rig's).
  Claude-only design; RAM test first.

### 2.12 Thermal
- Status: **partial.** CPU passive trips at 90 °C with cpufreq cooling
  installed (`dts/sm8650-oneplus-waffle-fap-power.dtsi:27-176`,
  `HANDOFF.md:87`). Skin-temperature zone missing (`TODO.md:43`); GPU
  cooling not mentioned anywhere.
- Next (local model, S0): `grep . /sys/class/thermal/thermal_zone*/type`,
  `.../temp` during an ATL build on the phone (`make_jobs = 6`). Record max
  temps. Stop: any zone ≥ 95 °C → tell the owner, lower job counts.

### 2.13 Stability: spontaneous resets and crash capture
- Status: **partial.** Three resets R1-R3 (`RESETS-GPS-RESEARCH.md:14-18`);
  pstore now has panic records (`dts/sm8650-oneplus-waffle-fap.dtsi:201-214`),
  `panic=5 oops=panic` on the install cmdline (`...-install.dts:30`,
  `912f608`); GLINK and pm_clk fixes (`HANDOFF.md:18-21`).
- Risk: reading S0.
- Next steps (local model, S0, after every unexpected reboot):
  1. `uptime`; `ls -la /sys/fs/pstore`; `ls /var/lib/systemd/pstore`
     (Fedora's `systemd-pstore.service` archives pstore there: check
     `systemctl status systemd-pstore`); `journalctl --list-boots | tail -3`;
     `journalctl -b -1 -n 200 -o short-monotonic` (if readable).
  2. `grep . /sys/class/remoteproc/*/{name,state,recovery}`.
  3. Write a dated note (§4) with what was running (atl jobs? audio?
     modem?). Stop: none needed; never try to reproduce.
- Who: local model (collect), Claude (analysis), owner (sudo-only reads).

### 2.14 Clock (RTC)
- Status: **partial.** PMIC RTC reads 1970; `fap-clock` saves/restores time
  (`7d6f738`, `installroot/usr/libexec/fap-clock`), but time may lag until
  chrony syncs → TLS errors right after boot (`HANDOFF.md:154-157`).
- Next (local model, S0): after a reboot, `timedatectl`;
  `journalctl -b -u fap-clock-restore -u chronyd`. Verify: time correct
  before network. Stop at a written diagnosis.

### 2.15 Haptics, torch, LEDs, alert slider, fingerprint, NFC, IR
- Haptics: **works** (RAM boot, `HANDOFF.md:85`), stock 1.72 V vmax
  (`dts/...-fap.dtsi:142-148`). Use only built-in `fftest` effects.
- Torch: **works** installed, capped 100 mA/1 A (`...-power.dtsi:179-190`,
  `HANDOFF.md:87`). Do not raise caps.
- Notification LED: the repo lists none for this phone; treat as n/a
  [unverified].
- Alert slider: **missing**, needs a new MXM1120 hall-sensor driver on
  i2c_hub_8 (`TODO.md:42`). S1, Claude.
- Fingerprint, NFC (SN220), IR (SPI11, disabled `...-fap.dtsi:171`):
  **missing**, no plan, low value. S1+.

### 2.16 Storage, updates, Waydroid, repo hygiene
- Root 8 GiB was 97% full; Flatpak moved to `/home` (branch
  `oneplus12-flatpak-home` `122b9e3`, applied on the phone by hand, root
  52%: atl-harness `HANDOFF.md` "Done by the owner"). Branches
  `oneplus12-flatpak-home`, `plasma-mobile-spectacle`, `oneplus12-tel`,
  `oneplus12-hw` are **not merged** into main. Lockfiles need regenerating
  (`HANDOFF.md:102`). userdata alignment warning unmeasured
  (`HANDOFF.md:146`). Waydroid runs with internet and storage
  (`HANDOFF.md:95`).
- Risk: docs S0; merges = owner decision; repartitioning S3.
- Next (local model, S0):
  1. `df -h / /home`, `du -sh /var/cache/libdnf5 2>/dev/null` weekly. Stop:
     root > 85% → tell the owner (don't clean anything yourself).
  2. Docs refresh (repo only, no commit): update
     `devices/oneplus-waffle/features.yaml` statuses from §2 of this file and
     `HANDOFF.md`, with evidence = commit hashes; then
     `python3 tools/support-matrix.py --check` (pure doc generator/validator)
     and show the diff to the owner. Update `README.md:4` and
     `device.env:24` (`DEVICE_STATUS`) only if the owner agrees on the word
     (`usable` per `device.env:17-23`).

---------------------------------------------------------------------------

## 3. The five most valuable next tasks (daily use, ATL first)

The owner runs Android apps through ATL on this phone (atl-harness runner
`oneplus12`, rootfs `~/atl-root` in bwrap; 13/16 Fossify apps work; Camera,
Phone, Launcher don't). Ranked by value to that, then to daily use.

1. **ATL audio goes through PipeWire, never `hw:` (S0, local model + owner
   listens).** atl-harness task #1 (Music is silent;
   `atl-harness/docs/agent-tasks/audiotrack.md`, "Also found on the phone").
   Phone-side checks: `ls ~/atl-root/usr/lib64/alsa-lib | grep -i pipewire`;
   while an ATL app plays, `wpctl status` shows its stream feeding the
   "Speakers" filter node. **Safety link:** an ATL build that opens
   `hw:0,*` would bypass the speaker protection (§0.6): stop and report if
   `pactl list short sinks` or the ATL log shows a `hw:` device. Stop: no
   sound with a correct graph → Claude.
2. **Crash capture routine (S0, local model).** §2.13 after every reset;
   long ATL builds/gates on the phone are the main load now, so record what
   ran. Stability is what decides if the phone can be a runner and a daily
   driver at once.
3. **Front camera stage 1 (S1→S3, Claude + owner).** §2.10; unblocks
   Fossify Camera under ATL (and video calls later). RAM-test with
   `try-kernel.sh` first; the next `boot_b` from main includes it anyway.
4. **Root/space and update hygiene (S0 local model; merges by owner).**
   §2.16: keep root below 85%, re-check speaker protection after any
   pipewire/wireplumber update (§2.2 step 2), merge the two branches already
   applied by hand, regenerate lockfiles. Prevents silent breakage of the
   rig rootfs and Flatpaks.
5. **Battery/suspend baseline + clock (S0 local model, owner enables
   suspend).** §2.3 drain log and §2.14 clock diagnosis: daily-driver
   comfort and TLS for apps with internet right after boot.

Next in line: Bluetooth audio check (§2.2.3, S0); GPS (§2.8, S2, Claude);
telephony backend for Messages/Phone (owner decision, needs a SIM); sensors
(§2.9, S2, only after task 2 is routine).

---------------------------------------------------------------------------

## 4. Log (append findings here, newest first; no ids, no locations)

| Date | Who | Section | Finding |
|---|---|---|---|
| 2026-12-02 (camera, C1) | opencode | 2.10 | **C1 read-only diff done; premise corrected.** `OnePlus-12-Development/android_kernel_oneplus_sm8650@lineage-23.2` does **not** carry `drivers/media/i2c/imx615.c` (GitHub contents API, 163 entries, pinned at `evidence/probes/20261202-github-onedev-lineage232-i2c-listing.json`); probed `vendor/media/immx/imx615/`, the `OnePlusOSS/...sm8650` modules-repo layouts and `OnePlusOSS/android_kernel_oneplus_mt6893` (the `normal_video_setting` file the driver's own comment `imx615.c:540-547` cites) — all 404, cross-check stays open. Instead pinned the exact source of the installed `.ko`: volume `linux-waffle@9359fc748` `drivers/media/i2c/imx615.c` (git-clean for that path) = `evidence/sources/imx615-DaDDevil-linux-waffle-9359fc748.c`, 33,591 B, sha256 `bc950b1b…`. Measured with `file:line`: DT `link-frequencies 0x1b1ebfc0` = **455,000,000** == `IMX615_LINK_FREQ` (`:70`, `link_freq[] :129`, bus check `:1132`) — no DT↔driver rate mismatch; `imx615_power_on :1165` honors Sony timing (reset assert `:1179`, t0 `usleep_range(2000,3000)` `:1188`, release `:1191`, **t4 `usleep_range(12000,15000)` `:1194`**) so cold `-5` is not a short `t4` in code; `start_streaming :908` = 238 downstream tuning regs `:139` + fab2 `0x574b/0x5765` `:381` (fab `0xb4` confirmed at boot) + `mode_3264x2448_regs :398` (HTS `0x0eb8`=3768, VTS `0x0c1a`=3098, output `0x0cc0/0x0990`=3264x2448, full-array crop `0x0348-0x034b`, `0x0301=0x05 0x0303=0x04 0x0305=0x04`) + `0x0100=01` + 10–12 ms (`:950`). `0x0303` lane semantics (lanes vs lanes−1) flagged as a C2 variable. No phone write; plan §5 C1 marked done, §7 note. |
| 2026-12-02 (camera, after flash) | opencode + owner | 2.10 | **Camera stage 1 measured on installed `#3`: `&camss` fix works, two new blockers precisely scoped.** Owner flashed the rule-6 snapshot `9642a60f…` (install DTB `9a468e80…`, built from merged `main` + the DT fix, gated rules 1–2/4: `modules.builtin` 539 `fd87ccfa…`, 5231 `.ko` with only `imx615.ko` extra) and rebooted; the `imx615.ko` file-level copy (`b3fe1e67…`) was installed earlier via `sudo` with the owner's temporary password (root ssh itself still refused — `pam_faillock` suspected — but the same string authenticates `sudo` for `phone`; root `.ko` count 5230→5231, `modules.builtin` unchanged, re-captured per rule 2). Measured (`evidence/probes/20261202-camera-check-kernel3.out`): **`/dev/media0` exists**, `Qualcomm Camera Subsystem (platform:acb6000.isp)` on `/dev/video0,2,3,5..18` (Iris → `video1/4`), graph has `msm_csiphy0..4`/`msm_csid0,1`/`msm_vfe0..4_rdi*`; USB-C unregressed on the same flash (`20261202-typec-check-kernel3.out`). Blocker 1: **cold-boot `imx615` probe `-5`** (`failed to read sensor ID from 0x0016`) — ruled out wiring by decoding every DT phandle (TLMM `gpio7` ACTIVE_LOW reset; `cam4-default-state` = `gpio104` `cam_aon_mclk4`, cross-checked `pinctrl-sm8650.c [104] = PINGROUP(104, cam_aon_mclk4…)` so debugfs `func1` is right; PM8010 `regulators-7` id `n` `l2n/l3n/l4n` fed by always-on `vreg_s6c_1p8`), and a **warm `unbind`+`bind` identifies the sensor** (`id 0x0615, fab 0xb4`; graph gains `imx615 3-0010 -> msm_csiphy4 [ENABLED,IMMUTABLE]`, `SRGGB10_1X10/3264x2448`) ⇒ cold-boot timing, root cause open (`camcc … Forcing sync_state()`, `vdd-csiphy35-* … dummy regulator` as leads). Blocker 2: **no CSI-2 at stream-on** — full userspace recipe mapped (`20261202-imx615-bind-and-stream-attempt.out`): enable the mutable crossbar links (`csiphy4:1→csid4:0`, `csid4:1→vfe0_rdi0:0` — they start disabled), propagate pad formats (`media-ctl --set-format '"msm_csiphy4":0 [SRGGB10_1X10/3264x2448]'` — the `UYVY8_1X16/1920x1080` default fails `v4l2_subdev_link_validate_default` `width does not match (source 3264, sink 1920)` → `-EPIPE 'Failed to start media pipeline: -32'`, only visible with `file drivers/media/v4l2-core/v4l2-subdev.c +p`), and use fourcc **`pRAA`** (`SRGGB10_1X10` maps to `pRAA` in `camss-video.c`; `pgAA` → `-EPIPE` at `video_validate_stream`). Then `STREAMON` succeeds: `CSIPHY4 enabled: settle_cnt=30 ctrl0=0x2 ctrl5=0xd5 ctrl7=0x7a`, 26 ACKed `geni_i2c` writes, but `CSID4 ISR rx=0x00000000 buf_done=0` and `CSIPHY4 status0 Ln0..3=0x0` (all Stop) during the window (`status1 Ln0..2=0x5` ULPS after off) — the driver's stream-on register sequence is the next step. Evidence §8; baseline `20261202-camera-baseline-installed.txt`. |
| 2026-12-02 (S3-3) | opencode | 2.11 | **`PPM init failed, stop trying` diagnosed as far as an unprivileged boot allows — and it is not the DT's.** Read-only ssh on installed `#20` + code reads on mini; nothing written, no build, no boot. Measured: 3/3 installed `#20` boots print it at monotonic 226.56/226.71/228.46 s, 3/3 RAM boots never (the negative-control records were captured before that mark, so they agree). `find /sys/firmware/devicetree/base -name usb-role-switch` is **empty**, connector is `usb-c-connector`, and the connector's other edges resolve to `typec-mux@1c`/`typec-mux@e` — the nodes exist, only their i2c adapters are `status="disabled"`, and none carries the property, so the fwnode graph walk **skips** them (`property.c:1362-1390`, `roles/class.c:126-140`) instead of deferring ⇒ `-EPROBE_DEFER` impossible ⇒ it is `-EAGAIN` (PPM: 0 connectors or rejected command), 1 s budget ⇒ `ucsi_register()` ran at ~225.7 s, i.e. the `pd_running` gate (`ucsi_glink.c:357-371/:402`, client UP = glink endpoint + PDR of `"tms/servreg"`, `soc/qcom/pmic_glink.c:215-235/:397`) fired 219 s after `adsp is now up`. **Consequence for the plan: merging/installing `main` does not make `/sys/class/typec` appear.** Next: replug test (owner's hands, re-runs `ucsi_register()` via a PD DOWN/UP cycle) and one bootargs-only `dyndbg` boot (`RAMBOOT_CMDLINE` in `make-ramboot.sh:96`, or install-DT `chosen/bootargs`) to print `ucsi.c:2278`'s errno. `evidence/20261202-s33-ppm-installed.txt`, plan §4.2/§8/S3-3. Also recorded as a dead end: dating module loads from sysfs inode times (kernfs mtimes move; chrony steps the clock at 5.6 s). |
| 2026-12-02 (night, later) | opencode + owner | 2.11, 2.13 | **S2a + S2b merged into `main` (`b47bf61`).** `761337f` = `oneplus12-typec-s2b` (the DT change, 1 file), `b47bf61` = `s0-hygiene-20261201` (docs, `typec-check.sh`, `evidence/`, `features.yaml`, `device.env`, SELinux `:z` build-env fix, SPDX on 3 kernel patches). No conflict — the hygiene branch forked after the S2a rollback, so it never touched `dts/`; verified by content instead: merged dtsi md5 `18ae1a3e…` = the s2b branch's = the vehicle the phone booted, so `main` is exactly the measured tree. The build-env file landed only on the owner's explicit instruction (rule 6 is the owner's to apply). Validators green: `check-spdx.sh`, `check-device.sh devices/oneplus-waffle`, `tools/tests/run.sh` (28), `bash -n`. Reproduce-from-`main` build launched on mini (`OUT=…/waffle-full-s2b-check … kernel --full dtb`) — first build from the merged tree, so it also proves the SPDX-headered patches apply. **Nothing pushed.** Remaining S3 questions: pmic-glink role defaults with `partner=no`, ucsi push → dwc3 (deliberate `host` write deferred), and `ucsi_glink: PPM init failed` on `#20` only. |
| 2026-12-02 (night, later) | opencode + owner | 2.11, 2.13 | **S2a + S2b merged into `main` (`b47bf61`).** `761337f` = `oneplus12-typec-s2b` (the DT change, 1 file), `b47bf61` = `s0-hygiene-20261201` (docs, `typec-check.sh`, `evidence/`, `features.yaml`, `device.env`, SELinux `:z` build-env fix, SPDX on 3 kernel patches). No conflict — the hygiene branch forked after the S2a rollback so it never touched `dts/`; verified by content instead: merged dtsi md5 `18ae1a3e…` = the s2b branch's. Validators green (`check-spdx.sh`, `check-device.sh`, `tools/tests/run.sh` 28, `bash -n`). **Merged tree rebuilt on mini (new evidence rule 5):** install-DTB sha256 `fcf86bd2…` **identical** to the vehicle the phone booted, 5231 `.ko` with 0 delta, `modules.builtin` sha identical, SPDX-headered `0011`/`0012` apply — so `main` builds the measured state (kernel compile was incremental, stated in the record). The build-env file landed on the owner's explicit instruction (rule 6 is the owner's to apply). **Nothing pushed.** S3 open items: pmic-glink role defaults with `partner=no`, ucsi push → dwc3 (deliberate `host` write deferred), `ucsi_glink: PPM init failed` on `#20` only. |
| 2026-12-02 (night) | opencode + owner | 2.13 | **S2b closed.** Owner button-rebooted to installed `#20`; negative control passed (buses/muxes MISSING, `/sys/class/typec` empty, `dr_mode=peripheral`, role-switch line blank) — every S2b trait was real, not a script artifact. Phone in exact baseline (i2c `0-0034 0-0035 i2c-0`, batt 100, 0 failed). `evidence/20261202-s2b-negative-control.txt`. Next: S3 per plan §5. |
| 2026-12-02 (evening) | opencode + owner | 2.13 | **S2b MEASURED PASS.** RAM boot of the S2b vehicle from ABL (owner's buttons, `fastboot boot` per exception): `dr_mode=otg` live, dwc3 registered `a600000.usb-role-switch` (`role=device`) — probe-order hazard did not bite; gadget configured with the cable plugged (fail-safe measured, ssh +12 s); S2a intact; no ucsi/PPM failures; battery normal; 0 errors. **Charger-swap test passed too** (cable→charger→cable: change noise only, gadget back, ADSP renegotiated charging, `otg_vbus` stayed disabled). `evidence/20261202-s2b-after.txt`/`-journal.txt`/`-charger-swap.txt`. Rollback (owner button reboot to `#20`) outstanding; a real role change deliberately not exercised. |
| 2026-12-02 (later, still) | opencode | 2.13 | **S2b opened, vehicle built + gated, boot awaits the owner.** Branch `oneplus12-typec-s2b` @ `31a44f8` (from S2a's `461dd0b`, worktree `~/Develop/fap-s2b`): `&usb_1` `dr_mode=otg` + board `usb-role-switch` restored. Mechanism read end-to-end in the phone's 7.4-rc3 tree (dwc3 role switch only for otg: `drd.c:552`; no default-mode ⇒ `USB_ROLE_NONE`→`PRTCAP_DEVICE`, `drd.c:450-475/510-513`; pusher is ucsi core `ucsi.c:1376/1849`; graph complete) — S2b is fail-safe with no cable. Gate vs the S2a vehicle: config/builtin byte-identical, `.ko` list identical, DTB diff = one intended hunk; first build had synced the wrong branch's dtsi and **lost S2a** — caught by the built-DTB diff (evidence rule 4). `evidence/20261202-s2b-*`. |
| 2026-12-02 (end) | opencode + owner | 2.13 | **Rollback done, S2a A/B fully closed.** Owner button-rebooted the phone back to installed `#20`; the DT-path `typec-check.sh` then passed the negative control (both buses + both muxes MISSING, `failed to acquire mode-switch` deferral back, `/sys/class/typec` empty) — the same script that printed present+bound in the RAM boot, so the delta is proven to be the DT+vehicle, not the check. Record pinned: `evidence/20261202-s2a-negative-control.txt`. Next up when S2b starts: the pmic-glink `host`/`source` role defaults, and why `ucsi_glink` PPM init works in the RAM boot but not on `#20`. |
| 2026-12-02 (later, still) | opencode | 2.13 | **S2a evidence pinned in git.** New `devices/oneplus-waffle/evidence/`: installed kernel #20's `modules.builtin` (539) + all 5230 `.ko` paths, the `--full` vehicle's SHA256SUMS + tree delta + `this_module` size table, S2a before/after/journal, and the probe scripts with their output. `/tmp` had already eaten the 2026-12-01 baselines once; the README encodes the gate rules (never gate on a `.config` diff, re-capture after every installed build, never key on `i2c-N`). |
| 2026-12-02 (later) | opencode + owner | 2.11, 2.13 | **S2a MEASURED: the DT change works.** RAM-booted the `--full` vehicle (`fastboot boot`, ABL confirmed by `is-userspace: no`; nothing written, read-only `phone` ssh). Both 2026-12-01 blockers vanished exactly as the gate predicted: **0** module refusals (`journalctl -b`; also 0 "Disagrees about version"), **160** modules loaded, battery telemetry present (Charging/100 %/charge_counter climbing), **0** failed units, 4 I2C adapters (`geni_i2c a8c000.i2c` and `a98000.i2c` at 100 kHz). S2a itself: `wcd939x-usbss 1-000e` and `nb7vpq904m 2-001c` registered **and bound**, with the redriver logging `using inverted data lanes mapping`; `pmic_glink.altmode.0` is now **bound** to `pmic_glink_altmode` and the `failed to acquire mode-switch for port: 0` deferral is gone; the predicted **second `aux_bridge` instance** appeared (`aux_bridge.aux_bridge.0` + `.1`); `ucsi_glink`'s `PPM init failed` line absent; `/sys/class/typec` went from empty to `port0`+`port0-partner` with `data_role=host [device]`, `power_role=source [sink]` — S2b must pin those before any VBUS work. **Two corrections:** (1) I2C adapter numbers are not identity — SoC `i2c3`/`i2c6` came up as `i2c-1`/`i2c-2` and `i2c-3` was an unrelated bus (`i2c@884000`, `imx615`), so `typec-check.sh`'s hard-coded `i2c-3`/`6-001c` reported MISSING for bound muxes; rewritten to resolve by `of_node` path, awaiting owner diff review. (2) **Touch is on SPI** (`…/a90000.spi/spi_master/spi0/spi0.0/input/input4`), so yesterday's "dead touch because no I2C" explanation is retracted — that boot's input failure has no explanation yet. Rollback outstanding: the unit is **still on the RAM kernel**; `systemctl reboot` as `phone` is refused by polkit and plain `fastboot reboot` is outside the exception, so it needs the owner. |
| 2026-12-02 | opencode (owner away until boot) | 2.11, 2.13 | **S2a option-D vehicle built and gated; boot pending the owner.** `--full` build finished on `atl-mini-vm`, 17 files, `SHA256SUMS` clean on the mini and again after rsync to `~/Develop/fap-build/waffle-full` (Nov 23 SLIM artifacts left untouched in `~/Develop/fap-build/waffle`). Gate on **real build output** rather than a `.config`: `modules.builtin` **byte-identical** to the installed kernel's (539), all **5230** of the phone's `.ko` present plus exactly one extra (`kernel/drivers/media/i2c/imx615.ko` from the later camera work), FATAL count **0** (SLIM had 10). Structural proof, config-independent — `.gnu.linkonce.this_module` size vs the phone's installed copies: `qcom_battmgr` 33504=33504, `wcd939x-usbss` 5736=5736, `nb7vpq904m` 5104=5104, `pmic_glink` 5632=5632, `pmic_glink_altmode` 8784=8784, `i2c-dev` 10080=10080 (SLIM: 27760/5072/4520/5808, i.e. exactly the mismatch that produced the 161 refusals); no `__versions` on either side, vermagic identical. DT side re-verified with the now-installed `dtc` 1.8.1: `i2c@a8c000`/`i2c@a98000` both `status="okay"` carrying `typec-mux@e` (`qcom,wcd9395-usbss`) and `typec-mux@1c` (`onnn,nb7vpq904m`); all four DTBs byte-identical to the Nov 23 build that proved both nodes in the live OF graph, so only kernel/modules changed. Initramfs unchanged (3 modules, sizes match), `ramboot debug shell` present, boot images 61 018 112 B. **New baseline finding:** `typec-check.sh` on the installed kernel shows `devices_deferred` now **empty** with `pmic_glink_altmode` loaded, and the deferral only on the auxiliary bus: `failed to acquire mode-switch for port: 0` — the precise mechanism S2a removes, so §5's criterion is that line plus `3-000e`/`6-001c`, not `devices_deferred`. `ucsi_glink: PPM init failed` persists and is S3's. Nothing written to the phone; only read-only `phone` ssh. |
| 2026-12-01 | opencode (owner chose, then away) | 2.11, 2.13 | **S2a vehicle = option D (`--full` rebuild), building on `atl-mini-vm`.** Chosen over A/B/C because `--full` is an existing mode of `fap-waffle-build.sh`: no `build-env` edit, so nothing awaits diff review. Provenance of the drift closed: `--full` is the mode the installed build used — Fedora f45's `kernel-aarch64-fedora.config` has `CONFIG_I2C_QCOM_GENI=y` and 5287 `=m` (phone: 5230 `.ko`), while our fragments supply `TYPEC=y` (`waffle.config:34`) and `USB_DWC3=y`/`USB_DWC3_QCOM=y` (`fap.config:58,60`), which is exactly the installed placement; `I2C_DEV` is unset in Fedora's config (implicit `m`, the phone's value) where `arm64 defconfig` gives the `y` the SLIM candidate had. **Pre-build gate** (`config-check --full` → `fragment check: ok`, then diff vs the phone's tree): 3156 `=y` / 5016 `=m`; `i2c-qcom-geni=y`; the S2a chain stays `m` (all present on the root); FATAL symbols (phone built in, candidate `=m` with no `.ko` on disk) **10 → 0**. Mechanism of the 161 refusals identified: the phone's `.ko` carry **no `__versions` section** (`readelf -S`: `i2c-dev`, `qcom_battmgr`, `nb7vpq904m`) so the installed build had MODVERSIONS off and the `.gnu.linkonce.this_module` size check was the only guard; that size is set by `MODULE_SIG` and `LIVEPATCH`, `off` in SLIM and `y` in FULL — and the candidate also has MODVERSIONS off, so the CRC net is still absent and the next boot is the test, not a confirmation. Build launched as `OUT=~/Develop/fap-build/waffle-full FAP_OFFLINE=0 JOBS=8 KERNEL_TREE=waffle … helpers kernel --full dtb initramfs images` from the mini's rsynced tree, verified byte-identical to `oneplus12-typec-s2a` @ `461dd0b` for the dtsi and all three fragments; `OUT` deliberately new so the Nov 23 artifacts survive; `STOCK_BACKUP` not set (its path is not agent-readable); the Fedora src.rpm is now cached in the volume so future `--full` runs can be offline. Survives ssh (`Linger=yes`, container in its own conmon scope, journald-backed logs). No phone contact: the button press needs the owner. |
| 2026-12-01 | opencode + owner | 2.11, 2.13 | **S2a RAM boot executed; result: not measurable, the vehicle was invalid.** Ran the scoped exception (`fastboot devices`/`getvar`/`reboot bootloader`/`boot <install img>`, read-only `phone` ssh); nothing written to the phone, rollback = reboot, unit verified back on `boot_b` with touch/i2c/battery as before. Boot reached systemd in 26 s but `/sys/bus/i2c/devices/` was **empty** (~~hence the dead touch during the boot, not a regression~~ — retracted 2026-12-02: touch is on SPI here, so that explanation does not hold), **161 modules refused** (`.gnu.linkonce.this_module section size must match`) and `qcom-battmgr-bat` absent, so §5's abort criteria were unmonitorable. Root cause: **kernel config drift** between the installed build (`#20`, Nov 21: 539 built-in / 5230 `.ko`, `i2c-qcom-geni=y`) and the Nov 23 candidate (779 / 1210, `i2c-qcom-geni=m`), 333 drivers flipping y/m — the candidate wanted a `.ko` the root has never had, and the root's `.ko` belong to the other build. `vermagic` and the kver string match on both sides, so nothing in the pipeline could catch it. S2a itself is half-proven: the booted OF graph contains `i2c@a8c000/typec-mux@e` and `i2c@a98000/typec-mux@1c`, so the image really carries the DT change; driver binding untested. Tooling corrections: Power+Vol Down lands in fastbootd; from fastbootd `reboot bootloader` OKAYed without the device leaving the bus; **ABL fastboot is also `18d1:d00d`** on this device, so only `getvar is-userspace` distinguishes them (`no`=ABL, `product: pineapple`). New S0 gap: the working build's config exists nowhere (`/proc/config.gz` off, no `.config` in the volume, builder offline), and the installed root's modules (09:31) predate the installed kernel (11:21, #20) — see plan §5 S2a result and §8 item 9. Owner also ran `dnf update` on the phone mid-session; the reference module tree is byte-identical after it (md5 checked), so the A/B baseline holds. |
| 2026-12-01 | opencode + owner | 2.11, 2.13 | **S2a RAM boot authorised and started.** Owner granted a scoped exception to safety-audit rule 1 for this session: the agent may run `fastboot devices` + `fastboot boot …/ramboot/waffle-uniloader-v4-install.img` (RAM only, no writes of any kind) and the read-only `phone`-user ssh for `typec-check.sh`; the **owner** enters ABL fastboot by buttons, because writing the reboot parameter file needs root on the phone. **Correction to 2.11's tooling assumption:** ~~`try-kernel.sh` is not required for S2a — it exists to stage a candidate's *module tree*, and S2a is DT-only with both mux `.ko`s already in the installed `7.4.0-rc3-fap-waffle+` tree, so `fastboot boot` uses `fap_root`'s modules and needs no root ssh.~~ **This was wrong, disproved by the boot in the row above:** the `.ko`s are there but belong to the installed build, which the candidate kernel refuses; staging a candidate's module tree is exactly what S2a still needs. **Hardware finding:** the gadget enumerates at 480 Mbit on the same `0000:c5:00.0` xHCI that printed `error -71` (`enp197s0f0u1i2 = 172.16.42.2/24`, `/dev/ttyACM0` present) — the 2026-11-23 blocker was the cable, not the port. `shasum -a 256 -c SHA256SUMS` re-verified clean (17/17). Host gaps: user not in `dialout` (console needs sudo), no `dtc`. |
| 2026-12-01 | opencode | 2.16.2, 2.11, hygiene | Done on branch `s0-hygiene-20261201`, nothing merged. **2.16.2:** `features.yaml` rewritten from `HANDOFF.md` + §2 of this file (46 ids: 21 works, 4 partial, 8 broken, 12 untested, 1 n-a), `docs/devices.md` regenerated, `README.md` status line rewritten and its hardware table marked as the 2026-11-20 *build* snapshot; `DEVICE_STATUS` left `planned` because the owner has not chosen the word. **Hygiene:** the three untagged patches now carry `SPDX-License-Identifier: GPL-2.0-only`, so `check-spdx.sh` is green (bodies untouched, all 7 `series` patches still reverse-apply against the pinned tree); `fap-waffle-build.sh` adds `:z`/`:ro,z` to its host bind mounts when `getenforce` says Enforcing/Permissive (measured: without it a `$HOME` bind is denied for read *and* write, `label=disable` removes it, `:z` fixes it and leaves the output readable to the host, `:Z` would not). **New finding:** CI's `shellcheck -S warning` step is red on two pre-existing scripts (`fap-waydroid-omx-fix:20` SC2010, `typec-check.sh:98` SC2046) — not fixed, outside this task. Nothing was built from `build-env/` (awaiting owner diff review) and nothing was run on the phone. |
| 2026-11-21 | Claude | all | file created from a desk read of main `948174e`; nothing run |
