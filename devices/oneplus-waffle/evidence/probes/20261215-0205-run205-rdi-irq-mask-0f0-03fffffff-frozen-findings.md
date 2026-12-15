# SPDX-License-Identifier: AGPL-3.0-or-later
# 0205 A/B - per-RDI `irq_mask 0xF0` write `0xffffffff`: the
# cell WRITES (readback `0x3fffffff` on every CSID at both
# configures) but the store stays frozen (`538=0x48000008`,
# `520/524=0`, `0EC=0`) - the per-RDI IRQ ENABLE-mask axis is
# CLOSED; also re-confirms the D27 lyt808 ko-regression trap
# (2026-12-15, run 205, boot 117, series 145, camss ko
# `75d22543`, lyt808 `f0bf06de`, imx581 `8283fc41`)

## Hypothesis

0204 exonerated the sensor-side write path (stream-on dump
answers the mode-table words verbatim), so the store axis
returned to the CSID per-RDI bank: 780.h :651-:679 names
`irq_status 0xEC / irq_mask 0xF0 / irq_clear 0xF4 / irq_set
0xF8` for RDI0 and the techpack logs that bank as
`csid%d_buf_done` (cam_ife_csid_hw_ver2.c :7610). The fork
defines 0xEC/0xF4/0xF8 (:68-:72) but NEVER 0xF0; 0163 saw
`0xEC=0x00e11ff8` (BIT23 `RUP_DONE` pending) yet
`0x094/0x07C` BIT13 never latches. If the techpack `irq_mask`
is an ENABLE mask, the hardware reset default (readback
`0x3fffffff` shows all named bits ALREADY enabled, so
`writel(0xffffffff)` is a no-op write of the same word) -
the write should still prove the cell writable and the mask
axis live.

## Patch + swap chain

- `0205-media-camss-csid-gen3-rdi-irq-mask-0xf0-0xffffffff-A-B.patch`:
  `#define CSID_CSI2_RDIN_IRQ_MASK(rdi) (0xF0 + 0x10*rdi)`
  (hunk 1 `-71,4/+71,15`) + ONE `writel(0xffffffff, ...)` at
  the 0174/0190/0199/0200 configure site + `0205
  rdi-irq-mask(0xF0): read 0x... 0EC=...` echo (hunk 2
  `-484,6/+484,13`, applies at 496, offset 12 = post-0203
  drift). Build `1797324444` exit 0 `applied: 0205` = 1;
  camss ko md5 `75d22543393e5fe398aae041b3681a79` 4-hop
  (mini -> `/tmp/opencode` -> `/home/phone` ->
  `/lib/modules/$(uname -r)`), sha256 `4f7bacf1b821` live.
- **Hunk-authoring saga (7 rebuilds, three distinct failure
  classes pinned):** (1) an insertion AFTER the 0167
  `dev_info`'s LAST readl arg line (486) SPLIT the
  multi-line call - `git apply` accepted every shape
  (`-484,6`/`-483,6`/`-486,4`) but the C compiler died at
  the NEXT statement (`:530 expected ')' before ';'` +
  `io.h:287 invalid use of void expression`), far from the
  hunk: the fix is to anchor the additions BETWEEN complete
  statements (after `0x568+0x100*port));` :486, before the
  0168 comment :487), and on a failed compile ALWAYS grep
  the applied tree for the inserted line and read +-10
  lines before theorizing about the hunk. (2) Hand-editing
  `@@` counts after editing the addition list produced
  `corrupt patch at :20/:35` repeatedly - the counts MUST
  be derived mechanically: old = leading+trailing context
  lines, new = old + `grep -c '^+'`. (3) A leading context
  run starting on a blank line remains rejected (0204
  lesson, re-confirmed).
- Swap: `swap-camss-0205.sh` - the 0204 adapter-drift fix
  generalized: ALL four i2c nodes resolved LIVE from
  `/sys/bus/i2c/drivers/<drv>/` (never hardcoded `N-00XX`),
  rebind loop tries adapters 3-6 until success. Reboot after
  `sleep 180` cooldown (boot 117 clean, no CCI `-110`).

## Result (`20261215-0205-run205-reargate.out` + journal)

- `CSID[012] 0205 rdi-irq-mask(0xF0): read 0x3fffffff
  0EC=0x00000000` x6 (every CSID, both configures): 0xF0 is
  WRITABLE (all-ones lands; bits 30:0 = the full named
  per-RDI event set) and the reset default was ALREADY
  `0x3fffffff` - so `0xEC=0x00e11ff8` RUP_DONE pending was
  NEVER mask-blocked: the enable-mask axis is CLOSED by
  direct readout, and `0x094/0x07C` BIT13 non-latch is not
  an IRQ-mask problem.
- Store frozen at every readout: `CSID1 0167 dbg rdi0/isr:
  520=0 524=0 538=0x48000008 53C=0 568=0` (identical to
  0202/0203/0204).
- Controls (boot 117 counters, cumulative-from-boot):
  ov64b `0 -> 3260` then `3260 -> 7290`, raw 201098240 B =
  PASS; lyt808 `0 -> 42377` then `42377 -> 82036`/0 B
  RX-live; imx581 `0 -> 69725` then `69725 -> 139855`;
  imx615 `0 -> 1` then `1 -> 2` + `STREAMON -1`.

## Verdict

**NEG** - `0xF0` writable-but-already-enabled (readback
`0x3fffffff` at configure proves it): the per-RDI IRQ
ENABLE-mask hypothesis is refuted with a direct readout, not
inferred. Combined with 0202 (`0x53C` W1C-like) and 0203
(`0x538` READ-ONLY), the ENTIRE named 780 per-RDI cell list
(0x500-0x568 + 0xEC/0xF0/0xF4/0xF8) is now probed.

## D27 regression trap re-confirmed (lesson, not a finding)

The 0205 build carried lyt808 `f0bf06de` (0204): `ov64b
201098240 B` PASS proves the 0203-camss + 0204-lyt808 combo
is healthy - exactly the combo the 12-13 D27 note flagged as
broken (`+1`/0 B) BEFORE 0133/0139. Any future `+1`/0 B on
this pair = a ko regression, not hardware drift.

## Next (0206)

With every named per-RDI cell probed, the open cells are the
780 COMMON banks: `buf_done_irq_mask 0x90` /
`buf_done_irq_status 0x94` / `buf_done_irq_clear 0x98`
(780.h :1273 area, 0163 read `0x90=0x004000` BIT14) and
`epoch_irq` - global banks never WRITTEN at configure (0200
covered only `RX_IRQ_CLEAR 0xA4`). 0206 = ONE
`writel(0x3fffffff, CSID_BUF_DONE_IRQ_MASK 0x90)` + `0206
buf-done-mask(0x90): read 0x... 094=...` echo.
