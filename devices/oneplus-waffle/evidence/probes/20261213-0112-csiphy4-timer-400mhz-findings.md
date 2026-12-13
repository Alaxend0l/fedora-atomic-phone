# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0112 (2026-12-13, run 75, boot 28): re-ground of 0079's
# forced CSIPHY4 timer_clk_rate 480000000 -> 400000000 (the
# value 0110 WATCHED as cam_cc_csi4phytimer_clk in the working
# 6.1 stack's clk_summary while streaming this exact front
# imx615) -> identical CSID4 +1/0 B signature: NEGATIVE.

== Primary readout (0098 script + camss dyndbg, run 75) ====
V0=/dev/video2 SEN=imx615 3-0010 kernel=7.4.0-rc3-fap-waffle+
BEFORE csid4=2 -> AFTER csid4=3: DELTA csid4 = 1
CSIPHY4 0112 timer: forced timer_clk_rate=400000000
(6.1 clk_summary cam_cc_csi4phytimer_clk 400 MHz) - the
dev_info relabel proves the new value reached
csiphy_set_clock_rates_legacy :207 and clk_set_rate on
both power paths (2 prints, same as 0079 era).
CSID4 ISR: top=0x00000001 rx=0x00000000 buf_done=0x00000000 en_vc=0x1
CSID4 configure-rx: cfg0=0x00532103 cfg1=0x00000001 cphy=0 lanes=4 assign=0x3210 phy=4
raw 0 bytes
Byte-identical CSID4 words to the 0111/0108-era
signature (480 MHz era): the settle-window tick math
(0x35 = 53 ticks = 132.5 ns at 400 MHz vs 110 ns at
480 MHz) is NOT the missing condition.

== Variable isolation =======================================
65-patch build 1797188001 ('applied: 0112' log line 65,
patch b1706c2 md5 e44e4361 both sides, APPLY-CHECK-OK on
the 64-patch replay state): ONLY delta vs the 0111 boot
is qcom-camss.ko ad85b9d5 -> 08c1b5c7 (single hunk in
camss-csiphy.c; expected hash move pinned in the commit).
imx615.ko 0e785df7 (0111) and on-disk ov64b e82325d0
unchanged (build's d4d39664 NOT staged). Prior live
qcom-camss saved as /home/phone/qcom-camss-0111-live.ko
(ad85b9d5, md5-verified) - reversible.
Boot 28: uptime 20:17:14 fresh RTC, disk kos md5
verified pre-run, imx615 detect 'id 0x0615, fab 0xb4'
at 3-0010, both modules initstate live, fap-home
mounted clean (fsck repair held across a second boot).

== Boot 28 cold-boot ov64b -110 recurrence ==================
Third consecutive cold boot with 'Error reading reg
0x300b: -110 / probe failed -110' at 6.07 s -> entity
absent -> garbage gate pass ('Unable to parse link:
Invalid argument (22)', csid0 irq 0 -> 1). Bind-only
recovery (echo 6-0010 > /sys/bus/i2c/drivers/ov64b/bind,
'id 0x6442', entity 442) -> rear gate exact C5 csid0
irq 1 -> 12 (delta 11), raw 201098240 bytes. Pitfall:
/tmp on the phone is tmpfs - the recovery script must be
re-scp'd after every reboot (first attempt this boot hit
'No such file or directory').

== Verdict ==================================================
0112 CLOSED NEGATIVE: the CSIPHY4 timer tick cell, as
run by the WORKING 6.1 stack (400 MHz), does not flip
the front CSID4 gate either. Named 0110 host-side cells
now closed: link_freq (0111), timer_clk (0112). One
named cell remains: 0113 = mode row width 3280
(0xcd0x09a0 QC row vs mode_3264x1856; patch 1260fb4,
series 66). If 0113 also closes NEGATIVE with the
identical signature, the agreed stop rule fires:
declare the 0110-named host/row cell set closed in
docs/decisions.md and pivot (Waydroid 0081 re-test, C6).
