# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0131 (2026-12-14, boot 46, run 93): FIRST CSID-side
# named-cell A/B (0129 PREP candidate 1, top of the
# re-ranked never-written list after 0130 EXHAUSTED the
# executed-path PHY re-map cells) - CSID_CSI2_RX_IRQ_MASK
# (0xA0) on the EXECUTED camss-csid-gen3.c. SPLIT VERDICT -
# POSITIVE as instrumentation (0xA0 LATCHES 0x1bfb800 on
# ALL four CSIDs incl. the lite core), NEGATIVE for the
# streaming signature (still +1/0 B) - 0xA0-at-0x01bfb800
# CLOSED; next 0132 = the is_lite-skipped CSID_IO_PATH_CFG0
# wrapper write.

== Scope ==================================================
0131 = 0130 series + one write in `csid_reset()` of the
gen3 file: `CSID_CSI2_RX_IRQ_MASK` (fork :45 = 0xA0) =
**0x01bfb800**, the value upstream itself names
`CSI2_RX_IRQ_ERROR_MASK` (sa8775p `[PATCH 33/45]`, 0129
online corroboration) - the only source-named non-zero
value for 0xA0. Placed after the `CSID_TOP_IRQ_MASK`
write = where techpack touches the RX irq bank at enable
(`cam_ife_csid_hw_ver2.c:5207` neighborhood);
`CSID_TOP_IRQ_MASK` stays `0x2001` (no rx bit) so the
enabled error bits cannot storm the top IRQ. Inline 0131
dev_info = latch proof.
PREP nuance pinned at build time: techpack 6.1 writes
`irq_mask_all = 0xFFFFFFF` to `irq_clear_addr = 0xA4` at
enable (`:5207`; addresses `cam_ife_csid_lite780.h:490-493`,
value `:523`) and only `0x0` to 0xA0 at stop (:5845) -
techpack leaves 0xA0 at HW default too; 0xA4-clear-all is
the recorded refinement variant.
Patch `de56626` md5 `939add46`, series `18ce1169` 82
entries; build `1797241878` exit 0, `applied: 0131` line
82/82, volume `qcom-camss.ko 6e54adc96d6e50cca2fd5d6d8acac7b1`
(hop-verified, HANDOFF `9f96617`).

== Boot 46 verification ===================================
`uptime -s` 2026-12-14 10:57:29, `up 0 minute`, RTC
10:57:59 - fresh boot + fresh RTC. Disk kos: qcom-camss
`6e54adc9` (NEW), imx615 `7e9c998c`, ov64b `e82325d0`
(single variable). Cold boot clean: `ov64b 6-0010: id
0x6442` + `imx615 3-0010: id 0x0615 fab 0xb4` (10:56:17),
no `-110`.

== ko-authenticity gate + rear gate (CONTROL) =============
Gate: `SEN=imx615 3-0010`, `--get-format` ACTIVE `3280x1856
crop:(0,608)/6560x3712`.
Rear `20261214-0131-run93-reargate.out` md5 `fd8f2027` -
**the live-path control HELD**: ov64b delta +11 /
201098240 B, lyt808/imx581 +1/0 B. This md5 is
byte-identical to the run-88 `V0=[/dev/video0]` variant
(`fd8f2027` in the 0125 entry): the diff vs run-92
`543d0b35` = ONLY the racy `V0=[/dev/video0]` enumeration
line + the fresh-boot `0 -> 11` counters (run 92's
`1 -> 12` was the ordering artifact) - no numeric or
behavioral change from the 0xA0 write on the working
rear csid0.

== The 0131 readout (10:59:03) ============================
`20261214-0131-run93-rx-irq-mask.out` + journal grep:
- **`CSID4 0131 RX_IRQ_MASK(0xA0): wrote 0x01bfb800 read
  0x1bfb800`** - 0xA0 LATCHES on the lite core (not
  RAZ/WI). Also `CSID0/1/2 0131 ...: 0x1bfb800` (10:58:13/
  :19/:35) - the write executes on every CSID instance of
  the shared gen3 ops, as predicted.
- 0110 stream readout confirms the cell through the whole
  path: `CSID4 stream=1 rdi0 cfg0=0x802b2140
  rx-mask=0x01bfb800 buf-mask=0x00000002 rdi-ctrl=0x00000001
  top-mask=0x00002001` - first time `rx-mask` is
  non-zero in any run.
- Streaming signature UNCHANGED: `configure-rx
  cfg0=0x00532103 cfg1=0x00000001 cphy=0 lanes=4
  assign=0x3210 phy=4`; `ISR top=0x00000001 rx=0
  buf_done=0 en_vc=0x1`; `HW Version = 0x00`; csid4
  `+1`, `raw 0 bytes`, window `10:59:03..10:59:18`.
- Note `rx=0x00000000` in the ISR even with rx-mask
  enabled: with no packets arriving (upstream), the RX
  status stays silent - consistent, not new information.

== Verdict =================================================
0131 named-cell A/B - SPLIT:
- POSITIVE (instrumentation): CSID-side 0xA0 EXISTS and
  LATCHES 0x01bfb800 on all four CSIDs incl. CSID4-lite;
  the 0110 `rx-mask` readback moved from 0x00000000
  (HW default, 0129 mainline parity) to 0x01bfb800.
- NEGATIVE (subject): enabling the RX error interrupt
  mask does not move the signature - csid4 `+1`/0 B,
  `en_vc=0x1`/`rx=0`. **0xA0-at-0x01bfb800 CLOSED.**
- The live-path control held exactly (rear +11/201098240
  B, gate md5 back to the known `fd8f2027` variant),
  proving the shared-gen3 write is regression-free.
- Next (0132, 0129 PREP candidate 2): the biggest
  live-vs-dead asymmetry - un-skip the `is_lite` early
  return in `__csid_configure_wrapper` (:164) and write
  `CSID_IO_PATH_CFG0` (OUTPUT_IFE_EN | INTERNAL_CSID) at
  `csid_wrapper_base` for CSID4, which the working rear
  csid0 DOES write. Alternate refinement if a re-rank
  needs it: techpack's `0xA4 = 0xFFFFFFF` clear-all at
  enable (:5207) as a 0131b value variant.

== State ==================================================
Live kos: qcom-camss `6e54adc9`, imx615 `7e9c998c`, ov64b
`e82325d0`. Revert: `qcom-camss-0130-live.ko
83973fa40eb269498e8b3cb7111b6a21` + chain 0128 `a4fe9798`/
0127 `2eb31de2`/0126 `5147b6e5`/0125 `067d4bed`/0124
`c9ab2714`/0123 `eff1b677`/0122 `514d4bfe`/0121 `8e1bec8b`/
0120 `54250b8e`/0119 `12647141`/0118 `08c1b5c7` + imx615
chain (`imx615-0116-live 73af1bca`, `0115 eceb6d44`,
`0113 78b43bd3`, phantom `d3ae74fa`).
