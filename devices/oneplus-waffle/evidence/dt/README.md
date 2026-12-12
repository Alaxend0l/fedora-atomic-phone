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
   `adb exec-out "tar -cf - /sys/firmware/devicetree/base/soc/<node>" > soc-<node>.tar`
   (nested paths get `/`→`_` in the filename). A whole-subsystem pass
   costs ~30 archives, a few KB to a few MB each.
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

## Queued: the FULL-tree dump (do after the /home restore is verified)

One `adb exec-out "tar -cf - /sys/firmware/devicetree/base"` of the
WHOLE live tree (a few MB compressed) enumerates every downstream
family at once — audio (`qcom,wsa*`/`qcom,audio-codec*`/q6 for the
TFA9874 TDMERR + 2x32-bit reset work), sensors (`qcom,ssc*` + IMU
children for the sensor-start resets), alert slider (MXM1120 hall),
VoLTE (`qcom,q6-voice`, QMI/GLINK cells), IR blaster (GENI SE),
rpmh regulator phandles (LDO ids behind `0x3b3`-style refs) and the
complete `pinctrl@f000000` state bank. Sequence agreed 2026-12-12:
**after** the c1 split's `/home` restore is verified (file-count
check against the manifest), on the next slot-a boot — same
read-only rules, gzip + sha-pin into this directory like 40c40614.
