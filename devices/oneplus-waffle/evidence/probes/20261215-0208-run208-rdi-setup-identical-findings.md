# SPDX-License-Identifier: AGPL-3.0-or-later
# 0208 readout - configure-exit RDI setup words are BYTE-IDENTICAL
# across CSID0 (PASS) / CSID1 (lyt808) / CSID2 (imx581): the
# static RDI routing/mux config axis is CLOSED, and the C A/B
# loop PAUSES per ADR 0007 in favor of the 0158 Rust host-AIDL
# plan (2026-12-15, run 208, boot 123, series 148, camss ko
# `d0ff6197`, lyt808 `f0bf06de`, imx581 `8283fc41`)

## Hypothesis

0207 localized the lyt808 break UPSTREAM of the RDI event
generators (per-RDI `0xEC` = `0x00000000` at all ~35k ISRs on
CSID1 vs `0x00000cc0` every ISR on CSID2). The remaining
suspects were the RDI sub-block SETUP: routing/mux
(`en_vc`/DT mapping in `RDI_CFG0 0x500`), `RDI_CTRL 0x504`
gating, or `CAMIF_FRAME_CFG 0x528`. 0208 = one read-only
`0208 rdi-setup` echo at the `camss_csid_hw_setup` exit
dumping all four words + `en_vc` per port.

## Patch + swap chain

- `0208-media-camss-csid-gen3-rdi-setup-read-only-dump-A-B.patch`:
  ONE read-only `dev_info` between the 0172 CFG0-EN echo and
  the function's closing brace (complete-statement boundary),
  hunk `-576,4/+576,12` (4 old context, 8 additions), applied
  zero-offset first try. Build `1797329703` exit 0,
  `applied: 0208` = 1; camss ko md5
  `d0ff6197d8878ed0a5a5a6bb2d58daf1` 4-hop; sha `0f1d077a309f`
  live after `swap-camss-0208.sh` + `sleep 180` + reboot to
  boot 123 clean (`ov64b 5-0010 identified`, no CCI `-110`).
- Launch-drift note: the PREP chain aborted at the ad-hoc
  verify step (`sh /patch/repro-0208.sh: No such file` - the
  container mount lacked the script at that moment), so
  `git commit` + `waffle-build` never ran and a later
  `waffle-wait` on the never-created
  `/tmp/waffle-kernel-1797327192.status` reported
  "cannot open ... log" (the "build stopped working" report).
  Re-running the chain committed `694e6ac` and launched
  `1797329703` for real.

## Result (`20261215-0208-run208-reargate.out` + journal)

Every CSID logs the SAME two configure passes with the SAME
words (per-port rdi0):

| Cell | CSID0 (ov64b PASS) | CSID1 (lyt808) | CSID2 (imx581) |
|------|--------------------|----------------|----------------|
| `RDI_CFG0 0x500` pass 1 | `0x882b2240` | `0x882b2240` | `0x882b2240` |
| `RDI_CFG0 0x500` pass 2 | `0x082b2240` | `0x082b2240` | `0x082b2240` |
| `RDI_CTRL 0x504` | `0x00000000` | `0x00000000` | `0x00000000` |
| `DEBUG_CLR_CMD 0x508` | `0x00009000` | `0x00009000` | `0x00009000` |
| `CAMIF_FRAME_CFG 0x528` | `0x00000000` | `0x00000000` | `0x00000000` |
| `en_vc` | `0x01` | `0x01` | `0x01` |

(The 0172 `CFG0-EN(0x504)` echo logs the same `0x882b2240` ->
`0x082b2240` pair - bit31 clears between passes.)

- Gate (boot 123): ov64b `0 -> 2929` PASS 201098240 B,
  lyt808 `0 -> 37469 -> 73749`/0 B, imx581 `0 -> 54457 ->
  108819`/0 B, imx615 `0 -> 1 -> 2` + `STREAMON -1`;
  `Unable to parse link: Invalid argument (22)` = known
  media-ctl noise.

## Verdict

**CLOSED - static RDI routing/mux config**: at the configure
exit the failing CSIDs' RDI setup words are indistinguishable
from the PASSing CSID0's, byte for byte. Combined with 0207
(events never fire) and 0160-0162 (`RDI_CFG0` pre-EN bit8/
bit9/DT_ID writes NEG), the differentiator is NOT any
statically programmed RDI cell. Remaining in-kernel
candidates are dynamic: per-stream `RDI_CFG0` bit8 `EN`
window (0160-0162 touched pre-EN only), the CSID1 clock
parent/rate during streaming, or cells written between
`hw_setup` and `STREAMON` that this echo point cannot see.

**Direction change (ADR 0007)**: per the owner ruling
("pivot to moving the camera driver to rust now ... do the
0158 plan"), the C A/B loop PAUSES here. Next probe number
(0209) labels the 0158 ranked step 1: add
`lxc.mount.entry = /dev/binder dev/host_binder none bind,rw,
create=file 0 0` to `/var/lib/waydroid/lxc/waydroid/config`
(backup first, agent-side, reversible), restart the
container, confirm `queryHostService` reaches handle 0.
