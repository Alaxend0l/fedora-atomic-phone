<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
# OnePlus 12 (waffle, SM8650): battery reporting and USB-C defects

Status: **measurements taken on the live phone 2026-11-23, read-only**; no
register, sysfs write, DT or image change was made. Source of the data: the
owner asked for a charging diagnosis and drove the phone over ssh from the
atl-harness session. Note that `docs/agent-tasks/safety-audit.md` hard rule 1
forbids agents from ssh'ing to the phone at all; this session was an explicit
one-off owner request, kept to `cat`/`ls`/`journalctl`/`upower`/`gdbus
introspect`. Treat every "fix" below as **not yet done**.

Machine under test: `waffle`, kernel `7.4.0-rc3-fap-waffle+` #20 SMP
(2026-11-21), Fedora 45, `upower-1.91.5-1.fc45`. Battery reaches userspace
through `qcom_battmgr` (PMIC GLINK / ADSP): psy devices
`qcom-battmgr-bat`, `qcom-battmgr-usb`, `qcom-battmgr-wls`.

## 1. What the owner sees

- The charging indicator appears for ~2–3 s after plugging in, then the
  battery icon goes back to "discharging", even though the phone is on a wall
  charger.
- Plasma Mobile's battery page shows **battery health 0 %**.
- Question raised: is the phone actually charging, or discharging?

It **is charging**. The display layer is wrong, three separate ways.

## 2. Measurements (2026-11-23, wall charger, screen on, Plasma idle-ish)

| sysfs (`/sys/class/power_supply/...`) | brick A 07:12–07:14 | brick B 07:19–07:21 |
|---|---|---|
| `bat/status` | `Charging` | `Charging` |
| `bat/capacity` | 16 % | 16 % → **17 %** (17 % at 07:21) |
| `bat/charge_counter` (µAh) | 404 000 → 409 000 → 415 000 | 439 000 → 444 000 → 446 000 |
| `bat/current_now` (µA) | −352 000 … −345 000 | −308 000 … −333 000 |
| `bat/voltage_now` (µV) | 3 760 000 → 3 769 000 | 3 776 000 → 3 781 000 |
| `bat/temp` (0.1 °C) | 305 | 308 |
| `bat/state_of_health` / `health` | 100 / `Good` (cycle_count 5) | same |
| `bat/charge_full`, `charge_full_design` | **`ENODATA`** ("No data available") | same |
| `bat/time_to_full_avg` | 1800 s (static; not credible) | same |
| `usb/online` | 1 | 1 |
| `usb/voltage_now` × `current_now` | 4.836 V × 0.84–1.06 A ≈ **4.1–5.1 W** | 4.81 V × 1.01–1.21 A ≈ **4.9–5.8 W** |
| `usb/input_current_limit`, `current_max` | 2 A / 3 A | same |
| `usb/usb_type` | `... [PD_PPS]` (5 V contract) | same |

`charge_counter` rising while `status = Charging` is the decisive proof: the
cell gains ≈ 300 mAh/h, i.e. ~1.2 W at 3.78 V, roughly **+12 %/h** on this
pack. Nothing measured is remotely unsafe: 30.8 °C, 3.78 V, SoH 100, and the
error mode is "charges slowly", not "charges too hard".

Reproduce with:

```sh
for f in status capacity charge_counter current_now voltage_now temp \
         state_of_health charge_full time_to_full_avg; do
    printf "%-18s %s\n" "$f" "$(cat /sys/class/power_supply/qcom-battmgr-bat/$f 2>&1)"
done
cat /sys/class/power_supply/qcom-battmgr-usb/{online,voltage_now,current_now,usb_type}
upower -i /org/freedesktop/UPower/devices/battery_qcom_battmgr_bat
```

## 3. Defect 1 — UPower turns `Charging` into `discharging`

