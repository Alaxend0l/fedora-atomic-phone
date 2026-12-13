# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0078 (2026-12-13, static) - vendor-DT timing/clock mining
# off the archived full devicetree dump (no phone action): the
# off-register-axis step named by the 0076 closure.

== Source ==============================================================
~/Develop/fap-backups/20261212-phone-dt-full/vendor-dt-full.tar
(raw dc080681..., kept off-repo per 20261212-vendor-dt-full-slotA.md),
extracted to /tmp/opencode/vdt/sys/firmware/devicetree/base and read
with od/python struct decoding. Slot A vendor tree, 32,525 entries.

== Front-path nodes located ==============================================
Sensor: soc/qupv3_2_geni_se@8c0000/i2c@884000/qcom,cam-sensor3
  (front imx615; note the tar entry name renders under find but not
  ls - plain path, verified via find -print0/od)
CSIPHY: soc/qcom,csiphy4@acec000 (cell-index 4, reg-cam-base 0x0ec000)
CSID:   soc/qcom,csid-lite1@accf000 (cell-index 4, reg-cam-base
  0x0d0000 - the vendor's CSID numbering matches our CSID4)
(The tree has NO node containing the string 'imx615' - the vendor
names sensors qcom,cam-sensorN under cci/i2c parents.)

== Timing-property mining result (candidate closed) =======================
The vendor sensor node's FULL property list:
  aon-camera-id cam_clk-supply cam_vana-supply cam_vdig-supply
  cam_vio-supply cell-index clock-cntl-level clock-names clock-rates
  clocks compatible csiphy-sd-index eeprom-src gpio-no-mux
  gpio-req-tbl-{flags,label,num} gpio-reset gpios name pinctrl-0/1
  pinctrl-names reg regulator-names rgltr-cntrl-support
  rgltr-{load,max,min}-voltage sensor-position-{pitch,roll,yaw}
  status
- ZERO C-PHY/D-PHY timing properties: no cphy-settle, no lp/exit/
  take/bridge timings, no qcom,csi-clocking on the sensor OR on
  qcom,csiphy4@acec000 (property list: cell-index clock-cntl-level
  clock-names clock-rates clocks csi-vdd-0p9-supply
  csi-vdd-1p2-supply gdscr-supply interrupt-names interrupts name
  phandle reg reg-cam-base reg-names rgltr-* shared-clks
  src-clock-name status).
=> The 'unmodeled vendor DT lp/exit timing cells' hypothesis is
   CLOSED NEGATIVE statically: the vendor kernel gets its C-PHY
   timing exactly where we do - compiled band constants in the
   driver (0x35-style) - not from DT.

== Named clock-rate divergences (new A/B candidates) ======================
Decoded vendor cells (big-endian, u32 unless noted):
- qcom,cam-sensor3: reg=0x20 (vendor CCI address; ours binds 0x10
  and identifies fine), csiphy-sd-index=4, clock-rates=0x0124f800
  = 19200000 (matches inclk=19200000), gpio-reset=1,
  sensor-position-yaw=0xb4 roll=0x10e (rear main is 0xb4/0x5a).
- qcom,csiphy4@acec000 clock-names [cphy_rx_clk_src csiphy4_clk
  csi4phytimer_clk_src csi4phytimer_clk] clock-rates [400 MHz,
  400 MHz, **480 MHz** (0x1c9c3800), 400 MHz] (64-bit cells).
  OURS: 'CSIPHY4 enable settle: timer_clk=400000000' (runs 49-53)
  - the upstream table selection picks the first entry above
  min_rate=link_freq/14+margin=60 MHz+, i.e. 400 MHz.
  DIVERGENCE: vendor drives the CSIPHY *timer* clock src to
  480 MHz. The timer tick period scales every hardware-timed
  C-PHY window measured in ticks (settle 0x35 = 53 ticks:
  53*2.083 ns = 110 ns at 480 MHz vs 53*2.5 ns = 132.5 ns at
  400 MHz) - the one physical-layer timing input that is NOT a
  register cell and survives the exhausted readback axis.
- qcom,csid-lite1@accf000 clock-names [ife_lite_ahb
  ife_lite_csid_clk_src ife_lite_csid_clk ife_lite_cphy_rx_clk
  ife_lite_clk cam_cc_cpas_ife_lite_clk] all phandles under camcc
  (0x3b: ids 0x50/0x55/0x54/0x53/0x51/0x18); clock-rates lead
  400 MHz then 480 MHz (0x1c9c3800) entries.

== Verdict / next A/B ======================================================
Static (no phone action): DT timing-property hypothesis CLOSED
NEGATIVE; the sharp new single-variable candidate is the CSIPHY4
timer clock rate 400 MHz -> 480 MHz. Since the upstream driver
computes csiphy->timer_clk_rate in code (camss-csiphy.c :190-192
clk_round_rate + clk_set_rate from the DT-parsed table), a ko-only
override for csiphy->id == 4 is A/B-able without touching the
DTB - landed as patch 0079.
