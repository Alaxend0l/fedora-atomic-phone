# SPDX-License-Identifier: AGPL-3.0-or-later
# FULL live vendor DT tree, slot a (2026-12-12) — capture + GitHub-safety split

Next-steps 3a executed (procedure: `README.md` in this dir; gate was the
verified c1 `/home` restore, `f45c0f0`). Read-only `adb` on slot a after
the owner rebooted into LineageOS; `adb -s 74f53f80 root` (userspace
adbd restart; a stale `192.168.10.106:5555 offline` wireless endpoint
made plain `adb` commands ambiguous — always pin `-s 74f53f80`).

## Capture

- `find /sys/firmware/devicetree/base`: 27,491 files / 5,034 dirs.
- `adb exec-out "tar -cf - /sys/firmware/devicetree/base 2>/dev/null"`:
  **trap hit** — the remote tar's stderr note "removing leading '/'
  from member names" corrupts the stream into a 30-byte text header
  (`tar: This does not look like a tar archive`) unless stderr is
  redirected INSIDE the quoted remote command. First attempt wasted.
- Raw archive: 39,034,919 B, 32,525 entries,
  sha256 `dc0806814b6e046fe006e9c9659d1ec666d2ecae7ef36ee02413d2a99ea3a750`.
  **Kept OFF the repo** (39 MB blob) at
  `~/Develop/fap-backups/20261212-phone-dt-full/vendor-dt-full.tar` —
  this sha pins it.
- Decompile: `dtc -I fs -O dts` → 37,560 lines (upstream
  `~/Develop/tools/dtc` 1.8.1).

## Why the repo copy is sanitized

`/chosen/bootargs` carries the unit identifier
`oplusboot.serialno=74f53f80` (the same value as the adb serial), plus
per-unit extras (`oplus.avbkeysha256=7590c9e1…`, `msm_drm.dsi_display0=
…PanelID-0x003E9601…`, `oplusboot.sku=31`, `verifiedbootstate=orange`).
A full-tree dump is otherwise public-style SoC wiring, but pushing the
serial to GitHub is a needless identifier leak (repo history is hard
to retract). Scan for worse: no `local-bd-address`/`mac-address`
properties anywhere in the tree (0 hits).

Sanitization + repo artifact:

- `sed`-equivalent on the extracted fs file `chosen/bootargs` (chmod
  `u+w` first — the dump preserves the original restrictive modes,
  which caused a silent `PermissionError` on the first attempt, a
  near-miss "sanitized" tar that still contained the serial; verify
  the grep count is 0 BEFORE re-taring).
- Sanitized `vendor-dt-full-slotA-sanitized.tar.gz` (816 KB):
  sha256 `69c029d99c8d32dbaa09745206be5a2501cb33a913689acddcca23817f89234a`
  — `oplusboot.serialno=<redacted>`, NUL terminator intact, re-parses
  with `dtc -I fs` (bootargs shows `<redacted>`). THIS is the file
  committed here.
- The earlier `20261212-vendor-dt-slotA.tar.gz` (`40c40614`) was
  re-checked clean: it contains only `soc/*` subtrees (no `/chosen`),
  no serial string — safe to keep in git.

## First-pass family inventory (mining substrate)

Top-level of the live tree is 10 containers (`/`, aliases, chosen,
cpus, ddr-regions, hypervisor, idle-states, memory, reserved-memory,
soc); the real surface is `/soc`: **585 vendor children vs 85 in our
`fap.dtb`** — 584 vendor-only names (our root `soc@0` label difference
also caught: `dtc -I dtb` emits `soc@0`, the live fs tree `soc`).
Highlight families relevant to open work (names verbatim):

- Audio (TFA9874 work): `wsa_core_clk`, `wsa_core_tx_clk`,
  `wsa2_core_clk`, `wsa2_core_tx_clk`, `wsa_spkr_en1_pinctrl`,
  `wsa_spkr_en2_pinctrl`, `spf_core_platform`, `audio_pkt_core_platform`,
  `lpass_audio_hw_vote`, `funnel_modem_q6`, `audio_etm0`,
  `oplus,audio-drv`, `usb_audio_qmi_dev`.
- Sensors (start-reset bug): `oplus_sensor`, `qmi_sensor`,
  `ssc_interactive`, `sensor_fb`, `lpass_ssc_sdc`.
- Alert slider / misc: `fingerprint_dev`, `qupv3_0`/`qupv3_1`/`qupv3_2`
  (+ `qupv3_0_i2c_hub`) — GENI SE banks for IR-blaster/hall hunting.
- Camera C6 follow-ups: `qcom,camera-flash1/2/3` (already covered by
  the partial dump), `regulator-ocp-notifier`.
- Modem/VoLTE adjacents: `adsp_loader/notify/pas/sleepmon`,
  `smp2p-adsp`, `mss_q6_cti`, `turing_q6_cti`, `ipcc_self_ping_adsp`.

Per-property mining (TDM cells, IMU i2c/IRQ, rpmh ids) proceeds
against the sanitized tree in this dir; the raw tar remains available
for anything the redaction touched (only one bootargs token was
altered).

## Addendum (2026-12-12): the accelerometer is a QMI/ADSP service, not a bare device

Asked "what do auto-rotating photos need?" — answer from ground truth:

- **No bmi/bma/icm/lsm/adis node exists anywhere in the tree.** The
  I3C masters (`i3c0-4` on `qupv3_1@ac0000` / `qupv3_2@8c0000`, SE0/4/8/10/11)
  carry only camera children (the `reg = <0x20>` slave is
  `qcom,cam-sensor3` again). The physical accel/gyro/mag live behind
  the **ADSP-side SSC**, and the apps CPU reaches them only through
  the QMI service node `qmi_sensor: qmi-ts-sensors` (`compatible =
  "qcom,qmi-sensors"`, `#thermal-sensor-cells = <1>`, per-instance
  `qcom,instance-id` + `qcom,qmi-sensor-names` tables).
- That is the **same QRTR stack already proven on this phone for the
  modem** (ModemManager starts at boot), so the sensor bring-up is a
  userspace+driver QMI client question, NOT a missing i2c-address DT
  cell. Consequence for the "starting them reset the phone" bug: the
  suspect surface is ADSP SSR/power-collapse interaction on the QMI
  handle, and our kernel likely just lacks `qcom,qmi-sensors` binding
  (vendor tree carries it; our 85-children /soc has none).
- Adjacent nodes pinned for later: `oplus_sensor` (`oplus,sensor-devinfo`,
  `mag_fusion` virtual sensor-type 6), `sensor_fb` (`oplus,sensor-feedback`
  smem-id 0x260 master-id 3), `fingerprint_dev` (two instances),
  `ssc_interactive`.
- Front camera bonus: the live front stack `qcom,cam-sensor3` carries
  `eeprom-src = <0x79b>` → `qcom,eeprom3` (`reg = <0x54>`, same rails/
  MCLK as the sensor) — our dtsi already binds `eeprom@54` to at24,
  so the front EEPROM cell is confirmed matched, and front
  `sensor-position-roll = <0x10e>` (270°) supplements the rear
  0xb4/0x5a set.

Auto-rotating photos therefore need BOTH workstreams: the camera
graph (C5 rear done, C4 front pending 0064) for the frames + static
`sensor-position-yaw/roll` (already captured), AND a live orientation
source — which on this SoC means the `qcom,qmi-sensors` ADSP client,
not a new i2c driver.