What UPower exports while the kernel says `Charging`:
`State = 2` (`UP_DEVICE_STATE_DISCHARGING`), `EnergyRate = 14.21 W`
(positive), `Energy = EnergyFull = 0 Wh`, `TimeToFull = 0`,
`IconName = battery-caution-symbolic`. Plasma Mobile reads this through
Solid, whose only notion of charging is that state
(`upowerbattery.cpp:142-146`, `UP_DEVICE_STATE_CHARGING → Charging`,
`..._DISCHARGING → Discharging`).

Root cause is in UPower, not in the UI. `upower-1.91.5`
`src/linux/up-device-supply-battery.c:537-544`:

```c
/* For some battery solutions, for example axp20x-battery, the kernel reports
 * status = charging but the battery actually discharges when connecting a
 * charger. Upower reports the battery is "discharging" when current_now is
 * found and is a negative value as long as the battery isn't fully charged.*/
values.state = up_device_supply_get_state (native);

if (values.state != UP_DEVICE_STATE_FULLY_CHARGED &&
    g_udev_device_get_sysfs_attr_as_double_uncached (native, "current_now") < 0.0)
        values.state = UP_DEVICE_STATE_DISCHARGING;
```

The kernel documents the opposite sign convention —
`Documentation/ABI/testing/sysfs-class-power`, `current_now`: *"Negative
values are used for discharging batteries, positive values for charging
batteries and for USB IBUS current."* `qcom_battmgr` passes the ADSP
battmgr values straight through (`drivers/power/supply/qcom_battmgr.c`:
`[POWER_SUPPLY_PROP_CURRENT_NOW] = BATT_CURR_NOW`, `... POWER_NOW =
BATT_POWER_NOW`), and on this hardware the firmware reports **negative while
charging** (proved by the rising coulomb counter). So UPower's axp20x
heuristic — correct per the ABI — overrides a correct `status` string.

That also explains the 2–3 s window: right after plug-in there is no
`current_now` sample yet (or it reads 0), so UPower briefly honours
`status = Charging`; the first negative sample flips it to discharging.

Side effect worth flagging separately: `power_now = −14 130 081 µW` is
inconsistent with `voltage_now × current_now ≈ 1.2 W`. Either the firmware's
`BATT_POWER_NOW` is bogus or its units differ; do not build anything on
`power_now`/`EnergyRate` from this driver.

Fix options, least to most invasive:

1. **Kernel-side sign fix in our fork** (recommended): negate `current_now`
   (and fix/zero `power_now`) for the battery psy in
   `drivers/power/supply/qcom_battmgr.c` so the ABI convention holds. This
   is a userspace-visible ABI fix, so it must be checked against other
   consumers (Plasma, `power-stat`, suspend daemons, `upower`'s own
   `EnergyRate`). Risk to the charge path: **none** — the driver only reads
   telemetry; it does not program the charger.
2. Report it upstream (linux-pm / `qcom_battmgr` maintainers) with the
   sysfs evidence in §2: `status=Charging` + rising `charge_counter` +
   negative `current_now`. Upstream may prefer a battmgr QMI field decode
   over a blanket negate; we cannot know without their input.
3. UPower-side quirk (skip the override when `status` says charging and
   `time_to_full_avg`/`charge_counter` agree). Rejected as our fix: it hides
   an ABI violation and every other consumer stays wrong.

Verify a fix by: `upower -i .../battery_qcom_battmgr_bat` shows
`state: charging`, `EnergyRate` plausible (~1–6 W), and Plasma Mobile shows
the bolt continuously.

## 4. Defect 2 — "battery health 0 %"

`charge_full` and `charge_full_design` return `-ENODATA`
(`qcom_battmgr.c:572-574` returns it when the firmware field is 0), so
UPower exports `EnergyFull = EnergyFullDesign = 0 Wh`. Any full-charge-based
ratio (health, time-to-full, "worn %") therefore evaluates to 0, and
`TimeToFull = 0`.

