# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0108 (2026-12-13, run 72, boot 23): the second
# power-ORDER permutation - XCLR asserted BEFORE the rail
# ramp - yields the byte-identical CSID4 signature:
# NEGATIVE. The reset-during-rail-ramp window is not the
# missing cell.

== Staging =============================================================
63-patch build 1797181799 ('applied: 0108' at log line 63,
ko 87f9dfed, qcom-camss ad85b9d5 byte-identical); series
0001-0104+0106+0107+0108 - ko delta d7b1b600 -> 87f9dfed is
exactly the one inserted gpiod_set_value(reset, 1)
statement. Owner reboot; boot 23 verified (disk md5
87f9dfed, initstate live, ID 0x0615 fab 0xb4).

== Gate ================================================================
Rear ov64b exact C5 first (+11 / 201098240 B, no -110 this
boot), then 0098 script (139b87bd).

== Result =============================================================
DELTA csid4 = 1 (ISR 'en_vc=0x1', rx=0x00000000,
rdi0-status 0x00000000), raw 0 bytes; configure-rx
'cfg0=0x00532103 cphy=0 lanes=4 assign=0x3210 phy=4' and
CSIPHY4 sites identical to runs 49-71; 'pre-stream cells:
inclk=19200000 dovdd=1 avdd=1 dvdd=1 xclr=0' as usual.

== Structural readout: why pre-release permutations collapse ==========
0107 measured 'no assert inside power_on' (the 0107 hunk
dropped the assert; addendum in 20261213-0107-*-findings.md)
and 0108 measures 'assert before rails'. Both end in the
same sensor-visible STATE at the only moment that matters
for MIPI streaming: XCLR low + rails up + MCLK running +
t4=100 ms of settle before any I2C transaction. Any
re-ordering of the assert/inclk/rails statements BEFORE the
release converges to that state through the fixed t0/t4
gaps, so the pre-release permutation family is
observationally degenerate - two of its slots now measured
identical, corroborating the convergence argument.

The sensor-visible, NON-degenerate orderings that remain:
- XCLR release BEFORE inclk enable (the sensor boots and
  latches its state machine WITHOUT MCLK, which arrives
  only after reset release - a genuinely different internal
  boot sequence; last high-value permutation),
- avdd/dovdd/dvdd internal ramp ORDER (regulator_bulk keeps
  DT-list order; the closed MTK HAL's main_power_id-then-
  backup_power_id args are the only vendor hint - a rail
  sequence change would need per-regulator enable calls, a
  larger hunk).

== Ledger state =======================================================
Order family: 0107 (no-assert-in-power_on) NEGATIVE, 0108
(assert-before-rails) NEGATIVE. All vendor-NAMED cells
closed (values 0101, mode rows 0092-0099, transactions
0102/0103, gaps 0051/0052/0062/0104, address 0105); host
i2c_speed flash-gated (0106). Decision point: 0109 =
release-before-inclk (the last non-degenerate power_on
permutation, one stageable hunk) or declare the sensor-side
space closed (values/timing/transaction/address/order all
A/B'ed or proven degenerate) and pivot (Waydroid 0081
re-test, qcom,qmi-sensors, C6 rear-periphery).
