# SPDX-License-Identifier: AGPL-3.0-or-later
# Rear-camera quality/behavior features present in the vendor DT dump

Source: `20261212-vendor-dt-slotA.tar.gz` (sha256 40c40614...),
decompiled `vendor-slotA.dts` (upstream dtc 1.8.1, `dtc -I fs
-O dts`). Line numbers below refer to that decompiled file. This
note mines the DUMP for what the working rear path leaves on the
table - periphery and metadata our Fedora stack does not currently
consume - separate from the front-imx615 fault analysis
(`20261212-vendor-dt-slotA.md`).

## Module map (cell-index -> CCI bus -> PHY)

| downstream node | cell-index | bus | csiphy-sd-index | role |
|---|---|---|---|---|
| `qcom,cam-sensor0` (cci0@ac15000) | 0 | cci0 | 1 | rear main (ov64b) |
| `qcom,cam-sensor1` (cci0@ac15000) | 1 | cci0 | 2 | rear ultrawide |
| `qcom,cam-sensor2` (cci1@ac16000) | 2 | cci1 | 0 | rear tele |
| `qcom,cam-sensor3` (qupv3_2/i2c@884000) | 3 | GENI i2c | 4 | front imx615 |

Our Fedora build brings up ONE rear module; the vendor tree shows
the full three-module complement on two CCI controllers.

## Periphery we do not bind (quality/behavior gaps)

1. **Autofocus VCMs** - `qcom,actuator0/1/2` under cci0/cci1
   (`eeprom-src`/`actuator-src` cross-refs: phandles 0x762/0x763
   -> `soc/qcom,cci0@ac15000/qcom,eeprom0` :540 /
   `qcom,actuator0` :570; 0x76a/0x76b -> eeprom1 :632 /
   actuator1 :676; 0x77a/0x77b -> cci1 eeprom2 :362 /
   actuator2 :390). Rails `cam_vio` 1.8 V + `cam_vaf` 2.8-3.0 V
   (`rgltr-min/max-voltage = <0x1b7740 0x2dc6c0>` etc.). Our
   V4L2 graph has no actuator subdev -> no AF on the rear.
2. **Factory EEPROMs** - `qcom,eeprom0/1/2` per module (same
   phandle rows). Downstream loads module calibration (lens
   shading, AWB, white-level) at probe. Our front graph binds
   `eeprom@54` to at24 but nothing consumes the nvmem/calibration
   content -> color/shading accuracy delta vs the vendor HAL.
3. **LED flash/torch** - `qcom,camera-flash1/2/3` (e.g.
   `cell-index = <0x01>`, `flash-source = <0x5f6 0x5f7>`,
   `torch-source = <0x5fa 0x5fb>`, `switch-source = <0x600>`;
   sensors reference them via `led-flash-src = <0x765>/<0x76c>/
   <0x77c>`). The LED-class phandles live outside the archived
   subtrees (regulator/led nodes) - a follow-up dump of
   `soc/i2c@*` LED devices would resolve addresses. No flash
   subdev in our stack -> no torch/strobe, and no HDR-strobe
   behavior.
4. **Module orientation metadata** - `sensor-position-yaw =
   <0xb4>` (180 deg), `sensor-position-roll = <0x5a>` (90 deg),
   `sensor-position-pitch = <0x00>` on ALL four modules. This is
   the vendor's per-module mounting quaternian consumed by the
   HAL for orientation/metadata; our stack hardcodes rotation -
   transcription point for EXIF orientation correctness.
5. **Exact rail loads/ramps** - `rgltr-load-current` per rail
   (e.g. sensor0 `cam_vana` 0x493e0 = 300 mA, `cam_vdig`
   0x124f80 = 1.2 A, `cam_vio` 0x927c0 = 600 mA; actuator
   `cam_vaf` 0x493e0 = 300 mA) with min==max fixed volts
   (0x1b7740 = 1.8 V, 0x2ab980 = 2.8 V, 0x10c8e0 = 1.1 V,
   0x2dc6c0 = 3.0 V); `clock-cntl-level = "nominal"` +
   `clock-rates = <0x124f800>` (19.2 MHz MCLK) for every
   sensor/eeprom. Mirroring loads in our regulator constraints
   bounds brown-out behavior during simultaneous ramps (a
   stability/behavior axis, not just volts).
6. **Power domains + CPAS QoS** - our `isp@` node already
   transcribes `power-domains = <0x58 0x02/0x03/0x04/0x00>`
   (ife0/1/2/top GDSC) and `interconnects` (ahb, hf_mnoc); the
   vendor's `qcom,cam-cpas` node carries per-client bandwidth
   vectors (`camera-bus-nodes`, client-names incl. csid0-4/ife0-4)
   that drive DMA smoothness downstream. Mainline uses static
   clock rates instead - relevant to frame-drop behavior under
   load on the working rear path.

## Also confirmed in passing (front analysis corroboration)

- `pinctrl-0 = <0x797 0x798>` -> `cam_sensor_mclk4_active` :3418 +
  `cam_sensor_active_rst4` :3667; `pinctrl-1 = <0x799 0x79a>` ->
  `cam_sensor_mclk4_suspend` :1853 + `cam_sensor_suspend_rst4`
  :6518 - matches the `gpios = <&tlmm 0x68 0 &tlmm 0x07 0>`
  (104/7, CAM_RESET4/CAMIF_MCLK4) cells for imx615.
- Front eeprom: `eeprom-src = <0x79b>` ->
  `qupv3_2_geni_se@8c0000/i2c@884000/qcom,eeprom3` :7691 (same
  GENI bus as the sensor), vs rear eeproms on CCI - consistent
  with our `eeprom@54` on i2c9.

## Not in this dump (candidate follow-up capture)

Regulator node bodies (LDO ids behind phandles 0x3ae/0x3b3/0x161/
0xeb/0x3a/0x3a6) and the LED flash devices (0x5f6/0x5f7/0x5fa/
0x5fb/0x600) sit outside the archived subtrees. A second read-only
dump pass of `soc/regulators*` (rpmh) + `soc/i2c@*` LED nodes
would complete the picture - cheap while slot a stays up.
