# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0135 PREP (2026-12-14): CSID4 DEEP DIVE (offline +
# online, no phone run) - why does CSID4 never emit? The
# decisive online source is upstream's OWN tested SM8650
# CAMSS series (Zapolskiy, v3, Oct 2025, "Tested-by on
# SM8650-QRD"), whose patch 3/4 adds the authoritative
# `lane_regs_sm8650[]` CSIPHY 2.2.0 D-PHY table. Cross-
# reading it against the fork's base 2ph define map
# (9359fc74) yields the strongest CSID4-silence mechanism
# found so far: the fork computes T_HS_SETTLE
# (csiphy_settle_cnt_calc :73-94) but writes it ONLY to
# the 0124-proven RAZ/WI offsets `LNn_CFG2/3 =
# 0x004/0x008 + 0x40*n`; the LIVE SM8650 settle cells are
# the stride-0x400 block cells `0x0008/0x0408/0x0808/
# 0x0C08` (+ clock-lane block `0x0E08`,
# CSIPHY_SETTLE_CNT_LOWER_BYTE, mainline value 0x19).
# With the HS settle timing unprogrammed at live offsets,
# CSID4's RX never time-gates SOT/EOT capture -> `rx=0`,
# no SOF/RUP/buf_done, `+1`/0 B - EXACTLY the live
# signature. 0135 A/B ranked accordingly.

== What was already ruled out (ledger recap) =============
- CSID4 identity/ops: `csid_lite1` @ 0xacd0000, `is_lite`,
  `csid_ops_gen3` (0129 audit); techpack 780/lite780
  offset tables re-verified cell-by-cell AGAINST the
  fork's gen3 map in this dive: top bank 0x7C/0x80/0x84/
  0x88 (780 :297-300), rx bank 0x9C/0xA0/0xA4 (780 :306-
  308), rdi banks 0xEC+0x10*i (780 :312-338), RDI cfg
  0x500/0x504/0x510 (780 :653-657), RX_CFG0 0x200
  (780 :1184), rst/irq cmd 0x10/0x14 (780 :1263-1264),
  vc bits 26:22 + dt shift 0x10 (780 :1225/:1229), rup_aup
  (BIT4|BIT20)<<i (780 :854 0x200020 for rdi1) - NO 0124-
  class wrong map on the CSID side (confirms 0129).
- CSID4 write sequence (fork gen3, live readouts):
  csid_reset: TOP_IRQ_CLEAR 0x84=1, IRQ_CMD 0x14=1,
  TOP_IRQ_MASK 0x80=0x2001 (BIT0 reset-done + BIT13
  buf-done), RX_IRQ_MASK 0xA0=0x01bfb800 (0131, latches),
  BUF_DONE_IRQ_CLEAR/MASK 0x94/0x90=BIT(1+rdi) (lite
  non-690 offset :56-58), RST_CFG 0xC=0x11, RST_CMD
  0x10=0x5 -> one ISR `top=1` (reset done) = the `+1`;
  configure_stream: RX_CFG0 0x200=0x00532103
  (lanes-1=3 | assign 0x3210<<4 | (phy4+1)<<20, cphy bit24
  clear - all decoded, matches live), RX_CFG1 0x204=0x1,
  RDI_CFG0 0x500=0x802b2140 (EN bit31 | DT 0x2b RAW10
  bits21:16 | VC0 bits26:22 | decode_format 2 bits15:12 |
  TS bit6 | STB bit8 | DT_ID0 bits28:27), RDI_CFG1
  0x510=PIX_STORE|PACKING_MIPI, SUBSAMPLE_PERIOD 0x54C=0/
  PATTERN 0x548=1, RDI_CTRL 0x504=BIT0 (latched, 0074/
  0110) -> CSID is fully enabled per the fork's map.
- Sensor side: 0049/0074/0076 mode-row POSITIVES; PHY
  side: 7 cell families LATCH at source-named offsets
  (0125/0126/0127/0128/0130/0133/0134), RAZ/WI class
  0x140/0x144/0x1EC/0x1F4/0x0C4/0x0C8/0x1ac+/0x1cc+
  (0124). Wrapper IO_PATH_CFG0-for-id4 CLOSED untestable-
  with-sources (0132, DT reg size 0xC) - BUT new online
  note below shows upstream names the wrapper window as
  size 0x1000, which WOULD cover 0x10; changing the fork
  DT reg is an Image flash (owner-blocked), stays closed
  for hot-swap A/B.
