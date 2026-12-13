# SPDX-License-Identifier: AGPL-3.0-or-later
# Research (2026-12-13): mainline Sony imx* register semantics for the
# imx615 write-vs-readback wall. D20 scope clause: "upstream" = the ATL
# repo only; the Linux kernel's qcom-camss/imx* drivers are a valid
# knowledge source for the sensor ko.
# Sources (raw.githubusercontent.com torvalds/linux master, fetched
# 2026-12-13): drivers/media/i2c/imx355.c md5 bc7ba3137308cc66606fe5bb
# cf259a09, drivers/media/i2c/imx412.c md5 e67005ea926526b272f670acee
# 911e5b (copies /tmp/opencode/mainline-sony/).

== 1. 0x0114 is the lane-count register; 0x0301/0x0303 are PLL divs ====
imx355.c (closest mainline relative of the 0x0301/0x0303/0x0305 block):
  :30  #define IMX355_REG_LANE_SEL        CCI_REG8(0x0114)
  :861 cci_write(..., IMX355_REG_LANE_SEL, num_lanes - 1, ...)
  :36  #define IMX355_REG_PLL_IVT_PCK_DIV CCI_REG8(0x0301)
  :39  #define IMX355_PLL_IVT_PCK_DIV     5      <- fap table writes
  :242 { 0x0301, 5 }                             {0x0301, 0x05} too
  :37  #define IMX355_REG_PLL_IVT_SYSCK_DIV CCI_REG8(0x0303)
  :857 cci_write(..., PLL_IVT_SYSCK_DIV, lane_idx ? 2 : 1, ...)
       (4-lane -> 0x01, 2-lane -> 0x02: a per-lane-config PLL input
       divider, NOT a lane count).
Vendor MTK imx615 (imx615-mtk.c): EVERY mode row writes
  :1003/:1089/:1174/:1250/:1336/:1421  0x0114, 0x03   (4 lanes)
fap tree (built, _data/linux-waffle imx615.c):
  :415/:501  { 0x0114, 0x03 }                         (already matches)
=> The FAP 0058/0092 premise "0x0303 = the sensor's lane-count
   register" is SEMANTICALLY REFUTED by mainline naming: the lane
   count is 0x0114 (num_lanes-1) and fap already writes the vendor
   value 0x03. 0x0303 = PLL IVT SYSCK div: a divider whose value
   depends on the lane configuration. The 0092 write (0x04, vendor
   capture/normal_video rows) is still a valid single-variable A/B of
   the vendor value, but it is a PLL divider change, not "lanes".

== 2. The 0x0305/0x0307/0x030d/0x030e PLL family is the top sensor-side divergence ==
imx355.c PLL block: :33 0x0136 EXTCLK_FREQ (16-bit), :34 0x030d
PLL_OP_PREDIV, :35 0x030e PLL_OP_MUL (16-bit), :244 0x0305=0x02,
:246 0x0307=0x78, :247 0x030b=0x01, :851-856 written per ext_clk +
lane_idx at stream time; :86 0x0820 REQ_LINK_BIT_RATE.
fap-vs-vendor mode-table audit (20261212-imx615-mode-table-audit.out):
  :58  0x0305 tree=MISSING   ven=0x04     <- fap never writes it
  :60  0x0307 tree=0xf9      ven=0x24
  :29  0x030d 0x13 vs 0x06, 0x030e 0x04 vs 0x01 (preview row)
  :140 fap does write {0x0136, 0x18} (vendor :754 0x0136,0x18 too)
These dividers/multipliers set the sensor's ACTUAL MIPI lane bit-rate.
The host streams expecting the 0086 vendor rate (716.3 Mbps/lane at
link_freq=840000000); if the fap PLL block yields a different lane
rate, CSID sees no frame start -> exactly the +1-interrupt/0-byte
signature, with every protocol/lane cell matching. Next A/B (0094
candidate): port the vendor PLL block (0x0305=0x04, 0x0307=0x24, and
the 0x030d/0x030e values of the capture row) onto mode_3264x2448_regs
as one named family.

== 3. 0x0104 hold/commit semantics (hypothesis (c) for 0093) ==========
imx412.c :48 IMX412_REG_HOLD CCI_REG8(0x0104); :454/:462 wrap control
writes with HOLD=1 ... HOLD=0 (imx412_write_ctrl). The MTK vendor
imx615 wraps EVERY group write in 0x0104=0x01/0x00 (:347/:354 and
throughout). Mainline imx355 never uses 0x0104 (its tables land via
cci_multi_reg_write with no hold), so (c) "the write is silently
dropped without 0x0104" is vendor-style-specific, not family-mandated
- 0093's standby bracket still discriminates (a)/(b)/(c) on the real
sensor.

== 4. Consequences for the ledger =====================================
- 0058's readback-matching rationale (final 0x0303=0x02 because the
  read said 0x02) predates both the 0086 vendor DT and this mainline
  naming; treat "0x0303 = lanes" as retired terminology. The run-59
  anomaly (ACKed 0x04 write, post-stream read 0x02) is consistent
  with a PLL divider readback semantics too (latched/strap value),
  which is hypothesis (a)'s mechanism - 0093 discriminates.
- Run-60 (0093 ko 6a4006bb, staged, owner reboot pending) stands as
  queued. If it shows the write sticking in standby (b: stream-on
  reverts) or everywhere 0x02 (a/c), the next single-variable probe
  after 0093 is the 0x0305/0x0307 (+0x030d/0x030e) PLL family, NOT
  another 0x0303 variant.
- CSID2 routing (0086 :1683 CAM_START_PHYDEV: 4, CSID:2 vs fap
  CSIPHY4->CSID4) remains a separate named host-side variable.
