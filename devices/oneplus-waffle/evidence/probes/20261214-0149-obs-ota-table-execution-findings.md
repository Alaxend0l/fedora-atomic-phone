# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0149 OBSERVATIONAL (2026-12-14): HOW the Oneplus 12
# OTA's camera driver EXECUTES the tables the 0148 OBS dump
# proved identical - vendor apply loops read from the
# proven-parity source tree (d87faa4443, same commit as the
# unlinked camera.ko 83f36d51) and compared line-by-line
# against the fork's 0124-0148 A/B program. Two structural
# decoding corrections + three never-executed value/timing
# dimensions pinned as ranked next probes.

== Method ==================================================
The shipping `camera.ko` ELF is relocatable, so `bl`/`adrp`
targets in `llvm-objdump` output are RELA placeholders
(`bl 0x<self>`); branch-following the unlinked binary is
unreliable (pinned: `cam_ife_csid_ver2_reset` @0x84c70
shows `bl 0x84c90` = next instruction). The 0148 OBS
byte-parity proof (tables value-for-value identical) makes
the SAME-commit offline source the authoritative "how":
`lineage-61-kernel/.../camera-kernel` @ `d87faa4443`.
All citations below are `file:line` in that tree
(`drivers/cam_sensor_module/cam_csiphy/cam_csiphy_core.c`
= C, `cam_csiphy_dev.h` = H,
`include/cam_csiphy_2_3_0_hwreg.h` = H30,
`drivers/cam_isp/isp_hw_mgr/isp_hw/ife_csid_hw/
cam_ife_csid_hw_ver2.c` = V).

== Correction 1: the third column is DELAY, not mask ======
`struct csiphy_reg_t` (H:220-225):
`int32 reg_addr; int32 reg_data; int32 delay;
uint32 csiphy_param_type;` - every walker ends each row
with `if (delay > 0) usleep_range(delay, delay + 5)`
(C:436-438 `__csiphy_prgm_common_data`, C:1599-1601
`cam_csiphy_config_dev`, C:551-557 `cam_csiphy_reset`).
The 0148 OBS file's "mask" label is superseded (historical
text kept): `{0x0E94, 0x07, 0xD1, DEFAULT}` = write 0x07
then sleep **209 us**; `{0x1054, 0xff, 0x64, DEFAULT}`
(H30:47-57 irq array) = sleep **100 us** after;
`csiphy_reset_enter_reg_2_3_0[]` (H30:37-39)
`{0x1000, 0x01, 0x01, DEFAULT}` = write 0x1000=1 then
sleep **1 us** (the 0128-proven ENTER cell);
`csiphy_reset_exit_reg_2_3_0[]` (H30:41-45)
`{0x1000, 0x0E, 0xBE8, CSIPHY_3PH_REGS}` = **3048 us**
delay on a C-PHY-gated row.
=> the fork's 0124-0148 programs wrote every cell
BACK-TO-BACK with ZERO inter-row sleeps: the DELAY column
is a never-reproduced TIMING dimension (probe candidate 3).

== Correction 2: csiphy_param_type is a BITFIELD =========
(H:44-58): DEFAULT=BIT(0)=1, LANE_ENABLE=BIT(1)=2,
SETTLE_CNT_LOWER=BIT(2)=4, SETTLE_CNT_HIGHER=BIT(3)=8,
2PH_REGS=BIT(4)=16, 3PH_REGS=BIT(5)=32, SKEW_CAL=BIT(6)=64,
2PH_COMBO=BIT(7)=128, AUX=BIT(10), CDR_LN=BIT(11),
SHORT/STD_CHANNEL=BIT(12)/13. The 0148 OBS "type 16/32/128
= ENTER_EXIT/TIMER/RESET phases" reading is superseded:
those values are PHASE-GATE flags on SEPARATE arrays -
`csiphy_reset_exit_reg_2_3_0` writes `0x1000=0x02` only
when gated `CSIPHY_2PH_REGS`(16), `0x1000=0x00` gated
2PH_COMBO(128), `0x1000=0x0E` gated 3PH(32) - which is
exactly why the 0128 `RESET_EXIT(0x1000)=0x02` readback
matched (D-PHY path) and confirms `0x1000=0x0E` (delay
0xBE8) is a DEAD C-PHY row the fork's 0130-era copies
executed harmlessly. The five `0x19` rows (0x0E08/0x0008/
0x0408/0x0808/0x0C08, H30:99/111/123/135/147) are
`CSIPHY_SETTLE_CNT_LOWER_BYTE`(4): the walker writes
`settle_cnt & 0xFF` with `settle_cnt = settle_time /
200000000` (C:1565-1567) - the static 0x19 is a
placeholder overwritten at runtime; 0136 (computed 0x31) +
0138 (static 0x19) already bracketed this value dimension.
`csiphy_lane_en_reg_2_3_0[]` (H30:26-28) `{0x1014, 0x00,
0, LANE_ENABLE}` -> computed `lane_enable` bitmask (the
0125 cell). No `mask`-column RMW exists ANYWHERE: every
case in every walker is plain `cam_io_w_mb` (C:414-434,
C:1305-1345, C:1568-1598) - the "mask RMW vs plain writel"
hypothesis floated after 0148 OBS is REFUTED; the fork's
writel matches the vendor's write primitive exactly.

