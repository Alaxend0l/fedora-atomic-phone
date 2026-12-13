# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0106 (2026-12-13): the last vendor-NAMED host cell -
# i2c_speed = 1000 kHz (imx615-mtk.c :228) - BUILDS AND
# APPLIES but is NOT STAGEABLE under the module-only A/B rule:
CONFIG_I2C_QCOM_GENI=y (built-in) in kernels/qcom-sm8650/
fap.config, so the patch lands in vmlinux (Image-waffle),
not a .ko. CLOSED BUILT/BLOCKED-STAGING pending an owner
boot-image flash decision.

== Patch + build =================================================
0106-i2c-qcom-geni-1mhz-bus-speed-A-B.patch (md5 000b0114,
hunk index ef48ab3..5d42d51, @@ -1204,6 +1204,25): gi2c->
clk_freq_out = 1000000 after the DT clock-frequency read in
geni_i2c_probe (:1200); i2c_geni_se_configure_clock
re-programs the SE divider at runtime-resume. Single
HOST-side variable (the ledger's first), grounded in the
0105 research note (5893ea5): every vendor transfer passes
imgsensor_info.i2c_speed = 1000 (kHz) to iWriteRegI2C/
iBurstWriteReg_multi (:704/:744) while fap runs the geni
adapters at the DT clock-frequency (400 kHz) on buses 3
(imx615) and 6 (ov64b).

Build 1797180698 (61-patch series dc40b4da): 'applied: 0106'
at log line 61, no errors, exit 0.

== Re-grounding proof ============================================
0105 (addr 0x20, CLOSED named negative 7803890) was DROPPED
from the series; the replay rebuilt imx615.ko BYTE-IDENTICAL
to the 0104 live baseline (3357502b) - the stacked-series
mechanism reproduces the pre-0105 state exactly, keeping the
run-to-run single-variable chain clean. qcom-camss.ko
ad85b9d5 unchanged. (Note: built ov64b.ko d4d39664 differs
from the older staged live ko e82325d0 - the mini-vm working
tree evolves across the ledger; ov64b was never staged from a
post-0103 build. Not staged this round; rear gate ran on
e82325d0 with exact C5 at boot 21.)

== Staging constraint (the finding) ==============================
find out-waffle-full: drivers/i2c/busses/i2c-qcom-geni.o
exists, NO .ko -> CONFIG_I2C_QCOM_GENI=y in
kernels/qcom-sm8650/fap.config (confirmed in
out-waffle-full/.config). The fedora-atomic-phone A/B rule
allows AGENT-stageable module-only file copies; a built-in
change requires flashing stage/Image-waffle (boot image),
which is an OWNER action. Flipping the config to =m would
itself be a second (configuration) variable AND risks the
boot chain: fap.config keeps QCOM_GENI_SE/I2C_QCOM_GENI/
SERIAL_QCOM_GENI built-in (the sm6115 kernel README lists
them as built-in requirements - console/root I2C/UART
availability at early boot); a modular i2c-qcom-geni could
shift probe order for the camera rails/regulators and
pmic_glink, adding confounders the ledger cannot absorb.

== Live state ====================================================
Phone untouched: disk kos = 0104 baseline (imx615 3357502b,
qcom-camss ad85b9d5, ov64b e82325d0), boot 21 rear gate
exact C5 (7803890/a2bbe9b). No reboot or flash needed for
this closure.

== Next ==========================================================
Owner decision point: (a) authorize a one-off owner-performed
boot Image flash carrying 0106 (reversible by flashing the
prior Image; risk: 1 MHz FM+ on boot-critical buses could
hang early probe - the same buses carry charger/PMIC I2C),
(b) probe the non-named sensor-side power-ORDER permutations
instead (still a stageable imx615.ko variable), or (c)
declare the vendor-grounded search closed and pivot to the
open workstreams (Waydroid 0081 re-test, qcom,qmi-sensors,
C6 rear-periphery).
