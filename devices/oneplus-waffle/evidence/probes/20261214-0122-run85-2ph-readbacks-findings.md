# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0122 (2026-12-14, boot 38, run 85): OBSERVATIONAL - first
# live readbacks INSIDE the executed front enable file
# (camss-csiphy-2ph-1-0.c, 0121 binding correction). NEW NAMED
# ANOMALY: CSIPHY4's 2-phase GLOBALS and INTERRUPT banks read
# ZERO immediately after non-zero writes, and lane3 CFG2/CFG3
# reads 0x0 while lanes 0-2 latch.

== Scope ==================================================
Read-only dev_info at the end of `csiphy_lanes_enable`
(:97): globals `GLBL_RESET(0x140) GLBL_PWR_CFG(0x144)
GLBL_T_INIT_CFG0(0x1EC) T_WAKEUP_CFG0(0x1F4)` + per-lane
`LNn_CFG2(0x004+0x40n) LNn_CFG3(0x008+0x40n)
INTERRUPT_MASKn(0x1ac+4n) INTERRUPT_CLEARn(0x1cc+4n)`
(macro values pinned from the built 2ph file :18-:28;
`CAMSS_CSI_PHY_LN_CLK = 1`). `#include "camss.h"` compile
fix only (build `1797234623` exit 2 -> `1797234705` exit 0).
Patch `b344751` md5 `8edb1882`, series `a4e5e6b5` 74
entries, `applied: 0122` line 74/74, dev_info @144, volume
`qcom-camss.ko 514d4bfe49f2a548ec70ec60a3ef3ba3`
(hop-verified, HANDOFF `4ca2fb2`).

== Boot 38 verification ===================================
`uptime -s` 2026-12-14 08:53:48, `up 0 min` - fresh boot +
fresh RTC. Disk kos: qcom-camss `514d4bfe` (NEW), imx615
`7e9c998c`, ov64b `e82325d0`; helpers re-scped (tmpfs).
Cold boot clean: `imx615 3-0010: id 0x0615 fab 0xb4` +
`ov64b 6-0010: id 0x6442` (08:53:54), no `-110`.

== ko-authenticity gate + rear gate =======================
Gate: `SEN=imx615 3-0010`, `--get-format` ACTIVE `3280x1856
crop:(0,608)/6560x3712`. Rear `20261214-0122-run85-
reargate.out` md5 `0584d47a` - **4th byte-identical C5**
(ov64b +11 / 201098240 B; lyt808/imx581 +1/0 B).

== 0122 readouts (the executed front path) ================
`20261214-0122-run85-2ph-readbacks.out` + separate journal
grep (script filter lacks the tag), 08:55:27 = stream
window start:
- `CSIPHY4 0122 2ph: reset=0x0 pwr=0x0 tinit=0x0 twake=0x0`
  - ALL FOUR GLOBALS READ ZERO immediately after the
  function's own writes: `T_INIT_CFG0=0x1`,
  `T_WAKEUP_CFG0=0x1`, `PWR_CFG=0x1|lane_mask<<1`
  (lane_mask = BIT1|BIT0|BIT1|BIT2|BIT3 = 0xF -> PWR_CFG
  write value 0x1F), `GLBL_RESET=combo_mode<<4=0` (0 as
  expected for combo=0).
- Per-lane (`num_data=3` -> data pos 0,1,2,3 + CLK=1):
  `lane0: cfg2=0x10 cfg3=0x31 mask=0x0 clear=0x0`
  `lane1: cfg2=0x10 cfg3=0x31 mask=0x0 clear=0x0`
  `lane2: cfg2=0x10 cfg3=0x31 mask=0x0 clear=0x0`
  `lane3: cfg2=0x0  cfg3=0x0  mask=0x0 clear=0x0`  <-- reads
  ZERO despite `writel(0x10/settle)` to 0x0C4/0x0C8
  `lane1: cfg2=0x10 cfg3=0x31 ...` (clock lane = pos 1,
  second write to lane1 - matches the same file's own loop)
  - `INTERRUPT_MASKn/CLEARn` (0x1ac+/0x1cc+) ALL read 0x0
  despite `writel(0x3f)`.
- `CSIPHY HW Version = 0x00` (0x188) - same value as the
  0035-era logs.
- Streaming signature UNCHANGED (read-only patch): CSID4
  `configure-rx cfg0=0x00532103 cfg1=0x00000001 cphy=0
  lanes=4 assign=0x3210 phy=4`; `ISR top=0x00000001
  rx=0x00000000 buf_done=0 en_vc=0x1`; `stream=1 rdi0
  cfg0=0x802b2140`; csid4 `+1`, `raw 0 bytes`, full window
  `08:55:27..08:55:42`.

== NEW named evidence (the anomaly) =======================
Within ONE function, immediately after the writes: lanes
0-2 `LNn_CFG2/CFG3` LATCH (0x10/0x31) but **lane3
(0x0C4/0x0C8), all four globals (0x140/0x144/0x1EC/0x1F4)
and the 8-entry INTERRUPT bank (0x1ac..0x1d8) read 0x0**.
Hypotheses for the next probe to discriminate (NOT yet
facts): (a) those registers are self-clearing/write-strobe
on this PHY generation (T_INIT/T_WAKEUP/PWR auto-return,
IRQ CLEAR self-clearing - but PWR_CFG latching to 0x0 while
CFG2 holds 0x10 argues against a uniform rule); (b) a CSIPHY4
sub-bank is unclocked at `lanes_enable` time (partial
register interface - consistent with `HW Version = 0x00`);
(c) posted-write ordering - `writel_relaxed` without an
intervening `readl` may not be flushed before the readback
(the 3ph file's 0048 sites interleave readl after EVERY
writel; the 2ph file has no such ladder).

== Verdict =================================================
0122 OBSERVATIONAL - POSITIVE as instrumentation: the live
2-phase enable values are now NAMED on the executed path,
and the zero-readback anomaly is the newest source-named
lead on the host axis. 0118 re-map continues: techpack
`csiphy_common_reg_2_3_0` equivalents of T_INIT/T_WAKEUP/
PWR_CFG need offset confirmation against THIS file.

== Next (0123 proposal) ===================================
0048-style per-write `readl` ladder INSIDE
`camss-csiphy-2ph-1-0.c csiphy_lanes_enable` (a `readl`
after each `writel_relaxed`, then readbacks) to test
hypothesis (c) posted-write ordering cheaply and
observational-ly; if lane3/globals latch with the ladder,
the fix class is ordering; if not, (a)/(b) remain.

== State ==================================================
Live kos: qcom-camss `514d4bfe`, imx615 `7e9c998c`, ov64b
`e82325d0`. Revert: `qcom-camss-0121-live.ko 8e1bec8b`,
`qcom-camss-0120-live.ko 54250b8e`, `qcom-camss-0119-live.ko
12647141`, `qcom-camss-0118-live.ko 08c1b5c7`, `imx615-
0116-live.ko 73af1bca`, `imx615-0115-live.ko eceb6d44`,
`imx615-0113-live.ko 78b43bd3`, phantom `imx615-0114-
void.ko d3ae74fa`.
