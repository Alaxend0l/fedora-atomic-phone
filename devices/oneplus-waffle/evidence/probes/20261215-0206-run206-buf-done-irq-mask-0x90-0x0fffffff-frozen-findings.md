# SPDX-License-Identifier: AGPL-3.0-or-later
# 0206 A/B - global `buf_done_irq_mask 0x90` write `0x3fffffff`:
# the WRITABLE cell lands (readback `0x0fffffff` = bits 31:28
# reserved) yet `094=0x00000000` at configure and CSID1 `538`
# stays FROZEN `0x48000008` - the global buf_done ENABLE-mask
# axis is CLOSED (2026-12-15, run 206, boot 119, series 146,
# camss ko `9605b90e`, lyt808 `f0bf06de`, imx581 `8283fc41`)

## Hypothesis

0205 closed the per-RDI `irq_mask 0xF0` axis by direct
readout (reset default `0x3fffffff`, already enabled). The
named 780 per-RDI cell list (0x500-0x568 +
0xEC/0xF0/0xF4/0xF8) is fully probed (0193/0202/0203/0205);
the never-WRITTEN cells left are the 780 COMMON banks:
`cam_ife_csid780.h` names `buf_done_irq_mask 0x90` /
`buf_done_irq_status 0x94` / `buf_done_irq_clear 0x98`, and
0163 read `0x90=0x004000` (BIT14 only). The fork defines
`CSID_BUF_DONE_IRQ_MASK 0x90` (:64) but writes it ONLY at
:632 (`writel(0)` on stop), never enabling it at configure.
If the global `0x90` mask gates the `0x094` BIT13
frame-commit event, enable-all should un-gate the store.

## Patch + swap chain

- `0206-media-camss-csid-gen3-buf-done-irq-mask-0x90-0x3fffffff-A-B.patch`:
  ONE `writel(0x3fffffff, csid->base + CSID_BUF_DONE_IRQ_MASK)`
  + `0206 buf-done-mask(0x90): read 0x... 094=...` echo at
  the 0174/0190/0199/0200/0205 configure site, anchored
  BETWEEN the 0205 `dev_info` statement end (:537) and the
  0168 comment (:538) = `-535,6/+535,13`, applied with ZERO
  offset (the 0205 statement-boundary lesson worked first
  try). Build `1797325267` exit 0, `applied: 0206` = 1;
  camss ko md5 `9605b90ec36873be0d7dd28fe5c60276` 4-hop
  (mini -> `/tmp/opencode` -> `/home/phone` ->
  `/lib/modules`), sha256 `a736c63d16ef` live.
- `repro-0206.sh` lesson: the series file has 2 raw `#`
  comment lines (147 physical lines, 146 entries), so
  `head -N`-style prefixes drift past the last entry - the
  pre-build stage script now iterates the WHOLE series
  (skip blank/`#`), never `head -N`. An ad-hoc `git apply
  --check` on the dirty stage tree (left by the STAGED-OK
  test) reported a false `patch does not apply`; the formal
  `apply_patches` reset makes the build the authority.
- Swap: `swap-camss-0206.sh` (0205 live-node pattern); the
  first reboot before running the swap script left the OLD
  ko installed (the script does the `install` step - always
  run swap BEFORE the reboot). `sleep 180` cooldown both
  times; boot 119 clean, `ov64b identified` no CCI `-110`.

## Result (`20261215-0206-run206-reargate.out` + journal)

- `CSID[012] 0206 buf-done-mask(0x90): read 0x0fffffff
  094=0x00000000` x6 (every CSID, both configures): `0x90`
  IS writable (`0x3fffffff` lands as `0x0fffffff` - bits
  31:28 reserved/R-O 0, all named event bits enabled) and
  `0x094` reads `0` at configure (before stream start, the
  same pre-stream baseline 0163/0205 saw).
- CSID1 store FROZEN identically to 0202-0205: `520=0
  524=0 538=0x48000008 53C=0 568=0` at rdi0 AND isr sites.
- CSID2 note (not a variable change): `538` MOVES across
  its stream (`0x8000019` -> `0x48000a08`) while raw stays
  0 B - CSID2's debug_camif_1 word is live on the imx581
  bus, unlike CSID1's frozen `0x48000008`.
- Controls (boot 119 cumulative): ov64b `0 -> 3367` then
  `3367 -> 6822`, raw 201098240 B = PASS; lyt808 `0 ->
  43223` then `43223 -> 84664`/0 B RX-live; imx581 `0 ->
  69675` then `69675 -> 139541`; imx615 `0 -> 1` then
  `1 -> 2` + `STREAMON -1`.

## Verdict

**NEG** - the global `0x90` buf_done ENABLE-mask axis is
CLOSED: the cell writes (readback proves it) but `0x094`
BIT13 never latches on CSID1/2 and the store stays frozen.
Both IRQ enable masks (per-RDI `0xF0` 0205, global `0x90`
0206) are now proven non-gating. Remaining un-probed 780
common cells are the CLEAR banks (`0x98`/`0x88`, 0200-style
write-one-to-clear) and `epoch` banks; the frozen-CSID1-vs-
moving-CSID2 `538` asymmetry is the sharpest open clue.

## Next (0207)

`538` MOVES on CSID2 (`0x8000019` -> `0x48000a08`, raw 0)
but is FROZEN at the identical `0x48000008` on CSID1 across
0160-0206 - decode the two words' bitfields against 780.h
`debug_camif_1` semantics before another blind write:
`0x48000008` vs `0x48000a08` differ in bits 8-11 (a
CAMIF-state/counter field), and `0x8000019` vs `0x48000a08`
differ in BIT31/BIT27 too. 0207 = read-only `0207 camif1
decode` echo splitting `538` into named 780.h sub-fields
per port at configure + isr, no writel.