The kernel *does* know the health figure — `bat/state_of_health = 100` — but
`upower-1.91.5` has no `StateOfHealth` D-Bus property at all (`git grep
state_of_health v1.91.5 -- src` → nothing) and its introspection of
`org.freedesktop.UPower.Device` ends with `Capacity = 0.0`, no SoH. **Not
verified which property plasma-settings uses for the health figure**: grepping
`/usr/share/plasma*`, `/usr/share/plasma-settings` and the Qt Quick modules on
the phone found no "health" string, so the plasmoid may be in a home-dir or
flatpak path we did not read. All candidate UPower inputs for it are 0, while
the real value (100) sits unused in sysfs.

Fix options: (a) make the driver populate `charge_full(_design)` from the
devicetree battery node (`power_supply_get_battery_info()`) when the firmware
leaves them 0 — telemetry only, no charge-path risk; (b) carry/add a UPower
patch exposing `STATE_OF_HEALTH`. Confirm which one plasma-settings actually
reads before doing either.

## 5. Defect 3 — `PPM init failed, stop trying` (and the altmode deferral)

Journal:

```
auxiliary pmic_glink.altmode.0: deferred probe pending: pmic_glink_altmode...: failed to acquire mode-switch for port: 0
ucsi_glink.pmic_glink_ucsi pmic_glink.ucsi.0: PPM init failed, stop trying
```

This message is **not** the firmware refusing PD. In `v6.18`-era code the
words come from `drivers/usb/typec/ucsi/ucsi.c:1906-1917`: `ucsi_init()`
returned `-EPROBE_DEFER` and after `UCSI_ROLE_SWITCH_WAIT_COUNT` retries the
core gives up (`ucsi.h:468-470`: interval `HZ/10`, count `10×10`, so ~10 s of
retrying). The only `-EPROBE_DEFER` producer on that path is the connector's
Type-C role switch: `ucsi.c:1588`
`con->usb_role_sw = fwnode_usb_role_switch_get(cap->fwnode)`.

Matches the device tree on this phone: `/proc/device-tree/pmic-glink/connector@0`
has `compatible`, `data-role`, `power-role`, `ports`, `vbus-supply`, `reg` —
and **no role-switch / mode-switch provider anywhere in the graph** (no
`typec`/`mux`/`role-switch` node; the parent `pmic-glink` node only has
`orientation-gpios` and `io-channels`). Consequently `/sys/class/typec` is
empty, and the altmode driver defers forever for the same missing mux. The
auxiliary devices `pmic_glink.altmode.0` and `pmic_glink.ucsi.0` exist;
`pmic_glink.power-supply.0` (the battery telemetry we rely on) works.

Safety reading — **why this does not threaten the battery**: the PD policy and
the charge-controller state machine live on the ADSP (remoteproc1 `running`,
firmware `qcom/sm8650/oneplus/waffle/adsp.mdt`; the kernel logged
`PDR: Indication received from msm/adsp/charger_pd`). Charging worked normally
with UCSI dead: 5 V PD/PPS contract, `online=1`, the cell taking 1.2 W. The
kernel's UCSI client is a *consumer* of port information; enabling it buys
`/sys/class/typec` partner visibility, DRP/role swap and DisplayPort altmode —
it cannot make charging safer, and it is not what limits our charge current.

> Correction after further reading (2026-11-23, same day): the paragraph above
> citing `ucsi.c:1906-1917`/`ucsi.h:468-470` is mainline **v6.18** line
> numbers. The phone runs 7.4.0-rc3-fap-waffle, where the same retry loop is
> `ucsi.c:2248-2290` with `ucsi.h:491-494`, and **two** return codes reach
> "stop trying": `-EPROBE_DEFER` (role switch missing, ~10 s budget) and
> `-EAGAIN` (the PPM answered `GET_CAPABILITY` with 0 connectors, ~1 s
> budget). Since our DT *deletes* `usb-role-switch` from `&usb_1`, the
> `-EAGAIN` branch is the leading explanation — it has to be measured, not
> assumed. Full analysis and the staged fix plan:
> [waffle-usb-typec-plan.md](waffle-usb-typec-plan.md).
>
> Also unresolved between the two write-ups: the live `dtc` dump above found
> **no** `typec`/`mux` node in the graph, while the board DT at our pinned
> kernel commit (`9359fc74`) describes `typec-mux@e` (WCD9395 USBSS, SBU +
> mode/orientation switch, `&i2c3` 0xe) and `typec-mux@1c` (NB7VPQ904M SS
> redriver, retimer + orientation switch, `&i2c6` 0x1c) fully wired into
> `connector@0`'s three ports. Either the DTB in `boot_b` predates that
> (it was built 2026-11-21) or the graph edges are not what the source says.
> Re-measure before changing anything — plan §8 item 1 and 7.