== The vendor's table-walk order (cam_csiphy_config_dev) ==
C:1462 `cam_csiphy_config_dev(dev, dev_handle,
datarate_variant_idx)` selects `csiphy_2ph_reg` =
`csiphy_2ph_v2_3_0_reg[]` for non-combo D-PHY
(C:1543-1546 `reg_array = csiphy_dev->ctrl_reg->
csiphy_2ph_reg`), then ONE sequential pass over
`cfg_size = csiphy_2ph_config_array_size` rows (C:1568):
`LANE_ENABLE` -> computed lane mask; `DEFAULT_PARAMS` ->
static value; `SETTLE_CNT_LOWER_BYTE` -> computed settle;
`SKEW_CAL` -> `skew_cal_enable ? reg_data : 0x00`
(C:1585-1591, `skew_cal_enable = csiphy_info[index].
mipi_flags`, H:337); `delay>0` -> usleep_range; then
`__cam_csiphy_prgm_bist_reg` (preamble, C:1394) +
`cam_csiphy_cphy_irq_config` (C:1607). Power sequencing:
`cam_csiphy_program_common_registers(false)` (C:560-595,
the 4-row H30:30-35 array, SKIPPED if
`active_csiphy_hw_cnt != 0` - COMMON rows are programmed
ONCE across all PHYs) + `cam_csiphy_reset()` (C:532-559,
enter `0x1000=0x01`+1us) + exit `0x1000=0x02`; shutdown
re-runs common rows with `reset=true` -> writes **0x00**
to 0x1084/0x108C/0x101C/0x1018 (C:415-416
`cam_io_w_mb(reset ? 0x00 : val, ...)`).

== CSID4 ver2 execution (V, ranked-#1 dimension) ==========
`cam_ife_csid_ver2_internal_reset` (V:2689-2781): for
`RESET_CMD_SW_RST` it FIRST writes **`cfg0(0x200)=0x0` +
`cfg1(0x204)=0x0` "Input cut off prior to SW reset"**
(V:2716-2719), THEN `reset_cfg_addr` (location+mode
shifted) + `reset_cmd_addr`, THEN
`cam_ife_csid_ver2_wait_for_reset` (completion);
`cam_ife_csid_ver2_enable_path` (V:4549-4607):
`val = resume_frame_boundary | (start_mode_global<<shift
if rdi_lcr && !dual else RMW of ctrl_addr)` (V:4595-4603,
matching the 0113 `rdi-ctrl=0x1` readback). The fork's
gen3 `csid_reset` NEVER writes 0x0 to 0x200/0x204 and the
cumulative LATCH map (0124-0148) has NO 0x200/0x204 entry
- while the 0148 OBS binary dump pinned `cfg0_addr=0x200,
cfg1_addr=0x204` for `cam_ife_csid_lite_780` (CSID4).

== New single-variable A/B candidates (ranked) ============
1. CSID4 pre-reset INPUT CUTOFF `0x200=0x00` +
   `0x204=0x00` immediately before the fork's reset write
   (V:2716-2719 sequence, OTA-binary-named cells) - sits
   inside the ranked-#1 CSID4 reset/IRQ dimension; a
   mid-reset RX-config blanking could change which
   latched state survives reset (top=1 rx=0).
2. SKEW_CAL DISABLED-PATH values `0x0060=0x00` +
   `0x0064=0x00` (+ lane twins 0x0460/0x0860/0x0C60,
   0x0464/0x0864/0x0C64): C:1585-1591 writes 0x00 when
   `mipi_flags` lacks skew-cal; 0147 wrote the ENABLED
   static 0xBD/0x7F and 0141 wrote 0x0094=0x00, but
   0x0060/0x0064=0x00 are never-written named values.
3. DELAY-column verbatim replay: re-run the 0146 DEFAULT
   block (or the 0141 block) with `usleep_range(delay,
   delay+5)` after the `0x0094=0x07` row (209 us) and
   enter `0x1000=0x01` (1 us) - timing dimension the 16
   LATCH families never reproduced.

== What this does NOT change =================================
- The named-cell axis closure (ADR 0005) stands: no NEW
  mystery register - the candidates above are values/
  timings on ALREADY-NAMED cells from the same
  binary-parity artifact.
- The mask-RMW hypothesis (raised in chat after 0148 OBS)
  is REFUTED by source: plain `cam_io_w_mb` everywhere.
- The 0128/0130 cell attributions stay; only the
  "type=phase" DECODING is corrected (bitfield gates),
  which retroactively explains why D-PHY executed exactly
  the cells the 16 LATCH families wrote.
