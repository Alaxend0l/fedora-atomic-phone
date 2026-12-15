# SPDX-License-Identifier: AGPL-3.0-or-later
# 0207 readout - per-RDI `0xEC` IRQ status sampled PRE/POST the
# buf_done-ISR clear: CSID1 (lyt808) shows `0x00000000` in ALL
# ~35k ISRs while CSID2 (imx581) shows `0x00000cc0` every ISR -
# the lyt808 failure localizes to RDI EVENT GENERATION, not
# masking/commit (2026-12-15, run 207, boot 121, series 147,
# camss ko `f1ebe4e0`, lyt808 `f0bf06de`, imx581 `8283fc41`)

## Hypothesis

0205/0206 closed both IRQ ENABLE-mask axes (per-RDI `0xF0`
and global `0x90` write fine, store frozen); 0206 recorded
the sharpest clue - CSID2's `debug_camif_1 0x538` MOVES
within one stream (`0x8000019 -> 0x48000a08`) while CSID1
re-reads an identical `0x48000008` across 0160-0206. Nobody
had sampled `0x538`/`0xEC` AROUND the buf_done ISR's
per-RDI clear (`writel(val, RDIN_IRQ_CLEAR(i))` :771): does
CSID2's word change per ISR entry (live CAMIF, frame-end
never commits) or is one frozen value re-read (the ISR
never services RDI)?

## Patch + swap chain

- `0207-media-camss-csid-gen3-0538-live-isr-read-only-A-B.patch`:
  TWO READ-ONLY `dev_info` echoes inside the per-port
  buf_done isr branch - `0207 0538-live pre rdi%u:
  538=0x%08x 0EC=0x%08x` between the `RDIN_IRQ_STATUS(i)`
  readl (:767) and the 0167 `isr rdi%u-status` dev_info
  (:768), and the same `post` echo after the
  `RDIN_IRQ_CLEAR(i)` writel (:771), before the RUP_DONE
  if. NO writel, zero behavior change. Hunks
  `-765,4/+765,9` + `-769,7/+774,12`, zero offset.
  Build `1797326674` exit 0, `applied: 0207` = 1; camss
  ko md5 `f1ebe4e047989c3fc42bb91337796466` 4-hop,
  sha256 `660aeb7a10d9` live.
- Hunk-authoring lessons pinned (3 rejects on one patch):
  (1) one hunk with TWO addition runs separated by context
  ending before a BLANK line was rejected by `git apply`
  (plain/`--recount`/`--ignore-whitespace`) AND GNU
  `patch` despite md5-identical context bytes; (2) the old
  side must be CONTIGUOUS - skipping the :772 blank
  between leading 768-771 and trailing 773-775 claims text
  not in the file (include the blank as a ` ` context
  line); (3) two hunks in one file need DISJOINT ordered
  old ranges - hunk 1 old 765-770 vs hunk 2 old start 768
  OVERLAPPED -> `patch failed :768`. Also: an ad-hoc
  verification loop with `case $p in \\#*)` over-escaping
  treated the series' `#` comment lines as patch names
  (FAIL noise, harmless; the formal `apply_patches` and
  `APPLY-OK` + build are the authority).
- Swap: `swap-camss-0207.sh` (live-node pattern), `sleep
  180` cooldown, reboot to boot 121 clean (`ov64b
  identified`, no CCI `-110`).

## Result (`20261215-0207-run207-reargate.out` + journal)

- CSID1 (lyt808, `5-001a`, ~35k ISRs/gate):
  `0538-live pre/post rdi0: 538=0x48000008 0EC=0x00000000`
  at EVERY ISR entry, pre AND post the clear - the per-RDI
  IRQ status bank NEVER goes non-zero: RDI0 generates ZERO
  events (no frame-end, no short packet, no RUP) even
  though the global CSID IRQ fires 34607x/gate (0163's
  `0xEC=0x00e11ff8` was a configure-time value, not a
  streaming one).
- CSID2 (imx581, `4-001a`): `0EC=0x20711dd0` at stream
  start then `0x00000cc0` (BITS 8-11) at every ISR pre AND
  post (the same 0167 `isr rdi0-status: 0x00000cc0` echo
  confirms), with `538=0x08000019` and one `0x08000c19`
  sample mid-stream (bits 10-11 move) - the per-RDI bank
  is ALIVE on CSID2, yet raw stays 0 B.
- CSID0 (ov64b PASS): controls healthy - `0 -> 2933 ->
  5891`, raw 201098240 B; lyt808 `0 -> 34724 -> 69331`/0
  B; imx581 `0 -> 57688 -> 115124`/0 B; imx615 `0 -> 1 ->
  2` + `STREAMON -1`.

## Verdict

**LOCALIZATION (read-only, no A/B write)** - the lyt808
failure is NOT mask (0205/0206), NOT commit-latch
(0163-0206 0x094), NOT the sensor write path (0204): the
per-RDI event bank `0xEC` is `0x00000000` across the ENTIRE
stream on CSID1 while CSID2's counterpart latches
`0x00000cc0` every ISR. The break sits UPSTREAM of the
RDI event generators: CSID1 receives CSI-2 traffic (global
RX ISRs, 0161 CSID_RDI_CFG0 EN chain) but its RDI0
sub-block raises no events at all - pointing at RDI
routing/mux (en_vc/DT mapping, `RDI_CTRL 0x504` bits) or
the CSID1 RDI clock/gating, NOT at the frame-end latch.

## Next (0208)

`0x00000cc0` = BITS 8-11 on CSID2 vs `0x00000000` on
CSID1 at identical configure code paths. 0208 = read-only
echo of `RDI_CTRL 0x504`, `RDI_CFG0 0x500`, `RDI_CFG1
0x504`-adjacent named cells + `en_vc`/DT values per port
at configure (no writel), to diff the CSID1 vs CSID2 RDI
setup words side by side before the next write axis.
