# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0114 (2026-12-14, boot 31, run 78): mode row `0x0114 0x03 -> 0x01` NEGATIVE

== Scope ==================================================
Single imx615.ko variable: `{ 0x0114, 0x03 } -> { 0x0114,
0x01 }` in `mode_3264x1856_regs` ONLY (the Sony clock-lane
timing byte; decoded vendor `imx615_3.pb` names
`0x0112/0x0113/0x0114 = 0A,0A,01` in its 3280x2464 row -
`20261213-0110-lineage-imx615-pb-decoded-writes.txt`;
0x0112/0x0113 already match mainline). Patch `54db52c`
md5 `a12ecb5e`, series `aca1c008` 67 entries; build
`1797194658` `applied: 0114` line 67/67, waffle-wait
exit 0. Run 77 (boot 30) was VOID (stale bytes, see
`20261214-0114-run77-void-stale-ko-findings.md`); this
run 78 is the first REAL execution of the 0114 ko.

== Boot 31 verification ===================================
`uptime -s` 2026-12-14 07:08:53 (fresh RTC, up 1 min;
owner reboot - an earlier 'rebooted' message had NOT
taken effect: `up 5:04` still matched boot 30 02:03:41),
`uname -r` 7.4.0-rc3-fap-waffle+. Disk kos: imx615
`ce63d86735f1500ce76795b3f9a91f76` (the verified
out-waffle-full artifact), qcom-camss
`08c1b5c7bc8fc16039fef6e017611b80`, ov64b
`e82325d073d3b4cfa7b3a10e5a3c50b0`. Script
`0113-stream-3280-row-cells.sh` md5 `d59dfe8a`;
`/tmp/ov64b-recover.sh` re-scped (rebuilt md5
`da559ee7` after the workstation power loss wiped host
`/tmp/opencode`). Cold boot clean: `id 0x0615, fab
0xb4` + `id 0x6442` at 07:08:42, no `-110`, no
`Failed to start`.

== ko-authenticity gate (passes before any A/B read) ======
Pre-stream `media-ctl --get-format '"imx615 3-0010":0'`
shows driver DEFAULT mode-0 `3264x2448 crop:(16,16)/
6528x4896`; after the script's set-format the sensor
ACTIVE is `SRGGB10_1X10/3280x1856` with
`crop:(0,608)/6560x3712` - the 0113 `.width=3280` +
`0x034d 0xc0->0xd0` cells PROVE the loaded ko is the
67-patch build (the boot-30 phantom could not accept
3280 at all: `Unable to setup formats: Invalid argument
(22)` + `3264x1856`).

== Rear gate (C5 first) ===================================
`rear-verify-sfmt.sh` (`20261214-0114-run78-reargate.out`
md5 `0584d47a`): ov64b 6-0010 csid0 irq 0 -> 11 (delta
11), raw 201098240 bytes - exact C5. NOTE the gate's own
front probe printed `VIDIOC STREAMON returned -1 (Broken
pipe)` + `csid4 0 -> 1`: the gate binds the 2448 row the
0113-width ko reports as 3264x2448 vs the gate's
expected set - the pre-existing gate/front-format quirk,
NOT a rear-gate failure (rear raw byte count exact).

== Run 78 readout =========================================
`20261214-0114-run78-clock-lane-0x0114.out` md5
`3eab8d29`:
- `BEFORE: csid0=11 csid1=1 csid2=1 csid3=0 csid4=1` ->
  `AFTER: csid4=2`; DELTAs `0/0/0/0/+1`;
  window `07:11:06..07:11:21` (full 15 s - the VOID run
  77 windows were degenerate `SS..SS` pre-first-frame);
  `raw 0 bytes`.
- CSIPHY4: power sites + `0112 timer
  forced timer_clk_rate=400000000` x2 + `HW Version
  = 0x00`; CSID4 `reset rst-cfg=0x00000011
  top-mask=0x00002001`; `configure-rx: cfg0=0x00532103
  cfg1=0x00000001 cphy=0 lanes=4 assign=0x3210 phy=4`
  (unchanged); `stream=1 rdi0 cfg0=0x802b2140
  rx-mask=0x00000000 buf-mask=0x00000002`;
  `ISR: top=0x00000001 rx=0x00000000 buf_done=0x00000000
  en_vc=0x1`; `isr rdi0-status: 0x00000000`.
- imx615: `0093 mode-write: 0x0303=0x02 (ret 0)` +
  `0093 ctrls: 0x0303=0x02` (inherited 0103 chunked-
  burst readback artifact, not a variable); `pre-stream
  cells: inclk=19200000 dovdd=1 avdd=1 dvdd=1 xclr=0`;
  `streamed: readback 0x0100=0x01 (ret 0)`.

== Verdict =================================================
0114 CLOSED NEGATIVE: the vendor-named clock-lane timing
byte `0x0114 0x01` (vs mainline `0x03`) on the streamed
1856 row leaves the identical `en_vc=0x1`/`rx=0x00000000`
`+1`/0 B signature - no frame, no CSID4 rx activity,
`cfg0`/`assign` unchanged. With the ko-authenticity gate
(3280x1856 + crop `6560x3712`) this is a clean single-
variable A/B and the 0110-named-cell stop rule (ADR
0005) stands: `0x0114` joins the closed set; remaining
decode-named cells `0x3246/47 89-vs-81`, `0x3F14
00-vs-01`, `0x3F80/81 0384-vs-00A0` stay queued under the
same bar.
Revert point unchanged: `/home/phone/imx615-0113-live.ko
78b43bd3`; void phantom kept
`/home/phone/imx615-0114-void.ko d3ae74fa`.
