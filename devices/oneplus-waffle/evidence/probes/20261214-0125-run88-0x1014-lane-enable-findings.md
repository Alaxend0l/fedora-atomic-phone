# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0125 (2026-12-14, boot 41, run 88): named-cell A/B #1 on
# the EXECUTED 2ph front path. SPLIT VERDICT - POSITIVE as
# offset proof (`0x1014 LANE_ENABLE: wrote 0xd5 read 0xd5`
# LATCHES, validating the 0125 PREP re-map), NEGATIVE for the
# streaming signature (still +1/0 B).

== Scope ==================================================
0125 = 0124 + ONE new write in `camss-csiphy-2ph-1-0.c
csiphy_lanes_enable`: techpack 2.3.0
`csiphy_lane_en_reg_2_3_0` offset **0x1014** with the
techpack encoding `BIT7 | BIT(pos*2)` per enabled lane
(data pos 0..3 + LN_CLK=1 -> 0xd5, the value the live 6.1
techpack logs on the working rear per 0118). The fork's
proven-dead 0x144 write stays; 0122/0123/0124
instrumentation retained. Patch `c68b369` md5 `f60fbe2c`,
series `f6529819` 77 entries; build `1797237460` exit 0,
`applied: 0125` line 77/77, write @154; volume
`qcom-camss.ko 067d4bed50f39122bdd9e4ef9eb1c474`
(hop-verified, HANDOFF `db3a8b7`).

== Boot 41 verification ===================================
`uptime -s` 2026-12-14 09:44:17, `up 0 min` - fresh boot +
fresh RTC. Disk kos: qcom-camss `067d4bed` (NEW), imx615
`7e9c998c`, ov64b `e82325d0`; helpers re-scped (tmpfs).
Cold boot clean: `imx615 3-0010: id 0x0615 fab 0xb4` +
`ov64b 6-0010: id 0x6442` (09:44:06), no `-110`.

== ko-authenticity gate + rear gate =======================
Gate: `SEN=imx615 3-0010`, `--get-format` ACTIVE `3280x1856
crop:(0,608)/6560x3712`. Rear `20261214-0125-run88-
reargate.out` md5 `fd8f2027` - **C5 numbers byte-identical**
(ov64b +11 / 201098240 B; lyt808/imx581 +1/0 B); the md5
diff vs the `0584d47a` streak is ONLY the
`V0=[/dev/video2]->[0]` enumeration-race line (diff pinned
below) - the known racy video-node numbering, not a
behavioral change.
`diff` run-87 vs run-88 gate (body): one line,
`V0=[/dev/video2]` vs `V0=[/dev/video0]`.

== The 0125 readout (09:45:53) ============================
`20261214-0125-run88-0x1014-lane-enable.out` + journal grep
`0125|0124|0122`:
- **`CSIPHY4 0125 LANE_ENABLE(0x1014): wrote 0xd5 read
  0xd5`** - the 0x1014 write LATCHES at the write site.
  The 0125 PREP re-map offset is CONFIRMED REAL for
  CSIPHY4 (first techpack-offset write that survives the
  0124 RAZ/WI screen).
- All 0124 readbacks UNCHANGED alongside it: `post-
  T_INIT(0x1EC): 0x0`, `post-T_WAKEUP(0x1F4): 0x0`,
  `post-PWR_CFG(0x144): wrote 0x1f read 0x0`, `lane3
  CFG2/CFG3: 0x0`, INT bank `0x0`, lanes0-2 `0x10/0x31`;
  0122 end-of-function line identical.
- Streaming signature UNCHANGED: CSID4 `configure-rx
  cfg0=0x00532103 cfg1=0x00000001 cphy=0 lanes=4
  assign=0x3210 phy=4`; `ISR top=0x00000001 rx=0
  buf_done=0 en_vc=0x1`; `stream=1 rdi0 cfg0=0x802b2140`;
  `HW Version = 0x00`; csid4 `+1`, `raw 0 bytes`, window
  `09:45:53..09:46:08`.

== Verdict =================================================
0125 named-cell A/B - SPLIT:
- POSITIVE (instrumentation): the techpack `0x1014`
  CSIPHY_LANE_ENABLE offset EXISTS and LATCHES on SM8650
  CSIPHY4 (`wrote 0xd5 read 0xd5`) - the 0125 PREP
  re-map table's global-family offsets are validated as
  the real 2.3.0 register space (0x1000 family live while
  0x144/0x1EC/0x1F4 are RAZ/WI).
- NEGATIVE (subject): the 0x1014=0xd5 write ALONE does
  not move the signature - csid4 still `+1`/0 B, CSID4
  `en_vc=0x1`/`rx=0`. The lane-enable cell is necessary
  context but not the missing piece by itself.
- Sequence note: the 0x1014 write lands BEFORE the
  0x140/0x1EC/0x1F4 writes (fork order kept); techpack's
  own order is reset-enter(0x1000=0x01) -> config ->
  lane_enable -> reset_exit(0x1000=0x02). Ordering vs
  reset state is a live unknown, pinned for later probes.

== Next (0126) ============================================
0125 PREP candidate 2: per-lane family B at the RIGHT
stride - write `LN3_CFG2 = 0x0C04` and `LN3_CFG3 = 0x0C08`
(techpack lane3 block base 0x0C00 + 0x04/+0x08, the cells
0124 proved dead at 0x0C4/0x0C8), same inline readback
proof + 0113-stream gate.

== State ==================================================
Live kos: qcom-camss `067d4bed`, imx615 `7e9c998c`, ov64b
`e82325d0`. Revert: `qcom-camss-0124-live.ko c9ab2714`,
`qcom-camss-0123-live.ko eff1b677`, `qcom-camss-0122-live
.ko 514d4bfe`, `qcom-camss-0121-live.ko 8e1bec8b`,
`qcom-camss-0120-live.ko 54250b8e`, `qcom-camss-0119-live
.ko 12647141`, `qcom-camss-0118-live.ko 08c1b5c7`,
`imx615-0116-live.ko 73af1bca`, `imx615-0115-live.ko
eceb6d44`, `imx615-0113-live.ko 78b43bd3`, phantom
`imx615-0114-void.ko d3ae74fa`.
