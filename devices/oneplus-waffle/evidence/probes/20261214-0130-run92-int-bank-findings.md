# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0130 (2026-12-14, boot 45, run 92): named-cell A/B #5 on
# the EXECUTED 2ph front path - the INT bank at the techpack
# offsets, the LAST source-named cell on the 0125 PREP
# executed-path re-map list. SPLIT VERDICT - POSITIVE as
# offset proof (0x102c/0x1034/0x1048/0x1054 all LATCH the
# written values; 5th re-map family validated), NEGATIVE for
# the streaming signature (still +1/0 B) - INT-bank-at-0x102c+
# CLOSED; the executed-path source-named re-map list is now
# EXHAUSTED.
#
# Note on run numbering: the stream capture was first saved
# as /tmp/opencode/0130-run91x-raw.out (name carried from the
# shell command) but belongs to BOOT 45 = RUN 92; the
# archived files use the run-92 name.

== Scope ==================================================
0130 = 0128 + writes of the techpack 2.3.0 interrupt bank
`csiphy_irq_reg_2_3_0[]` :48-58 - `0x102c=0xff 0x1030=0xff
0x1034=0xfb 0x1038=0xff 0x103c=0x7f 0x1040=0xff 0x1044=0xff
0x1048=0xef 0x104c=0xff 0x1050=0xff 0x1054=0xff` (COLUMN 1 =
D-PHY; the 0x64 @0x1054 is the cphy column, as 0125 PREP
:36-37 pinned) + W1C clear `0x1058` via read-modify-write of
`0x10B0` status (`cam_csiphy_2_3_0_hwreg.h:2174-2175`,
pattern `cam_csiphy_soc.c:126-141`). Placement in
`csiphy_lanes_enable` BETWEEN the 0127 readbacks and the 0128
reset_exit reproduces techpack's own order
(`cam_csiphy_cphy_irq_config()` `cam_csiphy_core.c:1150-1170`
right before the config EXIT :1600). The fork's proven-dead
0x1ac+/0x1cc+ INT_MASKn/CLEARn writes stay (0124 RAZ/WI).
Patch `adbb1c0` md5 `cdd8bd08`, series `1d2f85fb` 81
entries; build `1797240671` exit 0, `applied: 0130` line
81/81, volume `qcom-camss.ko 83973fa40eb269498e8b3cb7111b6a21`
(hop-verified workstation -> /home/phone -> installed path,
HANDOFF `aee8fcf`).

== Build gotcha pinned (3 VOID attempts) ==================
`f096e87` defaulted `fap-waffle-build.sh` to `FAP_OFFLINE=1`
(`--network=none` for kernel targets); `fetch_tree`
(:215-222) contacts github ONLY if the volume-tree HEAD !=
pinned `$WAFFLE_COMMIT` (9359fc74). The hunk-generation
replay + `git apply --check` left HEAD at the 0128 tip
`dbe0620e0`, so builds `1797240541/563/594` died exit 128
`Could not resolve host: github.com` at log line 1 (no
`applied:` lines at all - VOID attempts, no runs). `git
reset --hard 9359fc74 && git clean -fdq` before
`atlh waffle-build --detach` fixed it (pitfall #2 restated
for the new offline default).

== Boot 45 verification ===================================
`uptime -s` 2026-12-14 10:40:33, `up 2 min`, RTC 10:42:39 -
fresh boot + fresh RTC. Disk kos: qcom-camss `83973fa4`
(NEW), imx615 `7e9c998c`, ov64b `e82325d0` (single
variable). Cold boot clean: `imx615 3-0010: id 0x0615 fab
0xb4` (10:40:22) + `ov64b 6-0010: id 0x6442` (10:40:23),
no `-110`; i2c enumeration back on the usual bus 3 (run 91's
`4-0010` renumber was racy, auto-detect worked both ways).

== ko-authenticity gate + rear gate =======================
Gate: `SEN=imx615 3-0010`, `--get-format` ACTIVE `3280x1856
crop:(0,608)/6560x3712`. Rear
`20261214-0130-run92-reargate.out` md5 `543d0b35` - **C5
numbers unchanged** (ov64b delta +11 / 201098240 B;
lyt808/imx581 delta +1/0 B). The md5 break vs the
`0584d47a` streak is an ORDERING artifact pinned honestly:
the plain `rear-verify.sh` (which lacks the S_FMT fix and
STREAMONs -1 Broken pipe on every entity) was invoked once
before the pinned `rear-verify-sfmt.sh`, raising the
`before` irq counters, so the file shows `1 -> 12`/`1 -> 2`
instead of `0 -> 11`/`0 -> 2` - DELTAS and raw byte counts
identical, no behavioral change.

== The 0130 readout (10:44:54) ============================
`20261214-0130-run92-int-bank.out` + journal grep
`0130|0128|...|0122`:
- **`CSIPHY4 0130 INT_BANK: 0x102c=0xff 0x1034=0xfb
  0x1048=0xef 0x1054=0xff status(0x10B0)=0xff`** - all four
  spot-checked bank cells LATCH their written values; fifth
  0125 PREP re-map family validated (after 0x1014,
  0x0C04/0x0C08, 0x1018/0x101C, 0x1000).
