# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0163 (2026-12-14, run 119, boot 73, series 107, ko
# 0ba655a3/58782c78289f): READ-ONLY top-IRQ bank dump
# (0x07C-0x0B0) at csid_gen3 configure + in every csid_isr -
# ZERO REGRESSION confirmed (reargate md5 21a7d226: ov64b
# control +11/201098240 B, lyt808/imx581/imx615 +1/0 B) and
# the CSID0(PASS) vs CSID1/2(FAIL) delta NARROWS THE BLOCKER
# TO THE RDI frame-end/BUF_DONE stage: the failing instances
# log the IDENTICAL RX packet status 09C=0x400077 as the
# PASS at the post-stream configure, but 094 (BUF_DONE
# status) and 07C BIT13 never fire and RDI0 irq status is 0.

== Hypothesis tested ===========================================
0162 exonerated RDI_CFG0 (vendor lyt808 pre-EN 0x02b2240 ==
our 0161 readback 0x002b2240). Ranked #1 (0162 record): the
CSID top-IRQ bank - are the UNNAMED cells 0x094/0x098/0x09C/
0x0A8/0x0B0 per-instance different, or is a named status
stage missing? Read-only dump, zero writel, so any delta is
pure hardware state.

== Build (mini-vm, atlh waffle-build) ==========================
Series 107, log /tmp/waffle-kernel-1797267639.log: 107
`applied:` lines incl. 0160(104)+0161(105)+0162(106)+0163
(107), waffle-wait verdict 0. ko from the MODULE-INSTALL tree
`/work/out-waffle-full/.../qcom-camss.ko` (mtime 17:01,
`strings | grep -c 0163` = 2) -> md5 `0ba655a302bea2cff6e84cac962a6b0b`,
sha256 `58782c78289f`. md5 chain /tmp -> /tmp/opencode ->
/home/phone -> /usr/lib/modules post-boot (identical at all
4 hops). Patch-format: `@@ -241,9 +241,28 @@` +
`@@ -398,7 +398,24 @@` `git apply --check` OK on the
post-0162 container tree BEFORE committing. PITFALL
re-pinned: extracting with `sh -c "ls; strings; cat" > ko`
corrupts the binary when an earlier sub-command errors -
use a dedicated `podman run ... cat /work/...ko > file`
(first attempt hashed 9c36266f/1032837 B stale, clean
re-extract matched the in-container 0ba655a3/1032600 B).

