# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0148 run 109 (2026-12-14, boot 63): CSID4-side gen3
# `0xA4 = 0xFFFFFFF` RX-irq CLEAR-ALL A/B (the executed
# "0131b" refinement, 0148 PREP 28f8219) - NEGATIVE
# (latch YES, signature NO), with a SIDE FINDING: the
# PREP's W1C "inconclusive by construction" assumption is
# REFUTED - `0148 RX_IRQ_CLEAR(0xA4): wrote 0xFFFFFFF
# read 0xfffffff` (the clear cell RETAINS the written
# value; 17th LATCH family). CSID4 keeps the identical
# starvation signature (one reset-done `+1`, rx=0,
# buf_done=0, raw 0 B).

== Verdict =================================================
NEGATIVE (one cell = one variable):
- LATCH POSITIVE + PREP self-correction: the 0148 PREP
  predicted a W1C readback of 0x0 "inconclusive by
  construction" (0x0030/0x0E30-class precedent); the
  direct journal shows `CSID4 0148 RX_IRQ_CLEAR(0xA4):
  wrote 0xFFFFFFF read 0xfffffff` on EVERY CSID instance
  (CSID0 14:25:45, CSID1 14:25:50, CSID2 14:26:07, CSID4
  14:26:23 boot + 14:26:31 stream). The gen3 RX CLEAR
  bank cell 0xA4 is NOT read-zero - it holds the last
  written value, like the 0x0030/0x0430-class cells that
  latched 0x0. Inconclusive-by-construction list
  corrected: 0xA4 is latch-CONCLUSIVE at 0xFFFFFFF.
- SIGNATURE UNCHANGED: `CSID4 ISR: top=0x00000001
  rx=0x00000000 buf_done=0x00000000 en_vc=0x1` (boot
  14:26:23 + stream 14:26:31), `stream=1 rdi0
  cfg0=0x802b2140 rx-mask=0x01bfb800 buf-mask=0x2
  rdi-ctrl=0x1 top-mask=0x2001`, `stream=0` teardown,
  csid4 BEFORE=1 AFTER=2 DELTA=1, `raw 0 bytes`.
  The blanket clear-all at reset did NOT flush any
  hidden latched RX error blocking SOT/EOT.
- Same-visit chain intact (journal): 0147 SKEW/SKEWb ->
  0128 RESET_EXIT(0x1000)=0x02; 0131 0xA0 readback
  `0x1bfb800` beside the new 0148 line every visit.
- OTA cross-check (0148 OBS e2ff614): the value written
  is the shipping driver's own compiled
  `cam_ife_csid_lite_780_csi2_reg_info.irq_mask_all =
  0xFFFFFFF` @ irq_clear[0]=0xA4 - so the CSID4
  CLEAR-bank named dimension is CLOSED at the
  OTA-binary-named value.

== Controls / state ========================================
- Self-reboot (delegation 3bae3fd): `sudo reboot` 14:24
  -> boot 63 `up 0 minute`, uptime -s 14:24:48, RTC
  synced 14:25:27 at first query, disk ko `54e9f1a0`
  verified.
- Cold boot clean: imx615 id 0x0615 fab 0xb4 + ov64b id
  0x6442, no `-110`, no `Unable to handle`.
- ko gate: setfmt-exit 0, `crop:(0,608)/6560x3712`
  3280x1856 SRGGB10_1X10 first try.
- Rear gate (control): ov64b 6-0010 csid0 0 -> 11, raw
  201098240 bytes; reargate md5 `16f5b5cc` = the known
  `V0=/dev/video0` racy variant (3rd sighting: runs
  102/106/109; the `5e0be0ee` `video2` streak continues
  separately).
- head-30 pitfall honored: 0148 RX_IRQ_CLEAR confirmed by
  DIRECT `journalctl -b 0 | grep`.

== Cumulative LATCH map (updated) ========================
LATCH (source-named, executed path): ... (0147 list) +
**CSID gen3 0xA4=0xFFFFFFF (0148)** = 17th family (all
CSID instances). Inconclusive-by-construction list
CORRECTED: 0xA4 removed from the predicted-W1C class
(readback 0xfffffff, not 0x0); the W1C assumption itself
(0x0030/0x0E30 precedent applied to 0xA4) is REFUTED -
re-examine whether 0x0030/0x0020/0x0E30/0x0E20-class
readbacks are also retention rather than default-0
(queued check, no signature stakes).
CSID4 CLEAR-bank named dimension CLOSED at the
OTA-binary-named value.

== Ranked next =============================================
1. CSID4 IRQ-model dimension (0147 findings #2): the
   `+1` reset-done-only ISR with top-mask=0x2001 vs the
   mainline/gen3 CSID interrupt naming - now the
   least-exhausted host-side axis after both the CSIPHY
   2ph table (0147) and the CSID CLEAR bank (0148)
   closed; the OTA binary (0148 OBS) names the same
   top/rx/buf_done banks, so compare the fork's
   TOP_IRQ_MASK 0x2001 arming order against
   cam_ife_csid_hw_ver2.c's enable sequence line by
   line (binary-symbol offsets already located).
2. CSID4 0xA8 irq_set / 0x9C irq_status read-once
   dimensions (same ver2 bank, OTA-binary-named cells).
3. Owner-only flash batch (0106 i2c_speed / 0111 DT
   mirror); ADR 0005 pivot (qcom,qmi-sensors C6,
   Waydroid 0081 re-test).

== Artifacts ===============================================
Raw outputs: 0148-run109-stream.out
b1ab81131a745bfa70fb59369e59ad46, 0148-run109-reargate.out
16f5b5cc2e2cce0659701f82f6c09dc9. Patch 0148
831c256686c45053ba3c038b07848491, series
26d4813100bc1b085050df74a9206bc4 (97 entries), build
1797253957 exit 0 (applied: 0148 line 97/97). Live
qcom-camss `54e9f1a0`, imx615 `7a91d59e` (unchanged),
ov64b `e82325d0`; revert backup `qcom-camss-0147-live.ko`
bdb773de4762eb07eb3a367ce2e53ede + chain (0146 570e1e3b /
0145 b7786c9a / 0144 657a28d1 / 0143 7e2bbb1d / 0141
3d82c084 / 0140 8de77584 / 0139 bd33850e / 0138 6bb051a6
/ 0137 06f8dbaf / 0136 c6ed4d96 / 0134 d8d5f150 / 0133
75b49059 / 0132 0f34f106 / 0131 6e54adc9 / 0130 83973fa4
/ 0128 a4fe9798 / 0127 2eb31de2 / 0126 5147b6e5 / 0125
067d4bed / 0124 c9ab2714 / 0123 eff1b677 / 0122 514d4bfe
/ 0121 8e1bec8b / 0120 54250b8e / 0119 12647141 / 0118
08c1b5c7) + imx615 chain (0141-live 7e9c998c / 0116-live
73af1bca / 0115 eceb6d44 / 0113 78b43bd3). No reboot
pending.
