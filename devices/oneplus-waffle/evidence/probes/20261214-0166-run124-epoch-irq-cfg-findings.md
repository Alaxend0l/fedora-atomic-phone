# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0166 A/B - CONCLUSIVE NEG (2026-12-14, run 124, boot 79,
# series 110, ko 4dd7a3c1/e598ee4e80aa): the FIRST downstream-only
# named cell cracked from the offline vendor techpack - CSID780
# EPOCH_IRQ_CFG (0x52C + 0x100*rdi) written 0x2e70000
# (0159 epoch_cfg 0x2e7 << cam_ife_csid_hw_ver2.c epoch0_shift_val
# 16) at configure, readback `CSID0/1/2 0166 epoch-irq-cfg(0x52C):
# read 0x02e70000` on every instance - and the rear +1/0 B
# signature does NOT move; reargate md5 21a7d226 BYTE-IDENTICAL to
# the 0163/0164 gate (5th consecutive zero-movement capture).
# EPOCH_IRQ_CFG axis CLOSED; 0x528 camif_frame_cfg remains the
# last untouched named per-RDI cell from the same table.

== Hypothesis (0163-0165 + techpack mirror) ====================
All upstream-side NAMED RDI cells closed (0160-0165) while 094
BUF_DONE / 07C BIT13 / 0xEC RDIN status stay 0 on CSID1/2 despite
the identical RX status 09C=0x400077. The offline techpack
(lineage-22.2 d87faa4443) cam_ife_csid780.h :651-:663 names the
CSID780 per-RDI map: irq_status 0xEC / cfg0 0x500 / cfg1 0x510
(fork-identical) plus camif_frame_cfg_addr 0x528 and
epoch_irq_cfg_addr 0x52C the fork NEVER touches;
cam_ife_csid_hw_ver2.c :4394 writes `epoch_cfg <<
epoch0_shift_val(16)` to 0x52C before streaming and 0159 logs
`epoch_cfg = 0x2e7` in every working session. If the CAMIF epoch
config gated the RDI frame-end latch, 094/07C/0xEC would move.

== Build (mini-vm, atlh waffle-build) ==========================
Series 110, log /tmp/waffle-kernel-1797269820.log: 110
`applied:` lines incl. 0166 (`applied: 0166` = 1), waffle-wait
verdict 0. ko from the module-install tree (mtime 17:37,
`strings | grep -c 0166` = 1) -> md5 `4dd7a3c19653427a3faaafd63fdc4b59`,
sha256 `e598ee4e80aa`; md5 chain mini-vm -> /tmp/opencode ->
/home/phone -> /usr/lib/modules identical at all 4 hops.
Patch-format gates: `@@ -111,8 +111,21 @@` + `@@ -291,8 +291,17 @@`
- THREE mis-drafts pinned: new-budget undercount 20-vs-21 read
`corrupt patch :54` (header consumed as context), then the tree's
SUBSAMPLE macros are the 0061-era `(0x348/0x34C + 0x100*(rdi))`
7-tab form (NOT the pre-patch 0x3094/0x3098 + 0x200 6-tab text),
then a sed fix dropped the leading context space -> `corrupt
patch :36`. Recount BOTH budgets and diff context bytes against
the CURRENT container tree before shipping.

== False-alarm regression (runs 122-123, boots 76-77) ==========
First 0166 boot: `ov64b 6-0010: Error reading reg 0x300b: -110`
(failed to find sensor) at early probe -> media-graph link setup
broke -> VIDIOC_STREAMON -1 (Broken pipe) on ALL FOUR sensors
(0 configure_stream lines; `ov64b-probe-110.out` md5 2ec2acdb),
reproduced on boot 77. A/B revert to the 0165 ko (boot 78) ->
`OmniVision OV64B identified` immediately. Re-swapping the SAME
0166 ko md5 4dd7a3c1 (boot 79) -> ov64b identified + full PASS
pattern. VERDICT: transient i2c flakiness on the ov64b bus at
boot (0110-family host i2c window), NOT a 0166 code regression -
the new writel is unreachable before configure_stream, which
never ran. Lesson pinned: a probe-stage -110 + Broken-pipe
cascade across ALL sensors can mimic a ko regression; check
`grep -c 0166` (0 readbacks) + revert-A/B + same-ko re-test
before condemning an axis.

== Gate results (run 124, boot 79) ============================
`reargate.out` md5 `21a7d226` - BYTE-IDENTICAL to the 0163 and
0164 gates (5th consecutive zero-movement capture):
| sensor (bus, csid)     | irq delta | raw bytes  | verdict |
| ov64b 6-0010 csid0     | +11       | 201098240  | PASS (control) |
| lyt808 5-001a csid1    | +1        | 0          | NEG (unchanged) |
| imx581 4-001a csid2    | +1        | 0          | NEG (unchanged) |
| imx615 3-0010 csid4    | +1        | 0          | NEG (front) |
Readback proof (`epoch-irq-cfg-readback.out` md5 0dff17a4):
`CSID0/1/2 0166 epoch-irq-cfg(0x52C): read 0x02e70000` = the
exact 0159 epoch_cfg(0x2e7)<<16 value on every streaming
instance; CSID4 (lite) does not reach the cell in this capture.

== Closed axes + ranked next (0167) ===========================
Named CSID cells A/B'd now: RDI_CFG0 bit8/bit9/DT_ID (0160-
0162), top-bank static (0163), RUP_AUP_CMD (0164), RDI_CFG1
crop (0165), EPOCH_IRQ_CFG 0x52C (0166).
0167 candidates from the SAME cam_ife_csid780.h :651-:663 table:
1. camif_frame_cfg_addr 0x528 = 0159 `frame_cfg 0x0` (the only
   remaining untouched NAMED per-RDI cell; write 0x0 + readback
   - weak since 0 is the reset value, so pair with the
   debug_camif_1/0 0x538/0x53C READOUT first);
2. READ-ONLY dump of the debug cells 0x538/0x53C
   (debug_camif_1/0), 0x508 debug_clr_cmd, 0x568 debug_halt_status
   at configure + ISR: debug_halt_status 0x568 would NAME the
   stuck CAMIF/RDI sub-stage on CSID1/2 directly - read-only,
   zero risk, ranked #1 (0163-style).
