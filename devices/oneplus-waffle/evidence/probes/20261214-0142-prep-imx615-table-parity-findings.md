# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0142 PREP (2026-12-14): sensor-side imx615
# streaming-state RE-AUDIT (rank-1 dimension after 0141
# run 102 844c83a). Mechanical ordered-pair diffs of the
# BUILT tables (replay tip 8f4433b35) vs the vendor MTK
# source. Result: every fork table cell is values+order
# verbatim EXCEPT deltas already A/B-ed by the ledger;
# the ONLY never-written table cell is the vendor init
# table's LEADING 0x0100=0x00 standby pair -> 0142 adds
# it, ko-swap only.

== Vendor source recovery ==================================
`/tmp/opencode/imx615-mtk.c` (the 3415-line mt6893-
development `imx615mipiraw_Sensor.c` the 20261212 mode-
table audit and 20261213-0100-init-audit cite as
`:751-:998`/`:1085`/`:1171`) had aged out of the
workstation /tmp (session-volatile). Recovered from the
mini-vm `/tmp/imx615-mtk.c` (Dec 12 copy, still present):
3415 lines, md5 **8f020d7b26459cb851b33c5bfc546fd9**,
table anchors verified verbatim: `imx615_init_setting`
:751, `imx615_capture_setting` :999, `imx615_preview_
setting` :1085, `imx615_normal_video_setting` :1171 -
matching the audit citations exactly. No fetch URL was
pinned in earlier evidence (gap acknowledged); this
copy is now the pinned local artifact (mini-vm /tmp is
also volatile - a permanent copy follows in this batch
as evidence/sources entry if needed for later re-runs).
Parsers: /tmp/opencode/0142-init-diff.py +
0142-mode-diff.py (MTK bare `0xADDR,0xVAL,` lines vs
fork `{ 0xADDR, 0xVAL },` braces; comments stripped).

== init table (imx615_init_regs) ===========================
Vendor imx615_init_setting: **239 pairs**; fork built
imx615_init_regs (tip 8f4433b35 :140): **238 pairs**.
Address sets differ by exactly ONE: vendor `0x0100=0x00`
at table index 0 (**leading standby, mtk :752**). All
238 shared pairs match VALUES AND ORDER verbatim (the
value-diff listing shows only index-shift noise ven[i+1]
== fork[i]; 0101's four cell values 0x3C7E=0x02/
0x3C7F=0x09/0x3C17=0x00/0x9004=0x15 are already in the
table - 0101 landed as committed cells).
Ledger coverage of the 0x0100 class: 0083 A/B-ed the
CODE-driven `IMX615_REG_MODE_SELECT` standby write
(RETRACTED), 0094 the 0x0104 hold/commit sequence
(NEGATIVE), 0093 read-only standby brackets
(observational), 0057 post-stream readback (in the
tree). **No entry ever wrote 0x0100=0x00 as the
init table's leading cell** - the one untested
verbatim init delta.

== mode tables =============================================
- `mode_3264x1856_regs` (76 pairs) vs vendor
  `imx615_normal_video_setting` (72): address sets
  EQUAL (0x0305/0x0310 = 0070 additions); order diff =
  the known 0x0303/0x0306/0x030b/0x030f duplicate
  writes (vendor table itself carries these twice -
  the parser's dict keeps the final value, hence
  `0x0303 ven=04 fork=02` reflects the LAST pair: the
  fork's 0020/0058 2-lane value). All other value
  deltas (0x0114=01 0114, 0x3246/47=89 0115, 0x0303
  0020/0058, 0x3f14/0x3f80/0x3f81, 0x0306/0x0307/
  0x030b/0x030d/0x030e/0x030f) map to ledger A/Bs
  (0020-0076 era frequency/lane family, all measured
  NEGATIVE/POSITIVE as pinned).
- `mode_3264x2448_regs` (72) vs `imx615_preview_
  setting` (72): address sets equal, order equal, value
  deltas = 0x0202/0x0203 (exposure), 0x0303=0x04 (0092),
  0x0307/0x030b/0x030d/0x030e/0x030f (0022/0025 family),
  0x0340/0x0341 (frame length) - all ledger-covered.
- Vendor `streaming_control` (:661-:670) = bare
  `0x0100=0x01`/`0x00` only; `open()` (:2034) = i2c-addr
  probe -> `sensor_init()` (init table + mirror_flip) ->
  state init; mode tables applied at mode-switch, NOT
  re-applied per stream-on by the vendor. The fork's
  per-s_stream init+row rewrite is the mainline model -
  ordering dimension already A/B-ed (0051 30 ms after
  0x0100, 0104 8 ms table-to-stream gap, both NEG).

== Verdict / 0142 ===========================================
Sensor-side table parity CONFIRMED verbatim on 238 init
pairs + 72/72 mode pairs; the single untested cell is
the leading init standby `0x0100=0x00` (mtk :752).
0142 = prepend `{ 0x0100, 0x00 },` to
`imx615_init_regs` (anchor: unique two-line head
`imx615_init_regs[] = {` + `{ 0x0136, 0x18 },`),
verbatim table-order reproduction. Single I2C write
variable; ko-swap only (no Image flash); no new readback
line needed - the 0057 `streamed: readback 0x0100=` and
0093 brackets already observe the outcome. Reversibility:
revert chain + prior imx615 kos (0116-live 73af1bca /
0115 eceb6d44 / 0113 78b43bd3).

== State ====================================================
Live: qcom-camss `3d82c084` (0141), imx615 `7e9c998c`,
ov64b `e82325d0`; series `424de169` (90 entries);
revert chain head `qcom-camss-0140-live 8de77584`.
Replay tip for generation: 8f4433b35 (0141 applied).
