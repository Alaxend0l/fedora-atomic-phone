<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
# Hardware bring-up plans (OnePlus Nord N100)

Desk research written 2026-11-20 by research agents from the vendor DT dump,
vendor dmesg, the OnePlus GPL kernel and mainline v7.3. **Nothing in these
plans was run on the phone unless docs/status.md says so.** Each has an
inventory, mainline status, untested DT snippets, a test plan from least to
most risky, and risks. Read docs/status.md first for what already works.

| Area | Plan | Headline |
|---|---|---|
| Audio | [n100-audio.md](n100-audio.md) | Same design as QRB4210-RB2 (APR, LPASS macros, WCD937x); ADSP + DT nodes + AW87xxx amp driver + UCM needed. Speaker step can damage hardware. |
| Charging / USB-C | [n100-charging-usb.md](n100-charging-usb.md) | No PMI632 charger/QGauge driver. **Never bind qcom_smbx to PMI632 (writes 4.87 V float).** OTG is DT-only. |
| GPU / video / display | [n100-gpu-video-display.md](n100-gpu-video-display.md) | Adreno 610 needs only `&gpu` + zap firmware; Venus present; LCDB driver exists out of tree; 90 Hz mode computed. |
| Cameras | [n100-cameras.md](n100-cameras.md) | OV13B10, OV8856, GC02M1B, GC02K0; CAMSS/CCI nodes missing for SM6115; two sensors need drivers. |
| Sensors / misc | [n100-sensors-misc.md](n100-sensors-misc.md) | Sensors on ADSP (SSC/libssc); vibrator and LPG are DT-only; fingerprint not feasible (TZ-owned SPI). |
| Telephony / BT / GNSS | [n100-telephony-bt-gnss.md](n100-telephony-bt-gnss.md) | IPA v4.2 node portable from agatti; ModemManager over QRTR; BT WCN3988 on UART SE3; GNSS via QMI LOC. |
| Power / install | [n100-power-and-install.md](n100-power-and-install.md) | No MPM/system sleep state in mainline; phased install plan with every partition write listed and a go/no-go list. |

## OnePlus 12 (waffle, SM8650)

Written 2026-11-23. Unlike the N100 plans, the measurements quoted here were
taken on the running phone in an owner-granted **read-only** session
(`cat`/`ls`/`find`/`journalctl`/`upower` only, nothing written); every kernel
statement is a `file:line` in the phone's own pinned tree
(DaDDevil/linux `waffle-voice` @ `9359fc74`, 7.4.0-rc3) cross-checked against
mainline v6.18.

| Area | Plan | Headline |
|---|---|---|
| Charging / battery / USB | [waffle-charging-usb.md](waffle-charging-usb.md) | Charging and telemetry **work** (5 V PD/PPS, ~300-400 mAh/h); three separate userspace defects explain the missing charge icon and the 0 % health. Charging is ADSP-side: no charger nodes in the DT we boot, so no Linux current/voltage knob to raise or break (the only writable charge property pair is the ADSP charge window, never to be touched). Slow charging is not the brick. |
| USB Type-C / UCSI bring-up | [waffle-usb-typec-plan.md](waffle-usb-typec-plan.md) | `PPM init failed` and the altmode deferral root-caused. Altmode cause **proven on device**: `&i2c3`/`&i2c6` disabled while their `typec-mux@e`/`@1c` nodes stay "available", so the graph lookup defers forever. Staged plan S0-S6 with risk, verification and rollback per step; no charge-path writes. |
| Camera bring-up (stage 1: front IMX615) | [waffle-camera-plan.md](waffle-camera-plan.md) | **Measured on `#3`: the `&camss` DT fix works — `/dev/media0` live, full csiphy/csid/vfe graph, and a warm re-bind identifies the sensor (`id 0x0615`).** Two blockers scoped: cold-boot probe `-5` (timing; wiring fully decoded) and no CSI-2 at stream-on (`CSID rx=0` despite `STREAMON` ok). Userspace recipe mapped (enable mutable links, propagate pad formats, fourcc `pRAA`); staged plan C0-C5 with module-only iteration (no flash per cycle). |
| Camera: OTA blob + Qualcomm Linux service | [waffle-camera-service-plan.md](waffle-camera-service-plan.md) | **Recommended production architecture:** boot the OTA's exact downstream `camera.ko` and CamX/QTI userspace bundle on the FAP kernel, then put `qualcomm/camera-service` between Android and that driver. The Rust host-AIDL provider becomes a diagnostic client, not the camera system. Ten gated steps end with Open Camera working under ATL and the same hardware session also serving Waydroid and native Kamoso. |
