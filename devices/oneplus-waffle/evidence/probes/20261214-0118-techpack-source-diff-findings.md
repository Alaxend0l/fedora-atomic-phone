# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0118 (2026-12-14): LineageOS 6.1 DOWNSTREAM TECHPACK source
# diff vs the fork's 7.4 camss - OBSERVATIONAL.
# Corrects the 0110 assumption "same mainline camss family" and
# names NEW CSIPHY4 global cells (0x108C bit0, 0x1014 value,
# 0x102c..0x1054 bank) for ADR 0005 re-opening.

== What the 6.1 stack ACTUALLY runs ==================================
The public `LineageOS/android_kernel_oneplus_sm8650` common kernel
(commit `84220fe763edcf0c4508696c284cf046d2a127ee`, 2026-06-04,
verified via GitHub API, tarball sha256 `f24b827b...`) DOES contain
`drivers/media/platform/qcom/camss/` (mainline family), BUT that is
NOT what streams the front camera: 0110's own dmesg shows
`CAM_INFO: CAM-CSIPHY: cam_csiphy_core_cfg` / `msm_csid2` naming =
the DOWNSTREAM Qualcomm techpack stack, and the loaded module is
the 17 MB `camera.ko` md5 `83f36d51e21b02d87b97280663c25328`
(0110 `-dumpsys`/binaries section). Techpack source:
`LineageOS/android_kernel_oneplus_sm8650-modules` branch
`lineage-22.2` HEAD `d87faa44430befc42f2a0cffd1e9cf66314b4a69`
(2025-10-16, tarball sha256 `25d519bb...`), subtree
`qcom/opensource/camera-kernel` (22 MB extracted). The 6.1 tree
carries NO in-tree `imx615.c` - techpack drives the sensor via the
generic `cam_sensor` driver + DT power tables + the `imx615_3.pb`
HAL blob (already decoded in 0110).

== Axis 1: mainline camss 6.1 vs fork 7.4 (file-for-file) ============
Raw diff: /tmp/opencode/0118-camss-diff.raw (3531 lines, 27 common
files; fork-only: gen3/340/680/format/tpg files; 6.1-only:
camss-vfe-170.c). The CSIPHY `camss-csiphy-2ph-1-0.c` delta is ONLY
the `csiphy_init -> return 0` stub; `camss-csid*.c` deltas are the
upstream `csid_is_lite()` helper + `MIPI_CSI2_DT_*` rename +
`DATA_TYPE_*` -> same values. NO 6.1-side constant the fork lacks
=> ZERO named cells on this axis (NEGATIVE observation).

== Axis 2: techpack 2.3.0 vs fork 3ph-1-0 on SM8650 (named) =========
Fork binding: `camss.c:3321 csiphy_res_sm8650[]` -> CSIPHY4
`hw_ops = &csiphy_ops_3ph_1_0`; `camss-csiphy-3ph-1-0.c:1504
csiphy_init` sets `regs->offset = 0x1000`,
`common_status_offset = 0xb0` (=> the 0x10B0 status bank named by
0039). Techpack binding: `cam_csiphy_soc.c:383 ctrl_reg_2_3_0`
(`include/cam_csiphy_2_3_0_hwreg.h:2192`).

(a) Per-lane bring-up table: techpack
`csiphy_2ph_v2_3_0_reg` (`cam_csiphy_2_3_0_hwreg.h:61`) vs fork
`lane_regs_sm8650` (`camss-csiphy-3ph-1-0.c:713`) - SAME grid
(0x0E00 clock + 0x0000/0x0400/0x0800/0x0C00 lanes, +0x100
stride) and BYTE-IDENTICAL values: 0x0e94=0x00/0x07+d1us,
0x0ea0=0, 0x0e90=0x0F, 0x0e98=0x08, 0x0e30=0, 0x0e28=0x04,
0x0e00=0x80, 0x0e0c=0xFF, 0x0e38=0x1F, 0x0e2c=0x01, 0x0e34=0x0F,
0x0e1c=0x0A, 0x0e14=0x60, 0x0e3c=0xB8, 0x0e04=0x0C, 0x0e20=0,
0x0e08=settle(0x19 lower), 0x0e10=0x52 (0x00xx/0x04xx/0x08xx/
0x0Cxx identical). The fork's SM8650 D-PHY lane table IS the
vendor 2.3.0 table => lane-cell axis NEGATIVE.

(b) NEW named GLOBAL cells on the enable path (ADR 0005 bar -
source-named, not re-run):
- `0x108C (CMN offset+0x8C, i.e. CTRL35): techpack
  `csiphy_common_reg_2_3_0` writes
  0x01 (mask 0x01); the fork's gen2 path writes 0x00`
  (`csiphy_lanes_enable`: `0x1084 = 0, 0x108C = 0` comment +
  writel). ONE-BIT divergence during power-up, front path.
- `0x1014 (CTRL5) lane_enable: techpack runtime log
  (0110 lineage-dmesg.txt:1820) shows lane_assign 0x3210 ->
  lane_enable 0xd5; the fork computes
  BIT7|BIT(pos*2...)=0x80|... at 3ph-1-0.c:1406-1414` - the
  fork's live ctrl5 readback is NOT in the current 70-patch
  series log (no `CSIPHY4 enabled` dev_info in 0117 .out);
  a dynbg/readback probe would name the fork's exact value.
- `IRQ mask bank 0x102c..0x1054: techpack writes
  0xff,0xff,0xfb,0xff,0x7f,0xff,0xff,0xef,0xff,0xff,0xff
  (+0x64 delay on 0x1054); the fork zeroes all 11
  (3ph-1-0.c:1464-1468, "disable all interrupts")` -
  matches 0038's `b0=0xff` latch context; untested as a
  streaming gate.
- Reset enter/exit: fork 0x1000=0x01, usleep 1-1.2 ms, exit
  0x1000=0x02 (D-PHY, `c->is_cphy ? 0x0e : 0x02`) = techpack
  `csiphy_reset_exit_reg_2_3_0` `{0x1000, 0x02}` - MATCH.
- Common 0x101C=0x7A, 0x1018=0x01: MATCH.

== Verdict ==========================================================
0118 OBSERVATIONAL: the "6.1 uses the same mainline camss"
assumption is CORRECTED (slot a runs techpack `camera.ko`); the
per-lane CSIPHY grid is byte-identical (negative); three NEW
host-side CSIPHY4 global candidates are now NAMED by source -
`0x108C bit0 0x00->0x01` (cheapest single-variable A/B),
`0x1014 enable value`, `0x102c..0x1054 irq-mask bank values`.
CSID-side techpack diff (`cam_ife_csid_hw_ver2.c`, 7829 lines vs
fork `camss-csid-gen2.c`) NOT yet mined - queued follow-up.
These source-named cells satisfy the ADR 0005 re-opening bar
(NEW evidence naming a changed condition).

== Provenance =======================================================
Techpack files: `cam_csiphy_soc.c` (526 L), `include/
cam_csiphy_2_3_0_hwreg.h` (tables at :37 :61 :2192),
`cam_csiphy_core.c` (2965 L), `cam_ife_csid_hw_ver2.c` (7829 L) -
all under `qcom/opensource/camera-kernel/drivers/` at `d87faa4443`.
Fork files from `git archive 9359fc74` of the mini-vm volume tree
(tgz md5 `813d7ba1`). No code copied into the AGPL repo - only
facts (offsets/values) transcribed, per usual practice.
