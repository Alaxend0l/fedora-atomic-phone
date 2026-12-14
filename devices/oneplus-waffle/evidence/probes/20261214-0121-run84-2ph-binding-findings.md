# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0121 (2026-12-14, boot 37, run 84): VOID-front #2 - the
# DEEPER correction: SM8650 CSIPHY4 is bound to csiphy_ops_2ph_1_0
# (camss-csiphy-2ph-1-0.c), NOT csiphy_ops_3ph_1_0 as 0118 stated.
# 0119 AND 0121 both patched the dead 3ph file for the front; the
# 0120 "gen1 branch" reading is also superseded.

== Scope ==================================================
0121 = 0119's named cell `{0x108C, 0x01}` moved to the 3ph
file's gen1 else-branch after `csiphy_gen1_config_lanes`,
plus read-only `0121 gen1 cells` dev_info (ctrl0/ctrl4/
ctrl5/ctrl6/ctrl7/0x108C). Patch `b52e648` md5 `7394e3b7`,
series `1c314e4a` 73 entries; build `1797233863` exit 0,
`applied: 0121` line 73/73, source dev_info @2288 + 2x
`writel_relaxed(0x01, ... + 0x8c)` in the 3ph file; volume
`qcom-camss.ko 8e1bec8b0bccbf196ab0d6619aba7489`
(hop-verified, HANDOFF `8d22d01`).

== Boot 37 verification ===================================
`uptime -s` 2026-12-14 08:39:49, `up 0 min` - fresh boot,
fresh RTC. Disk kos: qcom-camss `8e1bec8b` (NEW), imx615
`7e9c998c`, ov64b `e82325d0`; helpers re-scped (tmpfs):
`0113-stream d59dfe8a`, `/tmp/ov64b-recover.sh 3064cce0`,
`/tmp/0116-gate.sh 06d6b374`. Cold boot clean: `imx615
3-0010: id 0x0615, fab 0xb4` + `ov64b 6-0010: id 0x6442`
(08:39:55), no `-110`, no `Failed to start`.

== ko-authenticity gate (FIRST) ===========================
`/tmp/0116-gate.sh`: `SEN=imx615 3-0010`, `--set-format
3280x1856` exit 0, `--get-format` ACTIVE `SRGGB10_1X10/
3280x1856 crop.bounds:(0,0)/6560x4928 crop:(0,608)/6560x3712`.

== Rear gate (C5) =========================================
`20261214-0121-run84-reargate.out` md5 `0584d47a` -
BYTE-IDENTICAL to run 82 AND run 83 gates (3rd identical
C5: ov64b `0 -> 11` delta 11, raw 201098240 B; lyt808/imx581
+1/0 B). Host ko `8e1bec8b` healthy for the 3ph-bound PHYs.

== Run 84 readout =========================================
`20261214-0121-run84-2ph-binding.out` md5 `998f6f52`:
- `SEN=imx615 3-0010`; BEFORE csid4=1 -> AFTER 2; DELTA
  `+1`; full 15 s window `08:41:33..08:41:48`; `raw 0 bytes`
  = baseline signature unchanged.
- `journalctl -b 0 | grep '0121 gen1 cells'`: NO kernel line
  for ANY PHY (only the sudo echo).
- Full-journal site census boot 37: `site-34..45|up-pwrdn`
  = 61 hits, ALL CSIPHY0/1/2 (3ph `csiphy_lanes_enable` ran
  for them at 08:40:46 rear power-up); **CSIPHY4: ZERO
  site-34..45/up-pwrdn lines** - only core-file sites
  (`set_power_legacy` site-1..5 x2, `stream_on_legacy`
  pre-enable/site-10/pre-enable2/site-11/post-enable/
  site-12, all `b0=0xff`, 08:41:33).

