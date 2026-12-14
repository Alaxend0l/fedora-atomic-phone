# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0138 run 99 (2026-12-14, boot 53): SETTLE VALUE
# A/B - NEGATIVE. The static vendor/mainline value 0x19
# overwrote the computed 0x31 in all five LIVE settle
# cells (`0x0E08=0x19 0x0008=0x19 0x0408=0x19 0x0808=0x19
# 0x0C08=0x19`) yet CSID4 keeps the identical starvation
# signature (one reset-done `+1`, rx=0, buf_done=0, raw
# 0 B). Combined with 0136 (clock-lane offset) and 0137
# (four data-lane offsets), the ENTIRE settle dimension -
# live offsets AND both source-named values (fork-computed
# 0x31 at 0112 400 MHz + vendor techpack table 0x19 +
# mainline-tested 0x19) - is CLOSED as the CSID4 silence
# cause. Next: 0139 = remaining upstream-TESTED 0x0E00-
# block cells (non-default-first).

== Verdict =================================================
NEGATIVE (single variable = VALUE):
- OVERWRITE CONFIRMED: journal sequence shows the fork's
  computed path then the static value in the SAME enable
  visit: `0136 SETTLE(0x0E08): wrote 0x31 read 0x31` ->
  `0137 SETTLE-DL: 0x0008=0x31 0x0408=0x31 0x0808=0x31
  0x0C08=0x31` -> **`0138 SETTLE-0x19: 0x0E08=0x19
  0x0008=0x19 0x0408=0x19 0x0808=0x19 0x0C08=0x19`** ->
  0128 RESET_EXIT(0x1000)=0x02 - all five live settle
  cells hold the vendor/mainline 0x19 at RESET_EXIT time.
- SIGNATURE UNCHANGED: `CSID4 ISR: top=0x00000001
  rx=0x00000000 buf_done=0x00000000 en_vc=0x1` (boot
  12:27:36 + stream 12:27:44), `stream=1 rdi0
  cfg0=0x802b2140 rx-mask=0x01bfb800 buf-mask=0x2
  rdi-ctrl=0x1 top-mask=0x2001`, `stream=0` teardown,
  csid4 BEFORE=1 AFTER=2 DELTA=1, `raw 0 bytes`.
- MECHANISM CLOSED (whole dimension): the 0135 PREP
  HS-settle starvation hypothesis is now refuted at both
  levels - wrong-offset (0136/0137 proved the live cells
  latch) AND wrong-value (this run: the two independent
  source-named candidates 0x31 and 0x19 both leave CSID4
  silent). No settle-related variable remains that is
  named by a source with evidence the vendor programs
  something else (the techpack dynamic
  `settle_time/200000000` from camx is not obtainable on
  this stack per 0138 PREP `d747ae8`).

== Controls / state ========================================
- ko gate: setfmt-exit 0, `crop:(0,608)/6560x3712`
  3280x1856 SRGGB10_1X10 first try.
- Rear gate (control): ov64b 6-0010 csid0 0 -> 11, raw
  201098240 bytes - known-good byte-length streak
  (reargate md5 `5e0be0ee` BYTE-IDENTICAL to run 98's);
  V0=/dev/video2 (known racy variant); lyt808 csid1 +1,
  imx581 csid2 +1 (known).
- Boot 53: `up 0 minute`, uptime -s 2026-12-14 12:26:05,
  RTC synced `Dec 14 12:26:30` at first query; disk kos
  qcom-camss 6bb051a642f3bc6e997c27a60bb9897b (NEW),
  imx615 7e9c998c, ov64b e82325d0 (untouched); cold boot
  imx615 id 0x0615 fab 0xb4, ov64b id 0x6442, no -110;
  no `Unable to handle` lines.
- head-30 pitfall honored: 0136/0137/0138/RESET_EXIT
  confirmed by DIRECT `journalctl -b 0 | grep`.

== Ranked next (0139) ======================================
1. 0139 = remaining upstream-TESTED 0x0E00-block cells
   never written (`lane_regs_sm8650[]` clock-lane block):
   0x0E00=0x80, 0x0E04=0x0C, 0x0E0C=0xFF, 0x0E10=0x52,
   0x0E14=0x60, 0x0E1C=0x0A, 0x0E20=0x00, 0x0E28=0x04,
   0x0E2C=0x01, 0x0E30=0x00, 0x0E34=0x0F, 0x0E38=0x1F,
   0x0E3C=0xB8 - non-default-first per the 0133 lesson:
   spot-latch batch 0x0E00=0x80 0x0E0C=0xFF 0x0E14=0x60
   0x0E38=0x1F (all != reset 0, one block family = one
   variable).
2. family-A data-lane block 0x0094/0x00A0/0x0090/0x0098
   (techpack :66-70) queued behind (0x0E-block
   writability evidence favors 0x0E first).
3. 0131b 0xA4=0xFFFFFFF CSID clear-all refinement stays
   recorded.
4. If the 0x0E00 set runs out with CSID4 silent, the
   CSIPHY-side named-cell space (upstream + techpack
   tables) is exhausted -> the next dimension is the
   CSID4 wrapper/CMU side (0132-closed wrapper 0x10
   needs an owner DT reg-size change to retest) or
   sensor-side streaming state re-audit.

== Artifacts ===============================================
Raw outputs: 0138-run99-stream.out 81e853d88e13d391ffff
b618af322320, 0138-run99-reargate.out 5e0be0eed2c480cbfb
0c037848f1750b (identical to run 98 - same known-good
control). Patch 0138 4fc047f234864d27aa57b5255335e334,
series ce06a71b67a767f11f203e5346c88496 (87 entries),
build 1797247439 exit 0 (applied: 0138 line 87/87).
Live qcom-camss 6bb051a6; revert backup
qcom-camss-0137-live.ko 06f8dbaf02d931bad44455dd2aa7411f
+ chain (0136 c6ed4d96 / 0134 d8d5f150 / 0133 75b49059 /
0132 0f34f106 / 0131 6e54adc9 / 0130 83973fa4 / 0128
a4fe9798 / 0127 2eb31de2 / 0126 5147b6e5 / 0125 067d4bed
/ 0124 c9ab2714 / 0123 eff1b677 / 0122 514d4bfe / 0121
8e1bec8b / 0120 54250b8e / 0119 12647141 / 0118 08c1b5c7)
+ imx615 chain (0116-live 73af1bca / 0115 eceb6d44 /
0113 78b43bd3). No reboot pending.
