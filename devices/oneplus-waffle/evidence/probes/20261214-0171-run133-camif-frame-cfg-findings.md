# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0171 A/B - CONCLUSIVE NEG, NAMED PER-RDI WRITE MAP EXHAUSTED
# (2026-12-14, run 133, boot 85, series 115, ko 70dcce0c/6a612eaaf46d):
# explicit writel(0x0) to the vendor camif_frame_cfg cell
# (0x528 + 0x100*rdi, cam_ife_csid780.h :663) - the LAST untouched
# NAMED per-RDI write cell of the :651-:683 table - reproduced
# readback `0171 camif-frame-cfg(0x528): read 0x00000000` on
# CSID0/1/2 (`39ed36d1`); ov64b control SURVIVES +11/201098240 B
# and lyt808/imx581 stay +1/0 B - reargate md5 21a7d226
# BYTE-IDENTICAL (9th consecutive zero-movement capture).
# With RDI_CFG0 (0160-0162), RDI_CFG1 (0165/0169/0170),
# EPOCH_IRQ_CFG (0166) and now camif_frame_cfg closed, EVERY
# named per-RDI write cell in the CSID780 :651-:683 table has
# been A/B'd: the CSID-side named-cell route is EXHAUSTED and
# the next axis is the CSIPHY window.

== Hypothesis (0170 follow-up) =================================
cam_ife_csid780.h :663 names camif_frame_cfg_addr = 0x528
(+0x100*rdi); the offline techpack ver2/ver4 drivers never
write the cell (grep: only the .h tables reference it) and the
0159 reference stack logs `frame_cfg 0x0` in EVERY working
session, so the reference value is the reset 0. Weak (reset
value) but it forces the CAMIF frame-config latch to a known
state before RDI_CFG0 EN and completes the named map.

== Build (mini-vm, atlh waffle-build) ==========================
Series 115, log /tmp/waffle-kernel-1797273270.log: 115
`applied:` lines incl. 0171 (`applied: 0171` = 1), waffle-wait
verdict 0. ko (mtime 18:34) -> md5
`70dcce0c2686a0ae34c08aa46dc1a1e0`, sha256 `6a612eaaf46d`; md5
chain identical at all 4 hops; ko string gate `strings |
grep -c 0171` = 1 (new dev_info label). Patch-format pitfall
re-pinned: hunk 2 cited a BLANK context line that the tree does
not have (no blank between the 0166 `readl(...));` and the 0167
comment) - `git apply` reported `patch failed :348`; always
diff the context block against `nl -ba` before shipping.
Hunks `@@ -146,3 +146,13 @@` + `@@ -348,7 +358,16 @@`.

== Gate results (run 133, boot 85) =============================
`20261214-0171-run133-reargate.out` md5 `21a7d226` -
BYTE-IDENTICAL to the 0163/0164/0166/0167/0168/0170 gates:
| sensor (bus, csid)     | irq delta | raw bytes  | verdict |
| ov64b 6-0010 csid0     | +11       | 201098240  | PASS (control intact) |
| lyt808 5-001a csid1    | +1        | 0          | NEG (unchanged) |
| imx581 4-001a csid2    | +1        | 0          | NEG (unchanged) |
| imx615 3-0010 csid4    | +1        | 0          | NEG (front) |
Readback (`camif-frame-cfg-readback.out` md5 `39ed36d1`):
`CSID0/1/2 0171 camif-frame-cfg(0x528): read 0x00000000` x2 per
instance = the cell accepts the write and sits at 0, matching
the 0159 reference log exactly.

== Closed axes + next (0172+) ===================================
Closed now: RDI_CFG0 bit8/bit9/DT_ID (0160-0162), top-bank
static (0163), RUP_AUP_CMD (0164), RDI_CFG1 x3 (0165/0169/
0170), EPOCH_IRQ_CFG 0x52C (0166), halt-status (0167),
byte-cntr discriminator (0168), camif_frame_cfg 0x528 (0171).
**Every named per-RDI write cell of cam_ife_csid780.h
:651-:683 is now A/B'd - CSID-side named route EXHAUSTED.**
multi_vcdt_cfg0 0x50C checked offline first (ver2 :3835-3859):
the vendor writes it ONLY when
`cid_data->vc_dt[CAM_IFE_CSID_MULTI_VC_DT_GRP_1].valid`
(VC1<<shift | DT1<<shift | en), and 0159 logs NO vcdt line for
any rear lens -> the reference cell stays reset 0, same weak
class as 0171; skip unless a multi-VC session appears in the
reference logs. 0172 = CSIPHY window: vendor cells
0x1084/0x0EA0/0x0E30/0xE20 (0163 proved the wire/C-PHY decode
works on the CSID side, so the remaining candidate for
CSID1/2 receiving zero SOF/EOF is PHY-side lane/period
programming differing per CSI-phy instance).