### Safe to do

- Nothing (default). The only cost is missing Type-C features and log noise.
- Silence it without touching the DT or the kernel: `pmic_glink_altmode` and
  `ucsi_glink` are their own modules (`drivers/soc/qcom/Makefile:13-14`,
  `drivers/usb/typec/ucsi/Makefile:23`), so blacklisting them in the netroot's
  modprobe config stops the messages while `pmic_glink` + `qcom_battmgr`
  (battery telemetry) keep working. Useful as a control, not as the fix.
- Do it properly: the staged plan in
  [waffle-usb-typec-plan.md](waffle-usb-typec-plan.md) — `dr_mode = "otg"` +
  restore `usb-role-switch` + re-enable `&i2c3`/`&i2c6` so the graph's providers
  actually exist, exactly as `sm8650-hdk/mtp/qrd.dts` do. Consequence to keep
  in mind: once UCSI works, Linux **can** switch VBUS (the connector's
  `vbus-supply = <&otg_vbus>`, enable GPIO `pm8550vs_e_gpios 4`), so dwc3's
  default role stays peripheral and nothing in the plan writes
  `input_current_limit` or any other charge knob.

### Do not do (the "battery blows up" list)

- Do not unbind/rebind or blacklist `pmic_glink`/`qcom_battmgr` while
  charging: that removes the only battery telemetry and the psy Plasma reads.
- Do not stop or restart the ADSP remoteproc
  (`/sys/class/remoteproc/remoteproc1`, `adsp.mdt`) while plugged in: the
  charger PD service lives there, and the charge IC would keep the last
  programmed contract with nothing supervising it.
- Do not write charge knobs (`input_current_limit`,
  `constant_charge_current_*`, `charge_control_limit`). None are writable on
  this kernel and the ADSP owns them.
- Do not attempt PPS/SUPERVOOC voltage forcing: Oplus' private fast-charge
  handshake and its state machine are what keep 100 W safe. That is exactly
  the scenario where a cell is damaged.
- Never touch `persist`, `ocdt`, `modemst*`, `oplusreserve*`, `vendor_boot_b`,
  `dtbo_b`, `vbmeta_b` (see `docs/agent-tasks/safety-audit.md` §0): a wrong
  pmic/charger image misconfigures the charge IC below the OS.

## 6. Charge rate: the brick is not the bottleneck

Two bricks, same result: 4.1–5.1 W vs 4.9–5.8 W at the wall, cell current
unchanged at 0.31–0.35 A. The contract is 5 V PD (never 9 V), the cell takes
~1.2 W, and the rest of the wall power is the machine itself: with Plasma up
(`plasma-settings` 14.6 % CPU, `kwin_wayland` 14.5 %) the phone burns ~4 W.
For overnight atl-harness runs: blank the screen / allow suspend and expect
~+12 %/h; monitor `capacity` or `charge_counter`, never the Plasma icon.
`time_to_full_avg` (1800 s) is a firmware constant here and must be ignored.

### Unplugged baseline (2026-11-23, same day, phone on Wi-Fi only)

```
qcom-battmgr-bat: status=Discharging capacity=21 voltage_now=3762000
                  charge_counter=541000 current_now=67000 temp=275 state_of_health=100
qcom-battmgr-usb: online=0
qcom-battmgr-wls: online=0
/sys/class/power_supply: qcom-battmgr-bat, qcom-battmgr-usb, qcom-battmgr-wls (nothing else)
```

