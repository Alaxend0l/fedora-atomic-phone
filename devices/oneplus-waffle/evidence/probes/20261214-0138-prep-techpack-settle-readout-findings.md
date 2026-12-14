# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0138 PREP (2026-12-14): TECHPACK SETTLE READOUT
# (offline, no phone run) - how to get "what settle value
# does the vendor techpack actually program", answering the
# open sub-question pinned by 0137 (`534d9e2`). Three
# routes were evaluated; route 1 (static table) is
# ALREADY DECISIVE from the pinned 6.1 techpack tree:
# `csiphy_2ph_v2_3_0_reg[]` - the exact array the techpack
# selects for SM8650 2-phase non-combo D-PHY
# (`cam_csiphy_core.c:1545` "2PHASE Non combo mode reg
# array selected", the 0134 write point) - rows
# :99 {0x0E08, 0x19}, :111 {0x0008, 0x19}, :123 {0x0408,
# 0x19}, :135 {0x0808, 0x19}, :147 {0x0C08, 0x19}, all
# flagged `CSIPHY_SETTLE_CNT_LOWER_BYTE`. Vendor static
# default = **0x19**, agreeing with mainline's
# hardware-tested `lane_regs_sm8650[]` 0x19 - two
# independent source-named numbers. The fork's computed
# 0x31 (in D-PHY spec at 400 MHz) is the only value ever
# written by US. Value A/B candidate: 0x19 into the 5
# live settle cells (single value variable).

== Route 1: static techpack table (DONE, decisive) =========
`cam_csiphy_2_3_0_hwreg.h` (lineage-22.2 techpack
d87faa4443, pinned offline by 0135):
- `csiphy_2ph_v2_3_0_reg[]` array start :61; settle rows
  :99/:111/:123/:135/:147 = 0x0E08/0x0008/0x0408/0x0808/
  0x0C08 with reg_data **0x19** and type
  CSIPHY_SETTLE_CNT_LOWER_BYTE (the second copy at
  :205-:257 is `csiphy_2ph_v2_3_0_combo_mode_reg[]`
  :167, also 0x19).
- Selection point: `cam_csiphy_core.c`
  `cam_csiphy_config_dev` :1462, non-combo D-PHY branch
  :1541-1546 selects `csiphy_reg = ...csiphy_2ph_reg` ->
  this exact table; the :1570-1581 switch writes
  `CSIPHY_DEFAULT_PARAMS` cells verbatim and
  `CSIPHY_SETTLE_CNT_LOWER_BYTE` cells with the dynamic
  `settle_cnt` (route 2) - the static 0x19 is the table's
  own value.
- Cross-source: upstream mainline
  `lane_regs_sm8650[]` (Zapolskiy v3, Tested-by
  SM8650-QRD) also names 0x19 for the same 5 cells
  (0135 pinning). Agreement of two independent sources.

== Route 2: dynamic override (needs vendor HAL, N/A here) ==
The techpack recomputes at `cam_csiphy_core.c:1563-1565`:
`intermediate_var = csiphy_info[index].settle_time;
do_div(intermediate_var, 200000000); settle_cnt = ...`
then :1577 `cam_io_w_mb(settle_cnt & 0xFF, ...)` - the
`settle_time` arrives from USERSPACE vendor camx HAL via
CAM_SENSOR_INIT payloads (`cam_cmd_csiphy_info
(.v2).settle_time`, :829-830/:868-869/:1721-1722; zeroed
at :274 and `cam_csiphy_dev.c:592`) and is echoed in the
init log `lane_cnt/lane_assign/lane_enable/settle time/
datarate` (:938-943, CAM_DBG(CAM_CSIPHY)). On the phone's
slot-a 6.1 Fedora stack NOTHING issues CAM_SENSOR_INIT
(no camx Android userspace - 0118 showed slot a merely
loads `camera.ko 83f36d51`), so a devmem-style live read
on slot a would show the reset default, not a vendor
programmed value: route 2 is NOT obtainable from the two
offline mirrors (no `sm8650-camera.dtsi` in either tree -
`find -name '*camera*.dts*'` empty) nor from Fedora
slot-a runtime. Route 3 (stock OxygenOS camx logcat)
would need an owner-partition boot - heavy, unnecessary
given route 1.

== Consequence for the A/B ladder (updated ranking) =======
1. **0138 = settle VALUE A/B: static 0x19 (vendor table
   + mainline-tested) written to the 5 live settle cells
   0x0E08/0x0008/0x0408/0x0808/0x0C08** in place of the
   fork's computed 0x31 - single VALUE variable (offsets,
   write point and latch behavior already proven by
   0136/0137); if rx/buf_done/raw move, the fork's
   formula (0112 400 MHz assumption) is the bug; if not,
   the whole settle dimension (offsets AND both
   source-named values) is closed.
2. 0139+ = remaining upstream-TESTED 0x0E00-block cells
   (0x0E00=0x80 0x0E0C=0xFF 0x0E14=0x60 0x0E38=0x1F...,
   non-default-first per 0133 lesson); family-A 0x00-class
   queued; 0131b recorded.
(0137 PREP ranking said 0x0E00-block next; this readout
inserts the cheaper value-A/B because both candidate
values are source-named, no extrapolation.)

== State ===================================================
No phone run, no ko/series change: live qcom-camss
`06f8dbaf` (0137), imx615 `7e9c998c`, ov64b `e82325d0`,
series `65ebebe2` = 86 entries, revert chain head
`qcom-camss-0136-live c6ed4d96`. Sources: 6.1 techpack
`cam_csiphy_2_3_0_hwreg.h` + `cam_csiphy_core.c`
(offline, pinned), mainline SM8650 v3 (0135).