- CSID980 upstream series (SM8750, 2026) confirms the
  interrupt MODEL: on 980 "frame based interrupts are
  gone: buffer done, register update completion and start
  of frame all come from the CSID" - on gen3 (SM8650) the
  same CSID-side buf_done/RUP bits exist (fork :324-331
  comment "bus done and RUP IRQ have been moved to CSID
  from VFE") - so `buf_done=0 rx=0` means the CSID's
  packet capture front-end literally saw nothing.

== THE ONLINE FIND (decisive) ============================
Upstream "media: qcom: camss: Add Qualcomm SM8650 CAMSS
support" v3 (Vladimir Zapolskiy, Linaro, 2025-10-17,
Reviewed-by Kozlowski/O'Donoghue, **Tested-by Neil
Armstrong on SM8650-QRD with a real SM5JN1 sensor**,
rebased on v6.18-rc1):
https://kernelthread.org/t/20251017031131.2232687-1-vladimir.zapolskiy@linaro.org
- Patch 3/4 "Add CSIPHY 2.2.0 lane configuration for
  SM8650" adds `lane_regs_sm8650[]` to
  `camss-csiphy-3ph-1-0.c` (`regs->offset = 0x1000`),
  the AUTHORITATIVE 5-block D-PHY table (clock block
  0x0E00 + data lanes 0x0000/0x0400/0x0800/0x0C00,
  stride 0x400):
  `{0x0e94,0x00},{0x0ea0,0x00},{0x0e90,0x0f},{0x0e98,
   0x08},{0x0e94,0x07,0xd1}, {0x0e30,0x00},{0x0e28,0x04},
   {0x0e00,0x80},{0x0e0c,0xff},{0x0e38,0x1f},{0x0e2c,
   0x01},{0x0e34,0x0f},{0x0e1c,0x0a},{0x0e14,0x60},
   {0x0e3c,0xb8},{0x0e04,0x0c},{0x0e20,0x00},
   {0x0e08,0x19, CSIPHY_SETTLE_CNT_LOWER_BYTE},
   {0x0e10,0x52}` then the same 19-cell block at
   0x0000/0x0400/0x0800/0x0C00 (data-lane values differ:
   0x0000=0x8e vs 0x0e00=0x80, 0x0038=0xfe vs 0x0e38=
   0x1f - the 0x0E block IS the clock-lane block).
- Patch 2/4 `csid_res_sm8650[]`: NO new CSID generation -
  SM8650 CSIDs use the SAME `csid_ops_gen3` the fork
  runs (3 x CSID + 2 x CSID Lite, csid_lite1 = 0xacd0000
  = our CSID4) -> re-confirms the CSID-side map parity.
- Patch 4/4 DT: `csid_wrapper` reg `<0 0x0acb6000 0
  0x1000>` - upstream sizes the wrapper at **0x1000**,
  which WOULD include offset 0x10; the fork's DT reg size
  `0xC` (sm8650.dtsi:5453) is the 0132 crash boundary.
  Not actionable by ko hot-swap (DT ships in Image),
  pinned as context for the 0132 closure.

== The mechanism (fork cross-read, new) ==================
Fork base `camss-csiphy-2ph-1-0.c` (9359fc74) defines:
`CAMSS_CSI_PHY_LNn_CFG2(n) = 0x004 + 0x40*n`,
`LNn_CFG3(n) = 0x008 + 0x40*n` (:17-18) -> lanes 0..3 at
0x004/0x044/0x084/0x0C4 + 0x008/0x048/0x088/0x0C8.
0124 proved 0x0C4/0x0C8 are **RAZ/WI** (and 0x140/0x144/
0x1EC/0x1F4/0x1ac+/0x1cc+ too). Yet `csiphy_settle_cnt_
calc` (:73-94: `t_hs_settle = (t_hs_prepare_max +
t_hs_prepare_zero_min)/2; settle_cnt = t_hs_settle /
timer_period - 1`) computes the D-PHY T_HS_SETTLE count
and `csiphy_lanes_enable` writes it into those DEAD
CFG2/CFG3 offsets. Meanwhile the live, upstream-tested
SM8650 cells for the same function are the stride-0x400
block cells `0x0008/0x0408/0x0808/0x0C08` (data lanes,
`CSIPHY_SETTLE_CNT_LOWER_BYTE`) and `0x0E08` (clock
lane). 0126 already proved `0x0C04/0x0C08` LATCH (with
spot-check values 0x10/...); 0134 proved the 0x0E90-class
clock-block cells LATCH. **No run has ever written the
fork's COMPUTED settle count to a LIVE settle cell.**
Mechanistic fit to the live signature: MIPI D-PHY HS
receive requires the PHY's T_HS_SETTLE to time SOT/EOT
state machines; if the live settle cells hold the reset
default, the lane receivers never declare HS validity ->
CSID4's CSI2_RX block captures no SOT/EOT/short/long
packets (`IFE_CSID_VER2_RX_DL0_SOT_CAPTURED` bits 0-12,
cam_ife_csid_hw_ver2.h :19-31) -> `rx=0` never asserts,
no SOF -> no RUP/buf_done (bits 23/13) -> the only top
IRQ ever is the reset-done `+1`, raw 0 B. This is the
first mechanism that explains BOTH halves of the
signature (why the PHY-side latches don't help - the
specific settle cells were never written with the right
values - AND why the CSID is silent, not merely
unmasked - 0131 showed the mask itself latches).

