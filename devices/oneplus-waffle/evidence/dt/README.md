<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
# Live vendor devicetree dumps (read-only `adb` capture procedure)

Reusable technique proven 2026-12-12 (`20261212-vendor-dt-slotA.tar.gz`,
sha256 `40c40614…`): the running LineageOS kernel exposes its compiled
DTB as a filesystem at `/sys/firmware/devicetree/base/`, so the
vendor's ground-truth cells (regulator phandles, clock parents,
GPIO/pinctrl states, per-rail loads, unit-address quirks) can be
read WITHOUT touching the vendor kernel source or flashing anything.

## Procedure (all read-only; owner boots slot a)

1. `adb devices` shows `74f53f80`; if `/sys/firmware/devicetree/base/`
   answers `Permission denied`, the owner enables LineageOS
   **Settings → System → Developer options → Root access → Apps and
   ADB**, then `adb root` + `adb wait-for-device` (restarting adbd is
   a userspace restart, not a reboot).
2. Archive subtrees verbatim:
   `adb exec-out "tar -cf - /sys/firmware/devicetree/base/soc/<node> 2>/dev/null" > soc-<node>.tar`
   (nested paths get `/`→`_` in the filename). **The `2>/dev/null`
   inside the quotes is required** — tar's stderr note "removing
   leading '/' from member names" otherwise prepends 30 bytes of text
   to the stream and the tar is garbage (`This does not look like a
   tar archive`, hit 2026-12-12 on the full-tree capture). Also pin
   `-s <serial>`: a stale wireless-debugging endpoint makes bare
   `adb` fail with "more than one device/emulator".
3. `sha256sum` the packed `tar.gz`, store it in git alongside the
   analysis `.md` (this dir), and verify the archives parse:
   `dtc -I fs -O dts <extracted>/sys/firmware/devicetree/base`
   (warnings about missing parent context are expected on partial
   trees; real property output proves the capture is usable).
4. Analysis pipeline: decompile both sides (`dtc -I fs -O dts` for
   the live tree, `dtc -I dtb -O dts` for our `fap-build/waffle-full/
   parts/*.dtb`), then `dtdiff a.dts b.dts` (upstream `dgibson/dtc`
   ≥1.8.1, built at `~/Develop/tools/dtc` — Fedora's packaged
   `device-tree-compiler` 1.8.1 predates `dtdiff`) for a normalized
   unified diff. Decode hex cells against the pinned `waffle-voice`
   tree's dt-bindings headers (e.g. `qcom,sm8650-camcc.h`: 0x2c=52
   `CAM_CC_CSID_CSIPHY_RX_CLK`, 0x53=83 `CAM_CC_IFE_LITE_CPHY_RX_CLK`).

## Results so far (this directory)

- `20261212-vendor-dt-slotA.md` — camera: five physical CSIDs,
  our CSID4 = the vendor's real `csid-lite1` (0xacd0000/IRQ 376),
  full-CSID rx-clock-family candidate; `bus-type = <1>` = C-PHY
  cross-check.
- `20261212-vendor-dt-rear-features.md` — rear quality/behavior
  inventory: actuator/eeprom/flash nodes, orientation metadata,
  per-rail loads (plan §5 C6).
- `20261212-vendor-dt-full-slotA.md` + `vendor-dt-full-slotA-sanitized.tar.gz`
  (sha `69c029d9…`) — the FULL tree (32,525 entries): first-pass
  family inventory (585 vendor `/soc` children vs our 85), audio
  `wsa*`/spf, sensors `oplus_sensor`/`qmi_sensor`/`ssc_interactive`,
  `fingerprint_dev`, `qupv3_*` banks.

## GitHub-safety rule for dumps

The live `/chosen/bootargs` carries the unit serial
(`oplusboot.serialno=…`) — an identifier that should not ride in
public repo history. Policy proven on the full dump: keep the RAW tar
off git (sha-pinned in the note, stored under
`~/Develop/fap-backups/20261212-phone-dt-full/`), commit a sanitized
copy with `oplusboot.serialno=<redacted>` (chmod `u+w` the extracted
`chosen/bootargs` first — the dump preserves restrictive modes and
the write can silently fail; verify `grep -c` is 0 before re-taring).
The 2026-12-12 partial `soc/*`-only tarball was re-checked clean (no
`/chosen`). Scan for worse leaks (`local-bd-address`/`mac-address`)
before each commit.

## Full-tree dump status

**DONE 2026-12-12** (`20261212-vendor-dt-full-slotA.md`): the
next-steps 3a capture ran on the first slot-a boot after the c1
restore gate; raw `dc080681…` off-repo, sanitized `69c029d9…` in git.
Per-property mining (TDM cells, IMU i2c/IRQ, rpmh ids) proceeds
against the sanitized tree.
