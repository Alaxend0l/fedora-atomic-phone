# SPDX-License-Identifier: AGPL-3.0-or-later
# 0190 A/B — camss csid-gen3 err_recovery_cfg0 (0x514) = vendor
# 0x9 (overflow_ctrl_en|mode 0x8): readback proven on all 3 CSIDs,
# lyt808 stays 0 frames (and clean-word samples did NOT increase) —
# the store-path cell is NOT the missing arm (2026-12-15, run 192,
# boot 104, series 134, camss ko `b85506e4`, lyt808 ko `0f035c72`
# back at the locked 300745614)

## Hypothesis

With the rate axis closed (0189: clean-RX spike exactly at
685700000/2.28), `buf_done=0`/CAMIF `520/524=0` on a framed CSID1
isolated the RDI store layer. Offline diff found a NAMED per-RDI
cell the vendor always writes and the fork never touches:
cam_ife_csid780.h :658 `err_recovery_cfg0_addr = 0x514` +
:631-:632 `overflow_ctrl_en = 1`, `overflow_ctrl_mode_val = 0x8`;
cam_ife_csid_hw_ver2.c :4096-:4098 writes `1|0x8 = 0x9` on EVERY
RDI path in rdi_init (identical in all six 780-family tables).

## Patch + swap chain

- `0190-media-camss-csid-gen3-err-recovery-cfg0-0514-0x9-A-B.patch`
  (PREP `3657549`+): one `writel(0x9, base + 0x514 + 0x100*rdi)` at
  the 0174 configure site + readback label + named define. First
  draft `corrupt patch at :60` (hunk line-count drift); re-anchored
  from `nl -ba` (`:408`/`:409` have NO blank between; `:194-197`
  define anchor) -> APPLY-OK.
- Series 134; first build `1797306076` missed 0190
  (`applied: 0190` = 0 — the mini-mirror rsync-lag again, third
  occurrence; `grep -c ^0` = 134 confirmed after re-rsync) -> build
  `1797306139` exit 0 `applied: 0190` = 1.
- camss 1041208 B md5 `b85506e45b638ffc759e824831652bb8` (grew
  1040648 -> 1041208 as expected) 4-hop chained; `swap-camss-0190.sh`
  + agent-side **reboot** (boot 104, `uptime -s 04:43:55`, 0184
  hot-swap != live pitfall), post-boot md5 re-verified; lyt808
  re-swapped to the pinned 0187 baseline ko `0f035c72` (300745614,
  no rebuild — the series head 0189 ko `c8107751` = 350M was NOT
  used).

## Result (`20261215-0192-run192-reargate.out` + journal)

- Write-path proof: `CSID[012] 0190 err-recovery-cfg0(0x514): read
  0x00000009` x6 (all three CSIDs, both configure passes).
- `CSIPHY1 enable settle: link_freq=300745614` (04:45:35) — locked
  word restored.
- lyt808: `csid1 irq 0 -> 40297 (delta 40297)`, raw 0 B; 39897
  ISRs with only **1 x `rx=0x00000000` and 0 x `rx=0x00400077`**
  (0187 had 10+4) — the extra 0x9 write did not improve framing,
  and `buf_done`/CAMIF counters stayed 0.
- Controls: ov64b `0 -> 11`/201098240 B (healthy family), imx581
  `0 -> 1`, imx615 `0 -> 1` + `STREAMON -1`.

## Verdict

**CONCLUSIVE NEGATIVE with write-path proof.** The vendor's
err-recovery/overflow word is not the missing store arm; the named
780 per-RDI write cells are now exhausted AGAIN on the store side
too (CFG0 0x500/0x504, CFG1 0x510, EPOCH 0x52C, camif_frame 0x528,
frm_drop 0x540/0x544, subsample 0x548/0x54C, debug_clr 0x508,
err_recovery 0x514 — all at vendor words). The remaining
un-attributed delta at the locked word is the CSIPHY **settle cell
at the v1 word**: the `enable settle` label computes `0x3f` while
the 0184 override writes `0x020C = 0x8a` (named 350Msps-row word) —
at the true 300.7 Msym/s the 350Msps-row spacing may be ~16% off
for the settle window, and clean-sample counts moved 10+4 -> 0+1
across runs at the same word (marginal-timing sensitivity).

## Next (0191, single variable)

camss-only: at the locked `300745614`, write the label-derived
`0x3f` (or the `<=1200M` bucket `0x35`) to the legacy settle cell
`0x020C` for CSIPHY1 instead of 0184's `0x8a`, gating on the
`rx=0x00400077` count rising back above baseline AND `buf_done`
latching.
