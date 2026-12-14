# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0114 run 77 (2026-12-14, boot 30): VOID - staged ko was stale bytes, not the 0114 build

== Scope ==================================================
0114: single variable `{ 0x0114, 0x03 } -> { 0x0114, 0x01 }`
in `mode_3264x1856_regs` (decoded vendor `imx615_3.pb`
clock-lane byte, 0110 evidence
`20261213-0110-lineage-imx615-pb-decoded-writes.txt`).
Patch `54db52c` md5 `a12ecb5e`, series `aca1c008` 67
entries; 67-patch build `1797194658` (`applied: 0114` log
line 67 of 67, `atlh waffle-wait` exit 0). Plan: boot 30,
rear gate C5 first, then
`/home/phone/0113-stream-3280-row-cells.sh` (md5
`d59dfe8a`).

== Boot 30 verification ===================================
`uptime -s` 2026-12-14 02:03:41 (fresh RTC, up 1 min),
`uname -r` 7.4.0-rc3-fap-waffle+. Disk kos at verification
time: imx615 `d3ae74fac4081081045bc39307562dda`,
qcom-camss `08c1b5c7bc8fc16039fef6e017611b80`,
ov64b `e82325d073d3b4cfa7b3a10e5a3c50b0`. Cold boot clean:
`imx615 3-0010: Sony IMX615 sensor identified successfully
(id 0x0615, fab 0xb4)` and `ov64b 6-0010: OmniVision OV64B
identified (id 0x6442)` at 02:03:29 - no `-110`, no
bind-only recovery needed. `/tmp/ov64b-recover.sh` re-scped
per the tmpfs pitfall.

== Rear gate (before front A/B) ===========================
`rear-verify-sfmt.sh` (`20261214-0114-run77-reargate.out`
md5 `523e597f`): ov64b 6-0010 csid0 irq 0 -> 11 (delta 11),
raw 201098240 bytes - exact C5. (The gate also probes the
front: `imx615 3-0010: csid4 irq 0 -> 1, raw 0 bytes` at
02:08:16 - the pre-existing front signature.)

== Run 77 attempts ========================================
`0113-stream-3280-row-cells.sh` run 3x (02:08:41,
02:09:20, 02:14:58;
`20261214-0114-run77-void-stale-ko.out` md5 `226dffa6`):
all three `VIDIOC STREAMON returned -1 (Broken pipe)`
(-EPIPE), csid4 delta +1, raw 0 bytes, degenerate window
`HH:MM:SS..HH:MM:SS` (fails before the first frame).
Journal (`journalctl -b -0 | grep imx615|camss`): CSIPHY4
power sites + `CSID4 reset` + `CSID4 ISR: top=0x00000001
rx=0x00000000 buf_done=0x00000000 en_vc=0x1` + `CSID4 isr
rdi0-status: 0x00000000` then `Failed to start media
pipeline: -32` - startup dies BEFORE `configure-rx`, so
the `cfg0=0x00532103` readout never appears.

== Diagnosis: EPIPE = ACTIVE format mismatch = stale ko ===
`camss-video.c` `-EPIPE` sites (video_get_subdev_format:98
NULL remote, :232 `pix->width != sd_pix->width` etc.).
Diagnostic script-file runs (`/home/phone/0114-setfmt-probe*.sh`):
- `media-ctl --set-format` (deprecated `-f` form) on
  sensor + csid4 + rdi0: `Unable to setup formats:
  Invalid argument (22)` exit 1 all three.
- `media-ctl --get-format '"imx615 3-0010":0'` shows the
  sensor ACTIVE `SRGGB10_1X10/3264x1856` with
  `crop.bounds:(0,0)/6560x4928 crop:(16,608)/6528x3712` -
  the PRE-0113 mode-1 geometry (0113 changed `.width` to
  3280 and the vendor-named `0x034d 0xc0->0xd0`).
  `3264x1856` is impossible in the 67-patch source
  (modes are 3264x2448 and 3280x1856, mini-vm volume
  `/work/linux-waffle/drivers/media/i2c/imx615.c:595/610`).
- `media-ctl -V` (non-deprecated) exits 0 on all three.
So `find_mode(3280,1856)` fails on the RUNNING driver ->
the loaded imx615.ko predates 0113.

== Staged-ko forensics ====================================
- Phone disk `imx615.ko d3ae74fa` == phone's ancient
  `/lib/modules/.../i2c/imx615.ko.bak-run47b d3ae74fa`
  (run-47b era, pre-0111).
- `d3ae74fa` exists NOWHERE else: not in the build volume
  (`/work/out-waffle-full/drivers/media/i2c/imx615.ko` =
  `ce63d86735f1500ce76795b3f9a91f76`, 36760 B), not among
  host `/tmp/opencode/imx615-*.ko` snapshots (0113 copy
  `78b43bd3` 36760 B fetched 20:41 CET = 14:41 EST, right
  after the 0113 build `1797189656` 14:34->14:39), not on
  mini-vm `/tmp` or home.
- 0114 build log `1797194658` verified genuine:
  `applied:` list contains 0111/0112/0113/0114 (67 lines,
  `applied: 0114` last), waffle-wait exit 0; volume source
  carries the hunks (`imx615.c:510 { 0x0114, 0x01 }` in
  the 1856 row, :416 `{ 0x0114, 0x03 }` kept on the 2448
  row, :610 `.width = 3280`).
=> the file that reached the phone at staging time was
   stale bytes (md5 `d3ae74fa` recorded in the 0114
   BUILT+STAGED HANDOFF entry cannot be reproduced from
   any build output); the recorded 0114 disk md5 passed
   the pinned freshness rule (disk ko md5 + `initstate
   live`) because the freshness check compares against
   the value staging ITSELF recorded - a self-confirming
   pair. New pitfall pinned.

== Verdict =================================================
0114 run 77 VOID: the 0114 ko never executed; the three
`STREAMON -1 (Broken pipe)` / `+1`/0 B reads characterize
the PRE-0113 ko failing `find_mode(3280,1856)`
(-EPIPE at video-vs-csid4 ACTIVE compare), not the
`en_vc=0x1`/`rx=0` silent-lane signature to beat. The
0113 run 76 NEGATIVE stands (host fetch `78b43bd3`
matches the 0113 build window; boot 29 ran it).
Remediation: genuine artifact fetched hop-verified
(volume `ce63d867` -> mini-vm `~/imx615-0114-67.ko
ce63d867` -> host `/tmp/opencode/imx615-0114.ko ce63d867`
-> phone `/home/phone/imx615-0114.ko`); phantom kept as
`/home/phone/imx615-0114-void.ko d3ae74fa`; revert point
`/home/phone/imx615-0113-live.ko 78b43bd3` untouched;
on-disk `imx615.ko` now `ce63d867` (36760 B),
`qcom-camss 08c1b5c7` and `ov64b e82325d0` unchanged.
**OWNER REBOOT PENDING -> boot 31 run 78: verify disk ko
md5 `ce63d86735f1500ce76795b3f9a91f76` + `uptime -s`
fresh + `initstate live`, cold-boot ov64b `-110` check +
bind-only recovery (re-scp `/tmp/ov64b-recover.sh`!),
rear gate C5 FIRST, then
`/home/phone/0113-stream-3280-row-cells.sh` (md5
`d59dfe8a`); readout = sensor `--get-format` must show
`3280x1856` (proves the 0113 width cell loaded), CSID4
`cfg0`/`en_vc`/`rx` + raw bytes vs the identical
0111/0112/0113 `+1`/0 B signature.**
