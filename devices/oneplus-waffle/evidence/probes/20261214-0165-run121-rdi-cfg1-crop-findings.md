# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0165 A/B - CONCLUSIVE NEG (2026-12-14, run 121, boot 75,
# series 109, ko f3163b77/f10cb393475d): RDI_CFG1 (0x510) set to
# the upstream "Fix RDI streaming for CSID GEN3" value
# PACKING_MIPI|PIX_STORE|DROP_H|DROP_V|CROP_H_EN|CROP_V_EN with
# NO crop-window registers written - readback `CSID0/1/2 0165
# RDI_CFG1(0x510): wrote crop read 0x00008580` on EVERY instance
# - and the rear +1/0 B signature does NOT move; the only delta
# vs the 0164 capture is the /dev/videoN enumeration order line
# (V0=video2 vs video0), all sensor lines byte-identical (4th
# consecutive zero-movement gate). RDI_CFG1 crop-enable axis
# CLOSED; all named CSID-side cells with vendor/upstream deltas
# are now A/B'd.

== Hypothesis (0163 + 0165 research) ==========================
0163 localized the stall to the RDI frame-end latch (094
BUF_DONE / 07C BIT13 / 0xEC RDIN RUP_DONE stay 0 though the RX
status 09C=0x400077 matches the PASS). Upstream v3 4/5
(O'Donoghue 2026-04-07, Fixes: d96fe1808dcc, Cc stable,
Reviewed-by Zapolskiy/Poulain) commits RDI_CFG1 =
PACKING|PIX_STORE|DROP_H|DROP_V|CROP_H_EN|CROP_V_EN with no
frame/crop windows written - the fork writes 0x8400. If an
explicit (empty = full-frame) crop bound were the frame-end
gate, 094/07C/0xEC would move on CSID1/2.

== Build (mini-vm, atlh waffle-build) =========================
Series 109, log /tmp/waffle-kernel-1797269103.log: 109
`applied:` lines incl. 0165 (`applied: 0165` = 1), waffle-wait
verdict 0. ko from the module-install tree (mtime 17:25,
`strings | grep -c 0165` = 1) -> md5 `f3163b772aa5ab19c3a750b60a260367`,
sha256 `f10cb393475d`; md5 chain mini-vm -> /tmp/opencode ->
/home/phone -> /usr/lib/modules identical at all 4 hops.
Patch-format gate: `@@ -275,7 +275,23 @@` - first draft
anchored at `:273` read `patch failed :273` because in the
post-0163/0164 tree :273 is the 0163 top-bank dev_info TAIL,
not the CFG0 writel (the 0164 +9 shift at :34 moved everything);
re-anchor context at the `val = RDI_CFG1_PACKING_FORMAT_MIPI;`
block, `git apply --check` OK on the post-0164 container tree
before committing.

== Gate results (run 121, boot 75) ============================
`reargate.out` (md5 7b0aa69b; diff vs the 0164 gate = ONLY the
`V0=[/dev/videoN]` enumeration-order line, all sensor lines
identical):
| sensor (bus, csid)     | irq delta | raw bytes  | verdict |
| ov64b 6-0010 csid0     | +11       | 201098240  | PASS (control) |
| lyt808 5-001a csid1    | +1        | 0          | NEG (unchanged) |
| imx581 4-001a csid2    | +1        | 0          | NEG (unchanged) |
| imx615 3-0010 csid4    | +1        | 0          | NEG (front) |
Readback proof (`crop-readback.out` md5 e7cc5ad6):
`CSID0/1/2 0165 RDI_CFG1(0x510): wrote crop read 0x00008580` =
BIT15|BIT10|BIT8|BIT7|BIT6|BIT5 = the upstream 0x8580 form on
EVERY instance (pre-EN readback; EN BIT31 set later via
RDI_CTRL read-modify-write).

== Closed axes (all named CSID cells now A/B'd) ===============
- RDI_CFG0 bit8 (0160) / bit9 (0161) / DT_ID (0162) - closed
- top bank 0x07C-0x0B0 static identical (0163 readout)
- RUP_AUP_CMD 0x18 AUP BIT(0) (0164) - closed
- RDI_CFG1 0x510 CROP_H_EN|CROP_V_EN upstream form (0165) - closed
=> the 094/07C-BIT13/0xEC frame-end stall is NOT gated by any
NAMED RDI_CFG0/CFG1/RUP_AUP/top-bank cell the fork or upstream
defines.

== Ranked next single-cell A/B (0166) =========================
The 0159 vendor logs per-session `frame_cfg = 0x0` +
`epoch_cfg = 0x2e7` (0x534/0x2E4 family in downstream techpack
CAMX debug names) - the fork defines NO FRAME_BASE/FRAME_CFG/
EPOCH macro (grep of camss-csid-gen3.c :30-:130 = none) and
never writes them, while RDI frame-end (094 BIT14 =
BUF_DONE_IRQ_STATUS_RDI_OFFSET 14) is the ONLY stage still
stuck. Candidate 0166: write EPOCH/frame-window named cells if
the offsets can be anchored from the offline techpack mirror
(lineage-22.2 d87faa4443 camss-csid.h), ONE offset per A/B.
Alternative lead if offsets unverifiable: CSID_CSI2_RX_CFG0
(0x200) NUM_ACTIVE_LANES bits[1:0] vs vendor lane_enable 0x2a
shape (0163 configure-rx logs lanes=3 -> verify readback
delta first), or the C-PHY link_freq band axis demoted by
0163's 09C=0x400077 RX-equality proof.
