# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0152 PREP (2026-12-14): CSIPHY4 2ph DELAY-column
# VERBATIM REPLAY - re-execute the 0141 family-A rows IN
# TABLE ORDER with the vendor's `usleep_range(delay,
# delay+5)` AFTER the `0x0094=0x07` row (delay 0xD1 =
# 209 us) and the 0128 RESET_ENTER `0x1000=0x01` row
# (delay 0x01 = 1 us): the LAST never-reproduced
# table-execution dimension from the 0149 OBS
# `struct csiphy_reg_t = {reg, val, DELAY, type}` decoding
# (0149 OBS ranked-#3; 0150/0151 closed #1/#2).

== Source evidence =========================================
- Techpack `struct csiphy_reg_t` third column = `int32
  delay` (`cam_csiphy_dev.h:220-225`, 0149 OBS
  correction 1, `72c9cea`); every row-application loop
  ends `if (delay > 0) usleep_range(delay, delay + 5)`:
  `__csiphy_prgm_common_data` C:436-438,
  `cam_csiphy_config_dev` C:1599-1601, `cam_csiphy_reset`
  C:551-557.
- Named delay rows in `cam_csiphy_2_3_0_hwreg.h`:
  DEFAULT row `{0x0094, 0x07, 0xD1, DEFAULT}` = **209 us**
  after the wake-config write;
  `csiphy_reset_enter_reg_2_3_0[]` `{0x1000, 0x01, 0x01,
  DEFAULT}` = **1 us** after reset-enter;
  `csiphy_irq_reg_2_3_0[]` `{0x1054, 0xff, 0x64, ...}` =
  100 us (0130 cell); the 3048-us `0x1000=0x0E` row is a
  dead C-PHY gate (0149 OBS correction 2).
- The fork's 0124-0151 programs executed every named cell
  BACK-TO-BACK (zero inter-row delay): the 19 LATCH
  families prove value retention, never the vendor's
  pacing. Timing is orthogonal to the ADR 0005 named-cell
  closure: same cells, same values, same order, ONLY the
  inter-row sleeps added = one variable (the delay
  dimension).

== Insertion (fork, one variable) =========================
0141 spot: the five family-A writel_relaxed calls
unchanged, PLUS `usleep_range(209, 214)` after the
`0x0094=0x07` write, before the read-back log (named as
`0152 FAMILY-A-D`); 0128 spot: `usleep_range(1, 6)` after
`writel_relaxed(0x01, 0x1000)` before the ENTER read-back
(`0152 RESET_ENTER-D`). `usleep_range(d, d+5)` is the
techpack's own call verbatim (values 209/214 and 1/6 from
delay=0xD1/0x01). All other 0124-0151 cells untouched.

== Gate & verdict reading ==================================
- LATCH: identical readbacks to 0141/0128 expected
  (values unchanged); the DELAY execution is evidenced by
  the log timestamps (SKEW/next-cell lines shift >=209 us
  later than the 0151 visit - journal timestamps prove
  the sleep, no new cell needed).
- SIGNATURE: CSIPHY4 `configure-rx ... assign=0x3210`,
  CSID4 `ISR top=0x00000001 rx=0 buf_done=0`, csid4
  `+1`, raw 0 B must MOVE (e.g. settle stabilization
  after the 209-us wake window) for POSITIVE; identical =
  the CSIPHY 2ph table-execution dig (0149 OBS) is
  FULLY closed at all three ranked dimensions and the
  remaining axes are the CSID4 IRQ-enable ordering, DT
  flash cells (0106/0111), and ADR 0005 pivots.

== Controls =================================================
ko gate `crop:(0,608)/6560x3712` first, rear gate
`+11`/201098240 B, `-110` recover re-scp after reboot,
head-30 direct journal grep.
