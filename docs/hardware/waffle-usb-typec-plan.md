<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
# OnePlus 12 (waffle, SM8650): USB Type-C / pmic-glink UCSI bring-up plan

Status: **desk research + live read-only measurements, 2026-11-23.** No DT,
kernel, config or image change has been made, and nothing has been flashed. The
phone data below comes from a **read-only** session the owner granted for this
diagnosis (`cat`/`ls`/`find`/`journalctl`/`upower`/`gdbus` only — no writes of
any kind); it is an explicit exception to hard rule 1 of
`docs/agent-tasks/safety-audit.md`, which still stands for normal work. Every
kernel/devicetree statement is a `file:line` read in a named tree: the phone's
own pinned tree, cross-checked against mainline v6.18. Steps are ordered least
→ most risky and each has its own verification and rollback.

Goal: get rid of

```
auxiliary pmic_glink.altmode.0: deferred probe pending: pmic_glink_altmode: failed to acquire mode-switch for port: 0
ucsi_glink.pmic_glink_ucsi pmic_glink.ucsi.0: PPM init failed, stop trying
```

and get `/sys/class/typec` populated, **without ever touching the charge
path** (the owner's constraint: the battery must not be put at risk).

## 1. Trees and sources used (so this is re-checkable)

| Source | What | Where |
|---|---|---|
| **The phone's kernel** | DaDDevil/linux `waffle-voice` @ `9359fc748607247425fe0e8f0e4592fcbd3a72a4` (Makefile: 7.4.0-rc3), the tree pinned in `devices/oneplus-waffle/build-env/fap-waffle-build.sh:92-93`, plus our 7 patches in `kernels/qcom-sm8650/patches/series` | driver copies in `/tmp/opencode/w74/*.c` |
| **The board DT the phone boots** | `arch/arm64/boot/dts/qcom/sm8650-oneplus-waffle.dts` from that same commit (1717 lines) — read, **never copied into this repo** (unlicensed, see `devices/oneplus-waffle/dts/README.md`) | `/tmp/opencode/waffle-board.dts` |
| Our trim | `devices/oneplus-waffle/dts/sm8650-oneplus-waffle-fap.dtsi` (and the `-install`/`-netroot` variants that `#include` it) | repo |
| Mainline reference | v6.18 sparse checkout (for cross-checking the same code paths in a released tag) | `/tmp/opencode/lk` |
| Our kernel config | `kernels/qcom-sm8650/fap.config` | repo |

Important: the phone's tree is **7.4-rc3-based**, so line numbers differ from
the v6.18 cross-check. Below, "ucsi.c:NNNN" means the 7.4-rc3 file unless the
v6.18 line is given explicitly.

How to reproduce the device-side evidence (all read-only; note that
`/proc/device-tree` is a **symlink**, so `find` needs `-L` or the real path):

```sh
B=/sys/firmware/devicetree/base           # NOT /proc/device-tree for find/grep -r
grep -ral status=disabled $B/soc@0 | sed "s|$B||"        # which buses are off
grep -ral sc8547 $B; grep -ral input-current-limit $B    # → no hits (charging is ADSP-side)
cat /sys/devices/platform/soc@0/a600000.usb/dr_mode      # peripheral today
ls /sys/class/typec/ 2>/dev/null                         # empty today
cat /sys/kernel/debug/devices_deferred                   # 2 entries today
journalctl -k -b | grep -ci "PPM init failed, stop trying"   # 1, and no
journalctl -k -b | grep -i ppm | grep -v "stop trying"       # "PPM init failed (-E…)" line
```

That last pair of greps is the evidence for §4.2: the absence of the
`dev_err_probe` variant is what proves the errno is `-EAGAIN`.

## 2. How the stack is wired on this platform

| Piece | Driver (7.4-rc3 tree) | Our config (`fap.config`) | DT node it needs |
|---|---|---|---|
| pmic_glink core (ADSP GLINK + PDR on `msm/adsp/charger_pd`) | `drivers/soc/qcom/pmic_glink.c` | `CONFIG_QCOM_PMIC_GLINK=m` (:109) | `pmic-glink` |
| Battery/USB telemetry (**what works today**) | `pmic_glink` → `qcom_battmgr` aux `power-supply` | `CONFIG_BATTERY_QCOM_BATTMGR=m` (:111) | — |
| Altmode (DP/TB + orientation + mux orchestration) | `drivers/soc/qcom/pmic_glink_altmode.c` — **separate module `pmic_glink_altmode.ko`** (`drivers/soc/qcom/Makefile:13-14`, both under `CONFIG_QCOM_PMIC_GLINK`) | same symbol | `pmic-glink/connector@N` + graph |
| UCSI client | `drivers/usb/typec/ucsi/ucsi_glink.c` | `CONFIG_UCSI_PMIC_GLINK=m` (:110) | `pmic-glink/connector@N` + graph |
| USB role switch provider | `drivers/usb/dwc3/drd.c` (`dwc3_setup_role_switch`, registered **only** when the dwc3 node has `usb-role-switch` **and** `dr_mode` resolves to OTG: `dwc3_drd_init()` gate at `drd.c:546-552` (w74; v6.18 `:541-546`), call from `core.c:1654` (w74; v6.18 `:1637`) — `dr_mode` itself comes from `usb_get_dr_mode()` at `core.c:1759`) | `CONFIG_USB_DWC3=y`, `CONFIG_USB_DWC3_DUAL_ROLE=y`, `CONFIG_USB_ROLE_SWITCH=y` (:58-63) | `usb_1` (`usb@a600000`) |
| SBU mux + SS mode/orientation switch | `drivers/usb/typec/mux/wcd939x-usbss.c` (I2C) | `CONFIG_TYPEC_MUX_WCD939X_USBSS=m` (:112) | `typec-mux@e` on `&i2c3` |
| SS redriver (retimer + orientation switch) | `drivers/usb/typec/mux/nb7vpq904m.c` (I2C) | `CONFIG_TYPEC_MUX_NB7VPQ904M=m` (:113) | `typec-mux@1c` on `&i2c6` |
| USB3/DP combo PHY (also a typec switch+mux once DP is used) | `drivers/phy/qualcomm/phy-qcom-qmp-combo.c` (`qmp_combo_typec_register()` :3905-3935) | `CONFIG_PHY_QCOM_QMP_COMBO=m` (:114) | `usb_dp_qmpphy` + its 3 ports |
| UCSI core | `drivers/usb/typec/ucsi/ucsi.c` | built with the client | — |

PD policy and the charge state machine live on the **ADSP** (remoteproc1
running `qcom/sm8650/oneplus/waffle/adsp.mdt`, PDR name
`msm/adsp/charger_pd`): the Linux side is a consumer. See
waffle-charging-usb.md §5.

## 3. The device tree as it boots

The board DT (`sm8650-oneplus-waffle.dts`, lines 117-167) already describes a
textbook mainline pmic-glink graph — same shape as `sm8650-hdk.dts`:

| connector@0 port | endpoint label | remote endpoint | remote parent node | declares |
|---|---|---|---|---|
| port@0 | `pmic_glink_hs_in` | `usb_1_dwc3_hs` | `usb_1` = `usb@a600000` (dwc3) | `usb-role-switch` (board line 407) |
| port@1 | `pmic_glink_ss_in` | `redriver_ss_out` | `typec-mux@1c` = `onnn,nb7vpq904m` @0x1c on `&i2c6` (board 463-495) | `retimer-switch`, `orientation-switch` |
| port@2 | `pmic_glink_sbu` | `wcd_usbss_sbu` | `typec-mux@e` = `qcom,wcd9395-usbss`,`qcom,wcd9390-usbss` @0xe on `&i2c3` (board 436-461) | `mode-switch`, `orientation-switch` |

Other board-DT facts read from the same file:

- `orientation-gpios = <&tlmm 29 GPIO_ACTIVE_HIGH>`; `io-channels` = three
  pmk8550_vadc AMUX channels (battery-connector / usb-connector / subboard).
- `connector@0` has `power-role = "dual"`, `data-role = "dual"` and
  **`vbus-supply = <&otg_vbus>`**. `otg_vbus` (board 76-88) is a
  `regulator-fixed` 5 V whose enable is **`pm8550vs_e_gpios 4`**, fed from an
  `otg_ovp` (over-voltage-protection) switch — i.e. the OTG VBUS booster path.
  This is the electrically interesting part of the port; see §6.
- `&usb_1` (board 405-410): `dr_mode = "otg"`, `usb-role-switch`, `status = "okay"`.
- `&usb_1_dwc3_hs` ↔ `pmic_glink_hs_in` (board 428-430) and
  `&usb_dp_qmpphy_out` ↔ `redriver_ss_in` (board 432-434): the SS path is
  dwc3 → QMP combo PHY → redriver → connector.
- `&usb_1_hsphy` (412-419) supplies + `phys = <&pm8550b_eusb2_repeater>`;
  `&usb_dp_qmpphy` (421-426) supplies, `status = "okay"`.
- `&mdss_dp0` `status = "okay"` in the board DT.
- `&i2c3` and `&i2c6` are `status = "okay"` in the board DT; other I2C:
  `&i2c_master_hub_0` (1417), `&i2c_hub_7` (1421, the TFA9874 amps), `&i2c9` (1676).

Our trim (`sm8650-oneplus-waffle-fap.dtsi`, all of it inherited by `-install`,
`-netroot`, `-lptest` — see the `#include` list) changes exactly four things
relevant here:

| line | ours | effect |
|---|---|---|
| 89-103 | `&usb_1 { dr_mode = "peripheral"; maximum-speed = "high-speed"; phys = <&usb_1_hsphy>; phy-names = "usb2-phy"; qcom,select-utmi-as-pipe-clk; /delete-property/ usb-role-switch; }` | no role switch at all; USB2 only |
| 115 | `&mdss_dp0 { status = "disabled"; };` | no DP controller |
| 172-173 | `&i2c3 { status = "disabled"; }; &i2c6 { status = "disabled"; };` | **the two mux devices never exist** |
| 162 | `&i2c_hub_7 { status = "disabled"; };` | amps off (unrelated) |

Nothing in the repo re-enables i2c3/i2c6 (grep over `*.dts*`), and the disable
has been there since the first DT commit `db2b6b3`.

### 3.1 Live device tree, measured 2026-11-23 (read-only, `ls`/`cat` only)

Method note that cost me a false conclusion earlier: **`/proc/device-tree` is a
symlink, and `find` does not follow it** — `find /proc/device-tree -name 'i2c@*'`
returns nothing. Always use `/sys/firmware/devicetree/base`.

Measured on the running kernel (`/sys/firmware/devicetree/base`):

| what | live value | reads as |
|---|---|---|
| `soc@0/usb@a600000` | `dr_mode = "peripheral"`, `maximum-speed = "high-speed"`, **`usb-role-switch` absent**, `status = "okay"` | our trim **is** in the `boot_b` DTB (plan §8 item 7 closed: the installed image matches HEAD here) |
| `pmic-glink/connector@0/ports` | `port@0`, `port@1`, `port@2` | the board's 3-port graph **is** live |
| `soc@0/geniqup@ac0000/i2c@a8c000/typec-mux@e` | exists; parent `i2c@a8c000` has **`status = "disabled"`** | `&i2c3` = `i2c@a8c000`: SBU/mode-switch provider's bus is off |
| `soc@0/geniqup@ac0000/i2c@a98000/typec-mux@1c` | exists; parent `i2c@a98000` has **`status = "disabled"`** | `&i2c6` = `i2c@a98000`: retimer/orientation provider's bus is off |
| the two `typec-mux@*` nodes themselves | no `status` property → `of_device_is_available()` = true | **exactly the blind spot of §4.1, confirmed on hardware**: the nodes are "available" while their bus can never probe |
| `soc@0/phy@88e3000` = `&usb_1_hsphy` (`qcom,sm8650-snps-eusb2-phy`) | device exists, bound to driver `snps-eusb2-hsphy` | the USB2 PHY is live |
| `soc@0/phy@88e8000` = `&usb_dp_qmpphy` (`qcom,sm8650-qmp-usb3-dp-phy`) | device exists, bound to driver `qcom-qmp-combo-phy` | **the QMP combo PHY probes and binds today** even though our dwc3 trim does not reference it (§8 item 4 closed for "does it probe") |
| `soc@0/phy@88e2000` | **does not exist** — no such node in the live tree | an earlier guess of this address was wrong; the SM8650 PHYs are `phy@88e3000` (eUSB2) and `phy@88e8000` (QMP USB3+DP combo). Do not repeat that mistake. |
| sysfs naming | OF platform devices are `<unit-addr>.<node-name>`, e.g. `a600000.usb`, `88e8000.phy`, `99c000.i2c` under `/sys/devices/platform/soc@0/` (84 entries) | `find /sys/devices -name of_node | while read n; do readlink $n; done` is how to map DT node → device without guessing |
| `i2c@99c000` | `okay`, children `audio-amplifier@34`, `audio-amplifier@35` | the speaker bus is the one I2C adapter we currently enable |

Also from the same pass:

```
$ cat /sys/kernel/debug/devices_deferred
pmic_glink.altmode.0    pmic_glink_altmode.pmic_glink_altmode: failed to acquire mode-switch for port: 0
aux_bridge.aux_bridge.0 aux_bridge.aux_bridge: failed to acquire drm_bridge
```

Two conclusions from that list:
1. The altmode deferral is the **only** Type-C provider failure, and it is the
   mux problem — proven, not inferred.
2. `pmic_glink.ucsi.0` is **not** in the deferred list: the UCSI aux device is
   bound and its module loaded, so its failure is inside `ucsi_init()` after
   registration → §4.2, and it is *not* the role switch (deleted) and *not* the
   muxes (`ucsi.c` never looks at muxes).

Module/builtin state (from `modules.builtin` + the installed tree, kernel
`7.4.0-rc3-fap-waffle+`):

| built into the kernel | installed as modules (loadable) |
|---|---|
| `typec.ko`, `dwc3.ko`, `dwc3-qcom.ko`, `dwc3-qcom-legacy.ko`, `phy-qcom-qmp-combo.ko`, `phy-qcom-qmp-usbc.ko`, `phy-qcom-eusb2-repeater.ko` | `pmic_glink.ko`, `pmic_glink_altmode.ko`, `qcom_battmgr.ko`, `typec_ucsi.ko`, `ucsi_glink.ko`, `wcd939x-usbss.ko`, `nb7vpq904m.ko`, `typec_displayport.ko`, `qcom_pmic_tcpm.ko` |

So everything S2 needs is already present in the image; no kernel-config change
is required for phase 1 (that matters because a kernel change means a bigger
flash than a DTB change — see safety-audit.md §0).

Config-layering note, so nobody is surprised later: `fap.config:114` asks for
`CONFIG_PHY_QCOM_QMP_COMBO=m` but the installed kernel has the QMP combo and
usbc PHYs **built in** (they are in `modules.builtin`). Our fragment does not
win for those symbols. Don't reason from the fragment alone — check
`modules.builtin` / `modules.dep` on the running kernel. (`/proc/config.gz` is
not enabled on this build, so there is no single file that dumps the effective
config; `modules.builtin` + the module tree is the way to read it.)

Blast-radius check for S2, also from the live tree: `i2c@a8c000` (`&i2c3`) has
exactly one child, `typec-mux@e`, and `i2c@a98000` (`&i2c6`) exactly one child,
`typec-mux@1c`. Enabling those two buses therefore creates exactly two devices
and no other traffic. Every other I2C controller in the live tree is
`status = "disabled"` except the one carrying the two TFA9874 amplifiers
(`i2c@99c000`, re-enabled by `fap-speakers.dtsi:38`), so the label↔address
mapping (`&i2c3` = `0xa8c000`, `&i2c6` = `0xa98000`) is confirmed twice: by the
board DT (`&i2c3` block at line 436 holds `typec-mux@e`, `&i2c6` at line 463
holds `typec-mux@1c`) and by the flattened tree the phone boots.

## 4. Why the two messages happen (read in the phone's own tree)

### 4.1 `failed to acquire mode-switch for port: 0` — mechanism is now known

- `pmic_glink_altmode.c:634-640`: probe does
  `alt_port->typec_mux = fwnode_typec_mux_get(connector_fwnode)` and fails on
  `IS_ERR()` with exactly that string (the retimer variant is :649-655, the
  orientation-switch one :664-670).
- `drivers/usb/typec/mux.c:320-368`: `fwnode_typec_mux_get()` collects matches
  for the connection property **`mode-switch`**; `count <= 0` → returns `NULL`
  (no error); an element that is `ERR_PTR` → returns that error.
- `typec_mux_match()` (`mux.c:277-297`): a graph-connected remote parent that
  has the `mode-switch` property but whose mux class device is not registered
  yet → **`ERR_PTR(-EPROBE_DEFER)`**.
- The graph walk `fwnode_graph_devcon_matches()` (`drivers/base/property.c`
  v6.18:1344-1375) skips remote parents that fail
  `fwnode_device_is_available()`. But
  `__of_device_is_available()` (`drivers/of/base.c:476-485`) looks **only at
  that node's own `status` property and does not walk parents**.

⇒ With our DT, `typec-mux@e` has no `status` of its own (it is "available")
while its I2C bus `&i2c3` is disabled, so the device is never created, the mux
never registers, and `pmic_glink_altmode` defers **forever**. Same for the
retimer/orientation lookups on `&i2c6`. This explains the altmode message
completely, with no firmware involvement.

**Confirmed on the device** (see §3.1): both mux nodes are live in the flattened
tree with `status` absent, their parent buses `i2c@a8c000`/`i2c@a98000 are
`status = "disabled"`, and `devices_deferred` shows the altmode device waiting
on exactly `mode-switch`.

Corollary: because the two mux *nodes* stay in the graph, the connector's
`mode-switch` lookup hits a provider that can never appear. Deleting the graph
*edges* (not the nodes) would make the lookup return `NULL` — probe would
succeed with no mux (`IS_ERR` false) — but that erases real hardware
description, so treat it only as a diagnostic, not as a merged state.

### 4.2 `PPM init failed, stop trying` — now narrowed by deduction, not guesswork

Read the whole retry block in the phone's own tree (`ucsi.c:2247-2290`):

```c
	if (ret == -EPROBE_DEFER || ret == -EAGAIN) {
		int limit = ret == -EPROBE_DEFER ? UCSI_ROLE_SWITCH_WAIT_COUNT
						 : UCSI_PPM_READY_WAIT_COUNT;
		if (ucsi->work_count++ < limit) {
			dev_dbg(ucsi->dev, "PPM init failed (%pe), retrying\n", ERR_PTR(ret));
			... queue_delayed_work(..., UCSI_ROLE_SWITCH_INTERVAL); return;
		}
		dev_err(ucsi->dev, "PPM init failed, stop trying\n");
		return;
	}
	dev_err_probe(ucsi->dev, ret, "PPM init failed\n");
```

So the string we see **only** follows `-EPROBE_DEFER` or `-EAGAIN`; every other
errno prints `PPM init failed (-E...)` instead (`dev_err_probe`, `:2289`). The
boot log contains exactly **one** UCSI line, the "stop trying" one, and no
`PPM init failed (-...)` line — therefore the failure **is** one of those two
codes. Budgets (`ucsi.h:491-494`): `-EPROBE_DEFER` 100 × 100 ms ≈ 10 s,
`-EAGAIN` 10 × 100 ms ≈ 1 s.

`-EPROBE_DEFER` is excluded, in two steps:

- `ucsi_register_port()` does `con->usb_role_sw = fwnode_usb_role_switch_get(cap->fwnode)`
  (`ucsi.c:1849`).
- `fwnode_usb_role_switch_get()` (`roles/class.c:190-202`) first tries
  `usb_role_switch_is_parent()`, which bails unless the node is
  `compatible = "usb-b-connector"` (`class.c:139-157`) — ours is
  `usb-c-connector`; then it runs the graph walk with
  `usb_role_switch_match()` (`class.c:126-137`):
  `if (id && !fwnode_property_present(fwnode, id)) return NULL;` — so a
  graph-connected remote parent **without** the `usb-role-switch` property is
  skipped, not deferred. The live tree has no `usb-role-switch` on
  `usb@a600000` (§3.1), so this lookup returns `NULL`.

⇒ **The code path is `-EAGAIN`**, which has exactly two producers in
`ucsi_init()`:

| site | condition |
|---|---|
| `ucsi.c:2108-2111` | `if (!ucsi->cap.num_connectors) { ret = -EAGAIN; goto err_reset; }` — the PPM answered `UCSI_GET_CAPABILITY` with **0 connectors** |
| `ucsi.c:2172-2185` (`err_reset`) | the PPM rejected a standard command (`ucsi_read_error()`'s `-EINVAL`) and the core maps it to `-EAGAIN` on purpose: "Some PPMs do that, or report zero connectors above, for a short while after boot before they are ready" |

Either way the ADSP's PPM was not answering correctly for the whole ~1 s
window. Which of the two it is still needs `dyndbg` (§5 S0-rem b), but the class
of failure — and therefore the upstream-aligned shape of the fix (§7, last
row) — is settled.

Two more negative facts that survived re-checking:

- `ucsi.c` contains **no** `typec_mux_get` / `typec_switch_get` / `retimer_get`
  call — the disabled muxes cannot cause the UCSI failure. UCSI and altmode are
  independent. This also corrects the popular "missing PHY ⇒ PPM init fails"
  phrasing (§7, Neil Armstrong): what that breaks is the *mux lookup* path, i.e.
  the altmode driver, which is exactly the other message we see.
- `pmic_glink.ucsi.0` is not in `devices_deferred` (§3.1) — the client is bound,
  so the failure is post-registration inside `ucsi_init()`.

**Measured on installed `#20` (2026-12-02), and it changes what S3 item 3
asks.** `evidence/20261202-s33-ppm-installed.txt`. Three installed boots carry
the line, at monotonic **226.56 / 226.71 / 228.46 s**; the three RAM boots of
2026-12-02 carry none (the two "negative control" records agree — they were
captured before the ~226 s mark). The first bullet above is now measured for the
whole tree, not just `usb@a600000`: `find /sys/firmware/devicetree/base -name
usb-role-switch` is **empty**, and the connector's other two graph edges resolve
to `i2c@a98000/typec-mux@1c` and `i2c@a8c000/typec-mux@e` — the mux **nodes** do
exist in the live tree (their adapters are `status="disabled"`, the children
keep their phandles `0x170`/`0x171`), they simply carry no `usb-role-switch`, so
the walk skips them. So the DT is neither the cause nor the cure **as a
mechanism** — but the installed-vs-RAM delta still contains the kernel build
(`#20` 2026-11-21 vs `#1`/`#3` 2026-12-01/02), the initramfs and the cmdline
(the install DT has no `clk_ignore_unused pd_ignore_unused
regulator_ignore_unused`; `dts/sm8650-oneplus-waffle-fap.dts:18` does), so a new
install may still change what is observed, for a reason that is not the DT.

Because the `-EAGAIN` budget is 1 s, a line at ~226.7 s means `ucsi_register()`
itself ran at ~225.7 s: the gate in `ucsi_glink.c:357-371` (only registers when
`pd_running`, set at `:402` from the client state, which
`soc/qcom/pmic_glink.c:215-235` raises only when the glink endpoint **and** the
PDR state for the service named at `:397` (`"tms/servreg"`) are both up) fired
**219 s after** `remoteproc1: remote processor adsp is now up` (6.39 s) and
181 s after the pmic_glink aux devices already existed (altmode deferral line at
44.0 s; all three aux devices come from one probe, `pmic_glink.c:151-200`). The
journal is completely empty for the 20 s around the failure, and there is no
suspend or remoteproc restart in the boot. S3 item 3 is therefore two
questions:

- why does the PMIC GLINK client state only go UP ~225 s after boot on the
  installed build, and
- why does the PPM still answer `UCSI_GET_CAPABILITY` with 0 connectors, or
  reject the command, at that moment?

Both are answerable with the `dev_dbg` line that names the errno (`ucsi.c:2278`)
and that needs **one bootargs flag, not new code**:
`typec_ucsi.dyndbg=+p ucsi_glink.dyndbg=+p pmic_glink.dyndbg=+p` — via
`RAMBOOT_CMDLINE` for a RAM vehicle (`boot/android-bootimg/make-ramboot.sh:96`),
or in the install DT's `chosen/bootargs`
(`devices/oneplus-waffle/dts/sm8650-oneplus-waffle-fap-install.dts:30`) for one
instrumented installed boot. `loglevel=4` does not hide it from journald.
Cheaper still, and it needs only the owner's hands on the cable: unplug ~5 s and
replug on `#20`. A PD DOWN/UP cycle re-runs `ucsi_register()`
(`ucsi_glink.c:369-371`), so a replug either ends with
`PPM init succeeded after N attempts` and a live `/sys/class/typec` — which
would make the whole thing a readiness race with a known workaround — or prints
a second `stop trying` at a new timestamp, which localises the trigger either
way. (`dmesg` stays denied; the journal is persistent, so read-only ssh can read
the result after the link comes back.)

### 4.3 Two log lines that are normal here, and one that is ours

```
Oct 17 02:00:00 kernel: /pmic-glink/connector@0: Fixed dependency cycle(s) with /soc@0/usb@a600000
Nov 23 06:57:07 kernel: auxiliary aux_bridge.aux_bridge.0: deferred probe pending: aux_bridge.aux_bridge: failed to acquire drm_bridge
```

- The **dependency cycle** is the expected consequence of the graph being
  mutually connected (connector `port@0` → `usb_1_dwc3_hs`, and the dwc3 graph
  node back to the connector). `fw_devlink` detects it and drops one link; it is
  not an error and it is present on every mainline SM8650 board. Its practical
  effect for us: probe order between dwc3 and pmic-glink is *not* enforced, so
  with `usb-role-switch` restored (S2b) a first `-EAGAIN`/`-EPROBE_DEFER` round
  is normal as long as it ends in `PPM init succeeded after N attempts`.
  The `Oct 17` date is just the pre-NTP RTC epoch, not a stale boot.
- **`aux_bridge` deferring is NOT caused by our DT**: `drm_aux_bridge_register()`
  is called by `phy-qcom-qmp-combo.c` (and by `nb7vpq904m.c:443`). The combo PHY
  *is* bound today (`88e8000.phy` → `qcom-qmp-combo-phy`, §3.1), so it publishes
  an aux bridge and the `aux_bridge` aux driver then waits for the DisplayPort
  bridge that `&mdss_dp0 { status = "disabled"; }` (fap.dtsi:115) removes. It is
  a permanent, harmless defer (no power side effects) and it is the concrete
  evidence for the S3 decision. Expect a **second** `aux_bridge.*` entry after
  S2a, from the redriver, and expect both to disappear only when DP comes back.

### 4.4 No hot-fix path for the altmode deferral

`driver_deferred_probe_trigger()` runs when a driver successfully *binds* to a
device (`drivers/base/dd.c:405-423`). So `modprobe wcd939x-usbss` on a running
phone cannot help if the I2C device does not exist (bus disabled): nothing
binds, nothing retriggers. It *would* help if the device exists and only the
module is missing → measure first:

```sh
ls /sys/bus/i2c/devices/            # want 3-000e (wcd9395-usbss) and 6-001c (nb7vpq904m)
cat /sys/kernel/debug/devices_deferred
lsmod | grep -E 'ucsi|typec|wcd939|nb7vpq|qmp|pmic_glink'
```

## 5. The plan, staged

Every step: build the DTB/kernel in this repo and boot it — RAM boot where
possible (`try-kernel.sh`, nothing written to a partition), `boot_b` flash only
when a change has to survive reboots, and then only what the repo's install flow
already flashes (`docs/agent-tasks/safety-audit.md` §0), keeping the previous
image to roll back. Re-check the battery numbers from waffle-charging-usb.md §2
after every boot, on both vehicles.

**What each step costs in hardware and in risk.** The remaining *measurements*
need nothing. But S2a and later change the DTB, so they need a new kernel+DTB to
boot, and that means the phone in fastboot: **one USB-C cable to the
workstation**. Two ways to get the new DTB running:

| how | what is written | rollback | script |
|---|---|---|---|
| **RAM boot (preferred for S1-S3)** | nothing on any partition; only files inside `fap_root` (module tree + guard unit) | reboot | `devices/oneplus-waffle/try-kernel.sh` |
| flash `boot_b` | our kernel+DTB in `boot_b`, previous image kept | flash the kept image | the repo install flow, `INSTALL.md` |

`try-kernel.sh` is the safer experiment vehicle: it RAM-boots the candidate
(`fastboot boot`, no partition touched) and puts the candidate's modules in the
spare tree while `fap-modules-guard` keeps the flashed kernel's own tree intact,
so a plain reboot gives the current system back. It does require the phone to be
put in the bootloader by hand, so the owner is in the loop either way.

Hardware to hand over, per stage: S2a/S2b — the USB-C cable plus the wall
charger (the 5 V PD/PPS brick is enough) to re-check telemetry after each boot;
S2b also wants a PC on the other end of a cable, to prove gadget/adb still
enumerates with `dr_mode = "otg"`; S4 — a USB3 stick or hub in a USB-C port.
Say what is needed before the boot, not after.

### S0 — Measure (read-only, no change)

Hard rule 1 of `docs/agent-tasks/safety-audit.md` forbids agents from ssh'ing
to the phone. The measurements in §3.1 were taken in an **explicit one-off
owner-granted read-only session** (`cat`/`ls`/`find`/`journalctl`/`upower`/
`gdbus` only, nothing written); the commands are repeated here so the owner can
re-run or extend them.

Done (§3.1): live DT for `usb@a600000`, the connector ports, the mux nodes and
their bus `status`; `devices_deferred`; module/builtin inventory; the PHY
devices and their drivers; the battery and charger numbers in
waffle-charging-usb.md §2.

Remaining, all read-only except the last one:

```sh
# a. Does the altmode/HPD bridge chain explain the aux_bridge deferral?
journalctl -k -b | grep -iE 'aux_bridge|drm_bridge|hpd|dp_aux'
# b. Which of the two -EAGAIN producers it is (0 connectors, or a rejected
#    command mapped to -EAGAIN at ucsi.c:2172-2185) — needs a bootargs change
#    (our DT owns bootargs), so it is a *boot* change, not read-only. Add to
#    chosen/bootargs for one test boot, then read the log:
#      dyndbg="file drivers/usb/typec/ucsi/ucsi.c +p"
#    and grep for "PPM init failed (%pe)"; the retry count in the eventual
#    "PPM init succeeded after N attempts" line also tells you how late the
#    ADSP comes up.
journalctl -k -b | grep -E 'ucsi|ppm|PPM|pmic_glink|typec'
```

Decision points resolved by §3.1 and §4.2: the DTB **does** match HEAD (no
stale-DTB branch); the role-switch `-EPROBE_DEFER` branch is excluded by code
and live DT; the failure is `-EAGAIN`, i.e. the ADSP's PPM was not answering
correctly inside the 1 s window. So the next measurement is about *when* the
ADSP becomes ready, not about whether our graph is wrong.

### S1 — Make the noise optional (module-level, fully reversible)

`pmic_glink_altmode` and `ucsi_glink` are their own modules
(`drivers/soc/qcom/Makefile:13-14`, `drivers/usb/typec/ucsi/Makefile:23`), so
the battery client (`pmic_glink` + `qcom_battmgr`) keeps working without them.
Blacklisting `pmic_glink_altmode` (and, if we decide not to chase UCSI,
`ucsi_glink`) in the netroot's modprobe config removes the messages with **zero
DT and zero kernel change**. Use it as a control: if after S3 something breaks,
this is the one-line revert. Do not treat it as the fix.

Verified on the running kernel (2026-11-23): both really are separate modules —
`lsmod` shows `pmic_glink_altmode`, `ucsi_glink`, `qcom_battmgr`, `typec_ucsi`
loaded, with `pmic_glink` at refcount 3 (altmode + battmgr + ucsi), and
`kernel/drivers/soc/qcom/pmic_glink_altmode.ko`,
`kernel/drivers/usb/typec/ucsi/ucsi_glink.ko` exist on disk — so the blacklist
leaves the battery client loaded. What blacklisting `ucsi_glink` costs: it is
the driver behind UPower's `LinePower` and `BatteryTimeToFull`, so the charge
icon and the time-to-full figure get **worse**, never better. That is why this
is a control and not a fix.

### S2 — UCSI + role switch, minimal and deliberate (the "proper" phase 1)

Split into two commits so each one has its own A/B and its own rollback. They
are independent: the mux buses affect the altmode driver, the dwc3 properties
affect the role switch (measured fact from §3.1: the altmode deferral and the
UCSI failure are separate problems).

**S2a — give the graph its providers back (no power-role change at all)**

```dts
&i2c3 { status = "okay"; };   /* i2c@a8c000, qcom,wcd9395-usbss @0xe: mode-switch + orientation-switch */
&i2c6 { status = "okay"; };   /* i2c@a98000, onnn,nb7vpq904m @0x1c: retimer-switch + orientation-switch */
```

`dr_mode` stays `peripheral`, `usb-role-switch` stays deleted, USB2-only stays.
UCSI is still dead after this, so nothing in the kernel can touch VBUS: this
step cannot change the port's power behaviour.

**S2a needs no build beyond the DTB.** Checked against the installed module tree
of `7.4.0-rc3-fap-waffle+`: `kernel/drivers/usb/typec/mux/wcd939x-usbss.ko` and
`kernel/drivers/usb/typec/mux/nb7vpq904m.ko` are already there (they do not bind
today only because their I2C parent is disabled), and `i2c-qcom-geni`, the
Type-C core (`typec`), `dwc3`, `dwc3-qcom` and `phy-qcom-qmp-combo` are listed in
`modules.builtin`, i.e. built into the kernel, so enabling the buses is enough
for udev to match the mux modalias.

Will the two mux drivers actually probe on this board? Checked in the phone's
own tree against the board DT's node contents:

| driver (7.4-rc3 tree) | what probe requires | waffle has it? |
|---|---|---|
| `wcd939x-usbss.c:600-645` | `reset` GPIO **optional** (`devm_gpiod_get_optional`) — a missing one just makes `gpiod_set_value()` a no-op; `vdd` is fetched with `devm_regulator_get_optional()` but the code then does `if (IS_ERR(vdd)) return PTR_ERR(vdd)`, so in *this* tree `vdd-supply` is effectively **required**; then `regulator_enable()`, 20 ms, regmap clears STANDBY and sets manual mode | `vdd-supply = <&vreg_l15b_1p8>` yes (board DT 442), `reset-gpios` no → fine |
| `nb7vpq904m.c:401-443` | `enable` GPIO optional; `vcc` via `devm_regulator_get_optional()` + `if (IS_ERR(vcc)) return PTR_ERR(vcc)` → again effectively required; `regulator_enable()` failure is only `dev_warn()`; ends with `drm_aux_bridge_register()` at :443 | `vcc-supply = <&vreg_l15b_1p8>` yes (board DT 469) |
| both | the codec-side lookups `fwnode_typec_mux_get()`/`typec_switch_get()` on their own fwnode (`wcd939x-usbss.c:614-624`) | waffle's `typec-mux@e` has only `port@0` (no WCD939x codec port), and `mux.c` returns `NULL` (not an error) when nothing in the graph declares the property → probe continues with `codec == NULL`. §8 item 3 therefore does **not** block S2a; it only blocks S6 (headset MBHC integration). |

Expected: the two mux devices appear on I2C, `pmic_glink_altmode` binds,
`devices_deferred` loses its `pmic_glink.altmode.0` line, and a **second**
`aux_bridge.*` line appears (from `nb7vpq904m.c:443`, see §4.3). Unknown:
whether binding the altmode driver then moves the deferral elsewhere — that is
the S3 question, and if it shows up we stop here and look rather than pushing on.

Re-measured 2026-12-02, which sharpens what to look for: on the live installed
kernel `devices_deferred` is now **empty** and `pmic_glink_altmode` is **loaded**
(`lsmod`: `pmic_glink_altmode(0) typec_ucsi(1) pmic_glink(3)`), and the deferral
shows up only on the auxiliary bus:

```
auxiliary pmic_glink.altmode.0: deferred probe pending:
    pmic_glink_altmode.pmic_glink_altmode: failed to acquire mode-switch for port: 0
ucsi_glink pmic_glink.ucsi.0: PPM init failed, stop trying
```

So the criterion is not `devices_deferred` (it is already empty) but: `i2c-3`
and `i2c-6` exist, `3-000e` and `6-001c` appear, that auxiliary line loses the
`failed to acquire mode-switch` reason, and `/sys/class/typec` gains a port.
The `PPM init failed` line belongs to S3 and is expected to survive S2a.

**Measured 2026-12-02: S2a passes.** Written against the corrected criterion,
because the bus-number half of the paragraph above was itself wrong: Linux
numbers I2C adapters in probe order, so the SoC buses appeared as `i2c-1` and
`i2c-2` and `i2c-3` was an unrelated bus. Identity is the `of_node` path:

```
wcd939x-usbss 1-000e  of=…/geniqup@ac0000/i2c@a8c000/typec-mux@e
nb7vpq904m    2-001c  of=…/geniqup@ac0000/i2c@a98000/typec-mux@1c
    nb7vpq904m 2-001c: using inverted data lanes mapping
auxiliary pmic_glink.altmode.0 -> pmic_glink_altmode.pmic_glink_altmode   (bound)
    (the "failed to acquire mode-switch for port: 0" deferral is gone)
auxiliary bus now also has aux_bridge.aux_bridge.1   (§4.3's prediction: correct)
/sys/class/typec: port0 port0-partner   data_role=host [device]  power_role=source [sink]
```

`ucsi_glink: PPM init failed` did not appear in this boot's log at all, so the
S3 question is now "why does it work in the RAM boot and not on the installed
kernel", not "why does it fail". Never key anything on `i2c-N`: use the DT path.

Before/after captures, the module-tree gate data and the `this_module` size
table are pinned in `devices/oneplus-waffle/evidence/` (see its README for the
gate rules; `/tmp` is not an archive — the 2026-12-01 baselines were cleaned
and had to be re-captured). Negative control closed the loop 2026-12-02: after
the owner's rollback reboot, the same DT-path script on installed `#20`
reports both muxes MISSING with the deferral line back
(`evidence/20261202-s2a-negative-control.txt`) — the delta is the DT+vehicle,
not the script.

What S2a actually turns on, so the risk is honest rather than hand-waved:

- Two SoC-side GENI SEs: `i2c3` = `i2c@a8c000` (`GCC_QUPV3_WRAP1_S3_CLK`) and
  `i2c6` = `i2c@a98000` (`GCC_QUPV3_WRAP1_S6_CLK`), both under `qupv3_id_0`
  (`geniqup@ac0000`) in `sm8650.dtsi:3122`, `:3344` — **not** LPASS-owned SEs,
  so Linux is their normal master. Pin groups are the SoC defaults
  (`qup_i2c3_data_clk`, `qup_i2c6_data_clk`, `sm8650.dtsi:3150`, `:3372`); the
  board DT sets no override, so these are the same pins the vendor tree drives.
- Each bus has exactly one child (verified by walking the board DT: `&i2c3` →
  `typec-mux@e` only, `&i2c6` → `typec-mux@1c` only). No other device can be
  disturbed by enabling them.
- One 1.8 V LDO, `vreg_l15b_1p8` (`ldo15`, fixed 1.8 V, board DT 1049-1057),
  which the muxes request as `vdd`/`vcc`. It is shared with the WCD939x codec's
  `vdd-buck`/`vdd-rxtx`/`vdd-io` and the audio amps — **not** a battery or
  charge rail. Bringing it up is what the vendor design does whenever the port
  or the codec is in use.
- The one real unknown is **co-ownership of the WCD9395 USBSS block**: if the
  ADSP also drives I2C device `0xe` for its own SBU handling, Linux and ADSP
  would be writing the same analog switch. Consequence of that is a
  mis-routed SBU/audio path (the port behaves oddly, headset detection wrong) —
  it is a 1.8 V signal switch, not a power path, so it cannot affect charge
  current. Abort and go back to S1 if `status`/`capacity`/`voltage_now` move at
  all, or if the audio path we do have (speaker via ADSP) regresses.

**S2a result — first attempt 2026-12-01: NOT measured. The vehicle was invalid,
not the DT change.** The image was RAM-booted under the owner's scoped exception
(`fastboot boot` only, nothing written; rollback = reboot). The payload reached
the phone and systemd came up: gadget `ramboot debug shell` on the bus at 12 s,
ssh at 26 s, `/proc/cmdline` = our bootargs (`nokaslr fap.menu=3 panic=5`),
`uname -v` = `#1 SMP … Nov 23 08:03 UTC` (the aarch64 build). But the kernel
could not use the installed root:

- `/sys/bus/i2c/devices/` was **empty** — no adapter at all, so no touch, no
  `3-000e`/`6-001c`, no headset jack. That is why the screen did not respond to
  touch during the boot.
- **161 module loads were refused**: `module <name>: .gnu.linkonce.this_module
  section size must match the kernel's built struct module size at run time`
  (`i2c_dev`, `qcom_spmi_haptics`, `camcc_sm8650`, `icc_*`, `bpf_preload`, …).
- `qcom-battmgr-bat` did not exist (also a module), so **the abort criteria
  above could not be monitored at all** — on its own a reason to stop, and we
  stopped rather than pushing on.

Cause: the Nov 23 candidate and the installed kernel were built with **different
kernel configs**. Measured by comparing the running phone's own tree against the
candidate build's artifacts — *not* against `fap.config`, which is what the §5
S2b prerequisite note warns about:

| | installed `#20` (Nov 21, the one that works) | Nov 23 RAM candidate |
|---|---|---|
| built-in drivers (`modules.builtin`) | 539 | 779 |
| `.ko` on the root | 5230 | 1210 (module tarball) |
| `i2c-qcom-geni` | **y** (no `.ko` installed) | **m** |
| `i2c-dev` | m | y |
| `wcd939x-usbss`, `nb7vpq904m`, `pmic_glink`, `pmic_glink_altmode`, `ucsi_glink`, `typec_ucsi`, `qcom_battmgr` | m | m — same |
| `typec`, `dwc3`, `dwc3-qcom`, `phy-qcom-qmp-combo`, `synaptics-s3910`, `aux-bridge` | y | y — same |

333 drivers flip between built-in and module across the two builds (50 y→m,
283 m→y; 1026 `.ko` are common to both trees). Two independent blockers follow:

1. `i2c-qcom-geni` is a module in the candidate but was built in by the installed
   build, so **no `.ko` for it exists on the root at all** → zero I2C adapters
   → no mux devices, no touch. S2a's DT change cannot be observed, in either
   direction.
2. Every `.ko` that *is* on the root belongs to the Nov 21 build and the
   candidate kernel refuses it by `struct module` size. Note what does **not**
   catch this: `vermagic` is byte-identical on both sides
   (`7.4.0-rc3-fap-waffle+ SMP preempt mod_unload aarch64`) and the kver string
   is the same, yet the modules are unusable. Neither `vermagic` nor the kver is
   a compatibility check; only loading is.

What the boot *did* prove — the DTB inside the image really carries S2a. The
live OF graph has both muxes as children of the two buses, which only happens
when both are `okay` (with the installed DT these lines never appear):

```
/soc@0/geniqup@ac0000/i2c@a8c000/typec-mux@e:  Fixed dependency cycle(s) with /pmic-glink/connector@0
/soc@0/geniqup@ac0000/i2c@a98000/typec-mux@1c: Fixed dependency cycle(s) with /pmic-glink/connector@0
```

So: **DT change confirmed present in the booted image; driver binding still
untested.** Snapshots: `before.txt` (installed kernel), `after.txt` (the RAM
boot), `ramboot-dmesg.txt` — on the workstation, not in git (unit data).

One more fact that matters for how strict to be: the installed root's module
tree is dated **2026-11-21 09:31** while the running kernel is build **#20 at
11:21**. The *shipped* system already relies on the config being stable between
builds, not on kernel and modules coming from one build. So the config drift
above is the thing to fix, not a curiosity.

**What S2a needs before it can be measured** (all three need a build on
`atl-mini-vm`; A and C also need a `build-env` change, so owner diff review):

**Chosen 2026-12-01: option D — rebuild the same tree with `--full`.** Not
listed below when this was written, and the cheapest of all: `--full` is an
existing mode of `fap-waffle-build.sh` (no `build-env` edit, no diff review),
and the evidence says it is the config the *installed* build used, so the
candidate stops drifting from the root at all. Gate measured before building:
`i2c-qcom-geni=y` again, the S2a chain still `m` (all six `.ko` exist on the
root), FATAL flips 10 → 0. The mechanism of the 161 refusals is now named
rather than inferred: the installed `.ko` carry no `__versions` (MODVERSIONS
off on the phone), so the `struct module` size check was the only guard, and
that size differs because `MODULE_SIG`/`LIVEPATCH` are `off` in SLIM and `y`
in a Fedora-based build. Candidate and phone both have MODVERSIONS off, so
there is still no CRC safety net: the next boot tests this, it is not proof.
Build log, invocation and monitor command: `HANDOFF.md`, 2026-12-01, "S2a
vehicle chosen (option D)".
**Built and gated 2026-12-02:** the build's `modules.builtin` is byte-identical
to the installed kernel's (539 entries), all 5230 of the phone's `.ko` exist in
it plus one extra (`imx615.ko`), FATAL count 0, and `.gnu.linkonce.this_module`
sizes match the installed ones exactly (`qcom_battmgr` 33504 vs SLIM's 27760,
`wcd939x-usbss` 5736 vs 5072, `nb7vpq904m` 5104 vs 4520). The four DTBs are
byte-identical to the Nov 23 build's, which already proved itself in the live
OF graph. Awaiting only the owner's button press; the pre-boot baseline is
`typec-check.sh` output showing `pmic_glink_altmode` loaded and failing with
`failed to acquire mode-switch for port: 0` — the mechanism this step removes.
Details: `HANDOFF.md` 2026-12-02, "S2a vehicle built and gated".

- **A. Give the RAM boot its own matched module tree.** Add the family
  (`i2c-qcom-geni`, `qcom_icc_gsi`/geni deps, `wcd939x-usbss`, `nb7vpq904m`,
  `pmic_glink`, `pmic_glink_altmode`, `ucsi_glink`, `typec_ucsi`,
  `qcom_battmgr`) to `RAMBOOT_MODULES` in `build-env/fap-waffle-build.sh`;
  `cmd_initramfs` already resolves dependencies with
  `modprobe --show-depends`, so they are insmod'ed from the initramfs *before*
  `switch_root` and come from the same build as the kernel. Cheapest, and it
  also puts battery telemetry back — which the abort criteria need. Cost: the
  rest of the root's modules are still refused, so that boot stays feature-poor
  (no Wi-Fi, no audio), i.e. not a like-for-like daily environment.
- **B. Swap only the DTB on the installed kernel** — the honest DT-only A/B, and
  the only variant where every module matches by construction. Needs the
  installed kernel `Image` out of `boot_b` (a read-only partition dump, owner's
  hands), then rebuild just the `images` step with that `Image` + the S2a DTB.
- **C. Fix the reproducibility hole first** (§8 item 9): commit a config fragment
  that reproduces the working build and gate on the `modules.builtin`/`.ko` diff
  against the installed tree. Slower, but it is the reason a "DT-only" change
  turned into a 333-driver change without anyone noticing.

**S2b — role switch + OTG (this is the step that grants VBUS control)**

```dts
&usb_1 {
        dr_mode = "otg";                    /* back to the board DT: needed for the role switch */
        usb-role-switch;                    /* undo our /delete-property/ */
        /* no role-switch-default-mode: dwc3 then defaults to peripheral
         * (drd.c:504-516 forces PERIPHERAL unless the property says "host") */
        /* keep maximum-speed = "high-speed" and qcom,select-utmi-as-pipe-clk
         * in this phase: USB3 stays off until S4 */
};
```

Why this shape is the right one (three independent confirmations):

1. **Mainline SM8650 boards**: `sm8650-hdk.dts:1304-1313`,
   `sm8650-mtp.dts:859-868`, `sm8650-qrd.dts:1287-1296` all do
   `&usb_1 { dr_mode = "otg"; usb-role-switch; }` + `&usb_1_dwc3_hs {
   remote-endpoint = <&pmic_glink_hs_in>; }`. HDK's connector port@1 goes
   straight to `usb_dp_qmpphy_out`; QRD and the waffle board DT insert a
   redriver hop (`redriver_ss_out`/`redriver_ss_in`, `data-lanes = <3 2 1 0>`).
2. **The binding**: `Documentation/devicetree/bindings/soc/qcom/qcom,pmic-glink.yaml`
   (example, lines 84-124) documents exactly three connector ports: role
   switch, SS PHY, SBU mux. Our graph already has all three.
3. **`role-switch-default-mode`** is defined in
   `Documentation/devicetree/bindings/usb/usb-drd.yaml:57` and dwc3's default
   without it is **peripheral** (`drd.c:504-516`) — so the port keeps behaving
   exactly as today (gadget, adb/netconsole) until something explicitly asks
   for host role.

Prerequisites, **checked** on the running kernel rather than assumed:
`pmic_glink.ko`, `pmic_glink_altmode.ko`, `ucsi_glink.ko`, `qcom_battmgr.ko`,
`wcd939x-usbss.ko` and `nb7vpq904m.ko` are all installed module files, and
`typec`, `dwc3`, `dwc3-qcom`, `dwc3-of-simple`, `phy-qcom-qmp-combo`,
`phy-qcom-qmp-usbc`, `qcom-geni-se` and `i2c-qcom-geni` appear in
`modules.builtin` — built in, not loadable. (That is true of **the installed
build**; a candidate build must be checked the same way, because the Nov 23
candidate had `i2c-qcom-geni` as a module and the boot could not be read — see
the S2a result above.) So S2b is DT-only as well, and the
only thing that can go wrong at module level is a modalias not matching, which
`journalctl -k` shows directly. (Do not read `fap.config` line numbers as
proof: the shipped config and `modules.builtin` can differ, so verify with
`modules.builtin` and `ls /sys/bus/i2c/devices` after the boot.)

Verification (must all pass before the next stage):
```sh
ls /sys/class/typec/                      # want: <name>-port (+ partner on plug-in)
cat /sys/kernel/debug/devices_deferred    # want: empty (no pmic_glink.altmode.0)
journalctl -k -b | grep -iE "ucsi|ppm"    # want: no "stop trying"; or "PPM init succeeded after N attempts"
upower -i .../battery_qcom_battmgr_bat    # battery telemetry unchanged vs waffle-charging-usb.md §2
cat /sys/class/power_supply/qcom-battmgr-bat/status  # still Charging on the wall charger
```
Also test: plug in a wall charger, a PC (adb/gadget must still come up), and a
USB stick (host role only if we deliberately ask for it — see §6).

**S2b implementation record (2026-12-02).** Branch `oneplus12-typec-s2b`
(commit `31a44f8`) on top of S2a's `461dd0b`; worktree
`~/Develop/fap-s2b`. Implementation detail: we do **not** write
`usb-role-switch;` back — we drop the `/delete-property/`, so the property
comes from the board DT (the built-DTB diff below proves it is present).

The mechanism was then verified end-to-end in the phone's own 7.4-rc3 tree
(`waffle-build` volume, `linux-waffle`), which also changed the risk
assessment: **S2b is fail-safe in the no-cable case.**
- dwc3 registers its role switch only for `dr_mode=otg`
  (`drivers/usb/dwc3/drd.c:552` → `dwc3_setup_role_switch`, :504-535), keyed
  on *this node's* fwnode (one merged node `usb@a600000` on this board).
- No `role-switch-default-mode` anywhere (we set none, the board DT sets
  none): `dwc3_usb_role_switch_set()`'s `default:` case forces
  `PRTCAP_DEVICE` (`drd.c:450-475`, `role_switch_default_mode` forced to
  PERIPHERAL at :510-513). UCSI's unconnected path pushes `USB_ROLE_NONE`
  (`drivers/usb/typec/ucsi/ucsi.c:1331` init, `:1376` push), which lands in
  that `default:` → **gadget behaviour is unchanged when nothing is
  plugged**. `ucsi_glink` (`drivers/usb/typec/ucsi/ucsi_glink.c`) forces
  `set_vbus(false)` whenever `!connected`.
- The role pusher is the **ucsi core**, not typec class:
  `typec_set_data_role()` (`typec/class.c:2267`) only updates sysfs; the
  push to dwc3 is `usb_role_switch_set_role()` from `ucsi.c:1376` (connector
  change) and at port registration. `ucsi_register_port()` resolves
  `con->usb_role_sw` from the connector fwnode (`ucsi.c:1849`) by the DT
  graph walk; our graph is complete in the RAM-booted install.dts
  (connector@0 port@0 → `usb@a600000/ports/port@0` [phandles 0xe4 ↔ 0x16f],
  port@1 → `typec-mux@1c`, port@2 → `typec-mux@e`). PARTNER_TYPE_UFP →
  `TYPEC_HOST`+`USB_ROLE_HOST`, DFP → device (`ucsi.c:1943-1947`).
- **Hazard to probe after boot:** `ucsi.c:1849` resolves the switch once at
  port registration. If dwc3's class device appears later, the result is
  NULL (not `-EPROBE_DEFER`), and `usb_role_switch_set_role(NULL)` is a
  silent no-op (`roles/class.c:75-83`, `IS_ERR_OR_NULL`) → roles never
  pushed. Check `/sys/bus/platform/devices/usb_role_*` exists and
  `journalctl -b` has no "con1: failed to get usb role switch".
  What is *not* fail-safe: if UCSI is dead **and a cable is plugged**, dwc3
  sits in the OTG default with no pusher; that is exactly what the boot
  measures (ssh-over-gadget must survive — abort = power cycle, RAM boot).

Gate of the built vehicle vs the S2a vehicle (rules in
`devices/oneplus-waffle/evidence/README.md`; record:
`evidence/20261202-s2b-*`): `parts/kernel.config` byte-identical,
`modules.builtin` byte-identical (sha256 `fd87ccfa…`), `.ko` list identical
(5231, phone-only 0, vehicle-only = `imx615` only, FATAL 0), BUILDINFO
identical, and the install-DTB diff is **exactly one hunk**:
`dr_mode "peripheral"→"otg"` + `usb-role-switch` present. `Image`/`.ko`
bytes differ only by rebuild timestamps (§8 item 9), so the `.ko`
section-size sweep (S2a tar vs S2b tar, all 5231) stands in for the
lost `komod.py`.

Near-miss worth recording: the **first** S2b build synced the dtsi from the
hygiene branch (`s0-hygiene-20261201`, which forked *before* S2a) — the
vehicle silently lost S2a. The stage-to-stage built-DTB diff caught it
(two extra hunks: `i2c@a8c000`/`i2c@a98000` `okay→disabled`). Rule added:
for every DT step, diff the **built DTBs of adjacent stages**, not just
against the installed one, and sync from the branch under test.

Vehicle: `~/Develop/fap-build/waffle-full-s2b/` (mini + workstation),
`ramboot/waffle-uniloader-v4-install.img` 61 018 112 B,
sha256 `6b0beb25…` — see `evidence/20261202-s2b-vehicle-SHA256SUMS.txt`.

**S2b MEASURED (2026-12-02, owner present): PASS.** RAM boot from ABL
(kernel #3, `uname -v` Dec 2 06:35 UTC). Records:
`evidence/20261202-s2b-after.txt`, `evidence/20261202-s2b-journal.txt`.
What the boot showed, point by point against the checks above:
- `dr_mode` now reads **`otg`**; dwc3 registered the class device
  `a600000.usb-role-switch` with `role=device` (writable) — the
  `ucsi.c:1849` probe-order hazard **did not bite**: the class device
  existed when ucsi looked (pmic_glink's glink-gated probe runs long after
  dwc3's; the journal's new `usb@a600000 ↔ connector@0` "Fixed dependency
  cycle" pair confirms the role-switch graph edge is live).
- The predicted fail-safe case is measured, not argued: with the **data
  cable plugged** and no explicit role push, the gadget was `configured`
  and ssh came up at +12 s — identical to S2a behaviour.
- S2a is intact (buses present, both muxes bound, `devices_deferred`
  empty); no ucsi/PPM failure lines at all this boot (the only `ppm` in
  the journal is chrony drift); 0 failed units, 0 errors; battery normal
  (`Charging`, `usb/online=1`).
- Still open (unchanged from S2a): port0's roles are pmic-glink's
  `host [device]`/`source [sink]` defaults with `partner=no` even with a
  plugged cable, and whether ucsi's connector-change push ever reaches
  dwc3 (a *role change* has not been exercised — writing
  `host` to the role attribute would drop ssh and is left for a deliberate
  later test with a known-good rollback). The `PPM init failed` line on
  installed `#20` vs silence on RAM boots also remains open.
- Charger plug transitions **tested** (owner, 2026-12-02, same boot):
  cable→wall charger→cable. PASS: connector-change noise only (battmgr-usb
  re-advertisement bursts, one benign `request ... not queued to ep1in`
  gadget-disconnect line), gadget reconfigured after replug, battery kept
  charging with the ADSP renegotiating `input_current_limit`, and the
  `otg_vbus` regulator `ucsi_glink` owns was present but **disabled
  throughout** — we never sourced VBUS. Record:
  `evidence/20261202-s2b-charger-swap.txt`. USB stick still untested
  (dormant while role is `device`).
- **Closed 2026-12-02**: owner button-rebooted to `#20`; the negative
  control passed (buses/muxes MISSING, typec empty, `dr_mode=peripheral`,
  role-switch line blank — every S2b trait absent, the RAM-boot traits
  were not script artifacts). Phone back in its exact baseline. Record:
  `evidence/20261202-s2b-negative-control.txt`.

Rollback: restore the trim block above (one commit), rebuild the DTB, flash.
Battery impact of S2: **none on the charge path** (the ADSP still owns
charging), but it does give Linux the ability to switch power role / VBUS —
§6 covers how we keep that inert.

**S2 (S2a + S2b) merged into `main` on 2026-12-02**: `b47bf61`, from `761337f`
(`oneplus12-typec-s2b`, the DT change) and `b47bf61` (`s0-hygiene-20261201`,
docs/scripts/evidence). Nothing pushed. The merged tree was rebuilt and
compared to the artifacts the phone actually ran, per rule 5 of
`devices/oneplus-waffle/evidence/README.md`: `20261202-merge-main-rebuild.txt`.

### S3 — Altmode consistency: DP is still off, say so explicitly

The "open item to verify before merging S2" asked below is **answered by the
S2a/S2b RAM boots**: with the muxes enabled the altmode driver binds
(`pmic_glink.altmode.0` bound to `pmic_glink_altmode`, and the predicted second
`aux_bridge` instance appears) while `&mdss_dp0` stays disabled, with **0
failed units and no deferred probes left** in either boot. So option (a) is the
measured state, and S3 becomes "record it and close the three loose ends"
rather than fixing a break:

1. pmic-glink advertises `data_role=host [device]` / `power_role=source [sink]`
   on the connector class with **no cable and `partner=no`** — wrong defaults
   for a phone; find where they are set (`pmic_glink_altmode.c` / the glink
   callback) and decide whether to fix them or leave them, without touching
   VBUS.
2. Whether a ucsi connector-change push actually reaches dwc3's
   `role_switch` callback. Deferred deliberately: the direct test is writing
   `host` to `/sys/class/usb_role/a600000.usb-role-switch/switch`, which drops
   the console (ssh runs over that gadget), so it needs a second path in or the
   owner at the cable.
3. Why `ucsi_glink: PPM init failed, stop trying` appears on installed `#20`
   but on **neither** RAM boot — **diagnosed 2026-12-02, not fixed**
   (§4.2 last block, `evidence/20261202-s33-ppm-installed.txt`): 3/3 installed
   boots print it at ~226.7 s, 3/3 RAM boots never do; `-EPROBE_DEFER` is
   measured impossible on the installed DT, so it is `-EAGAIN` from the ADSP's
   PPM, and the 1 s budget says `ucsi_register()` only ran at ~225.7 s. **The DT
   neither causes it nor cures it** as a mechanism, so this stays a UCSI-side
   task independent of the merge — though the install may still change the
   outcome, since the RAM-vs-installed delta also covers the build, the
   initramfs and the cmdline (see §4.2). Next, in cost order: put netroot's
   `etc/modules-load.d/fap-waffle.conf` (`qrtr`, `qcom_pd_mapper`) into
   `installroot` and re-measure the timestamp (**done as code 2026-12-02
   `490e056`; it reaches the phone only via the separate `installroot`
   command → `OUT/install-images/fap-root.img` → fastbootd `flash fap_root`,
   not via `boot_b`**); the replug test (owner's hands, no flash); then one
   `dyndbg` bootargs boot to name the errno (**in the install DTB as
   `491feed`, i.e. inside `boot_b`** — see
   `evidence/20261202-main-clean-rebuild-gate.txt` for the rule-4 hunk).
   **Update 2026-12-02 (post-flash): the line did not reproduce on the
   installed merged `main`** — at uptime 265.8 s and again on a second boot
   (`boot_id 932ed8a7…`, uptime 266.6 s) the journal has no `ucsi`/`PPM` line at
   all, and the absence of `PPM init succeeded after N attempts` means the PPM
   answered on attempt 0 (`evidence/20261202-kernel21-installed-boot.txt`).
   **2/2 installed boots clean, vs 3/3 failing on `#20`.** `/sys/class/typec/port0`
   is registered, so the practical symptom is gone; whether `#20` was
   deterministically bad still needs more boots of the new build (or the
   `waffle-full-main-dbg` `boot_b` for the errno if it returns).
   **Replug test done 2026-12-02 (owner's hands, same boot): no UCSI message at
   all after a cable cycle** — unplug at monotonic 433.50 s
   (`dwc3 … was not queued to ep1in`, `serial-getty@ttyGS0` deactivates, getty
   restarts at 434.18 s), the 420–470 s window
   (`evidence/probes/20261202-journal-replug-window.txt`) has 0 matches for
   `ucsi|ppm|pmic_glink|typec|connector|role.switch|altmode`, and `port0` returns
   to `host`/`source` with the udc `configured` and `usb/online=1`. Without
   `dyndbg` this rules out a *new failure line*, not a normal PD renegotiation,
   and it matches `ucsi_glink.c`, whose retry loop runs only inside
   `ucsi_register()`.

With the muxes enabled (`S2`) the altmode driver finally binds; it creates a
DRM HPD bridge per connector (`pmic_glink_altmode.c:626-631
devm_drm_dp_hpd_bridge_alloc/…:680-686 devm_drm_dp_hpd_bridge_add`) and
registers the DisplayPort altmode, while `&mdss_dp0` stays disabled in our DT.
**Open item to verify before merging S2** (do not guess): whether the
altmode/`displayport` altmode driver's component bind is happy with no DP
controller, or whether it leaves the display/altmode in a deferred state.
Decide between:
- (a) keep DP off and confirm altmode binds cleanly (preferred if true),
- (b) also re-enable `&mdss_dp0` — pulls in msm DP, the QMP DP lane graph
  (`usb_dp_qmpphy_dp_in` ↔ `mdss_dp0_out`) and the GPU/display work item: this
  is S5 territory and must not be bundled into S2.

### S4 — USB3 (SuperSpeed) on the same graph

Put the QMP combo PHY back: `phys = <&usb_1_hsphy>, <&usb_dp_qmpphy
QMP_USB43DP_USB3_PHY>`, `phy-names = "usb2-phy", "usb3-phy"`, drop
`maximum-speed = "high-speed"` and `qcom,select-utmi-as-pipe-clk`. This is the
config the board DT and all mainline SM8650 boards use; the SS lane graph is
already complete (`usb_1_dwc3_ss` ↔ `usb_dp_qmpphy_usb_ss_in` in the SoC dtsi,
`usb_dp_qmpphy_out` ↔ `redriver_ss_in`, `redriver_ss_out` ↔ `pmic_glink_ss_in`).
Risk we already hit and recorded: without a USB3 PHY the pipe clock had to come
from UTMI (`qcom,select-utmi-as-pipe-clk`, comment at fap.dtsi:94-101) — with
the PHY back, that property must go, and the "DWC3 controller soft reset
failed (-ETIMEDOUT)" failure mode must be watched for. Verify with a USB3
device/`lsusb -t` speed, and re-check §2 battery numbers (SS adds ~1 W).

### S5 — DisplayPort altmode over Type-C

Blocked on the display work: needs `&mdss_dp0` + msm DP bound + the QMP DP lane
graph + the altmode bridge chain. Out of scope for S2; record in
`docs/roadmap`-style status instead of half-doing it.

### S6 — USB-C analog headsets (the reason `&i2c3` was kept off)

Our own comment (fap.dtsi:165-167) already says the WCD9395 USB-C audio switch
is on `&i2c3`. Enabling `&i2c3` in S2 is therefore not only for Type-C
bookkeeping — it is the prerequisite for headset mode. Note a gap I found:
`wcd939x-usbss.c:613-624` fetches the **codec's** mux/switch over the graph
(`fwnode_typec_mux_get`/`fwnode_typec_switch_get` on its own fwnode, "failed to
acquire codec mode-switch"), and the waffle board DT gives `typec-mux@e` only
`port@0` — no port@1 to the WCD9395 codec — while `sm8650-qrd.dts` wires
`wcd_usbss_headset_out` ↔ `wcd_codec_headset_in`. Also `typec-mux@e` has no
`reset-gpios` on waffle (QRD: `reset-gpios = <&tlmm 152>`). Verify with the
real hardware whether the driver probes with `codec == NULL` (a `NULL` mux get
is not an error) and find the correct reset GPIO from the vendor DT before
adding one — this belongs to a separate headset step, not to S2.

## 6. Battery / hardware safety analysis (the owner's actual question)

**Who can touch power, verified by grep:** `pmic_glink.c` and
`pmic_glink_altmode.c` in the phone's tree contain **no** `regulator_*`,
`power_supply_*` or VBUS code at all (their only power-adjacent line is the PDR
lookup for `msm/adsp/charger_pd`, `pmic_glink.c:345-350`, `:397-398` — it is
subscribing to a death notification, not writing anything). VBUS control lives
in exactly one place, `ucsi_glink.c`:

- `ucsi_glink.c:493-501` grabs the connector's **`vbus-supply`** regulator;
  `pmic_glink_ucsi_connector_status()` (:246-259) then calls
  `pmic_glink_ucsi_set_vbus(port, power_dir)` on every connector-change
  notification, and `pmic_glink_ucsi_set_vbus()` (:89-119) does a real
  `regulator_enable()`/`regulator_disable()`. It also forces VBUS off when the
  ADSP's `charger_pd` service goes down (:369-375, :543).
- On waffle that regulator is `otg_vbus`: `regulator-fixed`, 5 V,
  `vin-supply = <&otg_ovp>` (an over-voltage-protection switch), enable on
  **`pm8550vs_e_gpios 4`**, `enable-active-high` (board DT 76-88).

Consequences, stage by stage:

- **S1 and S2a cannot change the port's power behaviour.** `ucsi_glink` stays
  failed (S2a) or unloaded (S1), and nothing else in the stack can enable
  `otg_vbus`. S2a does power up two 1.8 V rails (`vreg_l15b_1p8`, already used
  by the audio codec) and writes registers in the WCD9395 USBSS block and the
  NB7VPQ904M redriver — SBU/SS lane switching, no power path.
- **S2b is where the risk changes shape.** With UCSI working, the kernel will
  enable `otg_vbus` whenever the ADSP reports `PWR_DIR` (source). That is
  normal Type-C/OTG behaviour and it is how every mainline Qualcomm board runs,
  but it means the connector can become a 5 V source, so:

- Keep dwc3's default role **peripheral**: verified in the phone's tree,
  `dwc3_setup_role_switch()` (`drd.c:504-516`) reads
  `usb_get_role_switch_default_mode()` and *forces*
  `USB_DR_MODE_PERIPHERAL` / `PRTCAP_DEVICE` unless the property says `host`.
  So omitting `role-switch-default-mode` keeps the port behaving exactly as
  today.
- Note that `dwc3_role_switch.allow_userspace_control = true` (`drd.c:522`):
  once S2b lands, **userspace can flip the role** through
  `/config/usb_role/…/role`. Never write it from an agent; if we ever test host
  role, do it deliberately, with the owner watching, and with nothing attached
  that could be fed 5 V.
- Nothing in S2-S4 writes a charge parameter. There is no
  `input_current_limit` or `constant_charge_current_*` write anywhere in this
  plan, and no DT node to write one into: the tree we boot has no charger nodes
  (waffle-charging-usb.md §6). The only charge-related thing reachable from
  Linux at all is `qcom_battmgr`'s writeable `charge_control_start/end_threshold`
  pair (the ADSP charge window, clamped by the driver to 50-95 % / 55-100 %); it
  is absent from sysfs on the running kernel and it is **out of bounds for this
  plan** — see waffle-charging-usb.md §6.
- Do **not** touch the ADSP: never stop/restart remoteproc1 while plugged in
  (the charge IC would keep its last contract unsupervised).
- Do **not** attempt SUPERVOOC/PPS forcing, and do not touch
  `persist`/`ocdt`/`modemst*`/`oplusreserve*`/`vendor_boot_b`/`dtbo_b`/`vbmeta_b`.
- Abort criteria for any step: `qcom-battmgr-bat/status` stops being
  `Charging` while on the wall charger, `charge_counter` stops rising **within
  that boot** (it is not comparable across boots, see waffle-charging-usb.md
  §6), `temp` climbs above ~45 °C, or new `pmic_glink`/glink errors appear in
  the log. Revert the DTB and move on.
- One more thing to read before S2 lands: our own patch
  `0011-rpmsg-glink-refuse-reopen-while-a-local-close-is-pending.patch`
  (in `kernels/qcom-sm8650/patches/series`) touches the transport that all
  pmic_glink traffic — including battery telemetry — uses. Review it against
  the UCSI traffic pattern (bulk of small request/response messages) before
  concluding a UCSI failure is upstream's and not ours. **Reviewed 2026-11-23:
  it is not the cause of this failure, and §8 item 5 records what it does
  change** — an un-acked-close re-open of the shared `PMIC_RTR_ADSP_APPS`
  channel now fails instead of proceeding, so disappearing telemetry after S2b
  makes this patch suspect #1.

## 7. How other projects did it (the triple-check)

| Precedent | What it shows |
|---|---|
| `sm8650-hdk.dts` / `-mtp` / `-qrd` (v6.18) | The exact recipe of S2 (`dr_mode = "otg"` + `usb-role-switch` + hs endpoint), and that SS goes through the QMP combo PHY ± a redriver, SBU through `wcd9395-usbss`. |
| `sm8650-qrd.dts:748-760` + `sm8650-hdk.dts:821-847` | The WCD9395 USBSS node (`qcom,wcd9395-usbss`,`qcom,wcd9390-usbss` @0xe, `mode-switch`, `orientation-switch`, `reset-gpios`, `vdd-supply`) and its second port to the codec — the model for our S6 gap. |
| Abel Vesa, "arm64: dts: qcom: x1e80100: Describe 3 USB Type-C connectors" (v1 2024-05-27, applied as v2 2024-06-06) | Adding the port graph to PHYs/controllers is *the* upstream way to fix this; Johan Hovold still saw `PPM init failed, stop trying` on CRD afterwards, i.e. the graph alone is not always sufficient. |
| Johan Hovold, "fix USB OTG regressions" (2024-12-10) and Jonathan Marek, "enable OTG on USB-C controllers" (2024-10-11) | Both report the identical `ucsi_glink … PPM init failed, stop trying` when controllers go host mode → the message tracks role/OTG configuration, not PD itself. |
| Neil Armstrong on the OnePlus Pad Pro (caihong, SM8650) thread, 2025-05-26: *"Are you sure the QMP PHY and the dwc3 probe? if one is missing, UCSI PPM init will timeout because it doesn't find the connectors muxes & otg devices."* | Exactly the mechanism §4.1 (provider in graph, never probes → permanent defer). |
| Pengyu Luo, "[PATCH 2/2] arm64: dts: qcom: sm8650: Add support for Oneplus Pad Pro (caihong)" (2025-05-20) | The closest sibling device (SM8650 OnePlus): its own status list reports "Battery charging (up to 5v 0.5a) via pmic-glink", "Charging pump (dual sc8547)" and "UCSI over GLINK (PPM init fails)" as **not working** — our charge-rate ceiling and UCSI failure are the same family, not a waffle-specific break. |
| Dmitry Baryshkov on that thread | "caused by the UCSI not responding to the PPM_RESET command. A trace from pmic-glink would be helpful." → the next diagnostic if S0 shows an early UCSI transaction failure. |
| Jacob Riff, "ucsi: retry init when the PPM answers early commands incorrectly" (2026-07-25 → accepted direction by Heikki Krogerus 2026-08-24) | Upstream's own answer to "PPM answers garbage/zero early in boot": retry. **It is already in the phone's tree** as the `-EAGAIN` branch with `UCSI_PPM_READY_WAIT_COUNT = 10` × 100 ms = 1 s (`ucsi.c:2108-2111`, `:2172-2185`, `:2274-2287`, `ucsi.h:491-494`). §4.2 shows our failure **is** `-EAGAIN`, so a one-line increase of that window in our fork is the upstream-aligned experiment to try — but it is a kernel change (a bigger flash than a DTB change), so it comes after S2a/S2b, not before. |

Cross-check of the mechanism in a released tag (v6.18, `/tmp/opencode/lk`):
`drivers/usb/typec/ucsi/ucsi.c:1901-1919` (retry loop), `:1588-1591` (role
switch get), `drivers/usb/roles/class.c:126-137` (EPROBE_DEFER semantics),
`drivers/usb/typec/mux.c:265-322` (mode-switch/EPROBE_DEFER semantics),
`drivers/base/property.c:1344-1375` + `drivers/of/base.c:476-485`
(disabled-parent blind spot), `drivers/usb/dwc3/drd.c:541-546` +
`core.c:1635-1639` (role switch only with `usb-role-switch` + OTG),
`drivers/soc/qcom/pmic_glink.c` (`client_mask` always creates ucsi+altmode+batt
aux devices for `qcom,pmic-glink`; the altmode driver is a separate .ko).

## 8. Open items (check before/at each step)

1. ~~S0 measurements: actual live DT, module/device state.~~ **Done** (§3.1).
   Still open: which of the two `-EAGAIN` producers it is, and why the PMIC
   GLINK client state only goes UP ~225 s into the installed boot (§4.2,
   `evidence/20261202-s33-ppm-installed.txt`). Both need one `dyndbg` bootargs
   boot (§5 S0-rem b), and the replug test may answer the practical half of it
   without any rebuild. **Status 2026-12-02 after the flash: the symptom no
   longer reproduces on installed `main`** — `/sys/class/typec/port0` is
   registered and on two reboots (uptime 265.8 s and 266.6 s) the journal has
   no `ucsi`/`PPM` line at all, with no `succeeded after N attempts` either
   (⇒ attempt 0), so the ADSP PPM was ready in time on both boots
   (`evidence/20261202-kernel21-installed-boot.txt`). A replug on the same boot
   (unplug at 433.50 s) produced **no UCSI message either**
   (`evidence/probes/20261202-journal-replug-window.txt`). The
   two sub-questions stay open as "why was `#20` late/deterministically bad",
   answerable by more boots of the new build or by the `waffle-full-main-dbg`
   `boot_b` if the line returns.
2. ~~Why `aux_bridge` defers.~~ **Answered** (§4.3): `phy-qcom-qmp-combo` is
   bound and registers a DRM aux bridge, which waits for the DisplayPort bridge
   that `&mdss_dp0 { status = "disabled"; }` removes. No power side effects.
   The open S3 question is narrower now: with the muxes enabled, does
   `pmic_glink_altmode` bind cleanly and simply leave the DP altmode unusable,
   or does it add a third permanently-deferring aux device?
3. ~~Does `qcom,wcd9395-usbss` probe with no codec port (waffle has only
   `port@0`)?~~ **Answered for the probe question**: yes, it probes —
   `reset-gpios` is optional and the codec lookups return `NULL`, not an error,
   when nothing in the graph declares the property (§5 S2a table). What the
   missing codec port *does* block is headset MBHC integration (S6), and waffle
   has no `reset-gpios` for `typec-mux@e` (QRD uses `<&tlmm 152>`) — if S6 is
   ever attempted, the right GPIO has to come from a vendor source, not a guess.
4. ~~Does `phy-qcom-qmp-combo` probe at all today?~~ **Closed**: yes —
   `soc@0/phy@88e8000` (`qcom,sm8650-qmp-usb3-dp-phy`, = `&usb_dp_qmpphy`) is a
   live device bound to `qcom-qmp-combo-phy`, and `phy@88e3000` (`&usb_1_hsphy`,
   `qcom,sm8650-snps-eusb2-phy`) is bound to `snps-eusb2-hsphy` (§3.1). Still
   open: whether the combo PHY's typec switch/mux provider is registered and
   used — the connector's `port@1` points at the redriver, not at the PHY, so
   for the altmode lookup the redriver is what matters (§3).
5. ~~Review of our glink patch 0011 against UCSI traffic.~~ **Reviewed
   2026-11-23: not the UCSI failure, but one behaviour change worth knowing.**
   - Battery telemetry, altmode and UCSI are **aux clients of a single rpmsg
     channel**: `pmic_glink.c:284-288` matches `PMIC_RTR_ADSP_APPS` /
     `PMIC_RTR_SOCCP_APPS`, and `:330-340` creates the `ucsi`, `altmode` and
     `power-supply` aux devices. (Checked live: that channel is **not**
     DT-declared — the ADSP's `soc@0/remoteproc@6800000/glink-edge`
     (`label = "lpass"`, `qcom,remote-pid = <2>`, `sm8650.dtsi:4450`) declares
     only `fastrpcglink-apps-dsp` and `adsp_apps`, so `PMIC_RTR_ADSP_APPS`
     arrives through `qcom_glink_rx_open()`.) UCSI commands therefore share the
     endpoint that carries today's working battery notifications ⇒ the transport
     is healthy and the failure is above it, in the ADSP's PPM service.
   - The `-EBUSY` guard is reached from `qcom_glink_create_ept()`
     (`qcom_glink_native.c:1334-1348`: name lookup in `rcids`, then
     `qcom_glink_create_remote()` at :1346), i.e. once per rpdev probe. Had it
     fired for
     `PMIC_RTR_ADSP_APPS` there would be **no aux devices and no battery
     telemetry at all**; we have telemetry plus both aux devices (§3.1).
     ⇒ excluded as a cause of `-EAGAIN`.
   - What the patch *does* change: a **re-open** of that channel while a
     previous close is un-acked now fails, where mainline proceeds with the
     broken lcid bookkeeping the patch describes. If the ADSP ever re-announces
     the channel (a `charger_pd` PDR cycle), the visible symptom would be
     **telemetry disappearing** — an availability risk, not a charge-current
     one, since nothing in the glink layer writes power. If `status`/`online`
     ever go wrong after S2b, patch 0011 is suspect #1 and the test is to build
     without it (`kernels/qcom-sm8650/patches/series`).
   - Code note for a future upstream submission: the guard reads
     `channel->lcid` outside `glink->idr_lock`, while every other access holds
     it: `qcom_glink_send_open_req()` takes `idr_lock` only around `idr_alloc()`
     and assigns `channel->lcid = ret` after dropping it
     (`qcom_glink_native.c:491-499`), while `qcom_glink_rx_close_ack()` clears it
     under `idr_lock` — the field is already inconsistently protected upstream,
     so our unlocked read is no worse. Benign in-tree because `create_ept()` for
     one rpdev is serialized by the driver core, but the guard belongs inside
     the `idr_lock` section (with a `lockdep_assert_held`, ideally) before this
     goes to linux-remoteproc. The churn that motivated the patch is live on
     this image: the modem is enabled (board DT enables `&remoteproc_mpss`,
     fap.dtsi:193 points it at this unit's `modem.mdt`), so ModemManager really
     does open and close `rpmsg_wwan_ctrl` channels here.
6. ~~Which UPower/plasma-settings property feeds the "battery health" figure.~~
   **Closed 2026-11-23** (owner named the screen): the battery quick-setting
   opens `kcm_mobile_power`, whose "Health" row prints
   `Number(battery.capacity)` — `Solid::Battery.capacity` ← UPower `Capacity`,
   measured `0.0` on the live bus while `Percentage = 20.0`. That `Capacity` is
   not the kernel's `capacity` attribute (20 vs 0.0), and neither `upowerd` nor
   `libupower-glib` contains a `state_of_health` string, so the kernel's real 100
   % has no route to the UI; the missing `ENERGY_*` entries in `sm8550_bat_props`
   are the likeliest cause of the 0 (one inference step remains, see
   waffle-charging-usb.md §4 step 4). Independent of this plan, and not touched
   by any step in it.
7. ~~Whether the phone's current `boot_b` DTB matches the repo HEAD.~~
   **Closed**: `usb@a600000` in the live tree carries our trim (§3.1).
8. Charge rate, corrected: **the DT we boot contains no charger nodes at all.**
   Grepping the live flattened tree for `sc8547`, `pm8550b-charger`,
   `input-current-limit`, `qcom,bcl`, `oplus-charge`, `fcp` returns nothing, and
   the board DT at our pinned commit has none either (its only battery-related
   node is `pmic-glink` plus its three `io-channels` NTC inputs). So charging is
   ADSP-side: no charger driver, no current/voltage knob in the DT, nothing in
   Linux that could raise the current — the one exception being
   `qcom_battmgr`'s writeable charge-window thresholds, which this plan never
   touches (waffle-charging-usb.md §6).
   My earlier note here claimed two `qcom,sc8547-charger` instances on waffle —
   that was an unverified analogy with the OnePlus Pad Pro patch text, and it is
   **wrong for waffle**; corrected in waffle-charging-usb.md §6. If the charge
   rate ever needs to go up, step one is finding out what pumps waffle actually
   has, from a vendor DT dump (stock `dtbo_b`/vendor boot DTB) or the vendor
   kernel's OPLUS DTS — not from analogy.
9. **The config of the build that actually works is not recorded anywhere.** The
   installed kernel (`#20`, 2026-11-21 11:21 UTC) has no `/proc/config.gz`
   (`IKCONFIG_PROC` off), its `.config` was not copied out of the container, the
   build volume's `stage/` only holds Nov 23 files, and the box that built it was
   offline when checked. Neither current mode reproduces it: `SLIM`
   (`arm64 defconfig` + fragments) gives 779 built-in / 1210 `.ko` and
   `i2c-qcom-geni=m`; `--daddevil` (`waffle_defconfig`) sets `IKCONFIG_PROC=y`,
   `BATTERY_QCOM_BATTMGR=y` and `QCOM_PMIC_GLINK=y`, which the installed build
   does not. So a "DT-only" change silently became a 333-driver change on
   2026-12-01 (§5 S2a result) and the RAM boot could not be read at all.
   The check that catches it — cheap, run before booting any candidate:
   `zcat /proc/config.gz` (or the build's `kernel-<tree>.config`) and compare the
   y/m placement against the phone's own tree:
   `cat /usr/lib/modules/<kver>/modules.builtin` and
   `find /usr/lib/modules/<kver> -name '*.ko'`. Anything that flips from `y` on
   the phone to `m` in the candidate needs its `.ko` staged for the RAM boot
   (§5 S2a options A/B), because the root's modules belong to the other build.
   The fix is a committed fragment that reproduces the working build plus that
   diff as a gate; until then every RAM boot must carry its own modules.
   **Status 2026-12-01:** the mode is now identified (`--full`, see §5's option
   D), so the "which config" half of the hole is closed; the "gate it before
   booting" half is still not in the pipeline — the diff was run by hand.
   Turning it into a build step (`modules.builtin`/`.ko` list compared against
   the phone's own tree, refusing to emit an image whose FATAL count is
   non-zero) is a `build-env` change and still the owner's call.
10. **The rollback anchor for the first `main` install does not exist yet.**
    Audited 2026-12-02 (`evidence/20261202-bootb-rollback-inventory.txt`): the
    `boot_b` images that survive in `~/Develop/fap-build` hash `f3e6118f…`
    (slim), `45721f16…` (`--full`), `7795c851…` (S2b) — none is the `d01416bd…`
    or `7feeffad…` quoted in HANDOFF, and the `install-waydroid-net/boot_b/`
    path those notes cite is gone, because `images` recreates `OUT/boot_b` on
    every run (`fap-waffle-build.sh:571`). So before *any* flash: copy the
    gated `OUT/boot_b/fap-boot_b.img` to a dated path outside every build
    output dir, and have the owner confirm the stock `5bc8c79d…` and the
    `backup/boot_b-20261121-*` copies as the fallbacks. Evidence rule 6 in
    `evidence/README.md` now encodes this.
    **Done 2026-12-02**: the snapshot exists on both hosts
    (`~/Develop/fap-build/snapshots/20261202-main/`, `sha256sum -c` clean,
    `fap-boot_b.img` `3e312b3c…`) and is what the owner flashed. Outstanding:
    the `boot_b` **read-back** hash from the partition (`/dev/block/by-name/boot_b`,
    owner's access) has not been compared to `3e312b3c…` yet, and the
    `waffle-full-main-dbg` artifact has no dated snapshot of its own.

## 9. Files touched by this work so far

- Committed on `main` (`2ba293d`, `1b0a081` and the follow-ups — see
  `git log --oneline -- docs/hardware`): this file,
  `docs/hardware/waffle-charging-usb.md` (measurements + the three defects, §5
  points here) and the `docs/hardware/README.md` index section that makes them
  discoverable. All of it is documentation; nothing executable changed.
- `devices/oneplus-waffle/dts/sm8650-oneplus-waffle-fap.dtsi` — **comment only**
  in that commit: the block disabling `&i2c3`/`&i2c6`/`&i2c9` claimed those buses
  carry charger parts, which is false (§8 item 8). Replaced with the real
  contents of each bus. No functional DT line changed.
- `oneplus12-typec-s2a` (branch, **not merged to `main`**): S2a itself, i.e.
  `&i2c3 { status = "okay"; };` + `&i2c6 { status = "okay"; };` in the dtsi.
  Compile-verified before booting: the DTB was built in the pinned tree and
  decompiled, before and after, and the diff is **exactly two `status`
  properties** changing `disabled` → `okay` — one under `i2c@a8c000` (its only
  child `typec-mux@e`) and one under `i2c@a98000` (its only child
  `typec-mux@1c`) — with bootargs and `dr_mode = "peripheral"` unchanged
  (evidence in the commit message; `.dtb` shrinks by 8 bytes = the two shorter
  strings). Checked for **all four variants** the build produces
  (`-fap`, `-fap-install`, `-fap-netroot`, `-fap-lptest`): each decompiled diff is
  exactly 2 hunks containing nothing but those two status lines, so whichever
  variant gets booted carries the same change. Copies:
  `/tmp/opencode/dtb-base`, `/tmp/opencode/dtb-s2a`, `/tmp/opencode/dtb-s2a2`
  (rebuilt from the committed file, byte-identical behaviour). It has **not been
  booted**: that needs the owner (fastboot cable), see §10 item 5.
- Still true for `main`: **no functional DT, config, kernel or image change, and
  no flash.** S1 is a described step; S2a is a built artifact on a branch.
- Research caches used (temporary, do not rely on them surviving):
  `/tmp/opencode/lk` (v6.18 sparse tree), `/tmp/opencode/w74/*` (driver +
  Kconfig + Makefile copies from the phone's pinned tree),
  `/tmp/opencode/waffle-board.dts` (board DT, research copy only — licensing
  note in `devices/oneplus-waffle/dts/README.md`). Anything needed long-term is
  quoted in this file with `file:line`.

Build environment notes from bootstrapping the DTB build (2026-11-23), because
each one cost a failed run:

- `fap-waffle-build.sh dtb` builds fine on this **x86_64** workstation — a DTB
  needs no cross-compiler — but `images` (and therefore `try-kernel.sh`, which
  wants `ramboot/waffle-uniloader-v4-install.img` **and**
  `parts/modules-<kver>.tar.gz`) does **not**: the Containerfile installs Fedora's
  native gcc and no `gcc-aarch64-linux-gnu`, so the kernel/modules step has to
  run on an aarch64 host (`atl-mini-vm`), and its OUT folder then has to reach
  the machine holding the fastboot cable.
- The podman mounts in `fap-waffle-build.sh` (the outer run, around its
  `exec podman run … -v "$REPO:/repo:ro" -v "$OUT:/out"`) used to carry no SELinux
  label, so on a host with SELinux **Enforcing** the inner run dies with
  `bash /repo/devices/oneplus-waffle/build-env/fap-waffle-build.sh: Permission
  denied` after building the image successfully. Interim workaround, no repo
  change: run the inner command by hand with `-v "$REPO:/repo:ro,z" …`.
  **Trap, learned the hard way twice:** the SELinux option goes after a *second*
  colon — `-v "$OUT:/out,z"` is parsed as "mount `$OUT` at the directory literally
  named `/out,z`" (verified: `mount` shows `tmpfs on /out,z`, and in a container
  `touch /out/x` then fails with `No such file or directory`), so the build
  succeeds and `cmd_images` ends with `cp: target '/out/': No such file or
  directory`. Write `-v "$OUT:/out:z"`; the comma form is only right when the
  mount already has an option (`-v "$REPO:/repo:ro,z"`).
  **Fixed in the script (2026-12-01):** it now adds `:z`/`:ro,z` to every
  host-side mount when `getenforce` says Enforcing or Permissive, and leaves the
  argv alone elsewhere (macOS podman machine, SELinux off). Measured on an
  Enforcing host with the stock Fedora image: without the label option a bind of
  `$HOME` gives `Permission denied` on read and write, `--security-opt
  label=disable` removes that (so it is SELinux, not Unix permissions), `:z` fixes
  both, and the host can still read the build output afterwards (that is why it
  is `:z`, shared, and not `:Z`, private).
- The build volume `waffle-build` bootstraps only with network access (the
  pinned vendor tree is fetched into it), so `FAP_OFFLINE=0` is needed for the
  first run on every host; it is per-host state, so the aarch64 host needs its
  own first-online run too.
- DTB evidence copies: `/tmp/opencode/dtb-base/` and `/tmp/opencode/dtb-s2a/`
  (built `.dtb` plus `dtc -I dtb -O dts` output for baseline and S2a).

### The RAM-boot images for S2a exist (2026-11-23), and were checked end-to-end

`atl-mini-vm` (aarch64, 8 vCPU, 11 GB) was bootstrapped for the real thing: the
repo was rsynced there (no `.git`; source marker `~/Develop/fap-build-source.txt`
= branch `oneplus12-typec-s2a` @ `461dd0b`), `helpers kernel dtb initramfs
images` ran in `localhost/fap-waffle-build`, and the OUT folder came back to this
workstation at `~/Develop/fap-build/waffle` (384 MB, `shasum -a 256 -c
SHA256SUMS` clean on both ends). Contents that matter:

- `ramboot/waffle-uniloader-v4-install.img` (what `try-kernel.sh` RAM-boots),
  plus the `-lptest`, `-netroot` and plain variants;
- `parts/modules-7.4.0-rc3-fap-waffle+.tar.gz` (the candidate's module tree),
  `parts/Image`, `parts/initramfs.cpio.gz`, `parts/kernel.config`, the four
  `.dtb`s and uniLoader `.bin`s;
- `BUILDINFO` (OUT root) records kernel `waffle-voice 9359fc74… + 7 patches`,
  built on aarch64 2026-11-23 08:03 UTC.

Then the check that matters before a phone is touched: these v4 images carry no
separate DTB section, so the DTB lives **inside** the uniLoader payload. Extracted
it from `waffle-uniloader-v4-install.img` (`unpack_bootimg`, then the
`d0 0d fe ed` magic at offset `0x21cf000`, totalsize 151 497) and it is
**byte-identical** to `parts/sm8650-oneplus-waffle-fap-install.dtb`
(`5ef8e22f…`). Decompiled: `i2c@a8c000` and `i2c@a98000` both end with
`status = "okay"` with their single children `typec-mux@e`
(`qcom,wcd9395-usbss`) and `typec-mux@1c` (`onnn,nb7vpq904m`) intact, `dr_mode =
"peripheral"` unchanged, no `usb-role-switch`. So the image that would be
RAM-booted demonstrably contains S2a and nothing else — evidence in
`/tmp/opencode/preflight/` (`img.dtb`, `img.dts`).

`devices/oneplus-waffle/typec-check.sh` is the read-only post-boot comparison
(it is what produced the "before" snapshot: no `i2c-3`/`i2c-6` adapters, no
`3-000e`/`6-001c` devices, `/sys/class/typec` empty,
`devices_deferred = pmic_glink.altmode.0 aux_bridge.aux_bridge.0`,
`PPM init failed, stop trying`). It reads only sysfs/debugfs/journal, writes
nothing, and most of it works as the unprivileged `phone` user.

## 10. Where the diagnosis stands, in four lines

1. **Proven on the device**: the altmode deferral is our own DT — `&i2c3`
   (`i2c@a8c000`) and `&i2c6` (`i2c@a98000`) are `status = "disabled"` while the
   `typec-mux@e` / `typec-mux@1c` nodes under them have no `status` of their own
   and stay graph-connected, so the provider can never register and
   `pmic_glink_altmode` defers forever. Fix = S2a, two lines, no power-role
   change, and those two buses contain nothing else (§3.1).
2. **Proven not to be the cause**: the USB role switch (deleted from the live
   DT), the missing muxes (`ucsi.c` never looks at muxes), a stale DTB (the live
   tree carries our trim), the QMP PHY (bound, `qcom-qmp-combo-phy`), and our
   own glink patch 0011 (it gates channel *open*, and open plainly succeeded —
   telemetry plus both aux devices exist; §8 item 5).
3. **Narrowed by code, not guessed**: `PPM init failed, stop trying` can only
   follow `-EPROBE_DEFER` or `-EAGAIN` (`ucsi.c:2274-2287`), and the
   `-EPROBE_DEFER` producer is switched off by our own DT (§4.2) ⇒ it is
   **`-EAGAIN`**: the ADSP's PPM reported 0 connectors, or rejected a standard
   command, for the whole 1 s retry window. What `dyndbg` still has to tell us
   is which of those two it is (§5 S0-rem b). That decides whether S2b closes
   UCSI or whether we also need the upstream-aligned retry-window change (§7,
   last row).
4. **Untouched on purpose**: everything charge-related. The ADSP owns charging;
   no step in this plan writes a charge parameter, and S2a cannot change VBUS
   behaviour at all.
5. **Blocked on the owner, not on knowledge**: S2a is committed on the branch
   `oneplus12-typec-s2a`, compile-verified (two `status` properties, §9) **and**
   now built into RAM-boot images that were checked end-to-end (§9) — but never
   booted. S2a and later need the phone in fastboot (one USB-C cable) and a
   decision about how the new DTB gets booted — RAM boot through `try-kernel.sh`
   (recommended for S1-S3: no partition written, reboot is the rollback) or a
   `boot_b` flash (previous image kept). The last measurement, `dyndbg` in
   bootargs (§5 S0-rem b), needs one such boot by itself. Hardware for the
   verification pass: a 5 V PD brick, a USB-C cable to a PC, for S4 a USB3 stick.
6. **Two concrete blockers measured on 2026-11-23**, so the next person does not
   rediscover them:
   - *No root on the phone.* `Host atl-oneplus12` logs in as `phone` (uid 1000);
     `sudo -n` says "a password is required", `root@waffle.local` refuses the key,
     and `systemctl reboot --reboot-argument=bootloader` fails with
     `Failed to write reboot parameter file: Permission denied`. Nothing
     happened: the phone did **not** reboot (uptime kept running) and no fastboot
     device appeared. `try-kernel.sh` cannot run at all in that state — it
     `scp`s the guard and the module tar to `root@$FAP_PHONE` first. Either give
     this key root ssh (or sudo) on the phone, or enter the bootloader with the
     keys by hand while `fastboot devices` is watched.
   - *The USB link to this workstation is unreliable.* The phone's gadget
     (`ncm.usb0` + `acm.usb0`, `UDC = a600000.usb`, `state = default`) did
     enumerate — twice, as `Manufacturer: fedora-atomic-phone`, `Product: ramboot
     debug shell`, bus 3 port 1 = onboard xhci `0000:c5:00.0` — and then failed
     repeatedly with `Device not responding to setup address` /
     `device not accepting address N, error -71`, leaving no netdev on the host
     and `max_speed` empty. Before blaming the phone: change the cable and try a
     different port, not the Thunderbolt dock (that is also what
     `try-kernel.sh` warns about: "use the USB 2.0 cable").
   - Not a risk, for the record: the phone sat on its own battery at 24-25 %
     charging from that PC port the whole time, and nothing was ever written to
     any partition.
