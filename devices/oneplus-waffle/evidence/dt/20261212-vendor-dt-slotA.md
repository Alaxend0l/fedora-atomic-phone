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

## Structural finding - "wrong CSID instance?" answered (resolved offline)

The live vendor DT enumerates **csid0@acb7000, csid1@acb9000,
csid2@acbb000, csid-lite0@accb000, csid-lite1@acd0000 ONLY - five
physical CSID blocks, no `qcom,csid3/4/5` node in `soc/`** (full
`ls` + `dtc -I fs -O dts` recount: 5x `compatible = "qcom,csid*"`).
The `csid3`/`csid4` strings in `qcom,cam-cpas` `client-names` are a
static downstream name table with no matching DT node.

Our compiled `isp@acb6000` (`qcom,sm8650-camss`) node's `reg-names`
order (decompiled from `fap-build/waffle-full/parts/
sm8650-oneplus-waffle-fap.dtb`) is:
`csid_wrapper(acb6000), csid0(acb8000), csid1(acba000),
csid2(acbc000), csid_lite0(accb000), csid_lite1(acd0000)` -
mainline `csid_res_sm8650` resolves index 4 = `csid_lite1` =
**0xacd0000, IRQ 0x178=376**, byte-identical to the vendor's
physical `qcom,csid-lite1` node (`reg = <0xacd0000 0xa00>`,
`interrupts = <0 0x178 1>`). So CSID4 in our stack is NOT a
phantom instance: the register base matches a real vendor block
exactly, consistent with run 40's `top=0x00000001` RESET_DONE
answer (not a bus float).

Remaining sub-question (next analysis): which of the five physical
blocks the DOWNSTREAM CamX stack routes CSIPHY4 (`csiphy-sd-index
= <0x04>`) through at runtime - if the vendor streams the front
via `csid2@acbb000` (full) rather than `csid-lite1`, mainline's
gen3 full/lite interpretation of the same block (RDI config,
test-gen path) is the suspect axis. Analysis path: `dtdiff`
(decompiled vendor-slotA.dts vs fap.dts, 15131-line unified diff
built with upstream `dgibson/dtc` 1.8.1+ `dtdiff`, built at
`~/Develop/tools/dtc`) narrowed to csid*/csiphy*/cam-isp hunks.

sha256sum:

```
40c406142c3c361f90fa6fba2c2ad2525ee69a3ed3012c6be6491c5ccda89992  20261212-vendor-dt-slotA.tar.gz
```
