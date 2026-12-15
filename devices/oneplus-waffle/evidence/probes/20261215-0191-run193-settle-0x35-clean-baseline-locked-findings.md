# SPDX-License-Identifier: AGPL-3.0-or-later
# 0191 A/B — camss csiphy-3ph-1-0 CSIPHY1 settle 0x020C 0x8a ->
# 0x35 at the locked 300745614: clean-RX baseline FULLY REPRODUCED
# (10 x 0x00400077 + 4 x 0x00000000, the 0187 best) — settle word
# 0x35 adopted as the locked PHY1 baseline; buf_done STILL 0, so the
# store layer remains the target (2026-12-15, run 193, boot 105,
# series 135, camss ko `d259e531`, lyt808 ko `0f035c72`)

## Hypothesis

0190 showed clean-RX counts collapsing (10+4 -> 0+1) at the SAME
locked word across boots — marginal settle timing. 0184's `0x8a`
(138 ticks) was the 0159 350Msps-row word chosen under the old
685.7e6 belief; at the proven 300.7 Msym/s the `<=1200M` bucket
word `0x35` (53 ticks — the word the PASSING CSIPHY0 writes) should
recover/raise the clean-word count.

## Patch + swap chain

- `0191-media-camss-csiphy-3ph-cphy1-settle-0x35-locked-rate-A-B.patch`:
  ONE constant at the 0184-proven live site `:1946` (`id==1 ? 0x8a`
  -> `0x35`; PHY0 `0x35`/PHY2 `0x2e`/buckets untouched).
- Patch-draft pitfalls (all caught pre-build): `@@ -1943,6` vs a
  5-line body (`corrupt patch at :46`), a `csidphy` context typo,
  and an `nl -ba | sed` range dump DISPLAY shift — the real file
  indentation is 2 tabs, not the 3 the nl pipeline showed (proved
  via `git apply -v` `while searching for:` vs direct
  `sed -n | cat -A` of the file). Final hunk APPLY-OK.
- First build `1797306761` exit 1 `applied: 0191` = 0 — the mini
  repo mirror still held the PRE-sed-fix copy (fourth rsync-lag
  variant: fix committed locally but mirror not re-rsynced before
  launching). Re-rsynced (`grep -c ^0` = 135 + hunk bytes verified
  on the mirror) -> build `1797306780` exit 0 `applied: 0191` = 1.
- camss 1041208 B md5 `d259e5313fc35bff52caa34cfeba054c` 4-hop
  chained + `swap-camss-0191.sh` + agent-side reboot (boot 105,
  `uptime -s 04:54:24`); lyt808 re-pinned to `0f035c72` (300745614,
  no rebuild). Post-boot md5 re-verified: camss `d259e531` +
  lyt808 `0f035c72` live.

## Result (`20261215-0193-run193-reargate.out` + journal)

- Write-path proof: `CSIPHY1 enable cphy-rate: ... settle0c=0x35`
  (04:56:06; 0190/0184 read 0x8a); `CSIPHY0 ... settle0c=0x35`
  control unchanged.
- lyt808 CSID1: `csid1 irq 0 -> 42073`, raw 0 B; ~42073 ISRs
  (36574 x `0x1000`, 3663 x `0x1001`, 811/443 x `0x1810/0x1811`)
  with **10 x `rx=0x00400077` + 4 x `rx=0x00000000` — exactly the
  0187 best-count reproduction**; 0190's 0+1 dip is explained by
  the 0x8a word being marginal at this rate.
- Store layer unchanged: `buf_done=0`, CAMIF `520=0 524=0`,
  `538=0x48000008` (vs healthy CSID0 `0x000059`), `568=0`.
- Controls: ov64b `0 -> 11`/201098240 B (healthy family), imx581
  `0 -> 1`, imx615 `0 -> 1` + `STREAMON -1`.

## Verdict

**NEG for frames, POS for baseline quality**: the settle axis is
now at the passing control's word (`0x35`) and the clean-RX
reproduction is the best ever seen — the RX/link layer is as good
as it gets with current cells. `0x35` becomes the LOCKED PHY1 word.

## New named differential spotted (next single variable)

The same `enable cphy-rate` readback shows **CSIPHY1 `0214=0x20`
vs `0214=0x9` on the PASSING CSIPHY0 and on CSIPHY2** — a
per-PHY lane word left at the 0183-era value only for PHY1. 0183
closed `0214` at the OLD 685.7e6 rate; at the now-locked rate +
`0x35` settle, 0192 = write `0x9` to CSIPHY1 `0x0214` (match both
controls) and gate on `buf_done`/CAMIF counters.
