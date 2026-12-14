# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0162 A/B - CONCLUSIVE NEG (2026-12-14, run 118, boot 72,
# series 106, ko afc6f0a1/96683c7a409d): forcing the NAMED
# RDI_CFG0_DT_ID field (bits 28:27) to 1 on the 0160+0161 base
# (configure 0x082b2240 / stream 0x882b2240, BIT(27) read back
# on CSID0/1/2) does NOT change the rear +1/0 B signature;
# control ov64b/csid0 stays byte-identical PASS. DT_ID axis
# closed. Remaining low-half delta = UNNAMED bit23 -> 0163.

== Hypothesis (from 0159 re-decode) ============================
The 0159 per-lens table logs per-stream cfg0: lyt808/imx615
RDI_0 0x2b2240 (DT_ID bits[28:27] = 0) but imx581 RDI_1
0x8342240 and ov64b tele RDI_1 0x9ab2240 -> (0x834>>8)&7 = 1,
(0x9ab>>8)&7 = 1: the WORKING stack runs those streams with
RDI_CFG0_DT_ID = 1 (internal CID = VC<<2|DT_ID = 1, i.e. the
RDI1 data-type id). The fork always writes dt_id = port & 0x03
= 0 (camss-csid-gen3.c:196). 0162 = force dt_id = 1 as ONE
cell on the 0160+0161 base; readback must show configure
0x082b2240 / stream 0x882b2240.

== Build (mini-vm, atlh waffle-build) ==========================
Series 106, log /tmp/waffle-kernel-1797266009.log: 106
`applied:` lines incl. 0160 (104) + 0161 (105) + 0162 (106),
build exit 0 (waffle-wait verdict 0), kernel waffle-voice
9359fc7486. Fresh ko from the MODULE-INSTALL tree
`/work/out-waffle-full/drivers/media/platform/qcom/camss/qcom-camss.ko`
(mtime 16:33, `strings | grep -c '0160 CFG0'` = 1) -> md5
`afc6f0a1939759801c2920f5ce016e55`, sha256 `96683c7a409d`.
md5 chain /tmp -> /tmp/opencode -> /home/phone -> /usr/lib/
modules post-boot. Patch-format gate: `@@ -193,8 +193,20 @@`
(5+3 old context, 12 added; a 6-vs-8 old miscount reads
`corrupt patch at :31`) - `apply --check` on the 105-patch
container tree before committing.

== Gate results (run 118, boot 72) =============================
`/home/phone/rear-verify-sfmt.sh` (ov64b 56a18a72cfb0),
reargate.out md5 65dd9c54 - BYTE-IDENTICAL to the 0161 run
(65dd9c54): literally zero movement on any lens:
| sensor (bus, csid)     | irq delta | raw bytes  | verdict |
| ov64b 6-0010 csid0     | +11       | 201098240  | PASS (control) |
| lyt808 5-001a csid1    | +1        | 0          | NEG (unchanged) |
| imx581 4-001a csid2    | +1        | 0          | NEG (unchanged) |
| imx615 3-0010 csid4    | +1        | 0          | NEG (front) |
Journal proof (cfg0-dt-id-1-journal.out md5 16a5c1c9):
`CSID0/1/2 0160 CFG0_STB_SEL(0x8): cleared read cfg0=0x082b2240`
(pre-enable: BIT(27) DT_ID=1, bit8=0, bit9=1) and
`CSID0/1/2 stream=1 rdi0 cfg0=0x882b2240 rx-mask=0x01bfb800
buf-mask=0x00004000 rdi-ctrl=0x00000001 top-mask=0x00002001`.

== LATCH map update ============================================
RDI_CFG0 named fields, all on the same base:
- bit8 STB_SEL = 0 (0160) - no effect
- bit9 UNNAMED = 1 (0161) - no effect
- bits[28:27] DT_ID = 1 (0162, BIT(27)) - no effect
FULL verified field decomposition (fork layout :81-:87:
EN 31, DT_ID 28:27, VC 26:22, DT 21:16, decode 15:12,
STB 8, TS_EN 6):
| value                   | EN | DT_ID | VC   | DT   | dec | bits[11:0] |
| vendor lyt808  0x02b2240 | 0 | 0 | 0x00 | 0x2b (RAW10) | 2 | 0x240 |
| vendor imx581  0x8342240 | 0 | 1 | 0x00 | 0x34 (RAW12) | 2 | 0x240 |
| vendor ov64b   0x9ab2240 | 0 | 1 | 0x06 | 0x2b (RAW10) | 2 | 0x240 |
| vendor imx615  0x02b2240 | 0 | 0 | 0x00 | 0x2b (RAW10) | 2 | 0x240 |
| ours 0161      0x002b2240 | 0 | 0 | 0x00 | 0x2b | 2 | 0x240 |
| ours 0162      0x082b2240 | 0 | 1 | 0x00 | 0x2b | 2 | 0x240 |
KEY OBSERVATION: for lyt808 (and imx615) the vendor pre-EN
value 0x02b2240 is now BYTE-IDENTICAL to our 0161 configure
readback 0x002b2240 - RDI_CFG0 is FULLY EXONERATED for the
lyt808 +1/0B signature. The imx581 row's remaining deltas
are DT = 0x34 (RAW12 data_type from its mbus format) and
the ov64b tele row's is VC = 0x06 - both format/route
properties, not free-standing cells; a forced-DT A/B
(0163, low priority) would test whether imx581 actually
emits RAW12 on the wire while our RAW10 RDI filters every
packet out (fits +1 SOF/EOF, 0 BUF_DONE for that lens
only - but NOT the lyt808 case).

== Next (ranked) ===============================================
1. CSID top/IRQ + CSIPHY cells for csid1: RDI_CFG0 fully
   characterized (lyt808 low half byte-identical yet
   +1/0B) - the +1 IRQ delta with 0 BUF_DONE points at
   the CSID top IRQ bank (0x0A8/0x09C unnamed, top-mask
   0x2001 LATCHed) or CSIPHY1 frames; diff the 0159
   vendor CSIPHY1 cells (settle 12600000000, datarate
   685700000, assign 0x210, enable 0x2a) against our
   0130/0132-int-bank probes.
2. 0163 (low priority): force DT=0x34 for the imx581 row
   (RAW12-wire hypothesis, that lens only).
3. CSID-instance DT cells verified CLEAN this session
   (csid0 0xacb8000/601, csid1 0xacba000/603, csid2
   0xacbc000/605 in base sm8650.dtsi vs csid_res_sm8650
   reg/interrupt names; csid3/4 = csid_lite0/1 - the
   front imx615 runs on a LITE CSID, which the vendor
   never does; out of re-scope but pinned).
4. Waydroid route (0158 plan items) idle.
