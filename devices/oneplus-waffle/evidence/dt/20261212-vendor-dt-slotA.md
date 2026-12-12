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

## CSIPHY4 -> CSID routing analysis (offline, from the decompiled trees)

Decoded `qcom,csiphy4@acec000` (downstream standalone node):
`src-clock-name = "cphy_rx_clk_src"`, `clocks = <0x3b 0x1e 0x3b
0x39 0x3b 0x2b 0x3b 0x2a>` (`cphy_rx_clk_src`, `csiphy4_clk`,
`csi4phytimer_clk_src/_clk`), `cell-index = <0x04>`, IRQ 0x7a(122),
`csi-vdd-1p2/0p9` fixed 1.2 V / 0.875-0.902 V. Confirms the front
link is C-PHY at 400 MHz rx-clock level tables.

Decoded `qcom,csid0/1/2` (FULL blocks): `reg = <0xacb8000 0xd00
0xacb6000 0x1000>` (node unit-addresses name acb7000/9000/bb000 - a
downstream quirk: reg-names[0] `csid_wrapper` = acb6000 equals
every node's second reg pair, the unit-addresses are +0x1000 off),
`clocks = <0x3b 0x33 0x3b 0x32 0x3b 0x34>` = `csid_clk_src`,
`csid_clk`, **`csiphy_rx_clk` = CAMCC index 0x34**.

Decoded `qcom,csid-lite0/1`: `reg = <0xaccb000 0xa00>` /
`<0xacd0000 0xa00>`, clocks `ife_lite_cphy_rx_clk` = **CAMCC index
0x54** (a DIFFERENT rx-clock parent than the full blocks' 0x34).

### New top candidate (grounded by clock parents + rear control)

CSIPHY4's `csiphy4_clk` = CAMCC **0x39**, which is exactly the
`csiphy4` entry of OUR `isp@acb6000` clock-names list
(`... "csiphy3", "csiphy3_timer", "csiphy4"(0x39), "csiphy4_timer"
(0x3a), "csiphy5", ...` = dt-bindings order) - the same CAMCC
domain family the FULL csid0-2 `csiphy_rx_clk` (0x34) belongs to,
while the lite blocks' `ife_lite_cphy_rx_clk` (0x54) is a separate
`ife_lite` domain. Interpretation (single-variable A/B pending):
the SM8650 CSIPHY4 stream digit feeds the FULL csid0/1/2 blocks,
and mainline `csid_res_sm8650` index 4 -> `csid_lite1` (0xacd0000)
is the WRONG instance for the front path after all - not because
the base is phantom (it matches the vendor lite1 byte-for-byte),
but because the PHY's digit may never route there. This fits the
entire run-40 signature: CSID4 `top=0x00000001` RESET_DONE (lite1
is a real idle block, it acknowledges) with ZERO RX/BUF_DONE/RDIN
irqs, while the rear ov64b PASSed on mainline CSID0 (full block,
0xacb8000) - a full-block control that works. It also fits the
absence of any standalone `qcom,csid3/csid4` downstream node:
the vendor simply has no `csid4` hardware instance in the CamX
name table sense; mainline's numbering invented it as lite1.

NOT yet proven - the definitive check is instrumenting the FULL
CSID2 block (0xacbc000 wrapper-adjacent, mainline reg-names index
2... i.e. read `top`/irq counters of csid0/1/2 during a front
stream attempt) in one A/B ko (0064-style ladder extended to all
five instances). If CSID2 shows packet irqs while CSID4/lite1
stays silent, the fix is rerouting the front pipeline to the
full CSID (mainline res-table index choice), not another PHY/CSID
register value.

Side data: vendor `qcom,cam-sensor3` `csiphy-sd-index = <0x04>`,
`cell-index = <0x03>`, eeprom `reg = <0x54>`. bus-type cross-check:
`include/media/v4l2-fwnode.h` enum confirms
`V4L2_FWNODE_BUS_TYPE_CSI2_CPHY = 1`, matching our 0061 v2
`bus-type = <1>` on `&imx615_ep` (dtsi :119 comment correct; the
:6 "rear endpoints bus-type = <1> (CSI2 D-PHY)" comment is a
stale mislabel - <1> is CPHY in the fwnode enum, and the vendor's
CSIPHY4 `src-clock-name = "cphy_rx_clk_src"` corroborates C-PHY
on both PHYs; run 40's `cphy=1` matches). No bus-type mismatch -
this stays closed, keeping the CSID-instance question above as
the live candidate.

sha256sum:

```
40c406142c3c361f90fa6fba2c2ad2525ee69a3ed3012c6be6491c5ccda89992  20261212-vendor-dt-slotA.tar.gz
```