== Ranked next A/B (0136, source-named, no extrapolation) ==
1. **0136 = live settle cell A/B**: in `csiphy_lanes_
   enable`, write the fork's computed `settle_cnt` to the
   clock-lane live cell `0x0E08` (mainline row
   `0x0e08=0x19, CSIPHY_SETTLE_CNT_LOWER_BYTE`),
   readback inline; one variable. If the fork's computed
   settle_cnt for the front link_freq equals/≈0x19,
   also queue the 4 data-lane cells 0x0008/0x0408/0x0808/
   0x0C08 as 0137 (0126 already touched 0x0C08 with a
   spot value - the computed value is the subject).
2. 0137+ = remaining mainline-tested clock-block cells in
   table order (all never written): `0x0E00=0x80,
   0x0E04=0x0C, 0x0E0C=0xFF, 0x0E10=0x52, 0x0E14=0x60,
   0x0E1C=0x0A, 0x0E20=0x00, 0x0E28=0x04, 0x0E2C=0x01,
   0x0E30=0x00, 0x0E34=0x0F, 0x0E38=0x1F, 0x0E3C=0xB8`
   (values now upstream-TESTED, not just techpack-table);
   family-A data-lane block `0x0094/0x00A0/0x0090/0x0098`
   (:66-70) stays queued behind these.
3. Non-default-first rule (0133 lesson): prefer cells
   whose upstream value != 0 as latch spot-checks
   (0x0E00=0x80, 0x0E0C=0xFF, 0x0E14=0x60, 0x0E38=0x1F...);
   write-0 cells stay inconclusive-by-construction.
4. 0131b `0xA4=0xFFFFFFF` CSID clear-all refinement and
   the 0132 wrapper-0x10-closed status stay recorded
   (upstream reg size 0x1000 noted as context only -
   changing the fork's DT needs an owner Image flash).

== Cumulative cell knowledge (updated) ====================
LATCH (source-named, executed 2ph path): 0x1000 enter/
exit (0128), 0x1014 (0125), 0x0C04/0x0C08 (0126),
0x1018/0x101C (0127), 0x102c..0x1054+0x1058 (0130),
0x108C (0133), 0x0E90/0x0E94/0x0E98 (0134) - every
upstream/techpack-named family tried so far.
Inconclusive-by-construction (write == default): 0x1084,
0x0EA0. RAZ/WI (fork-legacy offsets): 0x140/0x144/0x1EC/
0x1F4/0x004-class/0x008-class (0x0C4/0x0C8 proven)/
0x1ac+/0x1cc+. Crash-class: wrapper 0x10 at id4 (0132,
fork DT reg 0xC; upstream names 0x1000). NEVER WRITTEN
(live): 0x0E08/0x0008/0x0408/0x0808/0x0C08 settle,
0x0E00-block remainder, family-A 0x00-class remainder.

== State ==================================================
No phone run for 0135 (offline+online PREP). Live kos
unchanged: qcom-camss `d8d5f150` (0134), imx615
`7e9c998c`, ov64b `e82325d0`; revert chain head
`qcom-camss-0133-live 75b49059`. Series `ce125bf7` = 84
entries. Sources pinned: kernelthread SM8650 v3 thread
(cover + 1/4 yaml + 2/4 camss.c + 3/4 lane_regs_sm8650 +
4/4 dtsi), CSID-980 patches (interrupt model), techpack
780/lite780/ver2 headers (offline), fork base 9359fc74
(offline).