Two notes for anyone using these numbers later:

- `charge_counter` is **not comparable across boots or PD contracts**: 404 000 →
  446 000 µAh while charging on one boot, 541 000 µAh at 21 % on another. Use it
  as a trend inside one boot only, which is how §2 used it.
- `current_now` is unreliable in **magnitude** as well as sign: 67 mA reported
  while discharging, against ~4 W drawn at the wall in §6. Trust `status`,
  `online`, `capacity`, `voltage_now` and `temp`; do not compute power from
  `current_now` on the battery side.
- The battery psy is the only one that exists: there is no separate `AC`/`USB`
  power_supply with a real `voltage/current`, which is another reason the
  desktop's charge icon has nothing to work from (defect 1, §3).

### Where the real ceiling is (and what I got wrong first)

**Corrected claim.** An earlier draft of this file said the board devicetree
describes two `qcom,sc8547-charger` charge pumps (`charger@16` on `&i2c9`,
`charger@13` on `&i2c_hub_7`) plus a `pm8550b-charger` with
`input-current-limit` tables. That was an analogy with the OnePlus Pad Pro
patch text, **not a reading of waffle's tree, and it is wrong.** Checked two
ways:

- live flattened tree on the phone (`/sys/firmware/devicetree/base`), grepping
  for `sc8547`, `pm8550b-charger`, `input-current-limit`, `qcom,bcl`,
  `oplus-charge`, `fcp` → **no hits**;
- `arch/arm64/boot/dts/qcom/sm8650-oneplus-waffle.dts` at our pinned kernel
  commit (`9359fc74`) → the same greps are empty. Its only battery-related
  content is the `pmic-glink` node (compatible `oneplus,waffle-pmic-glink`,
  orientation GPIO, three VADC `io-channels`) and its `connector@0`.

So on this system there is **no Linux-side charger driver, no writable charger
psy and no DT knob at all**: charging is 100 % ADSP-side, and the ~1 A input we
see is whatever the ADSP firmware's own configuration decides. That is both the
safety statement (there is nothing here to write a dangerous value into) and
the limitation (there is nothing here to raise the current with either).

What is *not* waffle-specific: the in-progress upstream support for the
**OnePlus Pad Pro (`caihong`, also SM8650)** lists three things as not working,
and they match ours: "Battery charging (up to 5v 0.5a) via pmic-glink",
"Charging pump (dual sc8547)" and "UCSI over GLINK (PPM init fails)". The
`sc8547` pumps are a statement about *that* device's vendor tree. Waffle's pump
topology is unknown to me; if raising the charge rate ever matters, step one is
identifying the actual parts from a vendor DT dump (stock `dtbo_b` / vendor boot
DTB) or the vendor kernel's OPLUS DTS. Source for the Pad Pro list: Pengyu Luo,
"[PATCH 2/2] arm64: dts: qcom: sm8650: Add support for Oneplus Pad Pro
(caihong)", 2025-05-20, with replies by Neil Armstrong and Dmitry Baryshkov.
Do not attempt PPS/SUPERVOOC forcing under any circumstances.

## 7. Next steps, in risk order

1. Confirm the health-figure source in plasma-settings (read-only file
   search in the right package path) — needed before choosing §4(a) or (b).
2. Fork-side patch for §3 (sign fix) in `kernels/qcom-sm8650`; A/B the
   `upower -i` output and the Plasma icon on the **next** boot the owner
   chooses to flash, not as a hot patch.
3. Same for §4(a) `charge_full` from DT.
4. Type-C/UCSI: follow the staged plan in
   [waffle-usb-typec-plan.md](waffle-usb-typec-plan.md), starting with its S0
   measurements. It is a feature (cable visibility, role swap, DisplayPort
   altmode, USB3, USB-C headsets), not a charging fix — but it is *also* the
   only route by which the charge-pump question could ever be addressed, so
   keeping the analysis written down matters.

