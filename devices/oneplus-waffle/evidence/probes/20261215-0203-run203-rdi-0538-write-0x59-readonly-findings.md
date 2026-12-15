# SPDX-License-Identifier: AGPL-3.0-or-later
# 0203 A/B — per-RDI `debug_camif_1 0x538` write `0x59` (the
# healthy second-configure word): readback NEVER honors 0x59
# (CSID1 `0x48000008` x2, CSID2 `0x48000008`/`0x48000a08`;
# CSID0's `0x59` readback is its own streaming value) — 0x538
# is a READ-ONLY status cell and the CSID readout-cell axis
# is CLOSED (2026-12-15, run 203, boot 116, series 143, camss
# ko `e63d9ea2`, lyt808 `0f035c72`, imx581 `8283fc41`)

## Hypothesis

0202 showed `debug_camif_1` (780.h :667, +0x100*rdi) is a
DYNAMIC readout (CSID0 `0x40000088 -> 0x000059`, CSID2
`0x48000008 -> 0x08000019`) while broken lyt808 CSID1 is the
only CSID frozen at `0x48000008` on both configures. If the
cell were writeable, injecting the healthy word might move
the CAMIF state and (if causal) latch `520/524` store
counters + raw bytes.

## Patch + swap chain

- `0203-media-camss-csid-gen3-rdi-0538-write-0x59-A-B.patch`:
  one `writel(0x59, csid->base + 0x538 + 0x100 * port)` +
  `0203 camif1(0x538): wrote 0x59 read 0x... 53C=0x...` echo
  at the 0174/0190/0199/0200/0202 configure site.
- Mechanical hunk build (`build-0203-body.sh`): the first
  draft anchored context 463-469 + trailing 470-472, which
  fell INSIDE the following `/* 0193 ... */` comment — the
  build compiled only to `error: invalid type argument of
  unary '*'` at :487 (the comment got split). Correct anchor
  = leading 461-467 (ending at the 0202 `readl(...));`) +
  trailing 468-470 (`-461,10/+461,27`): the insertion point
  must sit between complete statements, never mid-comment.
  Second failure mode: the local `0203-body.patch` was stale
  (assembled before the fixed re-run) — ALWAYS `scp` the
  freshly generated body back before `cat header + body`.
- Build `1797318292` exit 0 `applied: 0203` = 1; camss
  1045272 B md5 `e63d9ea2b03bbc4c1ba80643f7986d13` 4-hop;
  `swap-camss-0203.sh` + reboots.
- **Boot flake streak (113/114/115):** `i2c-qcom-cci
  ac16000.cci: master 0 queue 0 timeout` -> `ov64b 6-0010:
  failed to find sensor: -110` on three consecutive fast
  reboots (gate: all rear `Unable to parse link (22)`, 0 B).
  A 180 s wait before rebooting cleared it (boot 116 clean):
  rapid reboot cycles leave the CCI/rail state unsettled —
  cool-down, not a regression. Boot 116 gate: `rmmod: Module
  lyt808 is in use` warnings during re-pin are benign (the
  swap scripts fall back to unbind/rebind; ko md5s verify).

## Result (`20261215-0203-run203-reargate.out` + journal)

- Write-path probe: `CSID0 wrote 0x59 read 0x40000088` (1st
  configure), `CSID0 read 0x00000059` (2nd — its own natural
  streaming word, NOT the injected value: 1st readback
  already disproves writability), `CSID1 read 0x48000008` x2,
  `CSID2 read 0x48000008` then `0x48000a08`.
- `writel` to `0x538` has zero effect: every readback equals
  the un-injected dynamic status word. 780.h names it
  `debug_camif_1` (READ-ONLY) — now empirically confirmed on
  this fork.
- Store unchanged: `CSID1 0167 dbg rdi0: 520=0 524=0
  538=0x48000008 53C=0 568=0`; lyt808 `0 -> 39781`/0 B.
- Controls: ov64b `0 -> 11`/201098240 B (CSID0 `538=0x59`),
  imx581 `0 -> 1`, imx615 `0 -> 1` + `STREAMON -1`.

## Verdict

**NEG / axis CLOSED** — `0x538` and `0x53C` (0202) are both
read-only/W1C-like status cells; no CSID register in the
0x528-0x568 readout cluster is writable from the fork. CSID1
is still uniquely FROZEN at `0x48000008` across configures
while healthy CSIDs evolve (`0x40000088 -> 0x59`,
`0x48000008 -> 0x48000a08`): the CAMIF bridge never advances
its state machine, because no complete RDI line arrives.

## Next (0204)

The readout word's low bits mirror sensor-side framing
(healthy `0x59` = bits 0/3/4/6 = frame/line handshake; CSID2
`0x48000a08` after the 0194 1290728070 menu shows partial
movement). The remaining differential is the sensor stream-on
side: lyt808 `0x0136/0x0137` frame-size or `mode_select`
words for the locked 300745614 rate. Next single variable:
the 0159 reference dump's lyt808 `datarate 685700000` mode
table — read-only dump of the sensor's own `xIsSysClkOtp`-
class registers via the driver's probe log to compare the
stream-on register list A/B, before writing a sensor word.
