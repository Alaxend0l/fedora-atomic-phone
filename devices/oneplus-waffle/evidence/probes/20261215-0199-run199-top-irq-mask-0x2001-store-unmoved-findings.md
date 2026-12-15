# SPDX-License-Identifier: AGPL-3.0-or-later
# 0199 A/B — `CSID_TOP_IRQ_MASK 0x80: 0x1 -> 0x2001` (healthy
# CSID0's own word) at the 0174/0190 configure site: readback
# x6 PROVEN and the pending `07C=BIT2` cleared, but the store
# bank is unmoved (`520/524=0`, `538=0x48000008`, `568=0`) and
# lyt808 stays 0 B — the top-bank IRQ state was NOT the store
# blocker (2026-12-15, run 199, boot 110, series 140, camss ko
# `2f21c52d`, lyt808 `0f035c72`, imx581 `8283fc41`)

## Hypothesis

The 0197 boot's 0163 top-bank dump (780.h :1268-:1271) showed
the last named WRITABLE differential between healthy CSID0
(`080=0x002001`) and broken CSID1 (`080=0x000001`, the 0154
STOP value): with BIT2 pending at `07C=0x4` masked out of 0x1,
the :627-:628 ISR `readl STATUS -> writel CLEAR` path could
never clear it. Writing the healthy word on every configure
should unmask the top error, let the ISR clear it, and (if the
stuck top state gated RDI store) latch `buf_done`.

## Patch + swap chain

- `0199-media-camss-csid-gen3-top-irq-mask-0x80-0x2001-A-B.patch`:
  one `writel(0x2001, csid->base + CSID_TOP_IRQ_MASK)` (:49) +
  `0199 top-irq-mask(0x80)` readback after the 0190 block at
  :420. Self-A/B: CSID0/CSID2 already held 0x2001 (idempotent).
- **Patch-build lesson (took 6 attempts):** hand-typed hunks
  kept failing (`corrupt at :31` missing `diff --git/---/+++`,
  `:35`/`:36` context lines missing the single leading SPACE
  before the tab, `patch does not apply` under default `-C3`
  fuzz because the hunk had 6 top context lines and ZERO
  trailing context — `-C1/-C2` masked that). Final workflow:
  `build-0199-body.sh` IN CONTAINER extracts context lines
  mechanically (`sed -n '420,425p' | sed 's/^/ /'` + trailing
  `426,428`) and printf-builds the additions -> `BODY-OK`, then
  the local message + `diff --git` header + generated body =
  APPLY-OK (`@@ -420,9 +420,21 @@`).
- Build `1797316538` exit 0 `applied: 0199` = 1; camss 1043032 B
  md5 `2f21c52daf949d945f5465029db52f35` 4-hop;
  `swap-camss-0199.sh` + reboot (boot 110, `07:36:58`); post-boot
  re-pins lyt808 `0f035c72` + imx581 `8283fc41` (hot-swaps).

## Result (`20261215-0199-run199-reargate.out` + journal)

- Write-path proof: `CSID[012] 0199 top-irq-mask(0x80): read
  0x00002001` x6 (all three CSIDs).
- The hypothesized mechanism is CONFIRMED at the top bank:
  CSID1's configure-time `0163` dump now shows `07C=0x000000`
  (0197 boot: `0x000004` pending) with `080=0x002001`, and the
  second configure shows the ISR writing `0A4=0x001000`
  (global irq_clear) — the clear path runs.
- But the store bank is UNMOVED: `CSID1 0167 dbg rdi0:
  520=0x000000 524=0x000000 538=0x48000008 53C=0x000000
  568=0x000000`; lyt808 `0 -> 43177` ISRs / 0 bytes.
- CSID1 global status word census this boot: `rx=0x00001000`
  x38704 + `0x1001` x2547 + `0x1811` x747 + `0x1810` x595 —
  the BIT12 error family dominates, never the healthy
  `0x00400077` (CSID0 latches `09C=0x400077`).
- Controls: ov64b `0 -> 11`/201098240 B, imx581 `0 -> 1`,
  imx615 `0 -> 1` + `STREAMON -1`.

## Verdict

**NEG** — the top-IRQ mask is corrected and its error state now
clears, yet no RDI frame ever stores: the CSID1 block is deeper
in the RDI data path (`538=0x48000008`), not the top bank.

## Next (0200)

One write variable: global `irq_clear 0xA4` (780.h :1181) =
`0x1bfb800` (the full own-mask word, 0131) at the configure
site — clear every pending global error (incl. BIT12, the
dominant `rx=0x00001000` family) before STREAMON, then watch
`520/524/538/568`.
