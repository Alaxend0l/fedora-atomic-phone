# SPDX-License-Identifier: AGPL-3.0-or-later
# 0193 A/B — revert CSIPHY1 `0214` to `0x20` + READ-ONLY dump of
# the 5 never-read named 780 RDI cells: `50C/518/51C=0` and
# `530/534=1` are IDENTICAL on healthy CSID0 and broken CSID1/2 —
# the named per-RDI cell set (write AND read) is now EXHAUSTED;
# clean-word counts at the same words vary 10+4 vs 0+1 across
# boots, so the store counters (`520/524=0`, `538=0x48000008`,
# `568=0`) are the real invariant (2026-12-15, run 195, boot 108,
# series 137, camss ko `129c503c`, lyt808 ko `0f035c72`)

## Hypothesis

With rate (300745614), settle (`0x35`) and lane (`0x20`) axes each
locked at their best observed words and `buf_done` never latching,
the only named 780 per-RDI cells never touched by probes
0160-0192 were 780.h :656 `multi_vcdt_cfg0 0x50C`,
:659-:660 `err_recovery_cfg1/2 0x518/0x51C`, :665-:666
`epoch0/1_subsample_ptrn 0x530/0x534`. Their post-reset values on
the healthy CSID0 vs broken CSID1 would name the next write word.

## Patch + swap chain

- `0193-media-camss-revert-0214-read-only-untried-rdi-cells-A-B.patch`:
  0192 revert (`(id==1) ? 0x09 : 0x09` -> `0x20` at 3ph :1789, the
  one behavior variable) + read-only `dev_info` (zero writel,
  0167 precedent) at the 0174/0190 configure site. Hunk-count
  drift caught pre-build (`+423,21 -> 23 -> 22`, `corrupt patch at
  :61` twice, resolved with an awk line-number map of the hunk).
- Fifth rsync-lag variant: build `1797314491` exit 1
  `applied: 0193` = 0 — the mini repo mirror still had the
  pre-sed-fix copy (the fix had only gone to `/tmp/opencode`);
  full-dir re-rsync (137 both sides, header verified on mirror) ->
  build `1797314529` exit 0 `applied: 0193` = 1.
- camss 1042456 B md5 `129c503cf7ff73fe81ce5213265c3607` 4-hop;
  `swap-camss-0193.sh` + reboot.

## Boot 107 flake (NOT a 0193 regression)

First boot after the swap: `ov64b` was ABSENT from the media
graph (only imx615/imx581/lyt808 entities) — i2c probe-order
drift; the gate script's hardcoded `"ov64b 6-0010":0` link string
then failed with `Unable to parse link: Invalid argument (22)` /
`Operation not permitted (1)` on every sensor and camss configure
NEVER ran (0 x `0190`/`0174` labels, all deltas 1). Reboot 108
(`07:08:36`) restored the normal 4-sensor graph and a healthy
gate. Lesson: gate failures with missing sensor entities + zero
configure labels are boot flake; re-boot before bisecting.

## Result (`20261215-0195-run195-reargate.out` + journal, boot 108)

- `CSID[012] 0193 untried rdi0: 50C=0x000000 518=0x000000
  51C=0x000000 530=0x000001 534=0x000001` x6 — healthy CSID0
  (+11/201098240 B) and broken CSID1/2 IDENTICAL (and
  `530/534=1` matches the 0159 VFE `pattern 0x1`).
- `CSIPHY1 enable cphy-rate: ... 0214=0x20 settle0c=0x35`
  (baseline restored); lyt808 `+40734`/0 B with 0 x
  `rx=0x00400077` + 1 x `0x00000000` — but 0191 got 10+4 with the
  SAME word set, so the clean-word count is a NOISY cross-boot
  sample; the store counters (`520/524=0`, `538=0x48000008` vs
  healthy `0x000059`, `568=0`) never move.
- Controls: ov64b `0 -> 11`/201098240 B, imx581 `0 -> 1`,
  imx615 `0 -> 1` + `STREAMON -1`.

## Verdict

**Named-cell exhaustion complete**: every NAMED 780 per-RDI cell
is now at a vendor word (write side: CFG0/CFG1/EPOCH/camif_frame/
frm_drop/subsample/debug_clr/err_recovery_cfg0) and every
never-written named cell reads the SAME on healthy and broken
CSIDs (read side: 0x50C/0x518/0x51C/0x530/0x534). The remaining
CSID1 store block (`538=0x48000008`, bits 26/27/3, no named shift
fields in the ver2/780 headers) has no named differential left on
the CSID side.

## Next (0194): port the proven rate transform to imx581

lyt808's breakthrough chain was `0159 datarate / 2.28`
(685700000 -> 300745614, 0186+0187). imx581's 0159 per-lens row
says `datarate: 2942860000` -> `/2.28 = 1290728070` (inside the
0186 guard band). 0194 = add `IMX581_LINK_FREQ_VENDOR
1290728070` for the V4L2 menu (`:1016` `link_freq[]`) while
`IMX581_LINK_FREQ 1422400000` keeps the `:850` `check_hwcfg` DT
compare (0185 forensics: the DT cell only gates probe); imx581.ko
hot-swaps live like lyt808 (unbind `4-001a`/rmmod/modprobe — no
reboot), ov64b/imx615 kos untouched.
