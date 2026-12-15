# SPDX-License-Identifier: AGPL-3.0-or-later
# 0204 A/B — read-only lyt808 stream-on framing dump (8 x
# CCI_REG8 cci_read at the end of lyt808_start_streaming):
# the sensor answers EXACTLY the in-tree mode-table words
# (0111=0x0003 0112=0x000a 0113=0x000a 0114=0x0002
# 0136=0x0013 0137=0x0033) — the sensor-side write path is
# faithful at the register level at the locked 300745614
# menu (2026-12-15, run 204, boot 116, lyt808 ko `f0bf06de`,
# camss unchanged `e63d9ea2`, no reboot)

## Hypothesis

With the CSID readout cluster CLOSED (0202 `0x53C` W1C-like,
0203 `0x538` READ-ONLY, 0167 `0x568` halt=0) and CSID1 frozen
at `0x48000008` across two configures while healthy CSIDs
evolve, the un-probed axis is the SENSOR stream-on side: does
the fork's 300745614 menu actually program the framing the
0159 reference implies (`datarate:685700000` = 300745614 x
2.28, C-PHY)? A read-only dump of the Sony-style framing map
answers without touching behavior.

## Patch + swap chain

- `0204-media-i2c-lyt808-streamon-framing-regs-read-only-A-B.patch`:
  8 `cci_read(CCI_REG8(0x0111/0x0112/0x0113/0x0114/0x0136/
  0x0137/0x0138/0x013A))` + one `0204 streamon:` label after
  `MODE_SELECT 0x0100=0x01` + `usleep_range`. Zero writel.
- **Two zero sources caught on the way (each pinned):**
  (1) builder `printf` consumed a bare `%04llx` as printf's
  own missing arg, baking the LITERAL `0x0000` into the
  format string — the `08:26:57` label prints literal zeros;
  fixed with `%%04llx`. (2) the first draft used
  `CCI_REG16` while the mode table writes these registers as
  `CCI_REG8` (`:598 {CCI_REG8(0x0111), 0x03}`, `:816-818
  0x0112/0x0113/0x0114 = 0x0a/0x0a/0x02`, `:128-129
  0x0136/0x0137 = 0x13/0x33`); fixed to `CCI_REG8` before
  the build.
- **Hunk-authoring saga (5 rebuilds):** a leading context run
  STARTING on a blank line (1384) is rejected by BOTH
  `git apply` and `patch` even when bytes are identical
  (`-1384,6` and `-1383,7` each FAILED at byte-identical
  context); the accepted hunk anchors INSIDE statements —
  `usleep_range`(1386)+blank(1387) leading + `return 0;`(1388)
  +`}`(1389) trailing, `-1386,4/+1386,31` = BODY-OK +
  `REPRO-OK` replicating `apply_patches` on a fresh container
  (`repro-0204.sh`: reset 9359fc748 + series 0001-0203 +
  `git apply --check` 0204).
- Build `1797322592` exit 0 `applied: 0204` = 1; lyt808
  md5 `f0bf06def2d561c1fdf7775b4d5d1302` 4-hop verified
  (mini `f0bf06de` -> `/tmp/opencode` -> `/home/phone` ->
  `/lib/modules/7.4.0-rc3-fap-waffle+/...`). Hot-swap via
  `swap-lyt808-0204.sh` — now with the LIVE-FIXED dynamic
  i2c node (`D=$(ls /sys/bus/i2c/drivers/lyt808/ | grep -oE
  '[0-9]+-001a')`): the old hardcoded `5-001a` silently
  skipped unbind on a `4-001a` boot (rmmod "in use" -> old
  module stayed resident, no 0204 label on the first
  attempt). camss stayed `e63d9ea2` (no reboot; boot 116
  continues).

## Result (`20261215-0204-run204-reargate.out` + journal)

- `lyt808 4-001a: 0204 streamon: 0111=0x0003 0112=0x000a
  0113=0x000a 0114=0x0002 0136=0x0013 0137=0x0033
  0138=0x0000 013A=0x0000` (09:17:49, post-re-swap) — every
  value EQUALS the mode-table entry: the I2C path, the
  stream-on sequence and the menu are demonstrably healthy;
  the sensor IS programmed as the fork intends.
  `0 failed to start streaming` this boot.
- Framing decode: HTS = 0x030A = 778, VTS = 0x0A02 = 2562,
  X_OUT = 0x1333 = 4915. The 0159 vendor reference dump
  shows the SAME `0136=0x0013 0137=0x0033` for lyt808 at
  `datarate:685700000`, so the fork's X_OUT matches the
  reference; the HTS-vs-datarate identity
  (`685700000/2.28/778 = 881362` px/line-time vs X_OUT
  4915) stays an open arithmetic question — no offline
  vendor lyt808 per-mode HTS table exists in the techpack
  mirror to diff against.
- Store unchanged (read-only patch): CSID1 `520/524=0
  538=0x48000008 53C=0 568=0` (`08:27:11` 0167 line);
  lyt808 `124331 -> 166990` (delta 42659)/0 B.
- Controls: ov64b `33 -> 44` (delta 11)/201098240 B PASS,
  imx581 `3 -> 4` (delta 1), imx615 `3 -> 4` +
  `STREAMON -1 (Broken pipe)`. (i2c adapter nodes drifted
  again this gate: lyt808 `5-001a`, ov64b `6-0010`,
  imx581 `4-001a` — the gate script resolves live.)

## Verdict

**NEG** (diagnostic) — the sensor-side write path is
exonerated at the register level: the wire reaches the
sensor and the menu words land verbatim. The remaining
sensor-side question is semantic (is HTS=778 the right line
time for this link rate?), for which no offline table
exists. The axis returns to the CSID per-RDI bank.

## Next (0205)

780.h :651-:679 names `irq_status 0xEC / irq_mask 0xF0 /
irq_clear 0xF4 / irq_set 0xF8` for RDI0, and the vendor
techpack registers THAT bank as `csid%d_buf_done`
(cam_ife_csid_hw_ver2.c :7610) — the buf_done IRQ source.
The fork defines 0xEC/0xF4/0xF8 (:68-72) but NEVER 0xF0, and
:876 closed "RDI0 irq masked" only because the MAINLINE
gen3 map lacks the cell — a D20-rescinded inbound-knowledge
limit: the 780 header names it directly. 0163 already saw
`0xEC=0x00e11ff8` pending (BIT23 set, fork :69
`RUP_DONE_IRQ_STATUS BIT(23)`) while `0x094/0x7C` BIT13
never latches. 0205 = define `CSID_CSI2_RDIN_IRQ_MASK(rdi)
(0xF0 + 0x10*rdi)` + ONE `writel(0xffffffff, ...)` at the
configure site (techpack `irq_mask` is an ENABLE mask —
all-ones un-gates every per-RDI event incl. RUP_DONE; the
fork never touches the cell, so this tests the mask axis
alone) + `0205 rdi-irq-mask(0xF0): read ... 0EC=...` echo.
