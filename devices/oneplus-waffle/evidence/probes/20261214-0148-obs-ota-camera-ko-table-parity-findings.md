# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0148-OBS (2026-12-14): the ONEPLUS 12 OTA's OWN camera
# driver (vendor_dlkm camera.ko, unstripped ELF) dumped and
# cross-checked against the offline lineage-22.2 d87faa4443
# source - ZERO table drift. OBSERVATIONAL (answers "look into
# the OTA's camera driver": it confirms the 0124-0147 named-cell
# program is faithful to the shipping driver; it adds no new
# named cell).

== Provenance (re-pinned today, survives /tmp/opencode decay) ==
- M9 `super.img` = `~/Develop/fap-backups/super.img`
  sha256 `ec05dcc9cfee2e4d9fdcf01cfe06b330b3836709deb5cbc80135e921e693b3ea`
  (matches the 0110 pin `ec05dcc9...` exactly; the
  20260625 slot-a build the phone ships).
- Prior unpack survived: `~/Develop/fap-backups/m9-parts/`
  `vendor_a.img` + `vendor_dlkm_a.img` (EROFS) +
  `vendor-extract/`.
- `fsck.erofs` re-fetched as an RPM and unpacked without
  root (0110 precedent): Fedora 45 `erofs-utils-1.9.4-2.fc45`
  (SAME 1.9.4 0110 pinned) + its `intel-qpl`
  `libqpl.so.1` dependency via `dnf download` +
  `rpm2cpio | cpio -idm`;
  `LD_LIBRARY_PATH=... fsck.erofs --extract` ->
  `/tmp/opencode/ota-dlkm/lib/modules/camera.ko`.
- **md5 `83f36d51e21b02d87b97280663c25328` = EXACT match of
  0110's live slot-a pull** (17,340,608 B); also
  `oplus_camera_aw37004.ko` 7b3b1c75.
- Red herring pinned: `~/Develop/oppo_decrypt/extract/
  super.img` is a 2020 OxygenOS 10.5 **Nord** (bengal,
  SM4350) OTA (`bengal_14_E.05_201031.ops`) - its
  vendor_a has NO camera.ko; do not treat it as the
  Oneplus 12 OTA.

== The binary is NOT stripped - tables read directly ========
`nm camera.ko`: `csiphy_2ph_v2_3_0_reg` @0x85620,
`csiphy_common_reg_2_3_0` @0x854f0, `ctrl_reg_2_3_0`
@0x8cf28, `cam_ife_csid_lite_780_csi2_reg_info` @0x3100c
(+ 170/175/480/680/880/980 variants). .data vaddr==file
offset delta 0x2714c8; `csiphy_reg_t` = 4x u32
{reg, val, mask, param_type}.

== Table parity (binary vs offline source) =================
- `csiphy_2ph_v2_3_0_reg[]`: EVERY cell/value/mask matches
  the d87faa4443 header - 0x0E94=0x00 then 0x07 mask 0xD1,
  0x0EA0=0, 0x0E90=0x0F, 0x0E98=0x08, the 0x0094/0x0494/
  0x0894/0x0C94 twins, 0x0E00=0x80/0x0E0C=0xFF/0x0E38=0x1F/
  0x0E2C=0x01/0x0E34=0x0F/0x0E1C=0x0A/0x0E14=0x60/
  0x0E3C=0xB8/0x0E04=0x0C/0x0E20=0/0x0E10=0x52, the
  SETTLE rows 0x0E08/0x0008/0x0408/0x0808/0x0C08=0x19
  (type 4 = CSIPHY_SETTLE_MASK), and SKEW_CAL
  0xXX94=0xD7/0xXX5C=0x00/0xXX60=0xBD/0xXX64=0x7F
  (type 64). Ordering note (corrects the 0143 map's
  shape assumption): the compiled array runs
  DEFAULT(47) -> SKEW(16) -> DEFAULT-repeat(47+) - the
  values/masks are identical, only the row grouping in
  the shipping build differs from the source listing;
  the fork-side insertion order (DEFAULT then SKEW,
  0147 PREP) touches the same cells.
- `csiphy_common_reg_2_3_0[]` rows 1-4 = the source's
  4-row array verbatim (`0x1084=0 mask 0`, `0x108C=0
  mask 0x01`, `0x101C=0x7A`, `0x1018=0x01`); the
  following `0x1000=0x01 mask 0x01 (type 16 ENTER_EXIT)/
  0x1000=0x02 (type 32)/0x1000=0x00 (type 128 RESET)/
  0x1000=0x0E mask 0xBE8 (type 32 TIMER)/0x102C=0xFF/
  0x1030=0xFF/0x1034=0xFB/0x1038=0xFF` rows belong to
  the adjacent symbol - the 0128/0130-executed cells.
- `cam_ife_csid_lite_780_csi2_reg_info` (CSID4's ver2
  csi2 bank, 0129 `is_lite` match):
  `irq_status[0]=0x9C, irq_mask[1]=0xA0,
  irq_clear[0]=0xA4, irq_set[0]=0xA8, cfg0=0x200,
  cfg1=0x204, capture_ctrl=0x208, rst_strobes=0x20C,
  rst_done_shift_val=27, irq_mask_all=0xFFFFFFF` -
  BYTE-IDENTICAL to `cam_ife_csid_lite780.h:491/:523`,
  i.e. the 0148 patch's `0xA4 = 0xFFFFFFF` value is now
  **binary-authoritative**, not just source-named.

== What this does and does NOT change ======================
- DOES: closes the version-drift risk ADR 0006's rescission
  implied (the 2025-10-16 source snapshot == the 2026-06-25
  shipping binary for every table the 0124-0147 program
  reproduced); upgrades the 0148 `0xA4=0xFFFFFFF` from
  source-named to OTA-binary-named.
- DOES NOT: name any NEW unexecuted cell. The OTA's own
  driver contains exactly the cells the 16 LATCH families
  already wrote - which STRENGTHENS the stop-rule logic:
  the shipping driver's static tables are fully reproduced
  with zero signature movement, so the remaining suspects
  are non-table dimensions (CSID4 IRQ model, DT/flash
  cells 0106/0111, power/timing). No new named cell clears
  the ADR 0005 bar from this artifact.
- The 17 MB binary itself is NOT committed (size; provenance
  = M9 sha256 ec05dcc9 + md5 83f36d51 pins above; re-pull
  recipe in this file survives /tmp/opencode decay).
