# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0111 (2026-12-13, run 74, boot 27): host-side
# link_freq cell named by the WORKING 6.1 QC stack
# (0110 CAM_START_PHYDEV 'Datarate: 716300000' -> D-PHY
# link_freq 716300000/2 = 358150000) vs fap's 0069-era
# 840000000: identical CSID4 signature -> NEGATIVE.

== Primary readout (0098 script, run 74) ====================
V0=/dev/video0 SEN=imx615 3-0010 kernel=7.4.0-rc3-fap-waffle+
BEFORE csid4=3 -> AFTER csid4=4: DELTA csid4 = 1
CSID4 ISR: top=0x00000001 rx=0x00000000 buf_done=0x00000000 en_vc=0x1
CSID4 configure-rx: cfg0=0x00532103 cfg1=0x00000001 cphy=0 lanes=4 assign=0x3210 phy=4
CSID4 stream=1 rdi0 cfg0=0x802b2140 rx-mask=0x00000000 buf-mask=0x00000002
raw 0 bytes (window 19:45:44..19:45:59)
Byte-identical to the 0108-era 840 MHz signature (run 72:
same cfg0/cfg1/stream words, same +1/0 B). CSID cfg0 is
rate-independent by construction (VC/dt/lane fields), so
the identical word is expected; the changed input is the
ko menu link_freq[] :130 value that camss_get_link_freq()
reads for CSIPHY's D-PHY clock/settle math (0098 header
:56 'csiphy :162 takes the D-PHY link_freq/4 clock math').
run 74b re-run (camss-csiphy.c + camss-csid.c dyndbg
enabled) confirmed the same +1/0 B; the current
qcom-camss ad85b9d5 has no settle_cnt dev_dbg (that print
lived in the fccb8c3e-era instrumentation ko) - the code
path from menu to camss_get_link_freq is the proven single
input.

== Variable isolation =======================================
64-patch build 1797186927 ('applied: 0111' log line 64):
vs the 0108 build 87f9dfed the ONLY ko delta is
IMX615_LINK_FREQ 840000000 -> 358150000 +
IMX615_DT_LINK_FREQ_MIRROR 840000000 keeping the probe
membership gate (:1282) on the flashed dtsi endpoint
(flash-gated, 0106 class). qcom-camss ad85b9d5
byte-identical; on-disk ov64b e82325d0 untouched (this
build's ov64b hashed d4d39664 but was NOT staged).
Boot 27: uptime 19:39:02 fresh RTC, disk ko md5 0e785df7,
detect 'id 0x0615, fab 0xb4' at 3-0010, fap-home mounted
(fsck-repaired), initstate live.

== Boot 27 cold-boot ov64b -110 recurrence ==================
Known pitfall re-materialized: 'ov64b 6-0010: Error
reading reg 0x300b: -110 / probe failed -110' at cold
boot -> no ov64b media entity -> rear-verify-sfmt.sh
printed 'Unable to parse link: Invalid argument (22)' +
STREAMON -1 (Broken pipe)/-EINVAL with csid0 irq 0 -> 1
(garbage, entity absent). Bind-only recovery
'echo 6-0010 > /sys/bus/i2c/drivers/ov64b/bind' ->
'OmniVision OV64B identified (id 0x6442)' entity 442 ->
rear gate re-run exact C5: csid0 irq 2 -> 13 (delta 11),
raw 201098240 bytes. Rule re-pinned: check
'grep ov64b /proc'... dmesg for -110 BEFORE the first
gate pass; parse-link EINVAL + irq 0 reads mean the
entity is missing, not a graph bug.

== Verdict ==================================================
0111 CLOSED NEGATIVE: the single largest named host-side
discrepancy from the 0110 streaming observation
(Datarate 716300000/2 vs fap's 840000000, 2.3x) is NOT
the missing condition. The host samples the lanes at the
vendor's own link rate and still sees en_vc ack with
rx=0: consistent with the sensor never driving CSIPHY4
lanes (0086/0110 differential family). Remaining named
0110 cells: 0112 = CSIPHY4 timer_clk 400 MHz (0079's
forced 480000000 contradicted by 6.1 clk_summary
cam_cc_csi4phytimer_clk 400000000), 0113 = mode row
width 3280 (QC res 0xcd0x09a0 vs mode_3264x1856).
