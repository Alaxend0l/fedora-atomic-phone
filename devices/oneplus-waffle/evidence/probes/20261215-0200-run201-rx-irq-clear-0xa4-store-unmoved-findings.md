# SPDX-License-Identifier: AGPL-3.0-or-later
# 0200 A/B — global `CSID_CSI2_RX_IRQ_CLEAR 0xA4 = 0x1bfb800`
# (the 0131 own-mask word) at the configure site: write PROVEN
# (`read 0x01bfb800`, `09C=0x00000000` on every CSID) yet the
# store bank stays `520/524=0`, `538=0x48000008`, `568=0` and
# lyt808 0 B — the latched global error bits were a symptom,
# not the gate (2026-12-15, run 201, boot 111, series 141,
# camss ko `87f33075`, lyt808 `0f035c72`, imx581 `8283fc41`)

## Hypothesis

The 0199 boot showed CSID1's global status (`CSID_CSI2_RX_IRQ_STATUS
0x9C`, fork :53) stuck in the error family (`rx=0x00001000` x38704,
never the healthy `0x00400077` CSID0 latches). 0148 had written
`0xFFFFFFF` to the W1C clear cell only at ENABLE (:781); if stale
error bits latched BEFORE enable gated the first RDI store,
clearing with the exact armed mask word (`0x1bfb800`, the 0131
`RX_IRQ_MASK(0xA0)` value) at configure would reset the status
bank and let `buf_done` latch.

## Patch + swap chain

- `0200-media-camss-csid-gen3-rx-irq-clear-0xa4-0x1bfb800-A-B.patch`:
  one `writel(0x1bfb800, csid->base + CSID_CSI2_RX_IRQ_CLEAR)` +
  `0200 rx-irq-clear(0xA4): wrote ... read ... 09C=...` label at
  the 0174/0190/0199 configure site.
- Mechanical hunk build (`build-0200-body.sh`, the 0199
  workflow): context `sed -n '431,437p' | sed 's/^/ /'` + 3
  trailing lines `438,440`; header counts must cover BOTH
  context runs — three `corrupt patch at :28` iterations
  (`19 -> 21 -> 25 -> 24`, final `-431,10/+431,24` = 7+3 old /
  10+14 new) before `BODY-OK`.
- SIXTH rsync-lag variant: build `1797317210` exit 0 but
  `applied: 0200` = 0 and ko md5 = the 0199 build — the
  `echo >> series` line lived in the command that ABORTED at
  `cat: /tmp/opencode/0200-body.patch: No such file` (body not
  yet scp'd back), so the local series stayed 140 and the
  mirror matched it; re-append (141) + `git commit --amend` +
  re-rsync -> build `1797317259` `applied: 0200` = 1.
- camss 1043792 B md5 `87f33075f35250e8147839ffca260715` 4-hop;
  `swap-camss-0200.sh` + reboot (boot 111, `07:49:05`);
  post-boot re-pins lyt808 `0f035c72` + imx581 `8283fc41`.

## Result (`20261215-0201-run201-reargate.out` + journal)

- Write-path proof: `CSID[012] 0200 rx-irq-clear(0xA4): wrote
  0x1bfb800 read 0x01bfb800 09C=0x00000000` x6 — every CSID's
  global status starts clean at configure (healthy CSID0/CSID2
  re-latch `09C=0x00400077` on their second configure).
- CSID1 unchanged: `0167 dbg rdi0: 520=0 524=0 538=0x48000008
  53C=0 568=0`; `CSID1 ISR` census `rx=0x00001000` x35436 +
  `0x1001` x3281 + `0x1810/0x1811` — the error family
  re-accumulates immediately after the clear, and the store
  never moves. lyt808 `0 -> 40412`/0 B.
- Controls: ov64b `0 -> 11`/201098240 B (healthy `538=
  0x000059`), imx581 `0 -> 1`, imx615 `0 -> 1` + `STREAMON -1`.

## Verdict

**NEG** — clearing every armed global error bit at configure
does not unstick the RDI store. The differential narrows to the
CAMIF bridge words themselves: 780.h :667 `debug_camif_1
0x538` (READ-ONLY, no named shift fields in ANY ver2/780
header; `0x48000008` = bits 3/27/31 vs healthy `0x59` = bits
0/3/4/6) and :679 `debug_halt_status 0x568 = 0` on BOTH
CSIDs (no halt asserted, re-confirming 0167's refutation).

## Next (0202)

One write on the never-written per-RDI cell `0x53C` (780.h
`buf_done_irq_set 0x98`-class, +0x100*rdi): `writel(0x4000,
base + 0x53C + 0x100*port)` — the BIT14 word sitting in every
CSID's `090=0x004000` buf_done mask — with `0202 camif-cmd(0x53C):
read ... 538=...` echo, hunting whether `0x538` mirrors a
command handshake the fork never issues.