== ROOT CAUSE of the double VOID ==========================
Built-source res table (`awk '/csiphy_res_sm8650\[\]/,/^};/'
camss.c`): CSIPHY0/1/2/3/5 `.hw_ops = &csiphy_ops_3ph_1_0`,
but **CSIPHY4 `.id = 4, .hw_ops = &csiphy_ops_2ph_1_0`** -
the front's `lanes_enable` is `camss-csiphy-2ph-1-0.c:97`, a
different function with NO 0048/0119/0120/0121 hunks
(0048 sites exist only in the 3ph file, which is why CSIPHY4
showed no site-34..45 while the core anchors fired).
0118's claim "fork binds SM8650 CSIPHY4 to csiphy_ops_3ph_1_0
(camss.c:3321)" was WRONG - line 3321 is a different PHY's
entry. Consequently:
- 0119 (3ph gen2 branch): dead for CSIPHY4 (already VOID-
  front per 0120).
- 0120 "CSIPHY4 takes the gen1 (3ph) else-branch":
  SUPERSEDED - CSIPHY4 never calls the 3ph lanes_enable at
  all; the absent gen2 dev_info simply reflects the other
  file. The CSIPHY0/1/2 gen2 values (`ctrl5=0x2a` matching
  techpack `0x2a`) stay valid for the 3ph PHYs.
- 0121 (3ph gen1 branch): also dead for CSIPHY4 -
  VOID-front #2 (same class: authentic ko, rear C5 exact,
  variable never executed for the subject sensor).

== The ACTUAL front enable path (2ph file) ================
`camss-csiphy-2ph-1-0.c` `csiphy_lanes_enable` (:97) writes,
in order (:108-:136): `GLBL_T_INIT_CFG0(0x1EC)=0x1`,
`T_WAKEUP_CFG0(0x1F4)=0x1`, `GLBL_PWR_CFG(0x144)=0x1 |
lane_mask<<1`, `GLBL_RESET(0x140)=combo_mode<<4`, then per
lane (data lanes 0..num_data + clock `LN_CLK`):
`LNn_CFG2=0x10`, `LNn_CFG3=settle_cnt`,
`INTERRUPT_MASKn=0x3f`, `INTERRUPT_CLEARn=0x3f`.
`csiphy_lanes_disable` (:141) clears `LNn_CFG2=0` and
`GLBL_PWR_CFG=0`. This is the register surface the 0118
techpack `csiphy_common_reg_2_3_0` comparison must target -
the mainline 2ph define map (`0x140/0x144/0x1EC/0x1F4`,
`LNn_CFG*`) vs techpack 2.3.0 (`0x1000/0x1014/0x108C/
0x102c..0x1054`) needs RE-MAPPING before any further cell
A/B; 0118's named-cell inventory was built against the
WRONG fork file.

== Verdict =================================================
0121 CLOSED VOID-front (2nd phantom-build-class event on the
host axis; ko authentic, streaming signature `+1`/0 B
irrelevant to the variable). 0x108C remains OPEN-untested
on the executed path. 0118 evidence gets a CORRECTION
reference; its techpack-side values stand, the fork-side
file targeting did not.

== Next (0122) ============================================
Observational instrumentation INSIDE `camss-csiphy-2ph-1-0.c`
`csiphy_lanes_enable`/`lanes_disable` (readbacks of 0x140/
0x144/0x1EC/0x1F4 + per-lane CFG2/CFG3 + INTERRUPT banks) to
name the fork's live 2-phase values, then re-diff techpack
`cam_csiphy_2_3_0_hwreg.h` against the CORRECT fork file
for fresh named cells.

== State ==================================================
Live kos: qcom-camss `8e1bec8b` (0121 - inert for CSIPHY4,
live for CSIPHY0/1/2/3/5), imx615 `7e9c998c`, ov64b
`e82325d0`. Revert: `qcom-camss-0120-live.ko 54250b8e`,
`qcom-camss-0119-live.ko 12647141`, `qcom-camss-0118-live.ko
08c1b5c7`, `imx615-0116-live.ko 73af1bca`, `imx615-0115-
live.ko eceb6d44`, `imx615-0113-live.ko 78b43bd3`, phantom
`imx615-0114-void.ko d3ae74fa`.