- ORDER CONFIRMED as techpack's: `0128 RESET_ENTER(0x1000=
  0x01) -> 0124 config readbacks -> 0125 LANE_ENABLE(0x1014)
  -> 0126 LN3 -> 0127 T_INIT/T_WAKEUP -> 0130 INT_BANK ->
  0128 RESET_EXIT(0x1000=0x02)`.
- NEW observation to carry: `status(0x10B0)=0xff` AFTER the
  W1C clear (read 0x10B0 -> write 0x1058 -> re-read 0x10B0)
  = the status either re-latches immediately or defaults
  0xff; not actionable without the PHY irq line, pinned for
  later.
- All other 0124-0128 readbacks UNCHANGED: `0x1EC/0x1F4/
  0x144/0x140: 0x0`, `0x1014: 0xd5`, `0x0C04/0x0C08:
  0x10/0x31`, `0x1018/0x101C: 0x1/0x7a`, lanes0-2 `0x10/
  0x31`, lane3-at-0x0C4 `0x0`, per-lane INT bank-at-0x1ac+
  `0x0`, `0x1000: 0x1/0x2`.
- Streaming signature UNCHANGED: CSID4 `configure-rx
  cfg0=0x00532103 cfg1=0x00000001 cphy=0 lanes=4
  assign=0x3210 phy=4`; `ISR top=0x00000001 rx=0
  buf_done=0 en_vc=0x1`; `stream=1 rdi0 cfg0=0x802b2140`;
  `HW Version = 0x00`; csid4 `+1`, `raw 0 bytes`, window
  `10:44:54..10:45:09`.

== Verdict =================================================
0130 named-cell A/B - SPLIT:
- POSITIVE (instrumentation): techpack 2.3.0 INT bank
  0x102c..0x1054 EXISTS and LATCHES (spot-checks
  0xff/0xfb/0xef/0xff) + clear 0x1058 + status 0x10B0
  present. FIFTH and LAST source-named re-map family on the
  executed-path list validated.
- NEGATIVE (subject): masking/enabling PHY-side interrupts
  via the bank does not move the signature - csid4 `+1`/0 B,
  `en_vc=0x1`/`rx=0`. **INT-bank-at-0x102c+ CLOSED.**
- **The 0125 PREP executed-path source-named re-map list is
  now EXHAUSTED**: LATCH = 0x1000 (0128), 0x1014 (0125),
  0x0C04/0x0C08 (0126), 0x1018/0x101C (0127),
  0x102c..0x1054+0x1058 (0130). RAZ/WI = 0x140, 0x144,
  0x1EC, 0x1F4, 0x0C4, 0x0C8, 0x1ac+, 0x1cc+. Every cell
  the fork's 2ph file writes AND techpack names has been
  A/B'ed. The fork-in-the-road from the 0128 findings has
  arrived: the remaining suspects are cells the fork NEVER
  writes.
- Re-ranked candidate list for the next PREP round
  (0131+):
  1. CSID-side (0129 audit): write
     `CSID_CSI2_RX_IRQ_MASK=0xA0` on the executed gen3
     file (upstream now names `CSI2_RX_IRQ_ERROR_MASK
     0x01bfb800`, sa8775p PATCH 33/45) - 0131.
  2. CSID-side: un-skip the `is_lite` early return and
     write `CSID_IO_PATH_CFG0` (OUTPUT_IFE_EN |
     INTERNAL_CSID) at `csid_wrapper_base` for CSID4 -
     the working rear csid0 DOES write it; biggest
     behavioral asymmetry between live and dead path -
     0132.
  3. PHY never-written cells (techpack
     `csiphy_common_reg_2_3_0[]` :30-33 `0x1084=0x00
     0x108C=0x00` - note 0x1084/0x108C were also listed
     in the 0128 findings; and 2PH block
     `csiphy_2ph_v2_3_0_reg[]` :60+: `0x0E94/0x0EA0/
     0x0E90=0x0F/0x0E98=0x08` combo + family-A `0x0094/
     0x00A0/0x0090=0x0F/0x0098=0x08`) - 0133+, one cell
     per A/B.
  4. Sensor-side unchanged (0111 link_freq mirror
     decoupling still pending an owner flash).

== State ==================================================
Live kos: qcom-camss `83973fa4`, imx615 `7e9c998c`, ov64b
`e82325d0`. Revert: `qcom-camss-0128-live.ko
a4fe979847ff9c7580b30c6b273885f3` + chain 0127 `2eb31de2`/
0126 `5147b6e5`/0125 `067d4bed`/0124 `c9ab2714`/0123
`eff1b677`/0122 `514d4bfe`/0121 `8e1bec8b`/0120 `54250b8e`/
0119 `12647141`/0118 `08c1b5c7` + imx615 chain
(`imx615-0116-live 73af1bca`, `0115 eceb6d44`, `0113
78b43bd3`, phantom `d3ae74fa`).
