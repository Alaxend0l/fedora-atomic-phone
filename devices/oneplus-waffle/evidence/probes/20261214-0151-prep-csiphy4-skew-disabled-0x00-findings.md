# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0151 PREP (2026-12-14): CSIPHY4 2ph SKEW_CAL
# DISABLED-PATH named VALUES - write `0x00` to ALL SIXTEEN
# SKEW cells (0xXX94/0xXX5C/0xXX60/0xXX64 x4 lanes), the
# verbatim `else` branch of the vendor's
# `skew_cal_enable ? reg_data : 0x00` gate (0149 OBS
# ranked-#2 candidate, `cam_csiphy_core.c:1585-1591`) -
# the values the shipping driver writes when the sensor
# session's `mipi_flags` does NOT request skew calibration.

== Source evidence (0149 OBS 72c9cea candidate 2) =========
- Techpack `cam_csiphy_core.c:1585-1591`
  (`cam_csiphy_config_dev`, the SAME-commit d87faa4443
  source the 0148 OBS binary proved byte-parity for):
  `case CSIPHY_SKEW_CAL:
     if (skew_cal_enable)
         cam_io_w_mb(reg_array[i].reg_data, ...);
     else
         cam_io_w_mb(0x00, ...);`
  with `skew_cal_enable =
  csiphy_dev->csiphy_info[index].mipi_flags`
  (`cam_csiphy_dev.h:337`, the per-session MIPI phy
  flags). The 0x19-settle placeholder precedent (0149
  OBS: table value overwritten by a computed value at
  runtime) is the structural analogue: here the static
  0xD7/0x00/0xBD/0x7F are the ENABLED values and the
  DISABLED path writes uniform 0x00.
- 0147 (`fe3bd7c`) executed the ENABLED path values
  (0x0094=0xD7, 0x005C=0x00, 0x0060=0xBD, 0x0064=0x7F,
  lane twins) = 16th LATCH family. 0141 (`3d82c084` era)
  wrote 0x0094=0x00 among DEFAULT rows. NEVER-WRITTEN
  named values: `0x0060=0x00`/`0x0064=0x00` + lane
  twins `0x0460/0x0860/0x0C60 = 0x00` and
  `0x0464/0x0864/0x0C64 = 0x00` (0xXX5C=0x00 already
  latched by 0147, 0x0094=0x00 by 0141).
- The imx615 session's actual `mipi_flags` cannot be
  read from the offline techpack copy (sensor driver
  lives in the OPLUS sensor tree; 0110's `imx615_3.pb`
  does not expose it), so BOTH branches are A/B-able
  named value sets; the disabled set is the untested
  one.

== Insertion point (fork, one variable) ===================
Identical spot to 0147 (inside the 2ph power-on sequence
after the 0146 LANE0 block and before RESET_EXIT - the
vendor applies SKEW_CAL in the SAME config pass as
DEFAULT, 0147 PREP reasoning stands). Same 16 writel_relaxed
calls, values ALL `0x00` (the full verbatim disable set,
keeping the 0xXX94 last-write ordering 0x07 -> 0x00),
plus `0151 SKEW0/SKEW0b` read-back lines. One value-set =
one variable versus 0147 (all other cells/rows unchanged).

== Gate & verdict reading ==================================
- LATCH: `0151 SKEW0: 0x0094=0x0 ...` - 0x0-vs-0 cells
  are the weakest readback class (0150 lesson:
  inconclusive by construction, no-bus-abort proves
  landing); 4 cells 0xXX94/0xXX5C already latched 0x0 in
  earlier families, the signal is the 8 never-written
  0xXX60/0xXX64 cells + the signature.
- SIGNATURE: CSIPHY4 `configure-rx ... lanes=4
  assign=0x3210`, CSID4 `ISR top=0x00000001 rx=0
  buf_done=0`, csid4 `+1`, raw 0 B must MOVE for
  POSITIVE; identical = the SKEW_CAL value dimension is
  closed at BOTH source-named value sets (enabled +
  disabled).
- Controls: ko gate `crop:(0,608)/6560x3712` first each
  boot, rear gate `+11`/201098240 B, `-110` recover
  re-scp after reboot.