== Register map resolved (fork #defines :30-:105) ==============
0x07C TOP_IRQ_STATUS (BIT0 RESET_DONE, BIT13 BUF_DONE)
0x080 TOP_IRQ_MASK   0x094 BUF_DONE_IRQ_CLEAR (NOT status!)
0x084 TOP_IRQ_CLEAR  0x098 BUF_DONE_IRQ_SET
0x088 TOP_IRQ_SET    0x09C CSI2_RX_IRQ_STATUS
0x090 BUF_DONE_IRQ_MASK  0x0A0 CSI2_RX_IRQ_MASK
0x0A4 CSI2_RX_IRQ_CLEAR  0x0A8 CSI2_RX_IRQ_SET
0x0B0 UNNAMED (reads 0 everywhere)
RDI_CFG0(rdi)=0x500+0x100*rdi, RDI_CTRL=0x504, RDI_CFG1=0x510
RUP_AUP_CMD=0x18, RDIN_IRQ_STATUS(rdi)=0xEC+0x10*rdi.

== Key delta (20261214-0163-run119-top-bank-journal.out md5 2b01df0c) ==
Per-instance samples (cfg = at configure, isr = inside the
handler):
| sample            | 07C    | 080    | 090    | 094    | 09C      | 0A0      |
| CSID0 cfg (pre-stream) | 0x0 | 0x2001 | 0x4000 | 0x0    | 0x0      | 0x1bfb800 |
| CSID0 isr (streaming)  | 0x2000 | 0x2001 | 0x4000 | 0x4000 | 0x400077 | 0x1bfb800 |
| CSID0 cfg (post-stream)| 0x0 | 0x2001 | 0x4000 | 0x4000 | 0x400077 | 0x1bfb800 |
| CSID1 cfg (pre-stream) | 0x0 | 0x2001 | 0x4000 | 0x0    | 0x0      | 0x1bfb800 |
| CSID1 isr (only 1)     | 0x1  | 0x2001 | 0x4000 | 0x0    | 0x0      | 0x1bfb800 |
| CSID1 cfg (post-stream)| 0x0 | 0x2001 | 0x4000 | 0x0    | 0x400077 | 0x1bfb800 |
| CSID2 cfg (post-stream)| 0x0 | 0x2001 | 0x4000 | 0x0    | 0x400077 | 0x1bfb800 |
| CSID4 isr              | 0x1  | 0x2001 | 0x2    | 0x0    | 0x0      | 0x1bfb800 |
FINDINGS:
1. EVERY configuration cell is per-instance IDENTICAL between
   the PASS CSID0 and FAIL CSID1/2 (080=0x2001 top mask,
   090=0x4000 BUF_DONE mask, 0A0=0x1bfb800 RX mask; 088/098/
   0A8/0B0 all 0). No static top-bank cell explains the gap.
2. CSID1/2 CSI2_RX_IRQ_STATUS 0x09C reaches the EXACT
   0x400077 packet pattern of the PASS CSID0 at the
   post-stream configure -> the CSIPHY->CSID wire, C-PHY
   decode and short/long packet reception WORK on the
   failing lenses; CSIPHY timing cells are NOT the blocker.
3. The failure is precisely: 094 BUF_DONE never sets, 07C
   stays 0x1 (RESET_DONE) and RDIN_IRQ_STATUS(0) 0xEC reads
   0x00000000 (no RUP_DONE BIT23, no frame bits) vs CSID0
   0xEC = 0x00e11ff8 - the RDI channel stage between packet
   reception and frame-end/reg-update commit is where
   lyt808/imx581 stall.
4. CSID4 (front, LITE) shows 090=0x2 (BUF_DONE offset 0 for
   lite) - lite-vs-full difference pinned again.

== Ranked next single-cell A/B (0164) ===========================
0159 per-lens table logs the vendor's CSID RUP_AUP_CMD
commits: `rup_aup_mup = 0x110011` (RDI0: BIT(0)|BIT(4)|
BIT(20)) and `+0x350035` (RDI1: BIT(16)|BIT(20)|BIT(24)) in
working sessions. The fork's macro is
`CSID_RUP_AUP_RDI(rdi) = (BIT(4)|BIT(20)) << rdi` ->
RDI0 commit = 0x10010, MISSING BIT(0); RDI1 = 0x100010,
MISSING BIT(16)... but note the vendor RDI1 half 0x350035
= bits 0,1,4,5,16,17,20,21 - the fork's RDI1 shift gives
bits 20/4 only. 0164 = force the NAMED RUP_AUP_CMD RDI0
cell to the vendor 0x110011 form (add BIT(0) to the macro
result for rdi=0) on the 0160+0161+0162+0163 base; readback
via a new `0164 rup-aup` line at csid_subdev_reg_update.
Caveat pinned: ov64b PASSES on RDI_1 in the vendor table
where the fork's shifted macro matches the vendor's bit
pattern shape, so BIT(0) matters for the RDI0 commit path
specifically; this is the last named CSID-side cell with a
logged vendor delta.
SECOND candidate (weaker): CSID_CSI2_RX_CFG0 (0x200)
`CSI2_RX_CFG0_NUM_ACTIVE_LANES` bits[1:0] - our
configure-rx logs lanes=3 for every CSID (0x01102102 family
bits[1:0]=3?) vs the vendor CSIPHY `lane_enable:0x2a`
(0b101010 = 3 pairs active) - both mean 3; no delta.
DT=0x34 RAW12 forced-DT (old 0163 idea) DEMOTED: the 0159
table's FIRST imx581 RDI_0 cfg0 = 0x2b2240 (RAW10, shared
session) - the 0x8342240 RDI_1 row belongs to the
second-ensor stream, not the lens's RDI0.

== LATCH map update ============================================
CSID top bank: 0x07C/080/084/088/090/094/098/09C/0A0/0A4/
0A8/0B0 all read IDENTICAL across CSID0(+) and CSID1/2(-)
as static config; the dynamic status (094, 07C BIT13, 0xEC)
is the only delta -> blocker = RDI frame-end commit stage.
RDI_CFG0 axis CLOSED (0160/0161/0162). Next: RUP_AUP_CMD
0x18 named cell (0164).
