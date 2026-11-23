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
- Plasma Mobile's battery page (`kcm_mobile_power`, see §4) shows **battery health
  0 %**.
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

### 2.1 Same day, cable to a PC instead of a brick (09:04–09:12, root-free reads)

The cable was moved to a workstation USB-A/USB-2 port (no dock), so the contract
is a plain 900 mA/1.5 A one, not PD. Everything charge-related behaved; this is
the "does the phone notice a PC at all" answer that §1 asks for.

| sysfs | value |
|---|---|
| `bat/status` | `Charging` |
| `bat/capacity` | 24 % → 25 % |
| `bat/charge_counter` (µAh) | 618 000 → 648 000 |
| `bat/current_now` / `voltage_now` | −352 000 … −353 000 µA / 3.846–3.851 V |
| `bat/temp` | 242 → 245 (24.5 °C) |
| `usb/online` | 1 |
| `usb/type` | `USB` (the psy type, not the connector type) |
| `usb/voltage_now` × `current_now` | 4.935–4.952 V × 0.81–0.92 A ≈ **4.0–4.6 W** |
| `usb/input_current_limit` = `usb/current_max` | 1 500 000 µA (the port's limit, no PD negotiation) |

So the charging *indication* path is healthy: `qcom-battmgr-usb` goes online,
the ADSP reports VBUS and the battery charges and says so. What is broken on
this image is the **health figure** (§4) and the Type-C features (§5), not the
charging signal. Temperature was 2 °C lower than on the brick because the
machine is idle-ish and the contract is smaller.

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

`charge_full` and `charge_full_design` read as `-ENODATA` ("No data available"),
verified 2026-11-23 by reading every attribute of
`/sys/class/power_supply/qcom-battmgr-bat`. The reason is the ADSP's **unit**,
not a zero field, and the driver is the interesting part:

- `qcom_battmgr_bat_get_property()` refuses both charge-based properties unless
  `battmgr->unit == QCOM_BATTMGR_UNIT_mAh` (`battmgr.c:733-742`), and `unit` is
  whatever the firmware says: `battmgr->unit = le32_to_cpu(resp->info.power_unit)`
  (`:2416`), with the enum `mWh = 0`, `mAh = 1` (`:309-311`). The enum has only
  two values, so the `-ENODATA` above is itself the proof that this ADSP reports
  `mWh`.
- The `mWh` branch is fully implemented — `ENERGY_FULL_DESIGN`, `ENERGY_FULL`,
  `ENERGY_EMPTY`, `ENERGY_NOW` at `:756-774`.
- **but the property list waffle uses has no `ENERGY_*` entry at all**:
  `sm8550_bat_props` (`:1064-1088`), selected through the
  `qcom,sm8550-pmic-glink` compatible (`:2908`) that waffle's `pmic-glink` node
  carries (board DT 117-121). Confirmed live: no `energy_*` attribute exists.

So the figure exists in the ADSP and in the driver's code and is simply never
exported on this device. UPower therefore reports
`EnergyFull = EnergyFullDesign = 0 Wh`, and every full-charge-based ratio
(health, worn %, time-to-full) evaluates to 0, `TimeToFull = 0` included.

Same listing, one more trap worth recording (§2 already warns about it, and a
second boot confirms it): `power_now = -14070001` (µW, i.e. 14 W) next to
`current_now = 58000` (µA) at `voltage_now = 3751000` (µV) with
`status = Discharging` — inconsistent by two orders of magnitude. Neither field
is usable; `capacity`, `voltage_now`, `temp` and `status` are what we rely on.
Another tree detail that explains why `status` behaves at all: this vendor tree
has a waffle-specific path, `status_follows_power_online` →
`qcom_battmgr_bat_waffle_update_status()` (`battmgr.c:687-689`).

The kernel *does* know the health figure — `bat/state_of_health = 100` — but it
never reaches the UI. The widget that displays 0 % is now identified (owner:
"plasma-settings battery page", 2026-11-23). Full chain, every link verified
the same day:

1. The battery **quick-setting tile** only shows the percentage
   (`org.kde.plasma.quicksetting.battery/contents/ui/main.qml`:
   `status: i18n("%1%", MobileShell.BatteryInfo.percent)`, i.e. the correct
   20 %) and hands off with
   `settingsCommand: "plasma-open-settings kcm_mobile_power"`.
2. That opens **`kcm_mobile_power`** (package `plasma-settings-26.08.3-1.fc45`,
   `/usr/lib64/qt6/plugins/plasma/kcms/systemsettings/kcm_mobile_power.so`). Its
   QML is **not on disk**: it is a zstd-compressed Qt resource inside the plugin
   `.so` (frames at offsets 103636/105858/107143), which is why every filesystem
   grep came up empty. Decompressed, the row is (`/tmp/opencode/w74/ui/frame1.txt
   :113-117`):

   ```qml
   FormCard.FormTextDelegate {
       text: i18n("Health")
       description: i18nc("%1 is percentage value", "%1 %",
                          Number(battery.capacity).toLocaleString(Qt.locale(), "f", 0))
   }
   ```

   The row above it, "Current Charge", uses `battery.chargePercent` — that is
   the one that reads correctly, which is exactly what is seen on screen.
   The KCM has **no** charge-threshold UI (no `chargeStopThreshold` binding in
   any of its three QML frames), so §6's warning is about UPower's
   `EnableChargeThreshold()`/`charge_control_*` path, not about a button here.
3. `battery` is a `Solid::Battery`: `libKF6Solid.so.6` exports `capacity`,
   `capacityChanged`, `energyFull`, `energyFullDesign`. Live D-Bus on
   `/org/freedesktop/UPower/devices/battery_qcom_battmgr_bat`
   (`gdbus … Properties.GetAll org.freedesktop.UPower.Device`):
   `Percentage = 20.0`, **`Capacity = 0.0`**, `Energy = EnergyEmpty =
   EnergyFull = EnergyFullDesign = 0.0`, `EnergyRate = 14.584761`. So "Health"
   prints UPower's `Capacity`, and `Capacity` is 0.
4. `upowerd` exports `Capacity` — the interface docs
   (upower.freedesktop.org/docs/Device.html) describe it as "the capacity of the
   power source expressed as a percentage between 0 and 100 … some primitive
   power sources are not capable reporting capacity and in this case the
   capacity property will be unset", and an unset double reads back as `0.0` on
   the bus. What it is **not**: it is not the kernel's `capacity` attribute,
   which says 20 while the bus says `0.0`. What feeds it: `/usr/libexec/upowerd`
   names `charge_full`, `charge_full_design`, `energy_full`,
   `energy_full_design`, `charge_control_start_threshold`,
   `charge_control_end_threshold` and has **no** `state_of_health` string
   anywhere in `upowerd` or `libupower-glib`, and on this device both
   `charge_full*` are `-ENODATA` with no `energy_*` attribute at all. That
   link is inference from those names, not a source read: the raw files of
   upower 1.91.5 could not be fetched (GitLab serves an anti-scraper
   challenge), so the exact arithmetic in `up_native_device` is the one unverified
   step in this chain. Everything else here is measured.

Correcting the wording this file used earlier: UPower *does* expose the property
the UI reads — `Capacity` — it is simply exported as `0.0`, which the interface
docs describe as the "unset" case for a source that cannot report capacity.
There is no `StateOfHealth` D-Bus property in `upower-1.91.5`, which is why the
kernel's real `state_of_health = 100` cannot get through. The negative result of
`grep -rliI health /usr/share` and of searching the 413 `.qml`/`.js` files of
`plasma-mobile`, `libplasma`, `plasma-desktop` and `plasma-workspace` is
explained by the compiled-in qrc in step 2, not by a home-dir or flatpak widget.

Fix options, in the order the evidence now suggests:

(a) **the smallest real fix**: add `POWER_SUPPLY_PROP_ENERGY_FULL` and
    `POWER_SUPPLY_PROP_ENERGY_FULL_DESIGN` (and `ENERGY_NOW`) to
    `sm8550_bat_props` — the getter already implements them for the `mWh` unit,
    so it is one property list, telemetry only, no charge-path risk. Before
    trusting the numbers, check the scaling: the getter passes the raw firmware
    value (`val->intval = battmgr->info.design_capacity`, `:759`) while the psy
    core expects µWh, so compare against `charge_counter` × `voltage_now` on a
    RAM-booted kernel instead of assuming either unit.
(b) carry/add a UPower patch exposing `STATE_OF_HEALTH` — the kernel side
    already has it (`sm8550_bat_props` includes
    `POWER_SUPPLY_PROP_STATE_OF_HEALTH`, `:1084`, and sysfs reads
    `state_of_health = 100`); only UPower 1.91.5 has no such D-Bus property.

Which one the UI reads is now settled (step 3 above: `capacity`), so **(a) is
the change most likely to make the number appear**: `energy_full` /
`energy_full_design` are the only full-charge pair this device could produce, and
they are the only full-charge inputs UPower is known to look at (step 4, with its
caveat — worth confirming against the upower source from a network that is not
behind the anti-scraper wall before writing the patch). (b) on its own would
**not** move this row: the KCM binds `capacity`, not a state-of-health property,
so a UPower SoH property only helps once some UI reads it.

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

### `driver reporting unavailable enum value 17` on `qcom-battmgr-usb`

40 occurrences this boot, always on `qcom-battmgr-usb`. Read in the code:

- `qcom_battmgr_usb_get_property()` (pinned tree `qcom_battmgr.c:2111-2112`)
  returns `battmgr->usb.usb_type` straight out of the ADSP telemetry byte.
- `include/linux/power_supply.h:216-230` of that tree ends at
  `POWER_SUPPLY_USB_TYPE_APPLE_BRICK_ID` = **11**, and the driver's own
  `.usb_types` bitmap lists only 0-11. So 17 is a vendor-side value with no
  upstream equivalent (with the two PD bricks the same attribute printed
  `[PD_PPS]` normally, §2 — so this is what the ADSP reports for *this* port,
  a plain PC/USB-2 socket).
- psy core turns an out-of-range enum into a warning plus `-EINVAL`
  (`power_supply_sysfs.c:298` in mainline v6.18: warn "driver reporting
  unavailable enum value %d", return `-EINVAL`), which is why
  `cat usb_type` prints an empty line.

Harmless, but it is a marker worth keeping: whenever it appears, the ADSP is
talking about a connector mode this kernel cannot name. It is **not** evidence
about UCSI being broken — `qcom_battmgr` and `ucsi_glink` are separate
glink clients.

### The write surface that is live on waffle (safety, measured 2026-11-23)

Earlier notes here said "no charge knob is writable". That is **wrong for the
USB supply**, and it matters enough to write down exactly.

Waffle's own compatible enables the driver's OPLUS quirk
(`qcom_battmgr.c:2935-2937`):

```c
battmgr->status_follows_power_online =
        of_device_is_compatible(dev->of_node, "oneplus,waffle-pmic-glink");
battmgr->oplus_otg_control = battmgr->status_follows_power_online;
```

and the live DT does carry it
(`compatible = "oneplus,waffle-pmic-glink", "qcom,sm8650-pmic-glink", "qcom,sm8550-pmic-glink", "qcom,pmic-glink"`,
from `arch/arm64/boot/dts/qcom/sm8650-oneplus-waffle.dts:118`). Consequences,
both measured on the device:

- `qcom_battmgr_usb_property_is_writeable()` (`qcom_battmgr.c:1296-1303`)
  returns true for `VOLTAGE_NOW` and `CURRENT_NOW` when `oplus_otg_control`
  is set, and psy core adds `S_IWUSR` for exactly the properties it reports
  writable (`power_supply_sysfs.c:458-480`). So these two are root-writable:
  `/sys/class/power_supply/qcom-battmgr-usb/{voltage_now,current_now}`
  (`-rw-r--r--`). Everything else on that supply — `input_current_limit`,
  `current_max`, `online`, `usb_type`, `voltage_max` — is `0444`.
- Because `oplus_otg_control` is set, the driver also creates a debugfs
  directory (`qcom_battmgr.c:3051-3068`): readable
  `/sys/kernel/debug/qcom-battmgr/{pps,charger,thermal,mos_state,direct_state}`
  (0400) and **write-only** `direct_charge`, `charge_current_uA`,
  `input_current_limit_uA`, `fixed_voltage_mV` (0200, root). Those four files
  are the most direct way to damage this battery from user space: they program
  the charger directly, bypassing everything the ADSP state machine supervises.
- The battery supply is the clean one: `qcom_battmgr_bat_is_writeable()`
  (`qcom_battmgr.c:925-937`) only offers
  `CHARGE_CONTROL_START/END_THRESHOLD`, and `sm8550_bat_props` does not list
  them, so every `qcom-battmgr-bat` attribute on this device is `0444`
  (measured; only `uevent` is writable, as always).

Useful upside: the **readable** debugfs files (`pps`, `charger`, `thermal`,
`mos_state`, `direct_state`) are exactly the window the §6 charge-ceiling
question needs — `pps` prints the PPS capabilities the ADSP sees from the
source. Reading them needs root; nothing in this repo writes them.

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
- Do not write charge knobs. The obvious ones (`input_current_limit`,
  `constant_charge_current_*`, `charge_control_limit`) really are read-only
  here, but the OPLUS quirk does open a handful of root-writable files on this
  device — see "The write surface that is live on waffle" above. Never write
  `qcom-battmgr-usb/{voltage_now,current_now}` nor the debugfs files
  `direct_charge`, `charge_current_uA`, `input_current_limit_uA`,
  `fixed_voltage_mV`: the ADSP owns charge, and those paths bypass its
  supervising state machine. Reading the 0400 debugfs files is safe.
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

So on this system there is **no Linux-side charger driver and no DT knob**: the
~1 A input we see is whatever the ADSP firmware's own configuration decides, and
there is nothing in our tree to write a current or voltage limit into.

One correction, because "nothing writable at all" would be a dangerous sentence
to leave in a document: `qcom_battmgr` **does** have two writeable charge
properties in this tree — `CHARGE_CONTROL_START_THRESHOLD` and
`CHARGE_CONTROL_END_THRESHOLD` (`qcom_battmgr_bat_is_writeable()` returns 1 for
nothing else, `battmgr.c:926-941`; `set_property` at `:943-958` forwards them to
the ADSP through `qcom_battmgr_set_charge_{start,end}_threshold()`). The driver
clamps them to 50-95 % and 55-100 % (`:168-171`), so the worst a mistaken write
could do is strand the phone in a narrow charge window ("start at 50 %, stop at
55 %") — it cannot make the ADSP overcharge or overcurrent. In the running
kernel those two attributes are **not present** in the psy sysfs listing
(verified), and why is not established. Treat them as read-only in practice:
never write them from an agent or a script, and if a kernel bump makes them
appear, that is a reason to re-read this section rather than to tune.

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

1. ~~Confirm the health-figure source in plasma-settings.~~ **Closed
   2026-11-23**: it is `kcm_mobile_power`'s "Health" row printing
   `battery.capacity` ← UPower `Capacity` = 0.0 (§4). Consequence: §4(a) is the
   fix that changes what is displayed; §4(b) alone would not.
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
5. Cheap, root-only, and directly useful for §6: `cat
   /sys/kernel/debug/qcom-battmgr/{pps,charger,thermal,mos_state,direct_state}`
   while plugged into a PD brick (read-only, 0400). That shows what the ADSP
   was actually offered by the source, which is the half of the charge-ceiling
   question sysfs cannot answer. Blocked only on root access to the phone
   (plan §10 item 5).

