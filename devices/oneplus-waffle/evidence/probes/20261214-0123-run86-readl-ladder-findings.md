# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0123 (2026-12-14, boot 39, run 86): OBSERVATIONAL -
# hypothesis (c) posted-write ordering REFUTED. A readl_relaxed
# after EVERY writel_relaxed in the executed 2ph
# csiphy_lanes_enable produces BYTE-IDENTICAL 0122 readbacks:
# globals 0x0, lane3 0x0, INT bank 0x0; lanes0-2 still 0x10/0x31.

== Scope ==================================================
0123 = 0122 + 0048-style ladder: `readl_relaxed` (same
offset) inserted after each of the 8 `writel_relaxed`
sites in `camss-csiphy-2ph-1-0.c csiphy_lanes_enable`
(globals T_INIT 0x1EC / T_WAKEUP 0x1F4 / PWR_CFG 0x144 /
RESET 0x140 + per-lane CFG2/CFG3/INTERRUPT_MASKn/
INTERRUPT_CLEARn; 14 readl sites in built source). The
0122 end-of-function dev_info is the readout; readl has no
hardware side effect. Patch `1001a80` md5 `ae74964f`,
series `fd3d4a70` 75 entries; build `1797235261` exit 0,
`applied: 0123` line 75/75; volume `qcom-camss.ko
eff1b6773da3126caf4c184e1d591ba7` (hop-verified, HANDOFF
`96764d8`).

== Boot 39 verification ===================================
`uptime -s` 2026-12-14 09:03:14, `up 0 min` - fresh boot +
fresh RTC. Disk kos: qcom-camss `eff1b677` (NEW), imx615
`7e9c998c`, ov64b `e82325d0`; helpers re-scped (tmpfs).
Cold boot clean: `imx615 3-0010: id 0x0615 fab 0xb4` +
`ov64b 6-0-0010: id 0x6442` (09:03:20), no `-110`.

== ko-authenticity gate + rear gate =======================
Gate: `SEN=imx615 3-0010`, `--get-format` ACTIVE `3280x1856
crop:(0,608)/6560x3712`. Rear `20261214-0123-run86-
reargate.out` md5 `0584d47a` - **5th byte-identical C5**
(ov64b +11 / 201098240 B; lyt808/imx581 +1/0 B).

== Readout: identical to run 85 ===========================
`20261214-0123-run86-readl-ladder.out` + journal grep
(`grep 0122`, script filter lacks the tag), 09:05:03:
- `CSIPHY4 0122 2ph: reset=0x0 pwr=0x0 tinit=0x0 twake=0x0`
  - all four globals STILL read ZERO with the ladder in
  place (writes: T_INIT=1, T_WAKEUP=1, PWR_CFG=0x1F,
  GLBL_RESET=0 expected).
- `lane0/1/2: cfg2=0x10 cfg3=0x31 mask=0x0 clear=0x0`
  `lane3: cfg2=0x0 cfg3=0x0 mask=0x0 clear=0x0` (0x0C4/
  0x0C8 written 0x10/0x31, still reads 0)
  `lane1 (clock, second write): cfg2=0x10 cfg3=0x31`
- INTERRUPT_MASKn/CLEARn bank (0x1ac+/0x1cc+) still 0x0
  despite `writel(0x3f)` + immediate readl.
- Value-for-value BYTE-IDENTICAL to the run-85 (no-ladder)
  readouts: lanes0-2 latch, lane3/globals/IRQ bank zero.
- Streaming signature UNCHANGED: CSID4 `configure-rx
  cfg0=0x00532103 cfg1=0x00000001 cphy=0 lanes=4
  assign=0x3210 phy=4`; `ISR top=0x00000001 rx=0
  buf_done=0 en_vc=0x1`; `stream=1 rdi0 cfg0=0x802b2140`;
  `HW Version = 0x00`; csid4 `+1`, `raw 0 bytes`, window
  `09:05:03..09:05:18`.

== Verdict =================================================
0123 OBSERVATIONAL - NEGATIVE for hypothesis (c): posted-
write ordering is REFUTED as the cause of the 0122 zero-
readback anomaly (a same-offset `readl` after every write
forces flush; readouts did not change at all). Remaining
classes from 0122: (a) self-clearing/write-strobe
registers, or (b) unimplemented/unclocked register offsets
for this CSIPHY4 hardware - the observed pattern (lane3
0x0C4/0x0C8 zero while lanes0-2 at 0x004..0x088 latch,
globals 0x140..0x1F4 zero, INT bank 0x1ac..0x1d8 zero) is
consistent with RAZ/WI on offsets this PHY revision does
not implement, which would also fit `HW Version = 0x00`.

== Next (0124 proposal) ===================================
Discriminate (a) vs (b) by LOGGING each ladder readl's
return value inline (dev_info after every readl inside
`csiphy_lanes_enable`): if the value latches transiently
(0x1/0x1F/0x10/0x3f at write time) and the end-of-function
read is 0, class (a) self-clearing; if each inline read is
ALREADY 0, class (b) unimplemented offset (RAZ/WI) - and
the techpack `cam_csiphy_2_3_0_hwreg.h` offset re-map
(0118 axis) becomes the fix direction: the fork 2ph-1-0
define map (0x140/0x144/0x1EC/0x1F4/0x1ac) would be WRONG
offsets for CSIPHY4's register layout.

== State ==================================================
Live kos: qcom-camss `eff1b677`, imx615 `7e9c998c`, ov64b
`e82325d0`. Revert: `qcom-camss-0122-live.ko 514d4bfe`,
`qcom-camss-0121-live.ko 8e1bec8b`, `qcom-camss-0120-live
.ko 54250b8e`, `qcom-camss-0119-live.ko 12647141`,
`qcom-camss-0118-live.ko 08c1b5c7`, `imx615-0116-live.ko
73af1bca`, `imx615-0115-live.ko eceb6d44`, `imx615-0113-
live.ko 78b43bd3`, phantom `imx615-0114-void.ko d3ae74fa`.
