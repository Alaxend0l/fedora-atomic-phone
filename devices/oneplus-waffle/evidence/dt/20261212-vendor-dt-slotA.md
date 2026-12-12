# SPDX-License-Identifier: AGPL-3.0-or-later
# Live vendor devicetree dump from slot a (2026-12-12, run 41 follow-up)

Archive: `20261212-vendor-dt-slotA.tar.gz` (sha256 below), 37 `tar`
subtrees of `/sys/firmware/devicetree/base/soc/...` captured READ-ONLY
via `adb exec-out tar` (required the owner enabling LineageOS
"Root access → Apps and ADB" for `adb root`) while slot a booted
20261212-after-factory-reset, build `ro.build.date Thu Jun 25
06:15:37 UTC 2026` = 20260625. This is the vendor's compiled DTB as
the running kernel sees it - the ground truth for the cell-by-cell
diff against our `devices/oneplus-waffle/dts/` transcriptions.

Contents (soc-*.tar): qcom,cam-sensor0..3 (under cci0@ac15000,
cci1@ac16000, qupv3_2_geni_se@8c0000/i2c@884000), qcom,cci0/cci1,
qcom,csiphy0..5 (@ace4000..@acee000), qcom,csid0/1/2 (@acb7000/
acb9000/acbb000), qcom,csid-lite0/1 (@acca000/@accf000),
qcom,camera-flash1..3, qcom,cam-isp/icp/cpas/sync/req-mgr/res-mgr/
cdm-intf/cre/smmu/i3c-id-table, pinctrl@f000000 (all cam_sensor_*
states), clock-controller@ade0000 (cam_cc), i2c@884000 bus node.

Verification: `dtc -I fs -O dts` parses the extracted tree (warnings
only from missing parent context) and decodes real property values,
proving the archives are usable, not empty.

## Front imx615 (`qcom,cam-sensor3`) decoded cells

| cell | vendor live value | our stack |
|---|---|---|
| I2C bus | `qcom,qupv3_2_geni_se@8c0000/i2c@884000` | `i2c9` (same GENI SE, base-DT label) |
| I2C addr | `reg = <0x20>` (8-bit; = 7-bit 0x10) | 0x10 ✓ |
| PHY index | `csiphy-sd-index = <0x04>` → CSIPHY4@acec000 | `csiphy4` ✓ |
| MCLK | `clock-rates = <0x124f800>` = **19.2 MHz** (`CAMIF_MCLK4`) | to diff |
| GPIOs | `gpios = <&tlmm 0x68 0 &tlmm 0x07 0>` = **104 + 7**, labels `CAM_RESET4`/`CAMIF_MCLK4` | to diff (base-DT reset GPIO) |
| Rails | `cam_vana/cam_vdig/cam_vio`, min=max `0x2ab980/0x10c8e0/0x1b7740` = **2.8/1.1/1.8 V** fixed | avdd/dvdd/dovdd - to diff volts |
| Slot | `cell-index = <0x03>` (HAL `slot:3`) | n/a |
| pinctrl | `pinctrl-0 = <0x797 0x798>` (`cam_sensor_*` states under pinctrl@f000000) | to diff |
| EEPROM | `eeprom-src = <0x79b>` | `eeprom@54` at24 |

## Structural surprise (flagged, not yet analyzed)

The live vendor DT enumerates **csid0, csid1, csid2, csid-lite0,
csid-lite1 ONLY - there is no `qcom,csid3/4/5` node anywhere in
`soc/`** (alphabetically it would list after `qcom,csid2`). Our
mainline-fork pipeline drives **CSID4** for the front
(`csid_res_sm8650` static resource table, camss.c :3426, register
base derived by mainline, not from any vendor DT node). Run 40 read
`top=0x00000001` (RESET_DONE) from CSID4 - the block ACKNOWLEDGED,
so it is not an absent-block bus float - but the vendor routing the
front PHY4 to one of csid0-2/lite0/1 (which one: `qcom,cam-isp`/
`res-mgr` phandles in this dump answer that) is a NEW candidate
axis: mainline's SM8650 CSID instance map vs the vendor's actual
PHY-to-CSID wiring. Next analysis (offline, no phone risk): decompile
all csid*/csiphy* + cam-isp nodes and map PHY->CSID, then diff vs
`csid_res_sm8650`.

sha256sum:

```
40c406142c3c361f90fa6fba2c2ad2525ee69a3ed3012c6be6491c5ccda89992  20261212-vendor-dt-slotA.tar.gz
```
