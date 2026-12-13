<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
# 0005: The 0110-named host/row cell set for front imx615 is CLOSED — pivot to Waydroid re-test and C6

Date: 2026-12-13. Status: accepted.

## Context
Probe 0110 (OBSERVATIONAL POSITIVE, `evidence/probes/20261213-0110-lineageos-observation-findings.md`)
WATCHED the phone's own LineageOS 6.1 stack stream the SAME front
`imx615` on CSIPHY4 (`0xcd0x09a0` @30, live `msm_csid2` IRQs),
confining the fault to fap's 7.4 `qcom-camss`/`imx615.ko` glue or
DT, and named three concrete host/row constants the working stack
uses that fap contradicts:

1. `CAM_START_PHYDEV 'Datarate: 716300000'` -> D-PHY `link_freq`
   358150000 vs fap's 0069-era 840000000;
2. `clk_summary cam_cc_csi4phytimer_clk = 400000000` while
   streaming vs 0079's forced 480000000;
3. CamX res index 1 `0xcd0x09a0` = width 3280 vs the
   `mode_3264x1856` row (`0x034d = 0xc0`).

The owner ruling when 0110 landed was **keep going, don't pivot**,
with an agreed stop rule: if all three named cells close NEGATIVE
with the identical failure signature, declare the set closed and
pivot (Waydroid 0081 re-test, C6).

## Decision
All three cells closed NEGATIVE, one variable per boot, rear gate
exact C5 (`ov64b csid0 +11` / 201098240 B) on every boot:

| Cell | A/B | Run/boot | Readout |
|------|-----|----------|---------|
| host `link_freq` 358150000 | 0111 | 74 / 27 | `cfg0=0x00532103`, `en_vc=0x1`, `rx=0x00000000`, `+1`/0 B (`20261213-0111-link-freq-358mhz-findings.md`) |
| CSIPHY4 `timer_clk_rate` 400000000 | 0112 | 75 / 28 | same words; `CSIPHY4 0112 timer: forced timer_clk_rate=400000000` dev_info proves propagation (`20261213-0112-csiphy4-timer-400mhz-findings.md`) |
| mode row width `0x034d=0xd0` + `.width 3280` | 0113 | 76 / 29 | same words, 3280x1856 bound and `streamed: 0x0100=0x01` (`20261213-0113-mode-row-width-3280-findings.md`) |

The signature is byte-identical across all three and back to the
0108 era: CSID4 acks the VC (`en_vc=0x1`) but counts zero packets
(`rx=0x00000000`, raw 0 B). **The 0110-named host/row cell set is
declared CLOSED.** The pivot proceeds:

- Waydroid 0081 re-test once an OTA carries
  `provider@2.7-external-service` (`docs/waydroid.md`), or the
  host-side AIDL `ICameraProvider` / `v4l2loopback` route
  (0077-0081);
- C6 (auto-rotating photos) via the `qcom,qmi-sensors` IMU path
  even while front streaming remains broken;
- the black-console (`fb0` missing, boots 25-29) and
  `gunyah_wdt` shutdown-corruption items stay separate fap_boot
  side workstreams (owner-approved `e2fsck` repair held across
  boots 28+29).

## Consequences
- The differential (0086/0110) now points at axes NOT nameable
  from the 6.1 observation without a flash or vendor-internal
  state: the 0101 init-content axis (first-try `0x20` detect
  failure, 0105 `7803890` standing), the flash-gated DT endpoint
  mirror and `i2c_speed` 1000 kHz (0106 class, needs an owner
  `Image-waffle` flash for built-in `CONFIG`), and vendor HAL
  blob power-sequence timings (`com.qti.sensor.imx615.so`
  offline disassembly, side workstream).
- Re-opening any closed cell requires NEW evidence naming a
  changed condition (like 0110 itself did) — not a re-run.
- The 0111 `IMX615_DT_LINK_FREQ_MIRROR` decoupling must be
  reconciled at the next flash batch (pinned in the patch
  comment).
