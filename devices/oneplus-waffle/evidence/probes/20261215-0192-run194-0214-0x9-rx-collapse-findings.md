# SPDX-License-Identifier: AGPL-3.0-or-later
# 0192 A/B — camss csiphy-3ph-1-0 CSIPHY1 `0214 0x20 -> 0x9`
# (match both passing controls): readback proven, but clean-RX
# counts COLLAPSE again (0 x 0x00400077 + 1 x 0x00000000) — the
# 0159-named `0x20` word is GOOD for RX at the locked rate, 0x9 is
# not; `0x20` restored as the locked PHY1 word (2026-12-15, run
# 194, boot 106, series 136, camss ko `dd998b97`, lyt808 ko
# `0f035c72`)

## Hypothesis

0191's readback exposed `0214=0x20` (CSIPHY1) vs `0x9`
(CSIPHY0/CSIPHY2) as the last un-attributed per-PHY differential;
0183 keyed 0x20 from the 0159 BW-walk `hwreg.h :533` row under the
old 685.7e6 belief. If the row pick were wrong at 300.7 Msym/s,
0x9 would keep the clean baseline and might un-stick the store
layer (`buf_done`/CAMIF).

## Patch + swap chain

- `0192-media-camss-csiphy-3ph-cphy1-0214-lane-0x9-A-B.patch`:
  ONE constant at `:1789` (`(id==1) ? 0x20 : 0x09` -> `0x09`);
  APPLY-OK pre-commit; series 136 rsynced to the mini mirror
  first (gate 136 both sides).
- Build `1797314078` exit 0, `applied: 0192` = 1; camss 1041224 B
  md5 `dd998b974bb94bf504a74896705f37ba` 4-hop; `swap-camss-0192.sh`
  + agent-side reboot (boot 106, `uptime -s 06:56:02`); lyt808
  re-pinned `0f035c72` (300745614). Post-boot md5s re-verified.

## Result (`20261215-0194-run194-reargate.out` + journal)

- Write-path proof: `CSIPHY1 enable cphy-rate: ... 0214=0x9
  settle0c=0x35` (06:57:42).
- lyt808: `csid1 irq 0 -> 41131`, raw 0 B; 41089 ISRs with
  **0 x `rx=0x00400077`, 1 x `rx=0x00000000`** — the clean-RX
  baseline (10+4 at 0191) COLLAPSED, mirroring the 0190 0x8a
  signature: `0214=0x9` degrades RX framing at this rate, exactly
  as the 0159 row `0214=0x20` for PHY1 predicts.
- Store layer: `buf_done=0`, CAMIF `520/524=0`, `538=0x48000008`,
  `568=0` — unchanged.
- Controls: ov64b `0 -> 11`/201098240 B, imx581 `0 -> 1`,
  imx615 `0 -> 1` + `STREAMON -1`.

## Verdict

**NEG, and informative**: the CSIPHY1 word set that maximizes
clean-RX samples at 300745614 is `0214=0x20` + `settle0c=0x35`
(10+4, 0191) — both 0159-named picks at the true rate. The rate
(300745614), settle (0x35) and lane (0x20) axes are now each
locked at their best observed word; `buf_done` never latches in
any combination, re-isolating the RDI store/CAMIF layer.

## Best locked baseline (after this probe)

`link_freq 300745614` + CSIPHY1 `0214=0x20` + `0x020C=0x35` =>
10+4 clean words/run, `538=0x48000008`, `568=0`, `520/524=0`.

## Next (0193)

Revert 0192 (0214 back to 0x20, restoring the best baseline) and
add READ-ONLY labels for the only named 780 per-RDI cells never
touched by any probe: `multi_vcdt_cfg0 0x50C`,
`err_recovery_cfg1/2 0x518/0x51C`, `epoch0/1_subsample_ptrn
0x530/0x534` (cam_ife_csid780.h :656-:666) — compare healthy
CSID0 vs broken CSID1 post-reset values to pick the next WRITE
(single behavior variable = the revert; labels are zero-write).
