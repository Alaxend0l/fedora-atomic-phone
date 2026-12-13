# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0113 (2026-12-13, run 76, boot 29): mode_3264x1856 row
# 0x034d 0xc0 -> 0xd0 (0xcd0 = 3280, the width 0110 WATCHED the
# 6.1 QC stack name) + .width 3280 + hblank derived -> identical
# CSID4 +1/0 B signature: NEGATIVE. STOP RULE FIRES (0111+0112+
# 0113 all closed) -> docs/decisions/0005-imx615-0110-named-cell-set-closed.md.

== Primary readout (0113-adapted 0098 copy + camss dyndbg) ====
V0=/dev/video2 SEN=imx615 3-0010 kernel=7.4.0-rc3-fap-waffle+
BEFORE csid4=1 -> AFTER csid4=2: DELTA csid4 = 1
CSID4 ISR: top=0x00000001 rx=0x00000000 buf_done=0x00000000 en_vc=0x1
CSID4 isr rdi0-status: 0x00000000
CSID4 configure-rx: cfg0=0x00532103 cfg1=0x00000001 cphy=0 lanes=4 assign=0x3210 phy=4
CSID4 stream=1 rdi0 cfg0=0x802b2140 rx-mask=0x00000000 buf-mask=0x00000002 rdi-ctrl=0x00000001
imx615 3-0010: streamed: readback 0x0100=0x01 (ret 0) 0x0303=0x02 (ret 0)
raw 0 bytes (window 21:01:22..21:01:37)
Byte-identical to the 0111/0112/0108-era signature.

== The row cell was genuinely exercised =======================
The stock 0098 script hardcodes SRGGB10_1X10/3264x2448
(supported_modes[0]) and NEVER writes the 1856 row - the
named cell would have gone unexercised (zero-hit A/B, the
'A fix nobody can exercise' rule). Run 76 used the adapted
copy evidence/probes/0113-stream-3280-row-cells.sh (md5
d59dfe8a, staged at /home/phone/): set-format
SRGGB10_1X10/3280x1856 on sensor+csid4+rdi0 and
--set-fmt-video 3280x1856 on the video node; everything
else verbatim 0098 (139b87bd). Proof the 0113 mode[1]
bound: set-format did not EINVAL (mode table has 3280x1856
only post-0113), the graph streamed (DELTA csid4 = 1,
configure-rx + stream=1 words present) and imx615 printed
'streamed: readback 0x0100=0x01'. Mode selection itself
was 0072's closed axis. The 0x0303=0x02 readback is the
inherited 0103 chunked-burst artifact, not a new variable.

== Variable isolation =========================================
66-patch build 1797189656 ('applied: 0113' log line 66,
patch 1260fb4 md5 8a99feb6 both sides, APPLY-CHECK-OK on
the 65-patch replay): ONLY imx615.ko 0e785df7 -> 78b43bd3
(2 hunks: 0x034c/0x034d row byte + .width/hblank);
qcom-camss.ko 08c1b5c7 byte-identical to the 0112 live,
on-disk ov64b e82325d0 untouched (build's d4d39664 NOT
staged). Prior live saved as /home/phone/imx615-0112-live.ko
(0e785df7, reversible).
Boot 29: uptime 20:59:49 fresh RTC, disk kos md5-verified
pre-run, detect 'id 0x0615, fab 0xb4' at 3-0010, both
modules initstate live; cold-boot ov64b -110 ABSENT this
boot (clean 'identified (id 0x6442)' at 6.35 s) -> rear
gate exact C5 csid0 irq 0 -> 11 (delta 11), raw
201098240 bytes on the FIRST pass (the -110 recurrence is
itself racy, not deterministic). fap-home mounted clean
(e2fsck repair now held across boots 28 AND 29).

== Verdict ====================================================
0113 CLOSED NEGATIVE: the last 0110-named host/row cell
(mode row width 0xcd0/3280) is not the missing condition.
STOP RULE (owner ruling at 0110) FIRES: all three named
cells - link_freq (0111), timer_clk (0112), mode row
width (0113) - closed NEGATIVE with the identical
en_vc=0x1/rx=0/+1/0 B signature. The 0110-named host/row
cell set is declared CLOSED in
docs/decisions/0005-imx615-0110-named-cell-set-closed.md;
pivot proceeds: Waydroid 0081 re-test on the next mainline
OTA (provider@2.7-external-service) or host-side AIDL/
v4l2loopback (0077-0081), C6 auto-rotation via
qcom,qmi-sensors, and the remaining non-nameable axes
(0101 init-content, flash-gated DT mirror/i2c_speed 0106
class needing an owner Image-waffle flash, vendor HAL
blob timing disassembly) recorded as the open front-
camera ledger.
