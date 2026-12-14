# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0125 prep (2026-12-14, OFFLINE source diff - no run):
# the techpack 2.3.0 -> fork 2ph-1-0 OFFSET RE-MAP demanded by
# 0124's class-(b) verdict. Techpack per-lane stride is 0x400
# and its globals live in the 0x1000 family - the fork's
# csiphy_ops_2ph_1_0 map (0x40 stride, 0x140 family) names
# addresses SM8650 CSIPHY4 does not implement at the cells
# 0124 proved RAZ/WI.

== Sources (offline, pinned) =================================
- Techpack: `lineage-22.2` HEAD `d87faa4443` checkout
  `~/Develop/lineage-61-kernel/android_kernel_oneplus_sm8650-
  modules-lineage-22.2/qcom/opensource/camera-kernel/drivers/
  cam_sensor_module/cam_csiphy/include/cam_csiphy_2_3_0_hwreg.h`
  (the version the running 6.1 `camera.ko 83f36d51` stack
  builds - same file family the 0118 evidence cited).
- Fork: volume tree `9359fc74` + 0124 series
  `drivers/media/platform/qcom/camss/camss-csiphy-2ph-1-0.c`
  defines at :18-:28 (offsets pinned in the 0122 findings).
- 0124 live facts: `20261214-0124-run87-inline-readbacks-
  findings.md` (RAZ/WI-confirmed cells).

== Techpack 2.3.0 named offsets (file:line) ==================
Resource struct `csiphy_v2_3_0` (cam_csiphy_2_3_0_hwreg.h):
- :2177 **`.size_offset_betn_lanes = 0x400`** - per-lane
  stride 0x400, NOT the mainline 2ph-1-0 `0x004 + 0x40*n`
  stride 0x40.
- :2174 interrupt_status0 `0x10B0`; :2175 interrupt_clear0
  `0x1058`; :2176 glbl_irq_cmd `0x1028`.
- :27 `csiphy_lane_en_reg_2_3_0` = **`0x1014`
  CSIPHY_LANE_ENABLE**.
- :31-34 `csiphy_common_reg_2_3_0` = `0x1084=0x00`,
  `0x108C=0x00/0x01`, `0x101C=0x7A`, `0x1018=0x01`.
- :38 reset_enter `0x1000=0x01`; :42 reset_exit 2PH
  `0x1000=0x02` (:43 combo `0x00`, :44 3PH `0x0E/0xBE8`).
- :48-58 irq bank `0x102c..0x1054` = ff,ff,fb,ff,7f,ff,
  ff,ef,ff,ff,ff(+0x64 @0x1054).
- :61-137 `csiphy_2ph_v2_3_0_reg[]` TWO per-lane families,
  stride 0x400, 5 blocks each (4 data + one extra at 0x0E00/
  0x0E90):
  * Family A (`lane_set_cnt`-class): `0x0090/0x0490/0x0890/
    0x0C90/0x0E90` +0x00=0x0F, +0x04=0x07 (0xD1 at
    SKEW_CAL :166+), +0x08=0x08, +0x10(0x00A0)=0x00.
  * Family B (timing class): `0x0000/0x0400/0x0800/0x0C00/
    0x0E00` +0x00=0x8E, +0x04=0x0C, **+0x08 tagged
    `CSIPHY_SETTLE_CNT_LOWER_BYTE`** (0x19 default),
    +0x10=0x52, +0x14=0x60, +0x1C=0x0A, +0x20=0x00,
    +0x2C=0x01, +0x30=0x00, +0x34=0x0F, +0x38=0xFE,
    +0x3C=0xB8.
- Same `size_offset_betn_lanes = 0x400` + `0x1000` reset in
  `cam_csiphy_2_1_0_hwreg.h:906/:38` and
  `cam_csiphy_2_2_0_hwreg.h:2186/:38` - the 0x400/0x1000
  layout is CONSTANT across techpack 2.1.0..2.3.0; the
  mainline `2ph-1-0` v1.0 map corresponds to NO techpack
  generation here.

== THE RE-MAP TABLE (fork cell -> 0124 fact -> techpack) =====
| Fork 2ph-1-0 cell (write)        | 0124 inline read | Techpack 2.3.0 offset | Techpack value |
|----------------------------------|------------------|-----------------------|----------------|
| GLBL_RESET   0x140 (combo<<4=0)  | 0x0 (ambiguous)  | 0x1000                | enter 0x01, exit 0x02 |
| GLBL_PWR_CFG 0x144 (0x1|0xF<<1)  | **0x0 RAZ/WI**   | **0x1014** LANE_ENABLE | 0xd5 live rear log (0118) |
| GLBL_T_INIT_CFG0 0x1EC (0x1)     | **0x0 RAZ/WI**   | 0x1018 (common 0x01)  | 0x01 |
| GLBL_T_WAKEUP_CFG0 0x1F4 (0x1)   | **0x0 RAZ/WI**   | 0x101C (common 0x7A)  | 0x7A |
| LNn_CFG2 0x004+0x40n (0x10)      | lanes0-2 0x10; **lane3 0x0C4 = 0x0** | 0x0004/0x0404/0x0804/**0x0C04**/0x0E04 (family B +0x04) | 0x0C |
| LNn_CFG3 0x008+0x40n (0x31)      | lanes0-2 0x31; **lane3 0x0C8 = 0x0** | 0x0008/0x0408/0x0808/**0x0C08**/0x0E08 (family B +0x08 SETTLE) | 0x19-class (settle_cnt) |
| INTERRUPT_MASKn 0x1ac+4n (0x3f)  | **0x0 all**      | irq bank 0x102c..0x1054 | per-bank values above |
| INTERRUPT_CLEARn 0x1cc+4n (0x3f) | **0x0 all**      | clear0 0x1058 (+0x400 stride) | - |
| GLBL_IRQ_CMD 0x164 (not probed)  | -                | 0x1028                | - |
| HW_VERSION 0x188                 | 0x00             | (2.3.0 map differs)   | - |

== OPEN QUESTION (fact pinned, mechanism unresolved) =========
With stride 0x400 authoritative, the fork's lane1/lane2
writes at 0x044/0x084 land INSIDE the lane0 block range
(0x0000..0x03FF) yet 0124 saw them LATCH `0x10/0x31`, while
lane3 at 0x0C4 reads 0x0. Partial address decode (lane slots
0..2 decoded at stride 0x40, slot 3 not) vs aliasing is NOT
discriminated by any run yet - do not build fixes on this
detail without a probe.

== 0125 candidate A/B cells (executed 2ph file, one/run) ====
Ranked by 0124 RAZ/WI confirmation + techpack evidence:
1. `0x1014` LANE_ENABLE with the techpack encoding
   BIT7|BIT(pos*2) = 0xd5 (fork's 0x144/0x1F write is
   proven dead; rear techpack logs 0xd5 - 0118).
2. Lane3 at the RIGHT offset: `0x0C04=0x10`, `0x0C08=
   settle` (family B).
3. `0x1018`/`0x101C` T_INIT/T_WAKEUP candidates (fork's
   0x1EC/0x1F4 proven dead).
4. `0x108C bit0=0x01` - the 0119 cell, now on the
   EXECUTED file (0118 named it; 0119's 3ph placement was
   VOID).
5. irq bank `0x102c..0x1054` (+`0x1058` clear).
Each: single named cell per run, 0113-stream gate + rear C5
gate + ko gate, 0122-style inline readback for latch proof.
