# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0168 A/B - INCONCLUSIVE (BASELINE INVALID) (2026-12-14,
# run 127, boot 82, series 112, ko d2669863/a37d749207ba): armed the
# vendor CAMIF ping-pong byte counters per the offline techpack
# (cam_ife_csid780.h :655 debug_clr_cmd_addr = 0x508 x :736
# debug_byte_cntr_rst_shift_val = 2 -> writel(BIT(2),
# 0x508 + 0x100*rdi) at configure) and dumped 0x520/0x524 at
# configure + per-ISR. Readback `0168 cntr-arm rdi0: 508=0x000004`
# proves the arm bit landed on CSID0/1/2 - yet 0x520 = 0x524 =
# 0x000000 EVEN on the PASSing CSID0 delivering 201098240 bytes.
# The CSID0 PASS baseline is INVALID (counters never increment on
# this hardware/fork combination or need an enable the techpack
# table does not name), so the CSID1/2 zeros prove nothing about
# "no bytes reach CAMIF" vs "bytes flow, frame-end never
# latches". reargate md5 21a7d226 BYTE-IDENTICAL (7th consecutive
# zero-movement capture); the 0x508 BIT2 write itself caused no
# regression.

== Hypothesis (0167 follow-up) =================================
0167 found debug_byte_cntr_ping/pong (0x520/0x524) = 0 even on
the PASSing CSID0 - inert until armed. The same table names
debug_clr_cmd_addr 0x508 (:655) and
debug_byte_cntr_rst_shift_val 2 (:736): BIT(2) should
reset/arm the counters so a PASS baseline (CSID0 counting
bytes) calibrates the FAIL instances. If CSID1/2 counted 0
while CSID0 counted ~200 MB, "no payload bytes reach CAMIF"
would be proven; if they counted but 094/07C-BIT13/0xEC stay
0, "frame-end never latches" would be proven.

== Build (mini-vm, atlh waffle-build) ==========================
Series 112, log /tmp/waffle-kernel-1797271340.log: 112
`applied:` lines incl. 0168 (`applied: 0168` = 1), waffle-wait
verdict 0. ko from the module-install tree (mtime 18:02,
`strings | grep -c 0168` = 2) -> md5
`d26698632f1926b47b3487c06df2670e`, sha256 `a37d749207ba`; md5
chain mini-vm -> /tmp/opencode -> /home/phone -> /usr/lib/modules
identical at all 4 hops. Patch-format pitfall re-pinned: the new
side budget MUST count leading context + added + trailing
context - declaring 13 for 3+10+3 read `corrupt patch :46` AT
THE NEXT HEADER (git consumes the header as a hunk line);
old-start off-by-one 334-vs-332 alone still applies via search,
but keep starts exact.

== False-alarm repeat (run 126, boot 81) =======================
First 0168 boot hit the 0166-pinned transient i2c flakiness
again: `ov64b 6-0010: Error reading reg 0x300b: -110` at early
probe -> Broken-pipe STREAMON on ALL FOUR sensors with ZERO
`0168 cntr-arm`/0166/0167 configure readbacks (configure_stream
never ran). Per the 0166 lesson NO ko was condemned: plain
reboot (boot 82) -> all sensors identified, full pattern. The
0166 revert-A/B evidence already rules out ko causality for
this signature.

== Gate + readout (run 127, boot 82) ===========================
`20261214-0168-run127-reargate.out` md5 `21a7d226` -
BYTE-IDENTICAL to the 0163/0164/0166/0167 gates (7th
consecutive zero-movement):
| sensor (bus, csid)     | irq delta | raw bytes  | verdict |
| ov64b 6-0010 csid0     | +11       | 201098240  | PASS (control) |
| lyt808 5-001a csid1    | +1        | 0          | NEG (unchanged) |
| imx581 4-001a csid2    | +1        | 0          | NEG (unchanged) |
| imx615 3-0010 csid4    | +1        | 0          | NEG (front) |
Readout (`20261214-0168-run127-byte-cntr-readout.out` md5
`120c14b6`):
| instance | sample        | 508      | 520 | 524 |
| CSID0 (PASS) | cfg rdi0 x2 | 0x000004 | 0 | 0 |
| CSID0 (PASS) | isr x2      | -        | 0 | 0 |
| CSID1 (FAIL) | cfg rdi0 x2 | 0x000004 | 0 | 0 |
| CSID1 (FAIL) | isr x1      | -        | 0 | 0 |
| CSID2 (FAIL) | cfg rdi0 x2 | 0x000004 | 0 | 0 |
| CSID2 (FAIL) | isr x1      | -        | 0 | 0 |
| CSID4 (front)| isr x1      | -        | 0 | 0 |
`508=0x000004` = BIT(2) readback confirms the arm write reached
the cell on every streaming instance. Yet 0x520/0x524 stay 0
across configure AND every ISR on CSID0 WHILE it delivers 201 MB
- the counters do not increment on the PASS path, so the
diagnostic axis is UNUSABLE as modeled from the techpack table
(rst bit != enable, or the counters need a test_bus/debug-mode
enable the header does not name in this window). VERDICT:
INCONCLUSIVE - axis closed as a measurement tool, no regression.

== Closed axes + ranked next (0169) ============================
Closed: RDI_CFG0 bit8/bit9/DT_ID (0160-0162), top-bank static
(0163), RUP_AUP_CMD (0164), RDI_CFG1 crop (0165), EPOCH_IRQ_CFG
0x52C (0166), halt-status hypothesis (0167), byte-cntr
discriminator (0168, baseline invalid).
0169 candidates from the same cam_ife_csid780.h :651-:683 table:
1. camif_frame_cfg 0x528 + 0159 value: the LAST untouched named
   per-RDI WRITE cell. 0159 logs `frame_cfg 0x0` per working
   session, but the 0159 dump also prints composite fields -
   re-decode the 0159 `camif_frame_cfg` line for the exact
   non-zero composition (if any) and write it at (0x528 +
   0x100*rdi) with readback;
2. hcrop/vcrop 0x550/0x554 full-window values (sensor width/
   height << shift) PAIRED with the 0165 CROP_H_EN|CROP_V_EN -
   0165 enabled crop without ever programming the window; a
   zero window + crop-EN could zero the RDI line counter that
   feeds the frame-end latch on CSID1/2 (CSID0 unaffected if
   its crop path ignores 0). This is the strongest surviving
   mechanistic hypothesis on the named map;
3. multi_vcdt_cfg0 0x50C (multi-VC virtual channel data
   routing) - 0159 logs per-VC config;
4. CSIPHY-side vendor cells 0x1084/0x0EA0/0x0E30/0xE20 if the
   named CSID map exhausts.
