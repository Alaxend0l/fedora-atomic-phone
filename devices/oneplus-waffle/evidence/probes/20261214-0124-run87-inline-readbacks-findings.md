# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0124 (2026-12-14, boot 40, run 87): OBSERVATIONAL -
# DECISIVE (a)-vs-(b) discriminator. Class (a) self-clearing is
# REFUTED: the inline readl IMMEDIATELY after each write ALREADY
# reads 0x0 for the globals, lane3 and the whole INTERRUPT bank.
# Class (b) UNIMPLEMENTED OFFSET (RAZ/WI) CONFIRMED for those
# cells - the 0118 techpack offset re-map is now the named fix
# direction.

== Scope ==================================================
0124 = 0123 ladder + inline capture: each post-write
`readl_relaxed` stored in `u32 rd` and `dev_info`'d at the
write site (8 `0124 post-` tags: T_INIT 0x1EC, T_WAKEUP
0x1F4, PWR_CFG 0x144 wrote-vs-read, RESET 0x140
wrote-vs-read, per-lane CFG2 0x004+40n / CFG3 0x008+40n /
INTERRUPT_MASKn 0x1ac+4n / INTERRUPT_CLEARn 0x1cc+4n). The
0122 end-of-function dev_info remained as the second
observation point. Patch `b8b732e` md5 `b100a0f4`, series
`d04ed940` 76 entries; build `1797235791` exit 0,
`applied: 0124` line 76/76, 8 inline sites in built source;
volume `qcom-camss.ko c9ab271478c1ccafb310aa24b8b11afd`
(hop-verified, HANDOFF `b113c68`).

== Boot 40 verification ===================================
`uptime -s` 2026-12-14 09:11:44, `up 0 min` - fresh boot +
fresh RTC. Disk kos: qcom-camss `c9ab2714` (NEW), imx615
`7e9c998c`, ov64b `e82325d0`; helpers re-scped (tmpfs).
Cold boot clean: `imx615 3-0010: id 0x0615 fab 0xb4` +
`ov64b 6-0010: id 0x6442` (09:11:50), no `-110`.

== ko-authenticity gate + rear gate =======================
Gate: `SEN=imx615 3-0010`, `--get-format` ACTIVE `3280x1856
crop:(0,608)/6560x3712`. Rear `20261214-0124-run87-
reargate.out` md5 `0584d47a` - **6th byte-identical C5**
(ov64b +11 / 201098240 B; lyt808/imx581 +1/0 B).

== The decisive readout (09:13:32, one stream window) =====
`20261214-0124-run87-inline-readbacks.out` + journal grep
`0124|0122` (script filter lacks the tags):
INLINE (immediately after each writel):
- `post-T_INIT(0x1EC): 0x0`        <- wrote 0x1, reads 0 NOW
- `post-T_WAKEUP(0x1F4): 0x0`      <- wrote 0x1, reads 0 NOW
- `post-PWR_CFG(0x144): wrote 0x1f read 0x0`  <- smoking gun
- `post-RESET(0x140): wrote 0x0 read 0x0` (0 expected)
- `post-CFG2(lane0/1/2): 0x10` + `post-CFG3: 0x31` LATCH
- `post-CFG2(lane3): 0x0` + `post-CFG3(lane3): 0x0` <- 0x0C4/
  0x0C8 written 0x10/0x31, read 0 AT THE WRITE SITE
- `post-INT_MASK(lane0..3): 0x0` + `post-INT_CLEAR: 0x0`
  <- 0x1ac../0x1cc.. written 0x3f, read 0 AT THE SITE
- clock-lane second write: `post-CFG2(lane1): 0x10` latches
END-OF-FUNCTION (0122 line, same timestamp): identical to
runs 85/86 - globals 0x0, lanes0-2 0x10/0x31, lane3 0x0,
INT bank 0x0.
- Streaming signature UNCHANGED: CSID4 `configure-rx
  cfg0=0x00532103 cfg1=0x00000001 cphy=0 lanes=4
  assign=0x3210 phy=4`; `ISR top=0x1 rx=0 buf_done=0
  en_vc=0x1`; `stream=1 rdi0 cfg0=0x802b2140`; `HW Version
  = 0x00`; csid4 `+1`, `raw 0 bytes`, window
  `09:13:32..09:13:47`.

== Verdict =================================================
0124 OBSERVATIONAL - POSITIVE, DECISIVE:
- Hypothesis (a) self-clearing/write-strobe: REFUTED - a
  self-clearing register would read the written value at the
  write site and 0 later; the inline reads are 0x0 at the
  site (no transient latch observed at any of the 8 sites).
- Hypothesis (b) unimplemented offset (RAZ/WI on this
  CSIPHY4 hardware): CONFIRMED for the specific cells
  `0x1EC T_INIT_CFG0`, `0x1F4 T_WAKEUP_CFG0`, `0x144
  GLBL_PWR_CFG`, `0x0C4/0x0C8 LN3_CFG2/CFG3` and
  `0x1ac+/0x1cc+ INTERRUPT_MASKn/CLEARn` - the fork's
  `csiphy_ops_2ph_1_0` define map names offsets this PHY
  revision does not implement at those addresses, while
  `0x004..0x088 LNn_CFG2/CFG3` (lanes0-2) and `0x140
  GLBL_RESET` exist and latch. `HW Version = 0x00` is
  consistent with a register layout differing from the
  2ph-1-0 v1.0 map.
- Consequence: the front enable NEVER programs wake/init
  timings, the lane-3 data lane, or PHY interrupts - a
  direct mechanistic candidate for the `en_vc=0x1`/`rx=0`
  zero-packet signature.
- 0118 axis RE-MAPPED: the techpack
  `cam_csiphy_2_3_0_hwreg.h` offsets (0x1000-family:
  `CSIPHY_T_INIT_0 0x1028`-class cells, `0x1014
  lane_enable`, `0x108C`, `0x102c..0x1054` irq bank) are
  now the authoritative offsets to compare against - the
  fork 2ph-1-0 map is WRONG for SM8650 CSIPHY4 at the named
  cells.

== Next (0125 proposal) ===================================
Offline FIRST: exact per-cell offset table techpack
`cam_csiphy_2_3_0_hwreg.h` (csiphy 2.3.0, the version the
6.1 techpack `camera.ko 83f36d51` was built from) vs the
fork 2ph-1-0 defines, restricted to the CONFIRMED-RAZ/WI
cells; then a write-side A/B: program the techpack-named
offsets for T_INIT/T_WAKEUP/PWR_CFG/lane3/INT bank in the
2ph file (single named cell per run, 0113-stream gate) -
first true fix candidate on the executed path.

== State ==================================================
Live kos: qcom-camss `c9ab2714`, imx615 `7e9c998c`, ov64b
`e82325d0`. Revert: `qcom-camss-0123-live.ko eff1b677`,
`qcom-camss-0122-live.ko 514d4bfe`, `qcom-camss-0121-live
.ko 8e1bec8b`, `qcom-camss-0120-live.ko 54250b8e`,
`qcom-camss-0119-live.ko 12647141`, `qcom-camss-0118-live
.ko 08c1b5c7`, `imx615-0116-live.ko 73af1bca`,
`imx615-0115-live.ko eceb6d44`, `imx615-0113-live.ko
78b43bd3`, phantom `imx615-0114-void.ko d3ae74fa`.
