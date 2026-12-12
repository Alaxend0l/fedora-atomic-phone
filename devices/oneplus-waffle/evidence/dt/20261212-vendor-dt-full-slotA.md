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

Per-property mining (exact cells: rpmh regulator ids, TDM format
cells, IMU i2c addr/IRQ) proceeds against the sanitized tree in this
dir; the raw tar remains available for anything the redaction touched
(only one bootargs token was altered).
