# SPDX-License-Identifier: AGPL-3.0-or-later
# 0197 A/B — CSIPHY2 `settle0c 0x2e -> 0x35` at the 0159 symbol
# word 1290728070: readback proven, CSID2 STILL SILENT (1 ISR
# total) — the imx581 link produces no CSID traffic at all, so
# the CSIPHY settle axis is closed for PHY2 too; the 0163
# top-bank dump exposes a NEW writable differential
# (`top_irq_mask 0x80: 0x2001 healthy vs 0x1 broken CSID1`)
# (2026-12-15, run 198, boot 109, series 139, camss ko
# `62d56ebf`, imx581 ko `8283fc41`, lyt808 ko `0f035c72`)

## Hypothesis

0194 proved the 0159 `datarate/2.28 = 1290728070` word reaches
the wire (`CSIPHY2 enable settle: link_freq=1290728070`) yet
CSID2 logged exactly 2 ISRs (no `rx=0x1000` family at all). The
only unmatched CSIPHY2 word was the 0184 bucket `0x2e` (46
ticks, 1p2Gsps row); `0x35` (53 ticks) is the PASSING CSIPHY0's
own `settle0c` and 0191's proven-good PHY1 word. If settle
timing gated the PHY->CSID link, ISRs would jump to the
10^4-order RX-live stream.

## Patch + swap chain

- `0197-media-camss-csiphy-3ph-cphy2-settle-0x35-1290728070-A-B.patch`:
  ONE constant at the 0184-proven live site `:1947`
  (`csiphy->id == 2 ? 0x2e -> 0x35`). Patch-format lessons:
  a printf-built hunk needs a leading SPACE on context lines
  (`corrupt patch at :36` when omitted) and the old/new counts
  must match the body exactly (`5,5 -> 4,4` after a 4-line body,
  `corrupt patch at :41`); APPLY-OK after both fixes.
- Series 139 rsynced to the mini mirror + `/tmp/opencode` BEFORE
  building (no rsync-lag miss); build `1797315606` exit 0
  `applied: 0197` = 1; camss 62d56ebf2279894d189834345a4ed07e
  4-hop; `swap-camss-0197.sh` (sed of 0193) + agent-side reboot
  (boot 109, `07:21:29`); post-boot re-pin `swap-lyt808-0187.sh`
  (`0f035c72`) + `swap-imx581-0194.sh` (`8283fc41`, hot-swap).

## Result (`20261215-0198-run198-reargate.out` + journal)

- Write-path proof: `CSIPHY2 enable cphy-rate: Ln0 ... 0214=0x9
  settle08=0x0 settle0c=0x35` (07:23:25) — the 0184 chain now
  emits 0x35 for PHY2.
- imx581: `csid2 irq 0 -> 1 (delta 1)`, journal total 1 `CSID2
  ISR` line (`top=0x00000001 rx=0x00000000 buf_done=0
  en_vc=0x1`) — the link NEVER streams; `CSIPHY2 enable/disable`
  toggled 131 times (probe churn) with no CSID traffic.
- Controls: ov64b `0 -> 11`/201098240 B, lyt808 `0 -> 41992`/0 B
  (still RX-live), imx615 `0 -> 1` + `STREAMON -1`.

## New differential surfaced by the same boot's 0163 dump

`CSID[012] 0163 top-bank cfg` (configure-time, 780.h :1268-:1271
`top_irq_status 0x7C / top_irq_mask 0x80 / top_irq_clear 0x84 /
top_irq_set 0x88`):

| cell | CSID0 (healthy +11/201 MB) | CSID1 (lyt808, 0 B) | CSID2 (silent) |
|---|---|---|---|
| 07C status | 0x000000 | **0x000004 (BIT2 pending)** | 0x000000 |
| 080 mask | **0x002001** | **0x000001** | 0x002001 |
| 084 clear | 0x002000 | 0x000004 | 0x000000 |
| 09C status | 0x00400077 | 0x000000 (isr: 0x001000) | 0x00400077 |
| 0A4 clear | 0x00400077 | 0x000000 | 0x000000 |
| 0A0 mask | 0x1bfb800 | 0x1bfb800 | 0x1bfb800 |

Broken CSID1 is the ONLY CSID left at the 0154 STOP word `0x1`
in `CSID_TOP_IRQ_MASK (0x80, 3ph-1-0/csid-gen3 :49)` — its
pending `07C=BIT2` error is therefore masked, so the ISR path
(csid-gen3 :627-:628 `readl STATUS -> writel CLEAR`) never runs
to clear it, while healthy CSID0 configures the vendor-class
word `0x2001`.

## Verdict

**NEG** — the CSIPHY2 settle word is not imx581's gate either:
with `link_freq=1290728070` + `settle0c=0x35` + `0214=0x9`
proven on the wire, CSID2 remains a single status ISR. imx581's
silence is upstream of CSID RX (sensor stream-on or CSI-2
signalling), not PHY timing.

## Next (0199)

One write variable at the 0174/0190 configure site:
`writel(0x2001, csid->base + CSID_TOP_IRQ_MASK)` — the healthy
CSID0's own top-mask word — with an `0199 top-irq-mask(0x80)`
readback label, on all CSIDs (CSID0/2 already at 0x2001:
self-A/B).
