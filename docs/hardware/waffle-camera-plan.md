<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
# OnePlus 12 (waffle, SM8650): camera bring-up plan (stage 1 = front IMX615)

Status: **flashed and measured on hardware (2026-12-02, installed build `#3`,
snapshot `9642a60f…`, boot_id `d7683ad2-a7cb-40b7-a88f-1bb68fe6873b`).**
The `&camss { status = "okay"; }` DT fix works — `/dev/media0` is live and the
full CAMSS graph registers. Two precisely-scoped blockers remain (§4): a
cold-boot `imx615` probe `-5`, and no CSI-2 packets at stream-on. Nothing here
is guesswork-first: every kernel/DT statement is a `file:line` read of the
pinned tree or a raw journal/probe capture under
`devices/oneplus-waffle/evidence/`.

Goal of stage 1: front camera (Sony IMX615, D-PHY, `csiphy4`, SoC bus `i2c9`)
reaching a first recorded frame, then `v4l2-ctl --list-formats-ext` and later
libcamera. Rear sensors (`imx581`, `lyt808`, `ov64b`), CCI buses and C-PHY
stay off (D3 layering; `dts/sm8650-oneplus-waffle-fap-cameras.dtsi`).

## 0. Rules that bind this work

- Phone-repo safety rules: agents never `flash`/`erase`/`set-active`/`reboot`
  and never write partitions. Fastboot entry and every `fastboot flash
  boot_b`/`fap_root` stay the owner's hands.
- **Module iteration needs no flash.** `boot_b` stays frozen; the loop is
  rebuild `imx615.ko` in the build container → `scp` to `/home/phone/` →
  `sudo install -m 644 …/kernel/drivers/media/i2c/imx615.ko` + `sudo depmod`
  (owner-approved file-level route, 2026-12-02) → `unbind`/`bind` on the
  running kernel → measure. Only DTB/bootargs changes need a gated rebuild
  (rule 4 hunk diff), rule-6 snapshot and the owner's flash.
- Evidence rules 1–6 still apply: gate `.ko`/`modules.builtin` (`fd87ccfa…`,
  539 lines) before install; re-capture after; never key I2C on bus number
  (`i2c-3` here = `soc@0/geniqup@8c0000/i2c@884000`, resolve by DT node);
  rule-4 DTB hunk diff between adjacent builds; rule-5 clean rebuild after a
  merge; rule-6 dated snapshot before any flash.
- No fake fixes: delays/retries must mirror the vendor driver or the Sony
  datasheet, never invented catch-alls.

## 1. Trees and sources used (so this is re-checkable)

| Source | What | Where |
|---|---|---|
| The phone's kernel | DaDDevil/linux `waffle` @ `9359fc748607247425fe0e8f0e4592fcbd3a72a4` (Makefile `7.4.0-rc3`), pinned at `build-env/fap-waffle-build.sh:93`, plus our patches in `kernels/qcom-sm8650/patches/series` | build volume `linux-waffle/` on `atl-mini-vm` |
| Sensor driver | `drivers/media/i2c/imx615.c` (1442 lines): `IMX615_REG_ID 0x0016` (`:34`), `imx615_read_reg` (`:586`, 2-msg `i2c_transfer`, `ret < 0 ? ret : -EIO`), `imx615_power_on` (regulators → reset assert → `inclk` → `usleep_range(2000,3000)` → release → `usleep_range(12000,15000)`), `set_pad_format` (`:1152`) | same volume |
| CAMSS driver | `drivers/media/platform/qcom/camss/`: `camss.c` CSIPHY4 resources (`:2012-2018`, supplies `vdda-phy`/`vdda-pll`; CSIPHY3/5 use `vdd-csiphy35-*` `:3376`), `camss-video.c` `-EPIPE` at `:98` (no remote subdev) and `:232` (format mismatch), `video_start_streaming` `:252-264` | same volume |
| v4l2 core | `drivers/media/v4l2-core/v4l2-subdev.c`: `v4l2_subdev_link_validate_default` `-EPIPE` `:1377`, frame-desc aggregation `:2678/:2693` | same volume |
| Pinctrl | `drivers/pinctrl/qcom/pinctrl-sm8650.c`: `[104] = PINGROUP(104, cam_aon_mclk4, …)` `:1579`, `[7] = PINGROUP(7, qup2_se1, …)` `:1482` | same volume |
| Our DT | `devices/oneplus-waffle/dts/sm8650-oneplus-waffle-fap-cameras.dtsi` (`&camss okay`, `&i2c9`, `eeprom@54 read-only`), compiled into the install DTB `9a468e80…` | repo |
| Decoded flashed DTB | `dtc -I dtb -O dts` of the snapshot install DTB | `/tmp/opencode/cam.dts` (regenerate from `~/Develop/fap-build/snapshots/20261202-cam/`) |
| **Vendor downstream (corrected 2026-12-02; reference found 2026-12-11)** | `OnePlus-12-Development/android_kernel_oneplus_sm8650@lineage-23.2` does **not** carry `drivers/media/i2c/imx615.c` (API listing, 163 entries, pinned at `evidence/probes/20261202-github-onedev-lineage232-i2c-listing.json`). The driver's own comment (`imx615.c:540-547`) cites the real reference: `imx615_mipi_raw/imx615mipiraw_Sensor.c: normal_video_setting` — **found** at `mt6893-development/android_kernel_oplus_mt6893@lineage-23.2` `drivers/misc/mediatek/imgsensor/src/common/v1_1/imx615_mipi_raw/imx615mipiraw_Sensor.c` (3415 lines, Nord 2 community tree; the `OnePlusOSS@oneplus/MT6893_R_11.0` path itself still 404s, §7). `android_device_oneplus_waffle` (`extract-files.py`: `com.qti.sensor.lyt808` + ArcSoft libs) | GitHub, read-only; local copy `/tmp/opencode/imx615-mtk.c` (2026-12-11) |
| Built source (pinned) | `drivers/media/i2c/imx615.c` @ `9359fc748`: 33,591 B, sha256 `bc950b1b89131534e0f379a461a966436ff595ce0afb79f40a9b1d8933320977` | `evidence/sources/imx615-DaDDevil-linux-waffle-9359fc748.c` |
| Evidence | `evidence/20261202-camera-baseline-installed.txt` (§5 before, §7 gate/handoff, §8 after flash), `evidence/probes/20261202-camera-check-{before,kernel3}.out`, `20261202-typec-check-kernel3.out`, `20261202-imx615-bind-and-stream-attempt.out` | repo |

## 2. How the graph is wired (measured, entity numbers from `media-ctl -p`)

```
imx615 3-0010 (entity 432, /dev/v4l-subdev28)
  pad0 SOURCE fmt SRGGB10_1X10/3264x2448 crop.bounds (0,0)/6560x4928
       crop (16,16)/6528x4896
   -> msm_csiphy4:0  [ENABLED,IMMUTABLE]          (entity 13)
   -> (mutable) msm_csid4:0                       (entity 43)
   -> (mutable) msm_vfe0_rdi0:0                   (entity 49)
   -> msm_vfe0_video0:0 [ENABLED,IMMUTABLE]       (entity 52) = /dev/video0
```

- The csiphy→csid→vfe_rdi crossbar is a **full matrix** and every such link
  starts **disabled**; userspace must enable the chosen path. Two measured
  rules (`probes/20261211-s2c1-rear-lyt808-stream.out`, try1/try2): each
  `vfeN_rdiM` sink pad holds **one enabled link at a time** (second attempt
  → `EBUSY`), and csid output pads are **indexed by rdi number** –
  `csidN:(M+1) -> vfeN_rdiM:0` (`csid1:1->rdi1` → `EINVAL`; front path is
  `csid4:1->rdi0`).
- Video-node mapping (`/sys/class/video4linux/videoN/name`): `video0..3` =
  `vfe0_rdi0..2`+…, `video5..7` = `vfe1`, `video8..10` = `vfe2`,
  `video11..14` = `vfe3`, `video15..18` = `vfe4`; Iris VPU is
  `video1`/`video4` (it moved when CAMSS registered).
- Sensor DT (decoded `cam.dts:2078-2100`): `reg = <0x10>`; `clocks`
  `0x58:0x68` with `assigned-clock-rates = <0x16e3600>` (23,999,488 ≈ 24 MHz);
  `reset-gpios = <&pinctrl@f100000 7 ACTIVE_LOW>`; `pinctrl-0 =
  cam4-default-state` (`pins gpio104`, `function cam_aon_mclk4` — confirmed
  against `pinctrl-sm8650.c:1579`, so debugfs `func1` is right);
  `avdd/dvdd/dovdd = vreg_l4n_2p8 / vreg_l2n_1p056 / vreg_l3n_1p8` (PM8010
  `regulators-7`, `qcom,pmic-id "n"`, fed by always-on `vreg_s6c_1p8` +
  `vreg_s1c_1p2`/`bob*`); `data-lanes = <0 1 2 3>`;
  `link-frequencies = <0x1b1ebfc0>` (≈454 Mbps); `rotation = 90`.
  `eeprom@54` (`at24`, `read-only`) binds on the same bus.

## 3. Measured state on installed `#3` (2026-12-02)

Confirmed good:

- `/dev/media0` exists; `Qualcomm Camera Subsystem (platform:acb6000.isp)`
  with `/dev/video0,2,3,5..18`; graph lists `msm_csiphy0..4`, `msm_csid0/1`,
  `msm_vfe0..4_rdi0..3` (`probes/20261202-camera-check-kernel3.out`).
- `imx615.ko b3fe1e67…` installed on the root: `.ko` count 5230→5231,
  `modules.builtin` unchanged `fd87ccfa…`/2026-11-21, `modules.dep`
  regenerated, `modprobe --dry-run` resolves (§7).
- **Warm re-bind identifies the sensor** (`probes/20261202-imx615-bind-and-stream-attempt.out`):
  `imx615 3-0010: Sony IMX615 sensor identified successfully (id 0x0615,
  fab 0xb4)`; entity 432 appears with the `[ENABLED,IMMUTABLE]` link.
- Userspace pipeline recipe (all four steps proven necessary):
  1. enable mutable links: `media-ctl -l '"msm_csiphy4":1->"msm_csid4":0[1]'`,
     `'"msm_csid4":1->"msm_vfe0_rdi0":0[1]'`;
  2. propagate pad formats or link validation fails
     (`v4l2_subdev_link_validate_default`: `width does not match (source 3264,
     sink 1920)`, `media bus code (0x300f SRGGB10_1X10, 0x200f SBGGR8_1X8)`
     → `Failed to start media pipeline: -32`; only visible with
     `file drivers/media/v4l2-core/v4l2-subdev.c +p`):
     `media-ctl --set-format '"msm_csiphy4":0 [SRGGB10_1X10/3264x2448 field:none]'`
     (+ `csid4:0/1`, `vfe0_rdi0:0`);
  3. fourcc must be **`pRAA`** — `SRGGB10_1X10` maps to packed `pRAA` in
     `camss-video.c`, so `pgAA` is `-EPIPE` at `video_validate_stream`
     (`format is (3264x2448 pRAA/1p field:1), trying (… pgAA …)`);
  4. `v4l2-ctl -d /dev/video0 --set-fmt-video=width=3264,height=2448,pixelformat=pRAA
     --stream-mmap` — `STREAMON` then succeeds.
- USB-C unregressed on the same flash (`20261202-typec-check-kernel3.out`).

## 4. The two blockers and what is already ruled out

### 4.1 Cold-boot probe `-5`

```
[5.9] qcom-camss: supply vdd-csiphy35-0p9/1p2 not found, using dummy regulator (x2)
[6.21] at24 3-0054: 4096 byte 24c32 EEPROM, read-only     (same bus healthy)
[6.23] imx615 3-0010: failed to read sensor ID from 0x0016: -5
[6.24] probe with driver imx615 failed with error -5
```

Ruled out: wiring (every phandle decodes to real hardware, §2), the I2C bus
itself (`at24` binds 26 ms earlier), wrong address (0x10 ACKs on warm bind),
module/vermagic (`b3fe1e67…`, vermagic == `uname -r`), and DT status (warm
bind proves `okay`). It is **cold-boot timing/ordering** — the same sequence
succeeds seconds later. Leads, unproven: the driver's `usleep_range(12000,
15000)` after reset release vs Sony `t4` + real LDO ramp; supply enable order
in `regulator_bulk_enable` vs the datasheet; `camcc-sm8650 … Timed out.
Forcing sync_state()` (still fires, alongside gcc/gpucc) racing clock state.
The `vdd-csiphy35-*` dummy lines are on the **CSIPHY3/5** side
(`camss.c:3376`), not the sensor rails — cosmetic for stage 1 unless the
camera node needs them.

### 4.2 No CSI-2 packets at stream-on

With the §3 recipe, `STREAMON` succeeds and the trace shows the whole camss
side working: `CSIPHY4 enabled: settle_cnt=30 ctrl0=0x2 ctrl5=0xd5
ctrl7=0x7a`, `wm:23 image buf addr 0x…fe000000/ff000000`, ~26 **ACKed**
`geni_i2c` writes (`msg[0].len:3/4`) — yet:

```
CSID4 ISR: top=0x00000001 rx=0x00000000 buf_done=0x00000000 en_vc=0x1
CSIPHY4 status0: CLK=0x0 Ln0=0x0 Ln1=0x0 Ln2=0x0 Ln3=0x0   (all Stop, during stream)
CSIPHY4 status1: CLK=0x1 Ln0=0x0 ...                       (after off: Ln0..2=0x5 ULPS, Ln3=0x0)
```

The sensor answers I2C but never drives the lanes: `rx=0` ⇒ no packets, so
`DQBUF` never completes (0-byte file, `exit=124`). Front-runner: the
community port's stream-on **register sequence/mode row** diverges from the
Sony reference (mode_select vs the DT's `link-frequencies`/MCLK, lane-count
registers, group-hold release). Secondary: `data-lanes = <0 1 2 3>` vs the
module's physical lane count (the ULPS pattern `Ln0..2=0x5, Ln3=0` is a hint
worth testing). The camss side (settle count, write masks, VC enable) looks
correct and is de-prioritized.

## 5. The plan, staged

### C0 — Measure (done, 2026-12-02)

DT fix flashed, media0 live, cold `-5` vs warm identify split, full
userspace recipe mapped. Evidence: §3 files. No change made; this stage's
deliverable is the two narrowed blockers.

### C1 — Driver diff (read-only, no phone write) — **done 2026-12-02, premise corrected**

The planned "vendor copy in `OnePlus-12-Development`" does not exist (see §1).
Instead the exact source of the installed `.ko` was pinned (`evidence/sources/`)
and measured with `file:line` (§7 note): DT `link-frequencies 0x1b1ebfc0` =
455,000,000 matches `link_freq[]` exactly, `t4 ≥ 10 ms` is honored in
`imx615_power_on`, and the 3264x2448 mode row (HTS 3768 / VTS 3098 / RAW10 /
`0x0303=0x04`) was decoded. The cross-check against the mt6893
`normal_video_setting` file is **closed 2026-12-11** (file found, §1/§7):
the DaDDevil row's CSI-2 block is byte-identical to the vendor
`normal_video_setting` (`0x0301=0x05 0x0303=0x04 0x0305=0x04
0x0306=0x01 0x0307=0x24 0x030B=0x02 0x030D=0x06 0x030E=0x01`), and
`0x0303` = exact active lane count (vendor rows use `0x02` or `0x04`,
never `lanes−1`) — C2 run 1's negative is explained; lane semantics are
ruled out and the remaining C2 lever is the lower-rate row (item 3).

### C2 — Module-only A/B loop (no flash)

Rebuild → handoff copy → `sudo install` + `depmod` → `unbind` → `rmmod` →
`modprobe` (**2026-12-11 correction: `unbind`/`bind` alone re-probes the OLD
in-memory module — `lsmod` refcount 1 blocks `rmmod` until unbound, so the new
`.ko` on disk never reaches memory; runs 1-2 kernel-code variables were tested
against the stale module**) → `media-ctl` setup (§3, on the *camss* `videoN`
resolved by device name — this boot had `video0` = Iris, camss at `video2`) →
stream. One variable per A/B, both sides on the same
boot, every result pinned (negatives too), mirroring the USB-C matrix:

1. corrected stream-on register sequence from the C1 diff (blocker 4.2);
2. longer post-reset delay / datasheet `t4` (blocker 4.1, cold boot needs an
   owner reboot to test each variant);
3. mode row / lower `link-frequencies` — **concrete candidate pinned
   2026-12-11**: the vendor's own 4-lane `capture_setting` row
   (`0x0306=0x00 0x0307=0xF1 0x030B=0x02 0x030D=0x0D 0x030E=0x02`, frame
   length `0x0340/41=0x09FE`) vs the current `normal_video_setting` row
   (`0x0306=0x01 0x0307=0x24` = OPF 292, link 455 MHz). A slower OPF
   changes the real CSI-2 rate, so the patch must also recompute
   `link_freq[]` (`imx615.c:129`) *and* the DT `link-frequencies` cell
   (`0x1b1ebfc0`) together — CSIPHY settle and CSID timing derive from it.
   Alternative lowest-rate probe: the 2-lane `preview_setting` row
   (`0x0303=0x02 0x0307=0xF9`) with a `data-lanes = <1 2>` endpoint;
4. 3-lane `data-lanes` variant if the vendor DT says so (note: vendor rows
   only ever use 2 or 4 — see C1 close).

Gate each rebuilt tree with rule 2 (`modules.builtin fd87ccfa…` 539, 0-delta
vs the installed root, only `imx615.ko` differing in the handoff).

Hand-written `.patch` files (the A/B style used since 0025): the `@@ -L,N`
old-line count is easy to miscount, and `fap-waffle-build.sh`'s `apply_patches`
only fails at build time. Verify every new patch against the tree it applies
to — `scp` it to mini-vm and `patch -p1 --dry-run` inside
`.../volumes/waffle-build/_data/linux-waffle` (the post-previous-patch state)
before starting `kernel --full` (caught twice on 0029/0030).

### C3 — DTB/bootargs changes (needs rule-4 gate + rule-6 snapshot + owner flash)

Only if C1/C2 point at the DT: bootargs `imx615.dyndbg=+p i2c_qcom.dyndbg=+p`
to trace the **cold** first probe (the geni traces so far are warm-only),
`data-lanes` correction, or the CSIPHY4 supply pair `vdd-csiphy24-0p9` /
`vdd-csiphy24-1p2` on the camss node (per `camss.c:3390-3395` in the pinned
tree; `35` is the CSIPHY3/5 pair).
Same one-hunk-diff gate as the `&camss` fix.

### C4 — First frame declared

Criteria, in order: `CSID4 ISR buf_done>0`; `--stream-to` file non-zero bytes
at `3264x2448 pRAA`; `--stream-count=3` with 3 distinct buffers;
`v4l2-ctl --list-formats-ext` recorded. Then stage 2 begins.

### C5 — libcamera, Kamoso and tuning

**Kamoso is installed on the root (owner, 2026-12-11)** — it is the first GUI
acceptance step after C4: Kamoso opening a live IMX615 preview proves the
full libcamera → `v4l2-ctl`-equivalent pipeline (sensor → CSIPHY4 → CSID4 →
VFE RDI → `/dev/video0` → libcamera IPA → Wayland) without any ATL code in
the loop. **Target app decision (owner, 2026-12-11): Fossify Camera is cut
from the camera loop entirely; the ATL goal after Kamoso is Open Camera
(`net.sourceforge.opencamera`, GPLv3, on F-Droid).** Open Camera exercises
the Camera2 API far more deeply (manual exposure/sensor, zoom, multiple
camera selection, video) and needs no fork — it runs under ATL unmodified,
which is exactly what the harness is for; it also becomes a rich future
corpus target. The rest of the Fossify suite (Messages/Music/Gallery) stays
in the atl-harness corpus untouched. `cam` (from `libcamera-tools`; 0.7.2 ships
no `qcam` - superseded upstream by Qrca) remains the low-level
libcamera probe if Kamoso fails where `v4l2-ctl` succeeds. Known prior art: even on
old OnePlus devices libcamera detects sensors but lacks **calibrated tuning
files** (`docs/hardware/n100-cameras.md`, fajita port) — an untuned sensor
still streams (default/software IPA), but expect uncorrected exposure/white-
balance until a tuning file exists; budget for that gap before
Open-Camera-under-ATL is declared working.

### C6 — Rear periphery & image quality (opened 2026-12-12, from the live vendor DT dump)

C5 declared the rear `ov64b` streaming path PASS; the run-41 follow-up
dump of the live vendor devicetree (`evidence/dt/
20261212-vendor-dt-slotA.tar.gz`, sha `40c40614`, analysis in
`evidence/dt/20261212-vendor-dt-rear-features.md`) shows the vendor
drives a much richer rear stack than our graph. These are the
grounded, per-parameter roadmap items — each is a separate
stage-sized task, none started:

1. **Autofocus VCMs** — `qcom,actuator0/1/2` on `cci0@ac15000`/
   `cci1@ac16000` (phandle-resolved `eeprom-src`/`actuator-src`
   rows, decompiled lines :570/:676/:390), rails `cam_vio` 1.8 V
   + `cam_vaf` 2.8–3.0 V (`rgltr-min/max = <0x1b7740 0x2dc6c0>`).
   Our media graph has no actuator subdev → the rear is
   fixed-focus; a mainline `dw9714`/`dw9763`-class driver bind +
   `V4L2_CID_FOCUS_ABSOLUTE` control is the AF gap.
2. **Factory EEPROM calibration** — `qcom,eeprom0/1/2` per module
   (:540/:632/:362) hold lens-shading/AWB/white-level blobs the
   vendor HAL loads at probe. We bind `eeprom@54` to `at24` but
   consume nothing → the color/shading-accuracy delta flagged in
   C5's tuning-file note; nvmem-cell plumbing + libcamera
   `sensor-scalar`-style calibration import is the quality gap.
3. **LED flash/torch** — `qcom,camera-flash1/2/3`
   (`flash-source = <0x5f6 0x5f7>`, `torch-source = <0x5fa
   0x5fb>`, `switch-source = <0x600>`; sensors ref them via
   `led-flash-src`). No flash subdev → no torch/strobe/HDR-flash
   behavior. The LED-class devices sit behind phandles outside the
   archived subtrees — a second read-only `adb` dump of
   `soc/regulators` + `soc/i2c@*` LED nodes (while slot `a` is
   booted) resolves their I2C addresses first.
4. **Orientation metadata** — `sensor-position-yaw = <0xb4>`
   (180°), `roll = <0x5a>` (90°), `pitch = <0x00>` on ALL four
   modules: the vendor's authoritative per-module mounting angles;
   our stack hardcodes rotation. Transcribe as DT properties and
   feed the libcamera/EXIF orientation path.
5. **Exact rail loads** — `rgltr-load-current` per rail (main
   module: `cam_vana` 0x493e0=300 mA, `cam_vdig` 0x124f80=1.2 A,
   `cam_vio` 0x927c0=600 mA; actuator `cam_vaf` 300 mA) at
   min==max fixed volts — mirror in our regulator constraints for
   brown-out-free simultaneous ramps.
6. **Three rear modules, not one** — the map: `cam-sensor0`
   (main → CSIPHY1), `cam-sensor1` (ultrawide → CSIPHY2),
   `cam-sensor2` (tele → CSIPHY0, `cci1`); we bring up exactly
   one. Each additional module is one more DT endpoint +
   mainline-probed sensor driver (`ov64b` family/`imx` tele) on an
   existing CCI bus — mostly transcription, no new crossbar
   unknowns (CSID routing for CSIPHY0/1/2 is the same full-CSID
   family the PASSing rear already uses).

Ordering note: items 1–2 (AF + calibration) move the needle on
"how the rear *looks and behaves*" the most and are the natural
follow-ups once Open-Camera-under-ATL exercises the C5 path;
item 3's follow-up dump is cheap whenever slot `a` is next
booted.

## 6. How other projects stand (external prior art, searched 2026-12-02, updated 2026-12-11)

| Project | Device/SoC | Camera state | Relevance |
|---|---|---|---|
| **mainline `qcom,sm8650-camss`** | SM8650 (QRD EVB) | **merged for 6.19** (`[GIT PULL for v6.19] media updates` adds `qcom,sm8650-camss.yaml`; released 2026-02-08) — Zapolskiy v3, 4/4 Reviewed-by, Tested-by Neil Armstrong with an SM5JN1 sensor; RDI-only | the only externally validated SM8650 streaming config; our pinned tree predates/parallels it and matches its CSIPHY supply naming |
| postmarketOS wiki **OnePlus 15** (`oneplus-infiniti`, SM8850) | 8 Elite | "probes successfully through Qualcomm CAMSS, **but image streaming is not working**" | **identical blocker to §4.2 on a newer chip** — nobody has published the fix |
| **mainline SM8150 CAMSS series** (`[PATCH 0/8]`, 2026-11, patchew `20261109-sm8150-camera-v1`) | SM8150 (LG G8x) | in review; documents "with `camnoc_axi` at its 19.2 MHz boot rate the VFE gets a start of frame and one reg update but never a buffer done" | same *symptom family* as our `CSID rx=0`/no `buf_done`; the **clock-rate cause does not apply to us** — the pinned `csid_res_sm8650`/`vfe_res_sm8650` already set `csid=400 MHz`, `camnoc_axi=300–400 MHz`, `vfe=466–785 MHz` (`camss.c:3426-3640`) and vote `icc` (`:3642-3653`) |
| **mainline C-PHY series** (`20260617-qcom-cphy-v9`) | Gen2 CSIPHY (SDM845…) | v9 in review upstream, **but the pinned waffle tree already carries the equivalent**: `camss.c:4703-4717` parses `V4L2_MBUS_CSI2_CPHY` (special-cased for `CAMSS_8650`, 3 trios) and `camss-csiphy-3ph-1-0.c` has `lane_regs_sm8650_cphy` + 1200/1500/2500 Mb/s tables (`settle 0x35/0x2e/0x22`) | the stage-2 rear-camera C-PHY dependency is **already satisfied in our kernel** — only DT enablement (D3) is missing |
| `RubyLegend/opd2403-postmarketos` | OnePlus Pad 2, SM8650 | "🟥 Not Started — CamSS, requires libcamera" | same SoC family, nobody has a frame |
| `XpowerYT/waffle-linux-lab` | **OnePlus 12 `waffle`** | Phase 16: first native boot not yet attempted (6.1.177 vendor build) | far behind; watch for boot-chain notes |
| `OnePlus-12-Development/*` | OnePlus 12 downstream | vendor driver + `lyt808` ArcSoft blob list | C1 source; shows the closed tuning stack |
| `aman-dobriyal/waffle-camera` (owner-shared 2026-12-02) | OnePlus 12 `waffle`, **Android** (crDroid 14+) | Phase 0 alpha: CameraX preview + JPEG + lens flip on the **Camera2 HAL**, no kernel/CAMSS code | Android-side only (HAL above the closed QC stack); its sensor table confirms front IMX615 32 MP — not our wall, but a cross-check of sensor identity |
| `zakusworo/oneplus-fajita-postmarketos` | older OnePlus | libcamera detects, **no tuning file** | the far-end gap for C5 |

Conclusion: no public OnePlus 12 (or SM8650-family) camera frame exists yet;
our §3 recipe and §4 split are likely the first written-down map on this
SoC, which is exactly why every negative result gets pinned. The mainline
6.19 QRD `Tested-by` remains the closest known-good SM8650 config to
diff our DT against (endpoint lane positions, link-frequency value).

## 7. Notes log (dated; append anything important along the way)

- **2026-12-02** — `&camss` fix confirmed on `#3`: `/dev/media0`, full graph;
  USB-C unregressed. Cold `-5` vs warm `id 0x0615` split; all DT phandles
  decoded (`gpio104 func1 = cam_aon_mclk4` per `pinctrl-sm8650.c:1579`;
  PM8010 `id "n"` rails real). Streaming recipe mapped: mutable links must be
  enabled; pad formats must be propagated (default `UYVY8_1X16/1920x1080`
  fails validation → `-EPIPE`); fourcc is `pRAA`, not `pgAA`
  (`camss-video.c:232`). `STREAMON` succeeds but `CSID rx=0` /
  `CSIPHY4 Ln0..3=0` → §4.2 is the stage-1 gate. `root` ssh still refused
  (`pam_faillock` suspected; `faillock --user root --reset` would clear it);
  the temporary password authenticates `sudo` for `phone`, which is what made
  the module install and dyndbg possible.
- **2026-12-02 C1** — Driver diff, premise corrected. `OnePlus-12-Development/
  android_kernel_oneplus_sm8650@lineage-23.2` has **no** `drivers/media/i2c/
  imx615.c` (GitHub contents API, 163 entries, pinned at `evidence/probes/
  20261202-github-onedev-lineage232-i2c-listing.json`); probed
  `vendor/media/immx/imx615/`, `OnePlusOSS/...sm8650` modules-repo and
  `mt6893` MTK/QC layouts — all 404. The source that actually built the
  installed `.ko` is now pinned: `evidence/sources/imx615-DaDDevil-linux-
  waffle-9359fc748.c` (33,591 B, sha256 `bc950b1b…`, volume tree
  `9359fc748`, git-clean for that path). Measured with `file:line`:
  DT `link-frequencies 0x1b1ebfc0` = **455,000,000** == `IMX615_LINK_FREQ`
  (`imx615.c:70`, `link_freq[] :129`, bus check `:1132`) — no DT↔driver rate
  mismatch. `imx615_power_on :1165`: `regulator_bulk_enable` → reset assert
  `:1179` → `clk_prepare_enable` → `usleep_range(2000,3000)` (t0≥0.5 µs,
  `:1188`) → release `:1191` → `usleep_range(12000,15000)` (t4≥10 ms, `:1194`)
  — the code honors Sony minima, so cold `-5` (§4.1) is not a short `t4` in
  the driver. `start_streaming :908`: 238 "OnePlus 12 downstream" tuning regs
  `imx615_init_regs :139` → fab2 extras `:381` (`0x574b=0x01 0x5765=0x33`,
  taken because boot read `fab 0xb4` = `IMX615_FAB_ID_2 :45`) →
  `mode_3264x2448_regs :398` → controls → `0x0100=01` → `usleep_range(10000,
  12000) :950`; stop writes `0x0100=00 :955`. Mode row `:398-472`: HTS
  `0x0342/43=0x0eb8` (3768), VTS `0x0340/41=0x0c1a` (3098), output
  `0x040c/0d=0x0cc0` (3264) `0x040e/0f=0x0990` (2448), full-array crop
  `0x0348-0x034b` (6559×4927, 2×2 binning `0x0900=0x01 0x0901=0x22`),
  CSI-2 `0x0301=0x05 0x0303=0x04 0x0305=0x04`, pclk 350.4 MHz; the row
  self-cites `mt6893 imx615mipiraw_Sensor.c normal_video_setting`
  (`:540-547`, 24 MHz XCLK, 4 lanes, ~30 fps) — the cross-check against that
  file stays **open** (probed paths 404), so `0x0303` lane semantics
  (value = lanes vs lanes−1) is a C2 variable, ranked with stream-on order
  and lower-rate rows in §5 C2.
- **2026-12-02 C2 run 1** — `0x0303 = 0x04 → 0x03` (data lanes − 1): **negative**.
  Patch `kernels/qcom-sm8650/patches/0020-media-imx615-0x0303-data-lanes-minus-one-A-B.patch`
  added to `series` (rule-5 clean-tree flow: `apply_patches` does
  `reset --hard` + `clean -fd` every run, so in-tree volume edits get
  reverted — the A/B must live in `series`). Rebuild gated: `modules.builtin
  fd87ccfa…`/539, 5231 `.ko`, only `imx615.ko` new (`d52549949837c510a1390b
  4cff1d777af792024d546917607eb1dae0dc7631be`); installed on the root via the
  approved file-level copy + `depmod`, warm re-bind identifies (`id 0x0615,
  fab 0xb4`), links/formats set, `CSIPHY4 enabled: settle_cnt=30`, but
  `CSID4 ISR rx=0x00000000 buf_done=0x00000000`, `status0 Ln0..3=0x0`,
  0-byte `--stream-to` file (`evidence/probes/20261202-c2a1-0x0303-0x03-stream.out`).
  `status1` after off read `Ln0=0x5 Ln1=0x0 Ln2=0x1 Ln3=0x5` — the *same* line
  already varies across baseline attempts (`Ln0..3=5` at 16:27, all `0x0` at
  16:28:08, `Ln0..2=5 Ln3=0` at 16:28:34, `20261202-imx615-bind-and-stream-
  attempt.out:1135/:1486/:1837`), so it carries no signal. Lane-count
  semantics ruled out for 4.2; next per §5 C2 item 2: longer post-reset/
  stream-on delay.
- **2026-12-02 C2 run 2** — `0x0100` post-streaming settle `10–12 ms →
  30–35 ms` (patch `0021`, stacked on `0020`): **negative**. Gate green
  (`modules.builtin fd87ccfa…`/539, 5231 `.ko`, new `imx615.ko 3cd13f2ef4225bcc
  a32347750debd0bd382d936021d7a37ef618b263fd6bd53c`); identify ok
  (`id 0x0615, fab 0xb4`); `CSIPHY4 enabled: settle_cnt=30` and `CSID4 ISR
  top=0x1 rx=0x00000000 buf_done=0x00000000 en_vc=0x1` (unchanged ISR bit
  pattern), `status0 Ln0..3=0x0` during the window, `status1` after off
  `Ln0=0x0 Ln1..3=0x5`, 0-byte `--stream-to` file (`evidence/probes/
  20261202-c2a2-delay-stream.out`). Timing is not the 4.2 lever either.
  Next: §5 C2 item 3 — lower mode row / `link-frequencies`.
- **2026-12-11 — external research sweep + Kamoso installed (no phone writes).**
  Sources: pinned tree `9359fc748` re-read via GitHub raw (`camss.c`,
  `camss-csiphy.c`, `camss-csiphy-3ph-1-0.c`; local copies
  `/tmp/opencode/dad-*.c`), MTK Nord 2 community kernel
  `mt6893-development/android_kernel_oplus_mt6893@lineage-23.2`
  `drivers/misc/mediatek/imgsensor/src/common/v1_1/imx615_mipi_raw/
  imx615mipiraw_Sensor.c` (local `/tmp/opencode/imx615-mtk.c`), mainline
  `lkml.indiana.edu/2512.0/00273.html` (`[GIT PULL for v6.19]` — SM8650
  CAMSS **merged**), patchew `20261109-sm8150-camera-v1` (SM8150, Nov
  2026), `kernelthread.org/t/20260617-qcom-cphy-v9-…` (C-PHY v9). Findings:
  (a) **C1 cross-check closed** — `imx615.c:434-441` (`mode_3264x2448_regs`)
  matches vendor `normal_video_setting` (`imx615mipiraw_Sensor.c:1207-1215`)
  byte-for-byte on the CSI-2 block (`0x0301=05 0303=04 0305=04 0306=01
  0307=24 030B=02 030D=06 030E=01`); vendor rows use `0x0303=0x02` or
  `0x04` (exact lane count, `:1130`/`:1208`) — never `lanes−1`, so C2 run 1
  (`0x0303=0x03`) was testing a hypothesis the vendor tables disprove.
  (b) **C2 item 3 candidate pinned**: vendor 4-lane `capture_setting`
  (`:1043-1050`: `0x0306=00 0x0307=F1 0x030D=0D 0x030E=02`, VTS
  `0x0340/41=0x09FE`) — lower OPF (241 vs 292) at 4 lanes; needs
  `link_freq[]` + DT `link-frequencies` recomputed together. The vendor
  rows also set `0x030F=0xC7 0x0310=0x01`, absent from our row — include
  in the patch diff. (c) **The fork already carries the C-PHY series**:
  `camss.c:4703-4717` parses `V4L2_MBUS_CSI2_CPHY` (special-cased for
  `CAMSS_8650`, requires 3 trios), `camss-csiphy-3ph-1-0.c:1087`
  `lane_regs_sm8650_cphy` + `:1160/:1199/:1238` 1200/1500/2500 Mb/s rate
  tables + `:1394-1402` fixed settle `0x35/0x2e/0x22`, `:1434` writes
  `ctrl0=0x0e` (C-PHY) vs `0x02` (D-PHY), and `camss-csiphy.c:290-293`
  gates C-PHY `link_freq` to `1.0–1.5 GHz` or `1.8–2.5 GHz`. Stage 2's
  "unmerged C-PHY" dependency is satisfied in-tree; only the DT endpoint
  (D3) is missing. (d) **SM8150 "19.2 MHz camnoc" signature ruled out for
  us**: `camss.c:3426-3640` already sets `csid=400 MHz`,
  `camnoc_axi/cpas_fast_ahb=300–400 MHz`, `vfe0..2=466/594/675/785 MHz`,
  `vfe_lite=400/480 MHz`, with `icc_res_sm8650` votes `ahb`+`hf_mnoc`
  (`:3642-3653`) — the clock-underclock cause of the SM8150
  "start-of-frame but never buffer-done" bug does not apply to §4.2.
  (e) **`settle_cnt=30` is mainline math, not a fork deviation**:
  `camss-csiphy-3ph-1-0.c:994-1023` `ui=1e12/455e6/2=1098 ps`,
  `t_hs_prepare_max=85000+6·ui=91588 ps`, `91588/2500−6=30` (400 MHz
  timer); the `0x19` at `0x0e08` in `lane_regs_sm8650` (`:713`) is a
  placeholder overwritten via `CSIPHY_SETTLE_CNT_LOWER_BYTE`. No A/B
  needed. (f) **Kamoso installed on the root (owner)** — C5's GUI
  acceptance before ATL; libcamera is therefore already present.
  No Tavily credits used. Next: C2 run 3 = `capture_setting` clock row
  as patch `0022` (+ recomputed `link_freq[]`; DTB `link-frequencies`
  change needs the C3 flash gate).
- **2026-12-11 C2 run 3 — vendor `capture_setting` row at 334.15 MHz: NEGATIVE,
  and runs 1-2 redefined as stale-module tests.** Build: mini's Lima VM had
  been recreated (fresh disk, new host key, Ubuntu 24.04 not Fedora) —
  re-bootstrapped (`apt install podman`, repo rsync, image build, SRPM +
  waffle tree fetch), `kernel --full` gate clean: `modules.builtin`
  `fd87ccfa…`/539, 5231 `.ko` path set **identical** to the installed root,
  only `imx615.ko` changed → `d80957fe467f58852940147e22be89b8668f7595b8790e780e655bf1d1523ed9`
  (32,608 B); installed 14:21 + `depmod` (owner password from
  `~/.config/opencode/secrets/phone-pass.env`).
  **Process finding (invalidates runs 1-2 as code A/B):** the documented
  `unbind`/`bind` loop re-probes the **old in-memory module** — the module
  stays loaded after the boot-time `-5` probe (`lsmod` `imx615 … 1`),
  `rmmod` fails "in use" until unbound, and only `unbind → rmmod → modprobe`
  loads the new `.ko`. Run 3 is therefore the first genuine module-level
  A/B; run 1's `0x0303=0x03` and run 2's `+30 ms` were executed by the
  *unpatched* in-memory driver (their re-bind/media-ctl observations stand,
  the code variables stay OPEN).
  Run 3 (`probes/20261211-c2a3-capture-setting-stream.out`): reloaded module
  identifies 14:22:18; subdev control confirms the variable reached userspace
  — `link_frequency … value=0 (334150000 0x13eab970)` (was 455000000);
  §3 recipe on `/dev/video2` (this boot `video0` = **Iris**, camss =
  `video2..18` — resolve by `v4l2-ctl --list-devices`, not index; the 2026-12-02
  `video0` mapping did not survive the cold `-5` ordering); STREAMON at
  14:22:36 with **`settle_cnt=31`** — exactly the mainline math at
  334.15 MHz (`ui=1e12/334150000/2=1496 ps`, `(85000+6·1496)/2500−6=31`)
  where run 1 printed 30 at 455 MHz, so CSIPHY demonstrably consumed the
  new rate — yet `timeout 20 v4l2-ctl --stream-count=3` exited 124 with a
  0-byte file and the journal window shows **no `CSID4 ISR` line at all**
  (runs 1-2 at least printed `top=0x1 rx=0`): an even quieter negative.
  `CSIPHY4 status0 Ln0..3=0x0` during, `status1` all `0x5` after.
  **Lower link rate ruled out as the 4.2 fix direction** (at least downward).
  Next: re-run `0021`-style delay and any future driver variable through the
  corrected `unbind→rmmod→modprobe` loop; then the 2-lane
  `preview_setting` + `data-lanes=<1 2>` probe (needs the C3 flash gate for
  the DT half) and the SM8650-QRD `Tested-by` DT alignment.
- **2026-12-11 C2 run 4 — `0023` delay re-test on the corrected loop: TRUE
  NEGATIVE.** Same gated build path as run 3 (mini, `waffle-voice` `9359fc748` +
  7 baseline + `0023`, `0022` out of `series`): `modules.builtin` `fd87ccfa…`/539,
  5231 `.ko` set diff-identical, only `imx615.ko` →
  `e3d3087c1815fede256f6bc8dca5411d2e39347868c604ff6c8edf3023733f59`; installed
  13:59 + `depmod`, then the corrected `unbind → rmmod → modprobe` (identifies
  13:59:12). Variable check: control shows baseline `link_frequency (455000000
  0x1b1ebfc0)` (run 3's 334150000 gone → the new module is in memory) and
  STREAMON prints `settle_cnt=30` (the 455 MHz math) — so only the `0023` hunk
  (`usleep_range(30000,35000)` after `0x0100`, exactly the MTK
  `imx615_cmd_control` value) is live. Result: `timeout 25 --stream-count=3`
  exit 124, 0-byte file, no `CSID4 ISR` line at all (`probes/20261211-c2a4-
  delay-retest-stream.out`). Run 2's void verdict now closes as a **true
  negative**. Variables closed for 4.2: lane semantics (C1, source), lower
  334.15 MHz rate (run 3), longer post-`MODE_SELECT` delay (run 4). Remaining
  module-only ideas are thin; the 2-lane `preview_setting` + `data-lanes=<1 2>`
  probe (DT half = C3 flash gate) and the SM8650-QRD `Tested-by` DT alignment
  are the next steps, both pointing at the flash gate.
- **2026-12-11 C2 run 5 — `0024` vendor `imx615_init_setting` block
  verbatim (238 pairs) + 455 MHz: NEGATIVE, no CSID interrupt at all.**
  (An earlier same-day note claimed a 902-reg `imx615_normal_setting`
  with `rx=0x00000001`, but that patch was never on disk — mini log
  `No such file or directory`, `series` still listed `0022` — so those
  claims matched no committed build and are retracted; this entry is
  the verified re-run.) Same gated build path (mini, `waffle-voice`
  `9359fc748` + 7 baseline + `0024`): `modules.builtin` `fd87ccfa…`/539,
  5231 `.ko` set diff-identical, only `imx615.ko` →
  `2b8ca829485aaacf2b21c52bfbd9eff28f0e61d5419c562d2726f996a70eb075`
  (32,608 B); installed 14:31 + `depmod`, corrected `unbind → rmmod →
  modprobe` (identifies 14:32:37). The patch replaces only
  `imx615_init_regs` with MTK `imx615_init_setting`
  (`/tmp/opencode/imx615-mtk.c:751-997`, 238 pairs, `0x0136=0x18`;
  61 positional value diffs vs our table: register version
  `0x3C7E/F=0x02/0x09` vs `0x01/0x01`, `0x3C17=0x00`, `0x9004=0x15`,
  shifted `0xe2xx` tail…); mode tables + `link_freq[]` stay at the
  baseline 455 MHz row (control: `link_frequency (455000000
  0x1b1ebfc0)`, `settle_cnt=30 ctrl5=0xd5 ctrl7=0x7a` = baseline math).
  Result: `timeout 25 --stream-count=3` exit 124, 0-byte file
  (`probes/20261211-c2a5-vendor-normal-setting-stream.out`), **no
  `CSID4 ISR` line at all** — same quiet negative as runs 3-4;
  `CSIPHY4 status1` after off shows all `Ln=0x0` (the quietest lane
  state yet). Module-level variables now closed: lane semantics (C1),
  334.15 MHz (run 3), 30 ms delay (run 4), full vendor init (run 5).
  The remaining grounded probes (2-lane `preview_setting` row *with*
  the matching `data-lanes=<1 2>` endpoint, QRD-style DT alignment)
  are DT-side: they need the C3 flash gate.
- **2026-12-11 C3 run 1 — first flash A/B: `0025` 2-lane
  `preview_setting` + `&imx615_ep data-lanes=<1 2>` + 373.5 MHz:
  NEGATIVE — the lane-count axis is now closed end-to-end, and
  blocker 4.1 did not reproduce on this cold boot.**
  Owner flashed `snapshots/20261211-c3-2lane/fap-boot_b.img`
  `b5dcba0c…` (install DTB `438eafee…`, kernel `#5` built 14:18,
  rootfs `imx615.ko` pre-updated to `820cc756…` at 15:23 so the
  cold-boot probe would not `-EINVAL` at `imx615.c:1117` against the
  new 2-lane endpoint). Cold-boot identify succeeded with no rebind:
  `imx615 3-0010: Sony IMX615 sensor identified successfully (id
  0x0615, fab 0xb4)` at 15:24:53 — blocker 4.1's `-5` did **not**
  reproduce in this single cold-boot sample (not proof it is fixed;
  needs repeats). Live DTB cells confirm both variables landed:
  `data-lanes 00000001 00000002`, `link-frequencies 0000000016432860`
  (373500000), and the subdev control `link_frequency (373500000
  0x16432860)`. Result (`probes/20261211-c3a1-2lane-preview-stream.out`):
  §3 recipe green (`link1/2-ok`, `fmt1..4-ok`), `timeout 25
  --stream-count=3` exit 124, 0-byte file, `CSIPHY4 enabled:
  settle_cnt=31` (= 373.5 MHz math; the DTB cell + `820cc756…` hash
  disambiguate it from run 3's 31 at 334.15 MHz), and **no `CSID4
  ISR` line at all** — same quiet negative as runs 3-5. `CSIPHY4
  status1` shows `Ln0..3=0x5` on all four physical lane-status bits,
  but that is not 4-lane programming: this tree propagates the lane
  count from the *sensor* endpoint end-to-end — `camss.c:4693/:4699`
  parse `imx615_ep`, `camss.c:5208` sets `csiphy->cfg.csi2 =
  &csd->interface.csi2`, `camss-csid.c:1286-1289` sets
  `csid->phy.lane_cnt = lane_cfg->num_data` (= 2) with `lane_assign`
  from the `<1 2>` positions; the `csiphy4_ep data-lanes=<0 1 2 3>`
  cell (base dts `:1519-1521`) is not read for lane config on this
  path. So the lane-count axis is exhausted end-to-end at 2 lanes.
  Remaining grounded unknowns: lane *positions* (`<0 1>` vs `<1 2>`)
  and SM8650-QRD-style DT alignment; blocker 4.1 also needs more
  cold-boot samples (this one identified OK).
- **2026-12-11 — C3 run 2: DT-only lane positions `<0 1>` — NEGATIVE,
  lane axis fully exhausted; 4.1 clean a second time.** Owner flashed
  `snapshots/20261211-c3-2lane-01/fap-boot_b.img` `80a3f674…` (install
  DTB `1af962b9…`); single variable vs run 1 was the same endpoint's
  positions `data-lanes = <0 1>` (commit `a25d067`) — kernel `#5`
  (14:18), patch `0025` and rootfs `imx615.ko 820cc756…` unchanged
  (gate: `modules.builtin fd87ccfa…`/539, 5231 `.ko` set diff-identical
  with `LC_ALL=C sort`). Live DTB cells confirm: `data-lanes 00000000
  00000001`, `link-frequencies 0000000016432860`, `remote-endpoint
  0000005e`; subdev `link_frequency (373500000 0x16432860)`. Result
  (`probes/20261211-c3a2-01lane-preview-stream.out`): §3 recipe green,
  `timeout 25 --stream-count=3` exit 124 with a 0-byte file, `CSIPHY4
  enabled: settle_cnt=31` (rate math unchanged — `settle_cnt` depends
  only on `link_frequency`, which stayed 373500000) and **no `CSID4
  ISR` line** — same quiet negative as runs 1/3-5. With run 1's
  `<1 2>`, both halves of the lane axis (count and positions) are now
  measured at 2 lanes: neither helps. Blocker 4.1: cold-boot identify
  OK again at 15:44:08 with no rebind — second consecutive clean
  post-flash sample, `-5` still un-reproduced (keep collecting).
  Grounded DT-side unknown left: SM8650-QRD-style alignment (supply
  ramps, clock parents, interface flags).
- **2026-12-11 — SM8650-QRD `Tested-by` DT alignment CLOSED by
  inspection (no flash spent).** Grounded item by item against the
  mainline QRD config cited in sec. 6 (`sm8650-qrd.dts` @ master,
  `&camss` block :830-843 + `samsung,s5kjn1` node :849-873) and the
  `qcom,sm8650-camss` binding yaml (:160-182):
  (1) *supplies*: the binding names CSIPHY4's rails
  `vdd-csiphy24-0p9/1p2-supply` (yaml :168-174; `35` is the CSIPHY3/5
  pair, matching `csiphy_res_sm8650` in the pinned `camss.c:3321+`),
  and the base board dts already sets both to `vreg_l2i_0p88`/
  `vreg_l3i_1p2` (sm8650-oneplus-waffle.dts:1476-1477) — the very
  rails QRD picks; live DTB confirms phandles `0xa01`/`0xaf00` on
  `isp@acb6000`. The `vdd-csiphy35-* not found, using dummy` journal
  lines are the unused CSIPHY3/5 group (sec. 4.1 note stands).
  (2) *clock parents*: QRD's sensor has `clocks`+`assigned-clocks`+
  `assigned-clock-rates = <24000000>` (dts :852-854); ours is
  identical modulo the MCLK index (base dts :1685-1687, MCLK4 for
  csiphy4), and the driver enables it (pinned source
  `evidence/sources/imx615-DaDDevil-linux-waffle-9359fc748.c:1092`
  `clk_get_rate`, `:1181` `clk_prepare_enable(imx615->inclk)`).
  (3) *interface flags*: the `bus-type` endpoint cell differs (QRD
  omits it, our rear ports set `<1>`) but the pinned driver contains
  **zero** `bus-type` parses (`grep` over
  `drivers/media/platform/qcom/camss/*.c` — empty), and CSIPHY mode
  comes from the static `hw_ops = &csiphy_ops_3ph_1_0` in
  `csiphy_res_sm8650` — byte-for-byte the same table shape mainline
  HEAD uses for all six SM8650 PHYs (only the 3ph-1-0 file prints
  `CSIPHY%d enabled: settle_cnt=`, 3ph-1-0.c:1442, consistent with
  every observed line). No readable QRD diff remains on the CSIPHY4
  path. Next flash batch: the last unexecuted C3-list item —
  `imx615.dyndbg=+p i2c_qcom.dyndbg=+p` bootargs to capture the
  *cold* first-probe I2C sequence for 4.1 (commit `aa5c291`,
  DT-only, module identities unchanged).
- **2026-12-11 — C3 run 3: cold-probe dyndbg bootargs — measurement
  VOID (wrong module token); 4.1 clean a third time; stream
  unregressed.** Owner flashed `snapshots/20261211-c3-dynbg/
  fap-boot_b.img` `d6478fbe…` (install DTB `5f89e1a8…`); `/proc/cmdline`
  and the `Kernel command line:` journal echo confirm both flags
  landed, and the §3 re-run reproduced the run-2 state exactly
  (`settle_cnt=31`, no `CSID4 ISR`, 0-byte/exit 124, endpoint `<0 1>` +
  `0x16432860`) — no regression from the bootargs change. But the
  trace itself captured nothing: `MODULE.dyndbg=+p` keys on the built
  module name, and the GENI bus driver is
  `drivers/i2c/busses/i2c-qcom-geni.c` → **`i2c_qcom_geni.ko`**
  (`ls /sys/module/`), so `i2c_qcom.dyndbg=+p` matched no module
  (`journalctl -b | grep -c i2c_qcom` = 1: the cmdline echo), while
  `imx615.ko` has zero `dev_dbg` sites (pinned source grep: empty) and
  its flag is inert. Fix in `00664ce`: one-token bootargs correction to
  `i2c_qcom_geni.dyndbg=+p`. 4.1: third consecutive cold-boot identify
  OK (`Nov 05 01:00:01`, pre-NTP RTC, no rebind) — `-5` still
  un-reproduced across three post-flash cold boots.
  (`probes/20261211-c3a3-cold-dyndbg.out`)
- **2026-12-11 — C3 run 4: corrected `i2c_qcom_geni.dyndbg=+p` —
  cold first-probe I2C trace CAPTURED (C3 item 1 closed); 4.1 clean a
  fourth time; stream unregressed.** Owner flashed
  `snapshots/20261211-c3-dyndbg2/fap-boot_b.img` `c456084e…` (install
  DTB `a22b90fd…`). Naming caveat pinned first: dev_dbg lines carry
  the *driver* name prefix `geni_i2c`, not the module file name
  `i2c_qcom_geni`, so the journal text search must use `geni_i2c`
  (`grep -c i2c_qcom_geni` = 1 is only the cmdline echo) even though
  the bootargs token itself is correct. Monotonic trace
  (`probes/20261211-c3a4-cold-trace.out`): the camera bus
  (`884000.i2c` = i2c9) settles late — 12 deferred `I2C clk selected`
  re-probes 4.94-5.62, `Grabbed GPI dma channels` 6.0623, `Geni-I2C
  adaptor successfully added` 6.065350 — and the *successful* first
  imx615 attempt (6.241838 → identify 6.244129, `id 0x0615,
  fab 0xb4`) rides 6 `DMA xfer has pending: -2/-1/1` GPI-DMA returns
  inside 2.3 ms; the at24 transfer at 6.276 needs one retry too.
  Strongest 4.1 mechanism evidence yet (the cold `-5` at ~6.23 on
  earlier boots plausibly ends this same pending-churn window when a
  retry budget exhausts to EIO) — still unproven until a boot that
  actually shows `-5` is captured under this trace. §3 stream re-run:
  `settle_cnt=31`, no `CSID4 ISR`, 0-byte/exit 124 — identical quiet
  negative, no bootargs regression.
- **2026-12-11 — Targeted research pass on the run 1-4 facts (no
  flash; three questions answered from source).**
  (1) *CSIPHY4 D-PHY vs C-PHY*: the pinned `camss-csiphy-3ph-1-0.c`
  gen2 `lanes_enable` (:1385-1460) writes `ctrl0 = is_cphy ? 0x0e :
  0x02` (:1424-1426) — our observed `ctrl0=0x2` proves the PHY is in
  **D-PHY signaling mode** despite the shared 3ph ops file (mainline
  HEAD identical, and mainline `camss-csiphy.c` uses `cfg.csi2`
  unconditionally at :148/:271/:274/:300/:329, i.e. every SM8650 PHY
  is programmed through the 3ph IP in D-PHY or C-PHY mode per
  endpoint `bus-type`; the binding yaml :152-155 documents both).
  `settle_cnt` comes from `csiphy_settle_cnt_calc` (:1003-1022,
  `t_hs_prepare_max/timer_period - 6`, C-PHY overrides only if
  `is_cphy`) — depends solely on `link_frequency`, which explains
  runs 1-4's constant `settle_cnt=31`. `status0/status1` are raw
  per-lane register reads 0x0ec0/0x00c0/0x04c0/0x08c0/0x0cc0 and
  +4 (:1477-1490): all-`0x0` during stream = every lane in Stop, the
  sensor never drives LP→HS; `0x5` after disable = ULPS-entry IRQ
  bits. So the camss side is verifiably in the right mode - 4.2's
  remaining unknown stays sensor-side.
  (2) *4.1 mechanism grounded in the bus driver*: the observed
  `DMA xfer has pending: N` lines are `dev_dbg(result->residue)` in
  `i2c_gpi_cb_result()` (`i2c-qcom-geni.c:610-619`) — the **benign**
  branch (completion with residue, `DMA_TRANS_NOERROR`). The cold
  `-5` (EIO) producer is the *adjacent* branch at :615-617:
  `result->result != DMA_TRANS_NOERROR` → `dev_err "DMA txn
  failed:%d"` + `gi2c->err = -EIO`. Crucially that `dev_err` is
  unconditional (no dyndbg needed): **predicted 4.1 signature** = a
  `geni_i2c 884000.i2c: DMA txn failed:%d` line between the last
  `msg[0].len` and `failed to read sensor ID from 0x0016: -5` on a
  failing cold boot. Next -5 boot settles it from existing tracing.
  (3) *Complete vendor-vs-community mode-row diff* (grounding C2's
  "mode row" axis; vendor `imx615_preview_setting` imx615-mtk.c:1085
  vs community `mode_3264x2448_regs`
  evidence/sources/imx615-DaDDevil-linux-waffle-9359fc748.c:398,
  both 72 rows, names from upstream `imx258.c`/`imx319.c` defines):
  17 differing addrs — tested by 0022/0025: 0x0303 (lane count),
  0x0306/0x0307 (OPF), 0x030b/0x030d/0x030e/0x030f (PPR/OPF hi);
  **untested 8**: 0x0202/0x0203 EXPOSURE 0x0bea vs 0x0a22,
  0x0340/0x0341 frame-length 0x0c1a vs 0x0a52, 0x034c/0x034d
  X_OUT_SIZE 3264 vs 3280, 0x034e/0x034f Y_OUT_SIZE 2448 vs 2464,
  0x0408/0x0409 + 0x040a/0x040b DIG_CROP_X/Y_OFFSET 8 vs 0. None are
  MIPI-packet gating regs (no 0x0100/0x3620/PHY timing), so this is
  *coverage* of the vendor-row axis, not a new top candidate — but a
  patch 0026 applying the remaining 8 rows as one module-level
  variable would close the "vendor preview_setting row" question
  with zero untested addrs. Also verified the stream-on paths match:
  community `imx615_start_streaming` (:907-951: init regs -> mode
  regs -> ctrl handler -> 0x0100=0x01 -> 10 ms) vs vendor
  `streaming_control` (imx615-mtk.c:663-670: 0x0100=0x01), and the
  vendor declares D-PHY (`mipi_data_lp2hs_settle_dc = 85` ns at
  :67/:80/:107) — the sensor *is* a D-PHY device, consistent with
  (1)'s `ctrl0=0x2`.
- **2026-12-11 — C4 run 1 batch staged: patch `0026` completes the
  vendor `preview_setting` row (module-only, needs one flash).**
  `0026-media-imx615-vendor-preview-setting-full-row-C4-A-B.patch`
  (series after `0025`, commit `f82131c`) applies the last 8
  untested addrs of the 17-addr vendor diff (grounded in
  `probes/20261211-research-mode-row-diff.out`) as one
  module-level variable on top of 0025's 2-lane/373.5 MHz row:
  EXPOSURE `0x0202/0x0203` 0x0bea->0x0a22, frame length
  `0x0340/0x0341` 0x0c1a->0x0a52, X_OUT_SIZE `0x034d` 3264->3280,
  Y_OUT_SIZE `0x034f` 2448->2464, DIG_CROP_X/Y_OFFSET
  `0x0409/0x040b` 8->0 (names from upstream `imx258.c`/`imx319.c`).
  Only `mode_3264x2448_regs` touched; macros and the probe-time
  DT-contract checks stay as in 0025. Patch context generated by
  `git diff` on the pinned community source with 0025 applied
  first, guaranteeing it applies in series order. Honest
  expectation: these rows gate no CSI-2 packets, so a negative
  would *close* the C2 vendor-row axis (zero untested addrs left),
  not open a new suspect.
- **2026-12-11 — goal change (owner): Fossify Camera is cut from the
  camera loop; the ATL target app after Kamoso is Open Camera
  (`net.sourceforge.opencamera`, GPLv3, F-Droid).** No fork needed:
  it runs under ATL unmodified, and its Camera2 usage (manual
  sensor controls, zoom, multi-camera selection, video) makes it a
  stricter acceptance test than Kamoso and a rich future
  atl-harness corpus target. Kamoso stays the C5 native GUI gate;
  the Fossify *suite* (Messages/Music/Gallery) is unchanged in the
  atl-harness corpus. Sec. 5 C5 text and `features.yaml` updated
  accordingly.
- **2026-12-11 — C4 run 1 built, gate green, snapshot staged (owner
  flash pending).** Two VOID build invocations logged first: `c4r1`
  (`dtb && images` with no `kernel` step — stage kept the stale `#5`
  modules at 14:18) and `c4r1b` (`kernel` without `--full` -> the
  script's default `CONFIG_MODE=slim` arm64 defconfig: modroot 1210
  `.ko`, `Image` 33 MiB; note `$KO=/work/out-$KERNEL_TREE-$CONFIG_MODE`,
  so a check of `/work/out-waffle-full/modules.builtin` silently read
  the *stale* full-mode out dir - mode-dependent paths matter). The
  corrected HANDOFF-pinned chain `KERNEL_TREE=waffle
  fap-waffle-build.sh helpers kernel --full dtb initramfs images`
  (`~/fap-c4r1c-build.log`): `applied: 0026`, `Config (full)` (Fedora
  base config), `Image file 55 MiB, image_size 65 MiB`,
  `stage/kernel-config-mode-waffle` = `full`. Gate: install DTB
  unchanged `a22b90fd...` (bootargs `imx615.dyndbg=+p
  i2c_qcom_geni.dyndbg=+p`, endpoint `<0 1>` + `0 16432860`),
  `modules.builtin fd87ccfa...`/539, 5231 `.ko` name set
  **diff-identical** to the installed root (gotcha: `find .../kernel
  -name "*.ko" -printf %P` yields `kernel/...`-prefixed rows for
  in-tree `kernel/*.ko` - `sed 's|^kernel/||'` before `LC_ALL=C
  sort`), new `imx615.ko 382622082aef...`. Rule-6 snapshot
  `~/Develop/fap-build/snapshots/20261211-c4-full-preview-row/` =
  `fap-boot_b.img 86c6dc78c12fe2a506be29250d94499aefd3e2741658099efc57bb2483aa682f`
  + install DTB `a22b90fd...`, `SHA256SUMS -c` clean on mini and
  workstation. Rollback unchanged (`20261202-main`, `3e312b3c...`).
- **2026-12-11 — C4 run 1 ran (owner flashed `20261211-c4-full-preview-row`,
  `fap-boot_b.img 86c6dc78…`): full vendor `preview_setting` row =
  NEGATIVE, and the C2 vendor-mode-row axis is CLOSED at 17/17 addrs**
  (`probes/20261211-c4a1-full-preview-row-stream.out`). Kernel `#6`
  (15:44) cold boot: bootargs landed, live DTB endpoint `<0 1>` +
  `0x16432860`, 4.1 identify OK a **fifth consecutive boot**
  (`imx615 3-0010: Sony IMX615 sensor identified successfully (id
  0x0615, fab 0xb4)` 16:53:15). Process slip logged honestly: the
  rootfs `imx615.ko` was *not* pre-updated before the flash, so the
  cold probe bound the stale `#5` module (`820cc756…`); corrected via
  the approved module-iteration route (scp -> `sudo install -m 644` +
  `sudo depmod`, rootfs now `38262208…`) and a sysfs `unbind`/`bind`
  at 16:57:21 (identify OK on the 0026 module) - no re-flash needed.
  §3 recipe on `/dev/video2`: links + formats fine (deprecation
  warnings benign), `timeout 25 v4l2-ctl --stream-mmap
  --stream-count=3` -> exit 124, 0-byte file; journal shows
  `CSIPHY4 enabled: settle_cnt=31 ctrl0=0x2` and **no CSID4 ISR
  line** (status0 Ln0..3=0x0, status1 Ln=0x5), subdev controls
  confirm 373500000/350400000 (0026 touched no clock rows by
  design). Reading: all 17 addrs of the mechanical vendor diff
  (7 clock via 0022/0025 + 8 via 0026) are now A/B-ed negative as
  one mode-row axis; HTS/VTS and `mode_select` ordering were never
  in the diff. Remaining levers: capture a boot that actually shows
  the 4.1 `-5` under the `geni_i2c` trace (free), or stage 2 (rear
  C-PHY DT enable).
- **2026-12-11 — 4.1 cold-boot sample 6 (owner power-cycle, current
  0026 build, no flash): clean; `probes/20261211-41-cold-sample6.out`.**
  Identify OK a sixth consecutive boot (17:03:46, kernel `#6`);
  `failed to read sensor ID` count 0 and the predicted
  `DMA txn failed` dev_err (`i2c-qcom-geni.c:615-617`) count 0 under
  the `i2c_qcom_geni.dyndbg=+p` trace (4 benign `DMA xfer has
  pending` retries on the successful path, matching run 4's
  picture). The `-5` branch remains unobserved; the lever stays
  free.
- **2026-12-11 — stage 2 batch staged (commit `464eb4d`, build
  `~/fap-st2-build.log`): rear IMX581/LYT808/OV64B enabled -
  grounded correction of the "rear C-PHY" assumption.** Reading the
  pinned base DTS (`sm8650-oneplus-waffle.dts:1540-1700` via the
  build container) shows every rear endpoint declares
  `bus-type = <1>` (MIPI_BUS_TYPE_CSI2_DPHY) with `data-lanes
  <0 1 2>` and `link-frequencies` 1422400000 (imx581 ->
  `csiphy2_ep`), 2412800000 (lyt808 -> `csiphy1_ep`), 1050000000
  (ov64b -> `csiphy0_ep`) - plain D-PHY 3-lane, so the tree's
  C-PHY tables are *not* needed for the enable. Batch = one
  variable: `&cci0/&cci1` + `&csiphy0/1/2_ep` flip `disabled ->
  okay` in `fap-cameras.dtsi`, plus `CONFIG_VIDEO_IMX581/LYT808/
  OV64B=m` (drivers already present in the pinned tree:
  `drivers/media/i2c/imx581.c`, `lyt808.c`, `ov64b.c`; they ignore
  `lens-focus` - `grep lens` zero hits - so the ak7316/sem1217s
  lens nodes need no modules). Front IMX615 path untouched.
  Expected gate delta: `.ko` set +3 lines (imx581/lyt808/ov64b),
  `modules.builtin fd87ccfa…`/539 unchanged, `imx615.ko
  38262208…` unchanged, install DTB changed (5 status hunks);
  rule-6 snapshot + owner flash follows.
- **2026-12-11 — stage 2 built + gated + snapshotted; owner flash
  pending (build `fap-st2-build.log`, snapshot
  `fap-build/snapshots/20261211-stage2-rear-enable/`).**
  `helpers kernel --full dtb initramfs images`: `applied: 0026`,
  `Config (full)`, mode marker `full`, Image 55 MiB/65 MiB.
  Gate as predicted: `.ko` name set 5231 -> 5234 = exactly
  `+imx581.ko +lyt808.ko +ov64b.ko` (diff otherwise empty;
  two false-negative slips pinned on the way: parentheses inside
  the inner `podman ... bash -c` aborted the gate script (empty
  list), and `[a-z...]`/`|` grep classes dropped uppercase names
  (`xt_AUDIT`, `ste10Xp`) and matched `sha256sum` lines).
  `modules.builtin fd87ccfa...`/539 and `imx615.ko 38262208...`
  unchanged; install DTB `8f6cbbd0...` (was `a22b90fd...`) with
  `cci@ac15000/cci@ac16000 status = okay` (fdtget) and the front
  endpoint byte-identical (`<0 1>`, `0x16432860`). Snapshot
  `fap-boot_b.img 09dbab93...` `SHA256SUMS -c` clean on
  workstation + mini; the three rear `.ko` were pre-installed on
  the phone rootfs (`install -m 644` + `depmod`, modprobe OK,
  `v4l2_cci` pulled) so the flash needs no post-update `.ko`
  slip this time.
- **2026-12-11 — stage 2a flash NEGATIVE for the graph: missing
  `sem1217s` lens driver blocks camss `complete`
  (`probes/20261211-s2a1-rear-bind-no-links.out`, fix `6827cec`).**
  Kernel `#7`: all four sensors identify on the cold boot and 4.1
  signatures stay absent, but every sensor entity shows `0 link`
  and there are no `/dev/v4l-subdev*` nodes (stage 1 showed
  `1 pad, 1 link`): `camss_subdev_notifier_complete` never ran.
  Live trace (dyndbg on `v4l2-async.c` + module rebinds, no
  re-flash): the debug line is `need <candidate sd>, trying <asd
  fwnode>` (`v4l2-async.c:101`), and ov64b's own notifier retries
  its asd `/soc@0/cci@ac16000/i2c-bus@0/lens@61`
  (`onsemi,sem1217s`, base DT `lens-focus` phandle) against every
  subdev forever - `CONFIG_VIDEO_SEM1217S` was unset so the
  subdev never exists. camss is the v4l2-async *root* notifier
  (has `v4l2_dev`), and `v4l2_async_nf_can_complete`
  (`v4l2-async.c:257`) refuses while any bound child (ov64b) has
  a non-empty `waiting_list` - so the link-creating
  `complete` (`media_create_pad_link`, `camss.c:5242`) is
  blocked. Two rebind orderings (camss-first 17:25,
  sensors-last 17:31) bind all 4 cameras (`ret 0`) with no
  complete; a live configfs overlay to disable `lens@61` failed
  (`Operation not permitted` - no `CONFIG_OF_OVERLAY`). Fix =
  one config line: `CONFIG_VIDEO_SEM1217S=m` (driver already in
  the pinned tree, `sem1217s.c`, Kconfig `:1004`; ak7375 covers
  the ak7377/ak7316 lenses). Build `~/fap-st2b-build.log`;
  expected gate: `.ko` 5234->5235 (+sem1217s only), install DTB
  `8f6cbbd0...` unchanged, new snapshot + owner flash.
- **2026-12-11 — stage 2b fix built + gated + snapshotted; owner
  flash pending (`fap-st2b-build.log`, snapshot
  `fap-build/snapshots/20261211-stage2b-sem1217s/`).**
  Gate as predicted: `.ko` 5234->5235 = only `+sem1217s.ko
  e06c6589...`, install DTB byte-identical `8f6cbbd0...` (cci0/1
  okay, front `<0 1>`/`0x16432860`), `modules.builtin
  fd87ccfa...`/539 and `imx615.ko 38262208...` unchanged, mode
  marker `full`, image `4a53f013...` (`SHA256SUMS -c` clean on
  workstation + mini). `sem1217s.ko` pre-installed on the phone
  rootfs (depmod + modprobe OK) so no post-flash `.ko` slip is
  needed.
- **2026-12-11 — stage 2b flash POSITIVE for the graph, front
  frame still NEGATIVE (`probes/20261211-s2b1-graph-recovered.out`,
  `probes/20261211-s2b1-front-stream.out`, `a05bc4c`).**
  Kernel `#8` (16:37) cold boot: all four sensors identify
  (imx615/lyt808/ov64b 17:40:11, imx581 17:40:12), `sem1217s
  6-0061` + `ak7375` x2 bind, `camss_subdev_notifier_complete`
  ran - 35 `/dev/v4l-subdev*` nodes and `1 pad, 1 link` on every
  sensor entity (2a showed 0 links): the 2a regression is
  fixed. 4.1 signatures absent for an eighth consecutive cold
  boot. Front stream A/B after graph recovery: setup chain all
  ok (`link1-ok`, `link2-ok`, set-format x4), `CSIPHY4 enabled
  settle_cnt=31 ctrl0=0x2` (D-PHY), `--stream-count=3` timeout
  `rc=124` with 0 bytes - unchanged from the closed C2/C3/C4
  axes. Side observation, recorded not concluded: `CSIPHY4
  status1` data lanes now read `Ln0..3=0x5` where c2a5 line 44
  showed `Ln=0x0` (`CLK=0x1` in both); causation (stage-2 CCI
  power sharing vs boot timing) not established. Next: rear
  stream probes (`s2c*`) - the point of stage 2.
- **2026-12-11 — stage 2c1 rear stream NEGATIVE + C5 pre-check
  (`probes/20261211-s2c1-rear-lyt808-stream.out`,
  `probes/20261211-c5-precheck-libcamera-absent.out`, `73d26b5`).**
  lyt808 on the recovered graph (same build, no new flash):
  correct chain (`csiphy1:1->csid1:0`, `csid1:2->vfe0_rdi1:0`,
  set-format x4 `SRGGB10_1X10/4096x3072`) reaches `CSIPHY1
  enabled settle_cnt=34 ctrl0=0xe` but `status0 CLK=0x0 Ln*=0x0`
  and `status1` all 0x0 - no clock-lane activity, `rc=124` 0
  bytes: the C2/C3/C4 wall measured from the rear too. Setup
  rules pinned by failed attempts (also in sec. 2): one enabled
  link per rdi sink pad (`EBUSY` reusing rdi0), csid pad index
  = rdi number (`EINVAL`). C5 pre-check (owner-reported):
  Kamoso 26.08.3 crashes on open and Qrca 26.08.3 says "no
  devices found" - expected pre-C4, and the root carries **no
  libcamera libraries** (`ldconfig -p | grep libcamera` empty,
  no pipewire `module-libcamera.so`, `rpm -qR kamoso` has no
  libcamera requires). C5 preconditions for later: libcamera +
  libcamera-tools install (owner rootfs change) and the Kamoso
  crash diagnosis on camss video nodes.
- **2026-12-11 — C5 pre-check 2: libcamera installed, enumeration
  POSITIVE (`probes/20261211-c5-precheck2-libcamera-installed.out`,
  `a106539`).** Owner installed `libcamera-0.7.2-6.fc45` +
  `libcamera-tools` with **dnf5** - the FAP root is a plain
  mutable rootfs (`/usr/bin/dnf` -> `dnf5`, no rpm-ostree
  access; corrects precheck1's assumption). `cam --list` rc=0
  enumerates all four cameras via the `simple` pipeline handler
  (`/base/soc@0/geniqup@8c0000/i2c@884000/camera@10` + 3 rear),
  each with `uncalibrated.yaml` IPA fallback (no
  `imx615.yaml`/`lyt808.yaml`/`ov64b.yaml`/`imx581.yaml` - the
  sec. 6 tuning gap made concrete) and `IPASoft: Failed to
  create camera sensor helper` warnings. `qrca --list` core-
  dumped despite working enumeration - isolated Qrca GUI bug;
  Kamoso crash still open. 0.7.2 ships no `qcam` (sec. 5
  corrected: the probe is `/usr/bin/cam`). C4 first frame
  remains the gate ahead of C5.
- **2026-12-11 — stage 2c2 rear stream POSITIVE: FIRST FRAME
  (`probes/20261211-s2c2-rear-ov64b-stream.out`, `782ae6c`).**
  ov64b on csiphy0/csid0/vfe0_rdi0 delivered 3 buffers at
  `SGBRG10_1X10/4624x3472` = 60,329,472 bytes of real 10-bit
  pixel data - the platform's first frame. Root cause of the
  earlier `VIDIOC_STREAMON -1 (Broken pipe)` (`-32` "Failed to
  start media pipeline", `camss-video.c:264`) researched from
  the pinned tree: media core `__media_pipeline_start`
  (`mc-entity.c:776`) runs every enabled link's
  `link_validate = v4l2_subdev_link_validate`, whose default
  (`v4l2-subdev.c:1377`) compares the **sensor pad's ACTIVE**
  format against the csiphy pad's - ov64b reported mode 0
  (9248x6944) while the chain was set to 4624x3472 ->
  "width does not match" -> `-EPIPE`. Rule: `media-ctl
  --set-format` on the **sensor pad first** (it picks the
  matching mode; note media-ctl `rc=1` quirk - re-read with
  `--get-format` to confirm the ACTIVE format applied).
  Reproduced same-boot (`frame2`, `845aac4`); a stale
  `msm_csid2:1->msm_vfe0_rdi0:0` link from the imx581 probe
  EPIPE'd the re-capture until released - release **all**
  previous `csid*->rdiN` links when switching sensors.
- **2026-12-11 — stage 2c3 imx581 NEGATIVE + vendor split
  (`probes/20261211-s2c3-rear-imx581-stream.out`, `782ae6c`).**
  With the 2c2 lesson applied (sensor pad set-format first),
  the graph walk completes and `CSIPHY2 enabled settle_cnt=46`
  but `status0/status1` all `0x0`, `rc=124` 0 bytes. Combined
  with s2b1 (imx615) and s2c1 (lyt808): **all three Sony
  sensors go silent post-stream-on while OmniVision streams
  end-to-end** - the open wall is now vendor-specific.
- **2026-12-11 — ov64b control-commit bug: lit room, mean stuck
  16 (`probes/20261211-s2c2-rear-ov64b-stream.out` addenda,
  `a9678a5`).** Owner reports a LIT room, yet every buffer
  sits at mean ~16/1023 with no structure. Mid-stream sweep
  exposure 16..3760 x gain 256..4095 (~38,000x combined)
  changes optical output by 0%: the sensor never latches
  control writes and stays at power-on defaults. Suspected
  mechanism from the pinned `ov64b.c`: group-hold protocol
  mismatch - mode lists bracket writes `{0x3208=0x01 hold,
  ..., 0x3208=0x11, 0x3208=0xa1}` (`:2943/:3136/:3137`) but
  `ov64b_set_ctrl` opens with `0x3208=0` (`:3442`) and commits
  `0x10/0xa0` (`:3465/:3467`); on OmniVision CCI parts 0
  typically means commit, so the cluster never latches. Also
  pinned: `ov64b_start_streaming` (`:3625`) rewrites
  `ov64b_init_regs` on every power cycle, so controls set from
  a separate `v4l2-ctl` invocation revert at the next
  STREAMON; and one transient `i2c-qcom-cci master 0 queue 0
  timeout` (`Error writing reg 0x0103: -110`) cleared on a
  plain retry. Fix candidate = kernel patch **0027**
  (`kernels/qcom-sm8650/patches/`, `be83364`): `0->0x01,
  0x10->0x11, 0xa0->0xa1` in `ov64b_set_ctrl`; A/B = re-run
  the sweep post-flash and expect means to separate by the
  exposure/gain factors.
- **2026-12-11 — external-source research pass: what the
  Android BSPs do and do not provide.** Cloned (blobless,
  `/tmp/opencode/bsp/`) `LineageOS/android_kernel_oneplus_sm8650`
  @ `78f0d98` (lineage-22.2, 6.1 GKI - LineageOS's own
  codename for this device is literally `waffle`) and
  `OnePlusOSS/android_kernel_modules_and_devicetree_oneplus_sm8650`
  @ `908af6b` (branch `oneplus/sm8650_u_14.0.0_oneplus12`,
  sync msg cites `camera-kernel: AU_TECHPACK_CAMERA.LA.4.0.R2`).
  Findings: (1) both GKI kernels carry only the **mainline
  `camss`** under `drivers/media/platform/qcom/camss` - no
  vendor sensor drivers, so they are a cross-check of our 7.4
  tree, not a sensor-sequence source; (2) the modules/devicetree
  repo DOES carry the vendor techpack C sources
  (`vendor/qcom/opensource/camera-kernel/drivers/`:
  `cam_csiphy`, `cam_cci`, `cam_isp`, `cam_sensor_module` -
  ~15k files) plus CAF reference DT (`vendor/qcom/proprietary/
  camera-devicetree/kalama|pineapple-camera*.dtsi`), but those
  reference dtsi contain **no waffle sensors** (no
  imx615/ov64b/lyt808/imx581 nodes) - the OEM board dts with
  the real register tables is not in the OSS drop; (3) the
  vendor kernel drivers execute register tables handed down by
  the **binary camx HAL** (`settle_time` etc. arrive via
  `cam_cmd_csiphy_info`), so per-sensor init rows stay in
  on-device HAL blobs, not in any Git source - the MTK
  `imx615_preview_setting` diff (patch 0026's basis) remains
  the best external register prior art; (4) upstream mainline
  has **no `ov64b.c`** (404 on torvalds/master and v6.13-v6.17
  tags): the pinned driver is a Linaro/OnePlus out-of-tree
  port, so the strongest evidence for the correct 0x3208
  values is our own driver's mode-list framing
  (0x01/0x11/0xa1) - 0027 stands as the A/B. Net: the BSPs
  confirm the DT-level facts already recovered from the
  installed FDT and add vendor CSIPHY/CCI code as a comparison
  baseline, but the behavioral gaps (Sony stream-on rows,
  waffle sensor tables) are NOT in the Android sources - they
  live in binary HAL configs.
- **2026-12-11 — stage 2d built + installed, no flash needed
  (`snapshots/20261211-stage2d-ov64b-hold/`).** Build
  `logs/build-st2d-0027.log` (`10 patches`, `applied: 0027-...`
  confirmed): gate clean — `modules.builtin fd87ccfa...`/539 and
  `.ko` name set (5235, normalized `kernel/` prefix) identical to
  the installed root, install DTB byte-identical `8f6cbbd0...`,
  `imx615.ko 38262208...` unchanged, only `ov64b.ko` changed
  `1c6759f7...` -> `ec5b799b8b93...` (92,056 B). Snapshot
  `fap-boot_b.img cf62ecde...` + DTB, `SHA256SUMS -c` on both
  hosts. Because the change is a **module-only** delta (initramfs
  carries only `gpio_keys/pm8941-pwrkey/rtc-pm8xxx` `.ko`, kernel
  vermagic and deps unchanged), the A/B needs **no fastboot
  flash**: the gated `ov64b.ko` was installed on the mutable
  rootfs (owner-approved file-level `sudo install` + `depmod`,
  same pattern as the 2026-12-02/2026-12-11 imx615/sem1217s
  pre-installs) and activates on the next **plain reboot**. Note:
  build-tree `sem1217s.ko` (14,488 B, `e36fc118...`) differs from
  the installed root copy (13,896 B, `e06c6589...`) — the root
  copy came from an `INSTALL_MOD_STRIP=1 modules_install` pass;
  not a code delta.
- **2026-12-11 — stage 2d A/B POSITIVE (`probes/20261211-s2d-ov64b-hold-ab.out`)
  — VOIDED same day by stage 2e (see next entry).**
  Same flashed kernel `#8` + rootfs `ov64b.ko ec5b799b...` (plain
  owner reboot, no flash). The identical sweep that moved nothing
  pre-patch (means 15.98-16.20, max 17-25) now separates:
  `e16-g256` 70.63 / `e16-g4095` 152.60 / `e3760-g256` 152.65 /
  `e3760-g4095` 99.91, saturated(>900) 0.012%..2.35%, dark
  11.0%..0.42%. Default-controls frame mean 74 (vs the old ~16
  floor), decode clean (stuck >1000: 0%). The `0x3208`
  inference (`0->0x01`, `0x10->0x11`, `0xa0->0xa1`) is
  confirmed by behavior. Observations: `e3760` ~= `e16` at
  gain 256 (exposure likely capped by the frame line budget)
  and `e3760-g4095` < `e16-g4095` (non-monotonic extreme
  corner, sensor-internal clamping suspected - follow-up only).
  **Node-map gotcha cost two EPIPE attempts:** this boot
  `/dev/video2` = `msm_vfe0_video2` (rdi2), while 2c2's boot had
  rdi0 at video2; the validate trace showed the walk starting at
  `msm_vfe0_video2` with all upstream links disabled. Always
  resolve via `cat /sys/class/video4linux/videoN/name`
  (`msm_vfe0_videoN` == `vfe0_rdiN`) - the 2c2 recipe's
  `/dev/video2` is not stable across boots.
- **2026-12-11 — stage 2e: 2d A/B VOID, two analysis bugs found
  (`probes/20261211-s2e-ov64b-ab-corrected.out`).** Owner challenged
  "the raw file is corrupt" - the .raw dumps are intact (exact
  4x20,109,824 sizes), but two PARSER/TIMING bugs invalidated the
  2d numbers: (1) the on-phone stats loop `range(0,len(buf),5)`
  ignored the 5792-byte CAMSS row stride (5780 data + 12 pad),
  shifting 5-byte groups by 2.4 px per row - the 70.6/152.6/99.9
  "separation" and the pre-patch "~16 floor" were both
  padding-mixing artifacts (true pre-patch level: ~64 =
  OmniVision 10-bit optical black; correct decode
  `reshape(H,5792)[:, :5780]`, n must be 4624*3472=16,088,768 not
  16,087,856); (2) `--stream-count=4` (~0.9 s at 4.6 fps) finished
  BEFORE the `sleep 1.5` control set landed - the pre-patch "0%
  response" and the 2d sweep were both timing-void.
  Re-run (`s2d-sweep2.sh`: 20 buffers, set at 3 s, `-C` readback
  rc=0 mid-stream): controls ARE accepted (readback shows
  16/3760/256/4095) and min/max spread visibly reacts at the set
  point (e16-g4095 buf0 60-68 -> buf10+ 27-115), but the MEAN
  stays ~64 regardless: exposure 16->3760 moves it 0.06%, gain
  x16 does not scale black (64*16 would saturate to 1023 - it
  doesn't). Post-patch default frame does show real spread
  (74.00 mean, min 0 max 255) vs pre-patch flat (64.18, 61-76) -
  probe-time defaults now latch. Net: 0027 effect on probe-time
  writes visible; mid-stream photometric response still
  non-monotonic/unexplained. Next A/B: exposure ladder
  16/128/512/1608/3760 at fixed gain with per-buffer time series,
  and per-mode VTS/exposure-unit check.
- **2026-12-11 — stage 2f: ladder resolves the A/B — 0027
  POSITIVE (cross-session), in-session limitation pinned
  (`probes/20261211-s2f-ov64b-ladder.out`).** Mode timing from
  `--list-ctrls`: `pixel_rate 921600000`, HTS 8064, VTS 3808 ->
  **30.06 fps** (exposure unit = 1 line = 32.3 us; max 3760 < VTS,
  so no clamp) - which also explains why `sleep 1.5` AND `sleep 3`
  both landed after a 20-buffer (0.66 s) capture. New ladder
  (`s2f-ladder.sh`, 30 buffers, set at `sleep 0.4`, `-C` readback
  OK): exposure e=16..3760 at g=256 -> final means 64.19/64.26/
  64.49/65.13/66.40; gain g=256..4095 at e=1608 -> 65.13/66.12/
  67.98/71.86/78.85: **monotonic across sessions**, **zero change
  within a session** (buf5 == buf25 in all 10 runs). Photometry
  fits a very dark scene at 10-bit optical black 64 (signal ~0.01
  LSB at g256; g4095 delta ~16x the g256 delta - linear within
  noise): the "lit room" is effectively dark at these settings; a
  bright target is needed for visual acceptance. **Verdict: 0027
  fixes the register commit (the lit-room-dark bug) - controls
  now latch and act monotonically at the next streaming session;
  open limitation: in-session dynamic updates do not apply, which
  matters for libcamera/Kamoso AE at C5.** Decoded brightest
  corner: `/tmp/opencode/s2f-g4095-preview.jpg`.
- **2026-12-11 — C5 (Kamoso live view, no flash): crash fixed,
  negotiation fixed by patch 0028, black screen = CMA budget.**
  (a) Crash root cause: `qrc:/qml/Main.qml:14:1: module
  "org.freedesktop.gstreamer.Qt6GLVideoItem" is not installed` ->
  `engine->load()` fails -> `rootObjects().constFirst()` on an empty
  QList -> SIGSEGV in `WebcamControl` ctor (`probes/20261211-c5-kamoso-crash.out`).
  Fix: built the QML module on the phone from the `gst-plugins-good-1.28.9`
  SRPM (`-Dqt6=enabled -Dqt-method=qmake`, new `ext/qt6/qmlplugin.{h,cc}`
  with literal `Q_PLUGIN_METADATA` IID + meson
  `library('Qt6GLVideoItemplugin',...)`, `qt6-qtbase-private-devel`) ->
  `/usr/lib64/qt6/qml/org/freedesktop/gstreamer/Qt6GLVideoItem/`.
  (b) `v4l2src` format mismatch (`format is (4624x3472 pGAA/1p),
  trying (3840x2160 YUYV/1p)` -> `Buffer pool activation failed`):
  patch 0028 makes `video_enum_fmt` list the linked pipeline's ACTIVE
  bus code FIRST with no explicit `mbus_code`, keeping every fourcc
  unique and the `video/x-raw` union (hard-filter v1 -> "No device
  found"). Lesson: libcamera `v4l2_videodevice.cpp:1137` "Could not
  add sizes for pixel format X" means a **duplicate fourcc in
  ENUM_FMT**, not a framesize failure — the two-pass walk must skip
  every pass-0 match in pass 1 (`simple.cpp:714` passes non-zero
  `code`). Verified via C probe: `0x300e -> [0] pGAA [1] ERR 22`.
  (c) Black viewfinder (`probes/20261211-c5-kamoso-black-cma.out`):
  `configuring streams: (0) 3200x2400-ABGR8888` -> `dma-heap
  allocation failure for frame-2` — Kamoso's default 3200x2400 ABGR
  = 30.7 MB/buffer x >=3 vs `CmaTotal 65536 kB` (raising CMA = boot
  cmdline = owner flash). Not a driver bug: same stack streams
  `1280x720-ABGR` at 30.06 fps via `cam`. C5 path: owner selects a
  smaller size in Kamoso's resolution dropdown (no `kamosurc` key
  exists); `qcam` is not packaged (only `/usr/src/debug/.../qcam`).
  Delivery stayed flash-free: `rmmod qcom_camss` + `sudo install` +
  `depmod` + `modprobe` (`qcom-camss.ko 2b6924d2…`); `pgrep -f
  fap-waffle-build` **self-matches** the remote `bash -c` line ->
  use `[f]ap-waffle-build` bracket escaping for build verdicts.
- **2026-12-11 — C5 part 2 (no flash): ov64b selected, 1280x720
  live at ~23-27 fps; dark viewfinder = 0027 in-session gap.**
  Kamoso 26.08.3 has no resolution UI, so three FAP-local patches
  (rebuilt via SRPM on the phone) close C5's GUI layer
  (`probes/20261211-c5-kamoso-select-stream.out`):
  (a) `webcamcontrol.cpp` sets `camerabin viewfinder-caps`
  `video/x-raw,1280x720` -> `configuring streams: (0)
  1280x720-ABGR8888/sRGB`, no `dma-heap allocation failure`;
  (b) the libcamera provider's properties structure has **no
  `object.id`/`device.path`** (raw `gst_structure_to_string` dump:
  only `api.libcamera.*` fields), so stock `objectId` is `""` for
  every device and the config override never matches — patched
  `objectIdFromDevice` to use `api.libcamera.Model` (`"ov64b"`);
  (c) KF6 `KConfigSkeleton("kamosorc")` resolves to
  `~/.config/kamosorc` (statx shows `/home/phone/.config/kamosorc`
  `ENOENT` until created; the KF5-era `~/.config/kamosurc` "u"
  spelling is a red herring). Result: `media-ctl` shows
  `msm_csiphy0` (ov64b, immutable map imx581=2/ov64b=0/lyt808=1/
  imx615=4) ENABLED and frames flow: **`msm_csid0`
  `/proc/interrupts` 24355 -> 25055 in 30 s (~23 fps)**; bare
  `libcamerasrc ! jpegenc` = 539 frames in 20 s. **Measurement
  correction: `msm_vfe0` stays 0 even on the verified `v4l2-ctl
  --stream-mmap` capture** (10 buffers, `201098240` bytes written,
  `msm_csid0=24355`, `msm_vfe0=0`) — the RDI path interrupts on the
  CSID line; `vfe0-watch.sh` fixed to sample `msm_csid0`.
  (d) The viewfinder renders flat dark grey because the IPA's
  live `ExposureTime=32900 AnalogueGain=4095` (`cam -C --metadata`)
  never reaches the sensor mid-session (stage 2e: 0027 latches
  controls at next STREAMON). `jpegenc` files are equally dark ->
  the Qt GL viewfinder is exonerated. Next C5 axis: in-session
  control commit for ov64b (0027 follow-up), then re-check the
  red-dot/live-image acceptance.
- **0029-0034 in-session A/B series CLOSED (2026-12-12, runner `atl-mini-vm`,
  ov64b-only hot-swaps, no flash):** the 0x3208 bracket matrix is fully
  measured on ov64b — `0027 (0x01...0x11/0xa1)` is the ONLY working bracket
  and it commits at the NEXT STREAMON; `0029` start `0x00`
  (`probes/20261212-s29-ov64b-hold-start-A-B.out`, NEGATIVE both axes),
  `0030` commit `0x10/0xa0` (`20261212-s30-ov64b-commit-A-B.out`, NEGATIVE),
  `0031` start `0x03` (`20261212-s31-ov64b-hold-start-0x03-A-B.out`,
  NEGATIVE) and `0034` no-hold bare writes
  (`20261212-s34-ov64b-skip-hold-A-B.out`, NEGATIVE both axes: buf10==buf90
  in all 8 100-buf runs and cross-session flat) all fail. The diagnostics
  relocate the mechanism: `0032` (`20261212-s32-ov64b-in-session-warn.out`)
  showed no WARN/no `i2c_write`, but `0033`
  (`20261212-s33-ov64b-ctrl-state.out`) proves `s_ctrl` DOES run in-session
  (`set_ctrl id=9963793 val=3760 while streaming` WARN fired) — the earlier
  zero-effect ladders were **mutex serialization**: `ov64b_set_stream` holds
  `ov64b->mutex` across a ~3.4 s init+mode rewrite (2800 CCI writes at
  ~1.1 ms), so a `-c` at stream+0.4 s executes at ~3.45 s, inside the
  100-buf ladder's window (buf10 ~3.7 s) yet still changes nothing: the
  STREAMON dump `exp val=256 is_new=0 has_changed=0` +
  `[32-08-01],[35-00-00-01-00],[35-08-01-00],[32-08-11],[32-08-a1]` matches
  the 2f latch model exactly. **Conclusion: the fork's ov64b driver has no
  live-AE register sequence — every update needs `0x01...0x11/0xa1`, which
  commits at stream start.** For C5 that is fine (libcamera sets controls
  pre-configure; they latch at STREAMON, 2f-verified); IPA mid-stream AE
  changes never reaching the pixel array stays an open follow-up.
- **C5 final acceptance (2026-12-12, clean `0027+0028` build):** series
  restored to `0027,0028`; rebuilt ov64b.ko `ec5b799b8b93858ec544affbe9e16a8d
  a68411057ae339a8c4d57096aac9a24a` (non-deterministic rebuild sha),
  hot-swapped via `/home/phone/swap-acc.sh` (qcom-camss stays `2b6924d2…`,
  no flash, `fap-build/snapshots/*/SHA256SUMS` untouched). Kamoso
  (`deviceObjectId=ov64b` in `~/.config/kamosorc`): `configuring streams:
  (0) 1280x720-ABGR8888/sRGB`, **`msm_csid0` +900 in 30 s = 30.0 fps**,
  screenshot `c5-acc-shot.png` center mean 22.8/255 (visible content in the
  dim room, not flat grey). **Owner physical check (2026-12-12): moving the
  phone, the viewfinder tracks the scene BEHIND it — correct rear-camera
  behavior for `ov64b` (front `imx615` is still gated at C4, and Kamoso as
  a webcam app has no rear/front toggle). C5 acceptance: PASS.** Hand-written `.patch` hunk-count gotcha hit 3x (0034): `@@ -L,N`
  counts must match context+del/add exactly — always `patch -p1 --dry-run`
  AND `git apply --check` against a `git reset --hard <base> + series` tree
  before `kernel --full` (line anchors 3438/3465 verified against the
  0027+0028 tree).
- **Rear-triple field-report check (2026-12-12, `20261212-rear-verify-A-B.out`
  + `20261212-lyt808-streamon-journal.out`):** owner saw all three rear
  entries (named `… (ac16000.cci)` in the Kamoso dropdown) "show behind the
  phone". Raw-v4l2 re-arm on the current acceptance build (ov64b.ko
  `ec5b799b…`, qcom-camss `2b6924d2…`, no flash): **only `ov64b` delivers
  buffers** (`--stream-count=10` -> `<<<<<<<<<<`, 201098240-byte raw,
  `msm_csid0` +11); `lyt808`/`imx581`/`imx615` all end at `VIDIOC_STREAMON
  returned -1 (Broken pipe)` with csid irq delta 1 (setup only), and the
  journal shows the same signature: `Link 'msm_csiphy2':1 -> 'msm_csid2':0
  failed validation: -32`. Graph state verified fully armed for `lyt808`
  (`csiphy1:1->csid1:0`, `csid1:1->vfe0_rdi0:0` both `[ENABLED]`,
  `20261212-media-ctl-link-syntax.out`), so the gate is the sensor/csi-phy,
  not the crossbar. Verdict: "all three rears work" is **not confirmed on
  this build** — the Kamoso dropdown showing an image for every entry needs
  a libcamera-side explanation (frozen last frame / fallback) and remains
  open; owner agreed the dropdown alone is not proof. Probe gotchas
  pinned: sensor->csiphy links are `[ENABLED,IMMUTABLE]` and cannot be
  disabled at all (skip them in teardown); `media-ctl -l` needs the quoted
  `"entity":pad` form even for names without spaces (unquoted -> `Unable to
  parse link: Invalid argument (22)`); `--stream-to=/path/rv-$1.raw` with
  `$1` containing a space word-splits and v4l2-ctl dumps usage — quote or
  sanitize (`${1// /_}`).
- **Front `imx615` axis reopened (2026-12-12, owner-chosen): the raw-probe
  `-EPIPE` was stale `active_fmt`, the sensor wall remains.** Journal
  `dev_dbg video_check_format:221` (`20261212-imx615-stale-active-fmt-epipe.out`):
  the video node's `active_fmt` kept the previous ov64b session's
  `4624x3472 pGAA` while the armed pipeline ACTIVE is `3264x1856 pRAA` ->
  `video_check_format` -EPIPE (a probe artifact: `v4l2-ctl` without
  `S_FMT`; libcamera always S_FMTs, so C5 never hit it). With explicit
  `--set-fmt-video=width=3264,height=1856,pixelformat=pRAA` STREAMON
  succeeds, yet 10 bufs/15 s yields 0 bytes, `msm_csid4` irq delta 1 —
  the s2b1 clock-lane-silent signature. Prior art pinned from the cloned
  vendor techpack (`cam_csiphy_core.c:375-414`,
  `cam_csiphy_2_3_0_hwreg.h:19-21`): SM8650 = `ctrl_reg_2_3_0`; 3-phase
  (C-PHY) `status0` at `0x0340`, **2-phase (D-PHY) `status0` at `0x00C0`
  with the CLOCK lane status at the non-obvious offset
  `lane3_offset + size_offset_betn_lanes/2`** (lanes 0..3 at +n*stride).
  `imx615` DT endpoint has **no `bus-type`** (D-PHY default, 4 data lanes)
  vs rear `bus-type=<1>` C-PHY. Next diagnostic: instrument mainline
  `camss-csiphy.c` s_stream to dump the 2ph status regs for csiphy4
  post-settle and compare vs the working C-PHY csiphy0.
- **imx615 research pass (2026-12-12): no remaining DT/frequency mismatch
  lead; wall is HS-entry detection.** Checks run against the pinned sources
  (`imx615-DaDDevil-linux-waffle-9359fc748.c`, `/tmp/opencode/imx615-mtk.c`):
  (a) community init matches the vendor on the streaming-gating addrs
  (`0x0111=0x02` CSI-2 mode `:144`, `0x0112/0x0113=0x0A`, `0x0114=0x03`
  `:399-401`, `0x0136=0x18` 24 MHz `:140`, `0x0104` hold window used in
  `set_ctrl` `:712/:735`, `0x0100=0x01` last `:942`); power-on respects
  Sony t0/t4 (`reset=1 -> MCLK -> 2-3 us -> reset=0 -> 12-15 ms`);
  (b) OPF math: pclk = 24 MHz x `0x0306<<8|0x0307` / (`0x0301=5` x
  `0x0305=4`), link = pclk x 10/8 — current 0025 row `0x01/0xF9` ->
  298.8 MHz pclk -> **373.5 MHz**, matching the C3-flashed DTB cell and
  passing the probe check `:1136` (id `0x0615` seen); no MTK table hits
  455 MHz exactly (`0x0124`->438M, `0x012F`->454.5M), so the old 455M cell
  was an approximation, not a missed vendor row;
  (c) `csiphy_res_sm8650[]` (`camss.c:3321-3425`) gives **all six csiphy
  nodes `csiphy_ops_3ph_1_0`**, with D-PHY selected *inside* the module via
  `cfg.csi2->lane_cfg.is_cphy` (`3ph-1-0.c:1434` writes `0x02` D-PHY vs
  `0x0e` C-PHY) — so csiphy4 is NOT stuck in C-PHY mode; the async
  notifier binds the sensor endpoint's parsed `csi2` cfg
  (`camss.c:5208 csiphy->cfg.csi2 = &csd->interface.csi2`).
  Sharpened diagnostic (patch 0035 candidate): dump `msm_csiphy4`
  **interrupt** status regs — `CAMSS_CSI_PHY_INTERRUPT_STATUSn(n) =
  0x18c + 4*n` (`camss-csiphy-2ph-1-0.c:24`, read at `:171`) — plus the
  vendor-mapped 2ph `status0` block (`0x00C0`, clock lane at
  `lane3_offset + size_offset_betn_lanes/2`, `cam_csiphy_core.c:391-410`)
  right after `s_stream` settle: lane IRQ/ULPI bits separate "sensor never
  drives clock lane" from "PHY misses HS entry".
- **Rear-switching mechanism pinned (2026-12-12, research during 0035
  build): the switch works, but the Sony-rear "cannot switch" verdict is
  confounded by the stale-`active_fmt` artifact.** How a switch happens,
  from the fork tree: (1) DT fixes the PHY mapping —
  `sm8650-oneplus-waffle.dts:1489-1523` binds `ov64b`↔`csiphy0`,
  `lyt808`↔`csiphy1`, `imx581`↔`csiphy2` (all C-PHY `bus-type=<1>`,
  `data-lanes=<0 1 2>`) and `imx615`↔`csiphy4` (D-PHY, 4 lanes); the
  sensor→csiphy link is `[ENABLED,IMMUTABLE]`, so there is NO crossbar
  below the PHY — switching happens only at the mutable
  `csidN:1->msm_vfe0_rdi0:0` routing above it (all four sensors funnel
  into one Titan RDI0 → one `/dev/video0`). (2) The sequence is the one
  already scripted in `swap-acc.sh`/`rear-verify.sh`: STREAMOFF (vb2
  `video_stop_streaming` `camss-video.c:316` → subdev `s_stream 0`
  `:338`), disable `csid:1->vfe:0` then `csiphy:1->csid:0` (skip the
  immutable sensor link), enable the new chain, `--set-format` pads,
  S_FMT the video node, STREAMON →
  `video_device_pipeline_alloc_start` (`v4l2-dev.c:1211` →
  `media_pipeline_alloc_start`, fork-instrumented walk `mc-entity.c:634`)
  validating every enabled link via `.link_validate =
  v4l2_subdev_link_validate` (`camss-csid.c:1340`, `camss-csiphy.c:924`).
  (3) Two INDEPENDENT -EPIPE sites were conflated in `rear-verify.sh`
  (it never S_FMTs): (a) `video_check_format` `camss-video.c:209/:232`
  comparing the node's `active_fmt` — which persists across close and
  is only updated by S_FMT `:674` — proven as the imx615 cause via
  `dev_dbg` (`20261212-imx615-stale-active-fmt-epipe.out`), so the
  lyt808/imx581 `STREAMON -1 (Broken pipe)` in
  `20261212-rear-verify-A-B.out` is NOT yet proof of a sensor-side
  failure at that site; (b) the media-core
  `Link 'msm_csiphy2':1 -> 'msm_csid2':0 failed validation: -32`
  (`mc-entity.c:866`) from `v4l2_subdev_link_validate_default`
  mbus/width/height compare (`v4l2-subdev.c:1324-1340`) — pinned for
  imx581 only; the lyt808 journal pin
  (`20261212-lyt808-streamon-journal.out`) shows the walk but NO
  validation line, and the end-to-end `--get-format` pad dump was run
  for imx615 only (`20261212-imx615-pad-formats.out`). Zero-flash next
  probes (rear axis): dyndbg `v4l2-subdev.c +p` — the helper prints the
  exact failing field (`width does not match (source X, sink Y)`
  `:1332-1336`, same for code/height) on the -32 link — plus the
  `--get-format` chain dump for lyt808/imx581, and re-run
  `rear-verify.sh` with `--set-fmt-video` per sensor to separate (a)
  from (b). Verdict so far: the switching MACHINERY works (re-arm +
  pipeline alloc + stream on ov64b), "cannot switch to the Sony rears"
  is unproven at site (a) and still stands at site (b) for imx581.
- **Rear-axis probe bug + re-run plan (2026-12-12): the S_FMT variant
  first reported ALL FOUR sensors `STREAMON -1` because of a shell
  split bug, not a kernel change.** `rear-verify-sfmt.sh` derived
  width/height from the bus-code string `WxH` with `${wh%%/*}`/
  `${wh##*/}` (no `/` left after `${4#*/}`), so `S_FMT` set
  `4624x4624`/`4096x4096`/`3264x3264` and `video_check_format` failed
  vs the armed pads — journal `dev_dbg` nails each attempt
  (`format is (4624x3472 pGAA), trying (4624x4624 pGAA)`). The
  same-boot re-run of the ORIGINAL `rear-verify.sh` then also failed
  `ov64b` because the buggy probes left `active_fmt=3264x3264 pRAA`
  (`trying (3264x3264 pRAA)` at 06:55:18) — a live demonstration that
  `active_fmt` persists across closes and poisons the next probe. Fix:
  split on `x` (`${wh%%x*}`/`${wh##*x}`); expected clean separation on
  the same 0028 modules: ov64b green (positive control), lyt808/imx615
  STREAMON-ok + 0 frames (clock-lane wall), imx581 site (b) -32.
  Also enabled dyndbg `v4l2-subdev.c +p` so `mc-entity.c:866`'s -32
  prints the exact mismatching field (`v4l2-subdev.c:1332-1376`).
- **Rear/front walls collapsed to ONE signature (2026-12-12 run 4,
  `20261212-rear-sfmt-separate-epipe-sites.out`): both -EPIPE sites are
  probe-side, and switching to the Sony rears works at the media level.**
  On the same 0028 boot (ov64b.ko `ec5b799b`): (a) correct
  `--set-fmt-video` makes `video_check_format` match (dev_dbg
  `format is 4624x3472 pGAA, trying 4624x3472 pGAA`) — the
  20261212-rear-verify-A-B.out `lyt808/imx581 STREAMON -1` lines were
  the stale-`active_fmt` artifact; run 1 also pinned a shell bug
  (height split on `/` → S_FMT `4624x4624`, dev_dbg `trying
  (4624x4624 pGAA)`) and demonstrated `active_fmt` poisoning the next
  probe (`trying 3264x3264 pRAA`). (b) The `failed validation: -32`
  root-caused via dyndbg `v4l2-subdev.c +p`: `source 4000x3000 code
  0x300f (SRGGB10_1X10, media-bus-format.h:147) vs sink 1920x1080
  code 0x200f (UYVY8_1X16, :103)` — in-tree `imx581.c
  supported_modes[]` (`:395-399`) is `SRGGB10_1X10/4000x3000` ONLY, so
  the probe's `UYVY8_1X16/1920x1080` arm string was rejected by the
  sensor driver and the mismatch moved link-to-link depending on
  which pads were forced; with the correct arm code/size (run 4) the
  -32 disappears. Run 4: ov64b positive control green (10 bufs,
  csid0 +11, 201098240 B), while `lyt808` (csid1 +1), `imx581`
  (csid2 +1) and `imx615` (csid4 +1) all pass validation +
  check_format + STREAMON and then yield 0 frames — the single
  remaining wall for ALL THREE Sony sensors is the clock-lane/HS-entry
  signature. Also pinned: the existing 2ph disable dump prints
  `CSIPHY0 status0/status1: all 0x0` even for the streaming ov64b —
  the 2-phase block is the wrong readout for C-PHY links, exactly the
  0035 premise. 0035 build done on mini-vm: `qcom-camss.ko bca49f21`,
  ov64b/imx615 ko hashes unchanged, `modules.builtin` 539 (rule-2
  0-delta); next: hot-swap the new ko and compare the 3ph
  `status0` (0x0340+lane*0x400) dump, csiphy0 (frames) vs
  csiphy1/2/4 (silent).
- **0035 dump A/B measured (2026-12-12, `20261212-0035-cphy-status-dump-ab.out`):
  the silent C-PHY rears carry two extra common-status bits, and
  imx615's D-PHY clock lane DOES move.** ko hot-swapped to `bca49f21`
  (C2 recipe: `unbind acb6000.isp` → `rmmod` → install → `depmod` →
  `modprobe`), run 5 replayed. (1) `3ph-status0` r0 (`offset+0x0340+
  lane*0x400`, reg 0) reads 0x0 on ALL four PHYs incl. streaming
  csiphy0 — r0 alone is not a discriminator; vendor `status_regs_2_3_0`
  (`cam_csiphy_2_3_0_hwreg.h:18-23`) names `cphy_lane_status =
  {0x0358, 0x0758, 0x0B58}` (= 0x0340+0x18+lane*0x400, stride :2174) —
  the next diagnostic reads those words. (2) `cmn-status0` (0xb0
  block, `camss-csiphy-3ph-1-0.c:49-50,:1560`) at disable separates
  working vs silent: ov64b csiphy0 `s1=0x0 s4=0x20` vs lyt808 csiphy1
  AND imx581 csiphy2 `s1=0x20 s4=0x24` — s1 bit5 + s4 bit2 appear
  only on the sensors that never deliver data (identical rear
  profiles); enable-time all-zero on all three. (3) front imx615
  csiphy4 (D-PHY): enable `s0=0x4 s2=0x80 s5=0x10`, disable `s0=0x4
  s1=0x1 s2=0x80 s3=0x20 s5=0x10`, and the existing 2ph dump prints
  `CSIPHY4 status1: CLK=0x1 Ln0=0x5 Ln1=0x5 Ln2=0x5 Ln3=0x5` — the
  first nonzero clock-lane readout for imx615 (earlier probes:
  `CLK=0x0`), weighing against 'sensor never drives the clock lane'
  and toward 'HS-entry detection/settle timing'. (4) rears' 2ph
  status0/1 stay 0x0 even for streaming csiphy0 — the 0x00C0 block is
  the wrong readout for C-PHY (0035 premise confirmed). Run 5
  behaviour identical to run 4. Phone now runs diagnostic ko
  `bca49f21` (NOT C5-accepted `2b6924d2`); C5 acceptance re-measure
  on the clean ko stands.
- **0036 A/B (2026-12-12, `20261212-0036-cphy-lane-status-negative.out`):
  the vendor-named 3-phase lane words are a dead end — NEGATIVE.** ko
  hot-swapped to `690e6a2b` (0025-0028+0035+0036; gate:
  `modules.builtin` 539 0-delta, ov64b `ec5b799b`/imx615 `61f099b8`
  unchanged), run 6 replayed. `cphy_lane_status` {0x0358, 0x0758,
  0x0B58} (`cam_csiphy_2_3_0_hwreg.h:18-23` = 0x0340+0x18+lane*0x400)
  reads `Ln0=0x0 Ln1=0x0 Ln2=0x0` on ALL four PHYs at BOTH enable and
  disable, including streaming csiphy0 — with 0035's r0=0x0, the
  whole sampled 0x0340-block region carries no observable per-lane
  state at these sample points; the 'read the named 3ph lane word'
  hypothesis is closed. The only reproduced C-PHY discriminator stays
  `cmn-status0` (0xb0) at disable: ov64b `s1=0x0 s4=0x20` vs
  lyt808/imx581 `s1=0x20 s4=0x24` (run 6 == run 5 byte-for-byte);
  enable-time all-zero. No bit names for the 0xb0 block exist in
  either tree (vendor `:2188` just counts 20 regs), so the two bits
  are pinned as raw latched state. imx615 csiphy4 cmn-status0 stable
  across runs 5/6 (enable s0=0x4 s2=0x80 s5=0x10; disable s0=0x4
  s1=0x1 s2=0x80 s3=0x20 s5=0x10). Next axis: upstream composes a
  32-bit value from `CMN_CSI_COMMON_STATUSn` n=12..15
  (`camss-csiphy-3ph-1-0.c:935-944`) — an 0037 dump of n=6..15 could
  test correlation with the s1/s4 bits. Phone runs ko `690e6a2b`.
- **0037 A/B (2026-12-12, `20261212-0037-cmn-status6-15-ab.out`): the
  silent C-PHY rears latch `s6` bit 7 at disable; `imx615` latches a
  DIFFERENT D-PHY-specific set.** ko `33bd398a` hot-swapped, run 7.
  C-PHY at disable: ov64b csiphy0 `s6=0x0 s7=0x64` (frames) vs
  lyt808 csiphy1 and imx581 csiphy2 `s6=0x80 s7=0x64` (0 frames) —
  a THIRD latch bit alongside 0035's s1 bit5 + s4 bit2, same two
  PHYs, same sample point; s7=0x64 appears on all three rears
  (including streaming ov64b) so it is not a discriminator;
  enable-time all-zero. Upstream's n=12..15 composite
  (`camss-csiphy-3ph-1-0.c:935-944`) reads s12=s13=s14=s15=0 on
  every PHY — that path carries no waffle signal. Front imx615
  csiphy4 (D-PHY): disable `s6=0x4 s7=0x0 s8=0x82 s9=0x40 s10=0x4`,
  enable `s8=0x2 s10=0x4`, s11=0xd5 (vs 0x2a on C-PHY PHYs) — its
  latch set (s6 bit2, s8 bit1|7, s9 bit6) never includes the rears'
  s6 bit7, and its s7 stays 0x0 where every C-PHY PHY shows 0x64:
  the front's failure state is D-PHY-specific, consistent with the
  separate HS-entry/settle wall rather than the C-PHY bit-7 latch.
  Build slips pinned: (1) first 0037 build `make Error 2` —
  `error: expected ')' before 'readl_relaxed'`, generated `dev_info`
  missing comma after `csiphy->id`; (2) second build exit 2 — the
  comma fix was amended on the workstation but the **mini-vm repo
  copy of the patch was not re-scp'd** (the builder reads its own
  checkout); re-scp + md5 `39d7a883` both sides, third build exit 0
  under the new `atlh waffle-build`/`waffle-wait` harness command
  (atl-harness `fca5fce`: status-file exit-code capture, verdict
  0/124/126, no false grep-EOF TIMEOUTs). Gate: modules.builtin 539
  0-delta, ov64b `ec5b799b`/imx615 `61f099b8` unchanged. Phone runs
  ko `33bd398a`. Next axis: dump the vendor interrupt status
  (`mipi_csiphy_interrupt_status0_addr` 0x10b0,
  `cam_csiphy_2_3_0_hwreg.h:2171`) at disable to test whether it
  NAMES the s6-bit7/s1-bit5/s4-bit2 latches as a specific CSI PHY
  error irq.
- **0038 A/B (2026-12-12, `20261212-0038-irq-status-0x10b0-ab.out`):
  rears name nothing; front `csiphy4` latches a NEW named-register
  bit `0x4`.** ko `307e244c` hot-swapped, run 8. Vendor
  `mipi_csiphy_interrupt_status0_addr` 0x10B0
  (`cam_csiphy_2_3_0_hwreg.h:2174`): all three C-PHY PHYs read
  `0x0` at BOTH enable and disable — including the silent rears
  carrying the 0035 s1-bit5/s4-bit2 and 0037 s6-bit7 latches — so
  0x10B0 does NOT name the rear latch bits; the rear wall remains
  an unnamed 0xb0-block state (NEGATIVE for the naming
  hypothesis). Front imx615 csiphy4: `enable 0x4, disable 0x4` —
  bit2 set already at the post-`lanes_enable` sample and still
  latched at disable; no C-PHY PHY ever shows nonzero here. That
  is the first observable separating the front PHY from every
  rear PHY at a vendor-NAMED register; neither tree names the
  0x10B0 bits (vendor irq handler only dumps the common-status
  block, `cam_csiphy_core.c:1085-1092`), so bit2 is pinned as raw
  latched state set during lane enable. Next single variable:
  sample 0x10B0 BEFORE `lanes_enable` on csiphy4 to localize when
  bit2 latches (and/or write vendor clear word 0x1058 then
  re-enable to test latch semantics). Gate: modules.builtin 539
  0-delta, ov64b `ec5b799b`/imx615 `61f099b8` unchanged; build
  clean first try (exit 0 via `atlh waffle-build` status file,
  both repos md5 `b3d8d8a5` pre-build per the 0037 lesson). Phone
  runs ko `307e244c`.
- **Research pass (2026-12-12, `20261212-research-csiphy-2x-status-map.out`,
  no build): the 0x10B0 block is now NAMED and the front latch has a
  grounded clear recipe — guessing stops here.** Upstream SM8550
  "[PATCH v2 3/8] media: qcom: camss: Add new csiphy driver 2-1-2"
  (Yongsheng Li/Depeng Shao, `lkml.indiana.edu/2403.2/04011.html`)
  defines `CSIPHY_CMN_CSI_COMMON_CTRLn(n) = 0x1000+4n` and
  `CSIPHY_CMN_CSI_COMMON_STATUSn(n) = 0x10B0+4n`; every 2.3.0
  vendor address fits that map (`interrupt_clear0` 0x1058 =
  CTRL22, `glb_irq_cmd` 0x1028 = CTRL10, clear array
  `0x102c..0x1054` = CTRL11..21, `hwreg.h:48-58`), so
  `interrupt_status0` 0x10B0 is `STATUSn(0)` of a named 11-word
  bank `0x10B0..0x10D8` — 0038 read only word 0. The 2.1.2
  `csiphy_isr` gives the grounded clear: write each `STATUSn(i)`
  back to `CTRLn(i+22)` (0x1058+4n), pulse `CTRLn(10)` (0x1028)
  1→0, zero CTRL22..32 — nothing in the waffle 3ph-1-0 path ever
  clears it, explaining 0038's `0x4` at enable AND disable.
  `csiphy_settle_cnt_calc` supplies the D-PHY settle reference for
  the front axis (`ui=1e12/link_freq/2; settle=(85000+6*ui)/
  timer_period-6`). Phone-side Qualcomm/CAF research is allowed
  (D20 covers ATL upstream only); no code taken, only cited
  values. Next single variables: 0039a dump the named bank
  n=0..10 at enable/disable; 0039b clear csiphy4's latch per the
  recipe, re-enable, re-read `0x10B0` to test whether bit2
  re-latches during `lanes_enable`/settle.
- **0039 A/B (2026-12-12, `20261212-0039-named-irq-bank-clear-ab.out`):
  the `0xb0` block and the `0x10B0` bank are ONE status file; the
  2.1.2 clear recipe does NOT clear 2.3.0 latches; front bit2 is
  set during `lanes_enable`.** ko `2c731c41` hot-swapped, run 9.
  At disable the named bank `CMN_CSI_COMMON_STATUSn = 0x10B0+4n`
  mirrors 0035/0037's `0xb0` words word-for-word: ov64b csiphy0
  `b1=0x0 b4=0x20 b6=0x0 b7=0x64` vs lyt808 csiphy1/imx581
  csiphy2 `b1=0x20 b4=0x24 b6=0x80 b7=0x64` — one rear signature,
  two generation-shifted addresses (`b2=0x19` on all three: not a
  discriminator). **Clear-recipe NEGATIVE on 2.3.0**: the 2.1.2
  `csiphy_isr` sequence (`STATUSn→CTRLn(n+22)`, pulse `0x1028`,
  zero CTRL22..32) left every word identical post-clear
  (`b0=0x4→0x4`) — these latches are not clearable that way on
  this generation. **Front localization**: after a fresh
  modprobe (PHY reset) the *enable* dump already shows csiphy4
  `b0=0x4` — bit2 arrives with `lanes_enable`/settle; full named
  bank profile enable `b0=0x4 b2=0x80 b5=0x10 b8=0x2 b10=0x4`,
  disable adds `b1=0x1 b3=0x20 b6=0x4 b8=0x82 b9=0x40`; the
  rear `b7=0x64` vs front `b7=0x0` split reproduces 0037's s7.
  Run 9 behaviour identical to runs 4-8 — the disable-time writes
  are benign for the working C-PHY pipeline. Build slips pinned:
  (1) `grep -c 'csiphy->id,$'` hid one bare line — assert
  `bare=0`; (2) `waffle-build` launched *before* re-scp'ing the
  amended patch to the mini-vm repo — killed the doomed build,
  re-scp, md5 `92c4f76e` both sides, relaunch, third build
  exit 0. Gate: modules.builtin 539 0-delta, ov64b `ec5b799b`/
  imx615 `61f099b8` unchanged. Phone runs ko `2c731c41`. Next
  axis: front HS-entry/settle is localized to `lanes_enable` —
  try the 2.1.2 `csiphy_settle_cnt_calc` value vs the imx615
  driver's current settle as the next single variable.
- **0040 A/B (2026-12-12, `20261212-0040-settle-log-ab.out`): the
  in-tree front settle is NOT the suspect — `imx615`
  `settle_cnt=0x1f` already equals the 2.1.2 formula exactly.**
  ko `5890cc46` hot-swapped, run 10. One read-only `dev_info`
  after `settle_cnt = csiphy_settle_cnt_calc(...)` logs per PHY:
  ov64b `link_freq=1050000000 settle=0x1d`, lyt808 `2412800000
  0x1c`, imx581 `1422400000 0x1c`, imx615 `373500000
  timer_clk=400000000 settle=0x1f cphy=0` — the reference math
  checks out (`ui=1338ps; t_hs_settle=85000+6·1338=93028ps;
  timer_period=2500ps; 93028/2500−6=31`). The log prints the
  formula value *before* the `is_cphy` override block reassigns
  `0x35`/`0x22` for C-PHY writes. So the settle NUMBER is
  grounded-correct and the remaining front question is WHEN
  bit2 latches. Run 10 behaviour identical to runs 4–9. Gate:
  modules.builtin 539 0-delta, ov64b `ec5b799b`/imx615
  `61f099b8` unchanged; build exit 0 first try, both repos md5
  `ec320ddc`/series `3ce89a14` pre-build. Slip pinned: the
  `lanes_enable` CALL lives in `camss-csiphy.c:310`
  (`res->hw_ops->lanes_enable`), not in `3ph-1-0.c` — an 0041
  anchor on the call text in `3ph-1-0.c` matched 0 lines
  (`wrapped 0`, `diff-rc=0` caught it pre-build). Phone runs ko
  `5890cc46`. Next single variable: 0041 brackets the hw_op call
  with `0x10B0` samples — pre-enable `0x0` + post-enable `0x4`
  localizes the latch to `lanes_enable`/settle; pre-enable `0x4`
  moves it to power-up/PHY init.
- **0041 A/B (2026-12-12, `20261212-0041-lanes-enable-bracket-ab.out`):
  NEGATIVE for "set during `lanes_enable`" — the front bit2 is
  already `0x4` BEFORE the hw_op.** ko `2ff615a1` hot-swapped,
  run 11. Read-only samples of the named `CMN_CSI_COMMON_STATUSn(0)
  = 0x10B0` word around `res->hw_ops->lanes_enable`
  (`camss-csiphy.c:310`): front `CSIPHY4 pre-enable b0=0x4
  post-enable b0=0x4` — bit2 arrives earlier, in the PHY
  power-up/init path (`csiphy_enable()` reset/`CTRLn` writes),
  and 0039's enable-dump `0x4` was only the first sample point.
  Same bracket on the rears: csiphy0/1 `pre 0xff → post 0x0`,
  csiphy2 `pre 0x0 → post 0x0` — the pre-enable word is not a
  stable reset value across PHYs, so the front `0x4` is not an
  unclocked-read artifact; the D-PHY front latches earliest.
  Run 11 behaviour identical to runs 4–10. Gate: modules.builtin
  539 0-delta, ov64b `ec5b799b`/imx615 `61f099b8` unchanged;
  build exit 0 first try, both repos md5 `47800f66`/series
  `ddcf023d` pre-build. Phone runs ko `2ff615a1`. Next axis:
  sample `0x10B0` earlier on csiphy4 — at `csiphy_enable()`
  power-up steps (after PHY reset/CTRL0, after CTRL6 PWRDN_B,
  after CTRL5 CLK_ENABLE) to localize which write latches bit2.
- **0042 A/B (2026-12-12, `20261212-0042-powerup-steps-ab.out`):
  NEGATIVE for "set by a `lanes_enable` write" — the front
  `b0=0x4` is constant through the entire power-up sequence.**
  ko `3862352f` hot-swapped, run 12. Sampling the named
  `CMN_CSI_COMMON_STATUSn(0) = 0x10B0` at four in-`lanes_enable`
  steps: front csiphy4 `up-ctrl5 0x4, up-reset-entry 0x4,
  up-pwrdn 0x4, up-lane-cfg 0x4` — already `0x4` at the first
  sample after the first `CTRL5 CLK_ENABLE` writel, unchanged by
  `CTRL0=0x01` reset-entry, `CTRL6=0x01 PWRDN_B` or
  `gen2_config_lanes`. Rears: csiphy0/1 `0xff×4`, csiphy2
  `0x0×4` — the word is reset/idle-state dependent (`0xff`
  reset-asserted/unclocked read, `0x0` released C-PHY idle,
  `0x4` D-PHY front). Combined with 0041's pre-enable `0x4`,
  the set moment is earlier than `lanes_enable`: `csiphy_reset()`
  (`:958/:961`) or probe/power-on. Run 12 behaviour identical
  to runs 4–11. Gate: modules.builtin 539 0-delta, ov64b
  `ec5b799b`/imx615 `61f099b8` unchanged; build exit 0 first
  try, both repos md5 `e8584c95`/series `2477562e` pre-build.
  Slip pinned: the `writel_relaxed(0x01, ... CTRLn(0))` anchor
  also occurs in `lanes_disable` — first pass inserted a stray
  5th sample (grep count `2 != 1` caught it; removal range
  off-by-one `e=idx+3`→`idx+2` asserted first). Phone runs ko
  `3862352f`. Next axis: sample `0x10B0` inside `csiphy_reset()`
  (before/after the `CTRLn(0)` `0x01→0x00` pair) and at probe
  to separate "reset latches bit2" from "power-on default".
- **0043 A/B (2026-12-12, `20261212-0043-csiphy-reset-ab.out`):
  DOUBLE NEGATIVE — `0x10B0` is `0x0` at all three `csiphy_reset()`
  points on every PHY: bit2 is neither a power-on default nor
  set by reset.** ko `db6bd36a` hot-swapped, run 13. Samples
  inside `csiphy_reset()` (pre / after `CTRLn(0)=0x1` assert /
  after `CTRLn(0)=0x0` release): all four PHYs `0x0 0x0 0x0`.
  Combined with 0041's pre-enable `0x4` (`camss-csiphy.c:310`
  bracket), the front bit2 set moment is now between
  `csiphy_reset()` and `lanes_enable` — the clock/power-domain
  setup in `csiphy_probe()`/`csiphy_runtime_resume()`
  (`camif_top`/`cxrcl1`/`phy_timer` clks, regulator). The 0042
  rears' `0xff` (pre-`CLK_ENABLE`, clock-gated read) vs `0x0`
  pattern supports the word being clock-domain dependent. Run
  13 behaviour identical to runs 4–12. Gate: modules.builtin
  539 0-delta, ov64b `ec5b799b`/imx615 `61f099b8` unchanged.
  Build slip pinned: inserting the block after the *first* line
  of the two-line `writel_relaxed(0x1, csiphy->base +` statement
  split it (`void value not ignored`, exit 2) — split-statement
  anchors must insert *before* the first line; amended `4b6ae0b7`
  both repos pre-launch. Phone runs ko `db6bd36a`. Next axis:
  sample `0x10B0` in `csiphy_runtime_resume()`/probe after each
  clk enable; the C5 re-measurement on clean `2b6924d2` is due
  soon (0035–0043 never changed run behaviour).
- **0044 A/B (2026-12-12, `20261212-0044-base-clk-mux-bracket-ab.out`):
  NEGATIVE — `base_clk_mux` is NULL on SM8650, so the reset→
  `lanes_enable` window contains ZERO MMIO writes.** ko
  `0b3ab0aa` hot-swapped, run 14. `mux-pre`/`mux-post` `0x10B0`
  samples never appear in the journal for any PHY: `camss-csiphy.c:754-764`
  maps `base_clk_mux` only for `CAMSS_8x16/8x39/8x53/8x96` and
  sets it `NULL` otherwise, so `if (csiphy->base_clk_mux)`
  never runs on SM8650. Combined with 0043 (`reset` all `0x0`)
  and 0041 (pre-enable `0x4`), the front bit2 set moment must
  be a **non-MMIO** step in `csiphy_set_power_legacy(on=1)`:
  `pm_runtime_resume_and_get` (:218), `regulator_bulk_enable`
  (:224), `clk_set_rate` (:231), `camss_enable_clocks` (:237)
  or `enable_irq` (:245) — a clock-domain/regulator state
  change, consistent with 0042's rear `0xff` (clock-gated
  read) vs `0x0` pattern. Run 14 behaviour identical to runs
  4–13. Gate: modules.builtin 539 0-delta, ov64b `ec5b799b`/
  imx615 `61f099b8` unchanged; build exit 0 first try, both
  repos md5 `325cb994`/series `8a1dcab3` pre-build. Phone runs
  ko `0b3ab0aa`. Next axis: sample `0x10B0` inside
  `csiphy_runtime_resume()` after each clk enable and after
  `regulator_bulk_enable` to name the exact non-MMIO setter.
- **C5 re-confirmed (2026-12-12, `20261212-c5-recheck-2b6924d2.out`):
  phone hot-swapped back to the accepted ko `2b6924d2` and
  Kamoso re-measured on the owner's Wayland session.**
  `timeout 32 kamoso` → `RC=124` (no crash), libcamera
  `configuring streams: (0) 1280x720-ABGR8888/sRGB` on
  `ov64b 6-0010`, `msm_csid0 +737/~32 s ≈ 23.0 fps` — same
  signature and fps band as the pre-acceptance
  `c5-kamoso-select-stream` run (`+700/~30 s`). Launch detail
  pinned: Kamoso needs the owner's session env
  (`WAYLAND_DISPLAY=wayland-1` — `wayland-0` does not exist;
  bare `sudo ssh` launches Abort with `CSID0_DELTA=0`). The
  0035–0044 chain changed nothing in the working pipeline.
  Phone now runs the acceptance ko `2b6924d2`.
- **0045 A/B (2026-12-12, `20261212-0045-power-steps-ab.out`):
  NEGATIVE — all five non-MMIO power steps read `0x10B0 = 0x0`
  on every PHY, including front CSIPHY4.** ko `09160136`
  hot-swapped, run 15. Samples after `pm_runtime_resume_and_get`
  (`:218`), `regulator_bulk_enable` (`:224`),
  `csiphy_set_clock_rates_legacy` (`:231`), `camss_enable_clocks`
  (`:237`) and `enable_irq` (`:245`): all `0x0 ×5` on CSIPHY0/1/2/4.
  The complete bracket is now 0045 (`0x0 ×5`) → 0043 (reset `0x0 ×3`)
  → **`csiphy_hw_version_read()` `:249` — `writel(BIT(1), CTRLn(6))`
  (`camss-csiphy-3ph-1-0.c:930`, the ONLY MMIO write left)** → 0041
  (pre-`lanes_enable` `0x4`). Set moment is that CTRL6 `SHOW_REV_ID`
  write or async post-reset hardware state; 0046 brackets it
  (`hwver-pre`/`hwver-post`). Run 15 behaviour identical to runs
  4–14. Gate: modules.builtin 539 0-delta, ov64b `ec5b799b`/imx615
  `61f099b8` unchanged. Build slips pinned (3 python tries):
  out-of-order block copy (regulators landed before pm),
  `while cond: a; b` putting both increments in the loop body
  (runaway → OOM `Killed`, not a compile error), and an assert
  missing the same-line-brace `if (ret < 0) {` form. Phone runs
  ko `09160136`; C5 was re-confirmed on the clean ko immediately
  before this swap.
- **0046 A/B (2026-12-12, `20261212-0046-hwver-ctrl6-ab.out`):
  NEGATIVE — `hwver-pre`/`hwver-post` around
  `csiphy_hw_version_read()`'s `writel(BIT(1), CTRLn(6))`
  (`camss-csiphy-3ph-1-0.c:930`) read `0x0` on every PHY — the
  MMIO-write hypothesis is now EXHAUSTED.** ko `078ef425`
  hot-swapped, run 16. Every `writel` in the power-up path is
  bracketed with `0x0`: 0042 (in-`lanes_enable` ×4), 0043
  (reset ×3), 0044 (`base_clk_mux` NULL), 0045 (power steps ×5),
  0046 (CTRL6 ×2) — yet 0041's pre-`lanes_enable` bracket
  (`camss-csiphy.c:310`) reads `0x4`. The front bit2 set moment
  is the **write-free gap** between `hwver-post` (end of
  `csiphy_set_power_legacy`, `:249`) and `:310` — containing
  only the sensor's own stream-on and elapsed time. Remaining:
  (a) async D-PHY level status (bit2 = live clock-lane state;
  fits 0042's rear `0xff` clock-gated reads) or (b) the sensor
  driving its CSI clock lane before `lanes_enable`. Next axis
  0047: sample `0x10B0` in `csiphy_s_stream` after
  `csiphy_set_power` returns and before `csiphy_stream_on_legacy`
  to time-order against sensor `s_stream`. Run 16 behaviour
  identical to runs 4–15. Gate: modules.builtin 539 0-delta,
  ov64b `ec5b799b`/imx615 `61f099b8` unchanged; build `exit 0`,
  both repos md5 `8d93eaca`/series `6f501b39` pre-launch. Phone
  runs ko `078ef425`.
- **0047 A/B (2026-12-12, `20261212-0047-pre-enable2-ab.out`):
  no read side effect — two `0x10B0` reads microseconds apart
  both give `0x4` on the front; the "set moment" framing was
  the wrong question.** ko `9b3258b6` hot-swapped, run 17:
  `pre-enable`/`pre-enable2`/`post-enable` = `0xff/0xff/0x0`
  (csiphy0/1), `0x0/0x0/0x0` (csiphy2), `0x4/0x4/0x4`
  (CSIPHY4). 0041's `0x4` reproduces exactly; the rears read
  `0xff` at the *same* statement 0045 sampled as `0x0`
  (`:237`), proving the word is a **live clock-domain-dependent
  status**, not a latch: its value tracks the register-file
  clock gating at the read moment, and front `bit2=0x4` is the
  D-PHY clock-lane level state once its domain is live. The
  `:249 → :310` gap contains no csiphy MMIO (only
  `get_lane_mask`/`camss_get_link_freq`), consistent. Run 17
  behaviour identical to runs 4–16. Gate: modules.builtin 539
  0-delta, ov64b `ec5b799b`/imx615 `61f099b8` unchanged; build
  `exit 0`, md5 `fd663cc1`/series `5a01191d` pre-launch.
  Anchor slip pinned: `lanes_enable(csiphy);` shorthand missed
  the real 4-arg call (`inserted 0` — always check insertion
  counts). **Methodology pivot (owner question): after 3
  anchor slips (0043/0045/0047), the next diagnostic patch
  instruments ALL `writel*/readl*(csiphy->base + ...)` sites
  in ONE count-verified build instead of one hand-picked
  anchor per round.** Phone runs ko `9b3258b6`.
- **0048 A/B (2026-12-12, `20261212-0048-all-mmio-sites-ab.out`):
  the first all-sites build resolves the front bit2 question
  by TIME — `0x0 → 0x4` across the 1-second window containing
  only the sensor's own stream-on, no CSIPHY MMIO.** ko
  `4d29476d` hot-swapped, run 18. Generator inserted an
  `0x10B0` sample after **every** `readl`/`writel`
  (incl. `_relaxed`) referencing `csiphy->base` — 12 sites in
  `camss-csiphy.c` + 72 in `camss-csiphy-3ph-1-0.c`, 48 hunks,
  counts asserted pre-diff (zero hand-picked anchors, the
  0043/0045/0047 slip class eliminated). CSIPHY4 timeline:
  `set_power_legacy` `0x0 ×5` (function has ZERO native MMIO)
  → `reset` `0x0 ×5` → `hw_version_read` `0x0 ×4` → **1 s gap
  (imx615 `s_stream` I2C)** → `stream_on_legacy` `0x4 ×2` →
  `lanes_enable` `0x4 ×10`. CSIPHY0: same early `0x0`s, then
  `stream_on` `0xff`. The named word is a **live clock-lane
  input status**, not a driver-set latch: the D-PHY front
  reports `0x4` once the sensor drives its CSI-2 clock lane;
  C-PHY rears report `0x0`/`0xff`. Run 18 behaviour identical
  to runs 4–17. Gate: modules.builtin 539 0-delta, ov64b
  `ec5b799b`/imx615 `61f099b8` unchanged. Build slip pinned
  (exit 2): the inserted comment text `readl*/writel*`
  contains `*/` and closed the C block comment mid-text
  (`'touching' undeclared`) — never embed `*/` in generated
  comments; amended `b71aec6`, md5 `ec13a76a` both repos.
  Phone runs ko `4d29476d`.
- **Acceptance state restored (2026-12-12,
  `20261212-acceptance-restore-2b6924d2.out`, run 19): phone
  hot-swapped back to the C5-accepted ko `2b6924d2` after the
  0035-0048 diagnostic chain (14 module swaps, no flash); run 19
  matches runs 4-18 exactly (ov64b 10 bufs 201098240 B csid0
  +11; lyt808/imx581/imx615 0 frames csidN +1). The diagnostic
  axis is CLOSED: `0x10B0` is a live clock-lane input status
  (0048 all-sites time-ordering), so the front C4 wall stands
  at "no CSI-2 packets at stream-on" (CSID4 +1, 0 frames). The
  next front-axis patch is a FIX candidate at the HS-entry
  level, not another sample.
- **0049 A/B (2026-12-12, `20261212-0049-vendor-normal-video-ab.out`):
  the vendor `normal_video_setting` row in the mode slot is
  NEGATIVE — `csid4 +1, 0 frames`, identical to runs 4–19.**
  Mode-table audit (`20261212-imx615-mode-table-audit.out`):
  the built `mode_3264x2448_regs` was the vendor *preview* row
  verbatim (0026) — frame length `0x0A52`=2642 *below* the
  driver's own `vblank_min` total 3098, line time
  `0x0346/0x0347=0x0000`; the driver-cited reference
  `normal_video` row (frame `0x0C1A`=3098, line time `0x0260`)
  had never been A/B'd in the mode slot (0024 swapped only the
  init block). 0049 (`826fd99`) replaced it verbatim
  (count-asserted 74→72); `imx615.ko 08c3c717` swapped via the
  i2c-unbind recipe **on top of the accepted camss `2b6924d2`**
  (only the sensor table is the variable). Run 20: ov64b csid0
  +11/201098240 B unchanged; imx615 csid4 +1, 0 frames. Gate:
  modules.builtin 539 0-delta, ov64b `ec5b799b` 0-delta, camss
  `4d29476d` (0048-identical), imx615 `61f099b8→08c3c717` (the
  variable); build exit 0, md5 `74a71181`/`85535569` both
  repos. Verdict: the vendor register-values axis (init row
  0024 + mode row 0049) is exhausted at 455 MHz; remaining
  front axes: DTS link-frequency/lane cells, CSID D-PHY lane
  mapping, sensor power/reset timing. Phone: accepted camss
  `2b6924d2` + imx615 `08c3c717`.
- **0050 A/B (2026-12-12, `20261212-0050-normal-video-2lane-ab.out`):
  the DT audit's lane-mismatch hypothesis is NEGATIVE too —
  `normal_video` row with `0x0303=0x02` matched to the live
  `data-lanes=<0 1>` endpoint still gives `csid4 +1, 0 frames`.**
  DT endpoint audit (`20261212-imx615-dt-endpoint-audit.out`,
  zero-build): live `/proc/device-tree` + decoded snapshot
  agree — `data-lanes=<0 1>`, `link-frequencies=0x16432860`
  (373.5 MHz), matching driver constants `:70-71`; the 0049
  row wrote sensor `0x0303=0x04` (4 lanes) across that DT.
  0050 (`60a27a7`, 1 hunk, count-asserted) flipped that one
  value; `imx615.ko 8bd576f8` swapped on accepted camss
  `2b6924d2`, run 21. Gate: modules.builtin 539, camss
  `4d29476d`, ov64b `ec5b799b` all 0-delta; build exit 0, md5
  `3741f3e7`/`808e1372`. Process slip pinned: the first gate
  call raced *ahead* of the `waffle-wait` verdict and read the
  previous build's ko (`08c3c717`, stale mtime `04:34:52` <
  install `04:35:00`) — gate only after the verdict
  notification. Combined with 0024/0025/0026/0049, the imx615
  mode/init **table** axis is now exhausted at both endpoint
  configs; remaining front axes: `0x0112/0x0113` MIPI-PHY
  timing block vs the D-PHY settle/T terms at 373.5 MHz,
  CSID4 D-PHY config, `imx615_power_on` reset/inclk delays.
  Phone: accepted camss `2b6924d2` + imx615 `8bd576f8`.
- **0051 A/B (2026-12-12, `20261212-0051-30ms-settle-vendor-row-ab.out`):
  the post-0x0100 settle delay is NEGATIVE on the vendor row —
  `csid4 +1, 0 frames` with `usleep_range(30000, 35000)`.**
  The planned `0x0112/0x0113` PHY-timing A/B was dropped by
  evidence: that pair is a constant `0x0A` in *all 10* vendor
  tables (`imx615-mtk.c` :1001/1087/1172/1248/1334/1419/1494/
  1570/1674/1749) — no grounded alternative value exists, so
  no arbitrary target. The grounded timing variable was 0021's
  rationale (sensor ACKs `0x0100` over I2C yet CSID4 rx=0:
  D-PHY may need >12 ms to leave Stop), which run 4/0023 only
  ever tested on the DaDDevil baseline row. 0051 (`434f142`,
  1 hunk, count-asserted) applied it to the 0050 vendor
  normal_video 2-lane row; `imx615.ko 50339275` swapped on
  accepted camss `2b6924d2`, run 22. Gate: modules.builtin
  539, camss `4d29476d`, ov64b `ec5b799b` all 0-delta; ko
  mtime `04:43:12` verified *after* the verdict (0050 race
  lesson); md5 `e348b771`/`c6ca6d62`. Verdict: mode/init
  tables + post-streaming delay are both closed sensor-side;
  remaining un-varied axes: `imx615_power_on` regulator/
  reset/inclk sequencing vs the vendor power spec, and
  CSID4-side D-PHY config. Phone: accepted camss `2b6924d2`
  + imx615 `50339275`.
- **0052 A/B (2026-12-12, `20261212-0052-power-on-delays-ab.out`):
  `imx615_power_on` t0/t4 at datasheet minima is NEGATIVE —
  `csid4 +1, 0 frames`.** Zero-build power_on audit
  (`20261212-imx615-power-on-audit.out`): live
  `/proc/device-tree` `assigned-clock-rates=0x366e01`
  (57073409 ≈ 24.0 MHz) confirms the MCLK the vendor pclk
  math assumes IS delivered (wrong-inclk ruled out); the MTK
  reference has no power C code (`SensorResetDelayCount=5`
  “not use” `:2480-2481`), so no vendor constant to copy —
  the grounded targets were the driver's own cited minima
  (t0 ≥ 0.5 us, t4 ≥ 10 ms), never A/B'd. 0052 (`2a53216`,
  1 hunk, counts 1+1): `(2000,3000)→(1000,1100)`,
  `(12000,15000)→(10000,10500)`; `imx615.ko e594ad22` on
  accepted camss `2b6924d2`, run 23. Gate: modules.builtin
  539, camss `4d29476d`, ov64b `ec5b799b` 0-delta; md5
  `550f6910`/`88ce45ce`. **Sensor-side axes are now ALL
  closed**: tables (0024/0025/0026/0049/0050), post-0x0100
  settle (0023/0051), power_on (0052), CSIPHY registers
  (0035–0048). The only un-varied axes are HOST-side and
  need a flash (owner): DT endpoint 4-lane/455 MHz cells +
  CSID4 D-PHY config. Phone: accepted camss `2b6924d2` +
  imx615 `e594ad22`.
- **0053 flash batch prepared (2026-12-12,
  `20261212-0053-flash-prepared.out`): the vendor-native
  4-lane DT endpoint is built, decoded and snapshotted —
  awaiting the OWNER flash.** Last un-varied axis class
  after sensor-side closure (tables 0024–0050, settle
  0023/0051, power_on 0052) and CSIPHY closure (0035–0048):
  `&imx615_ep` `data-lanes=<0 1 2 3>` +
  `link-frequencies=455000000` (base dts `:1704-1708`) with
  patch 0053 constants the probe *forces* to match
  (`:1119/:1134`) and mode row `0x0303→0x04` (0020 Sony
  mapping) — one coherent config, `48879c2`. Built install
  DTB **decoded**: `fdtget … data-lanes = 0 1 2 3`,
  `link-frequencies = 0 455000000`; snapshot
  `fap-boot_b.img 2754bc2c…` + `install.dtb 19840b1f…`
  (`SHA256SUMS -c` clean, `20261212-0053-4lane-455/`);
  post-reboot `imx615.ko e8e9e553` staged on the phone.
  Two slips pinned: (1) the first chain emitted a
  fresh-timestamped DTB with the OLD cells — a dtsi-only
  change must be scp'd to the builder too (sha gate alone
  would pass it; the `fdtget` cell decode caught it);
  (2) `$TS` inside inner single quotes expanded empty ->
  `waffle-wait` polled a nonexistent path and returned its
  own 124 while the job exited 0. Phone still runs accepted
  camss `2b6924d2` + imx615 `e594ad22` until the flash.
- **0053 A/B (2026-12-12, `20261212-0053-4lane-455-ab.out`,
  OWNER flash + reboot): the vendor-native 4-lane/455 MHz
  DT configuration is NEGATIVE — `csid4 +1, 0 frames`,
  identical to runs 4–23, while the rear stays `+11`/201 MB
  on the new DTB.** Live DT verified post-boot
  (`<0 1 2 3>`, `0x1b1ebfc0`). Boot pinned the predicted
  coupling: the pre-swap rootfs ko (0052, `NUM_DATA_LANES=2`)
  failed probe `-22` (“number of CSI2 data lanes 4 is not
  supported”) until `imx615-0053.ko e8e9e553` was swapped
  (“identified 0x0615”). Rear cold-boot `ov64b -110` (known
  flakiness class) recovered by i2c re-bind — the first
  probe attempt was VOID (0-link graph, `Unable to parse
  link`); run 24 after binding all four sensors is valid.
  Slip pinned: **never `rmmod qcom_camss` on the phone** —
  the attempt ended in a ~1 s panic boot (`panic=5`);
  recover by re-binding sensor devices instead. With this,
  the whole A/B matrix (sensor tables ×2, settle, power_on,
  DT 2-/4-lane, CSIPHY registers) converges on the same
  wall; un-explored: CSID4 internal D-PHY config, physical
  layer, vendor CCI init extras. Phone: accepted camss
  `2b6924d2` + imx615 `e8e9e553` + `ov64b ec5b799b`.
- **2026-12-12 init-block audit (`20261212-imx615-init-block-audit.out`,
  zero-build) CORRECTS the 0053 "matrix exhausted" claim: the
  count-verified diff of our `imx615_init_regs` (238 pairs) vs
  vendor `imx615_init_setting` (`imx615-mtk.c:751-997`, 239
  pairs) shows `0xBCF1,0x00` — the vendor's last pair, `:996`
  "//disable embedded line", written exactly once in the
  file — was never written by ANY run (0024's "238-pair
  verbatim" extraction missed it too), plus an undocumented
  fab-0xb4-only delta `{0x574B,1},{0x5765,33}` (`imx615.c:381
  /:923`, DaDDevil `:382-383`) that the vendor file never
  mentions (grep `fab` = 0 hits), and an extra `0xE186`.
  Embedded-line ON fits the wall mechanistically (lanes alive
  + `csid4 +1` + 0 frames through the RDI0 VC/DT filter).
  Also closed for free: PM8010 rails decode (`avdd ldo4`
  = 2.8 V, `dovdd ldo3` = 1.8 V, shared with the working
  rear), `bus-type` default D-PHY, `qcom,sm8650-camss` SoC
  match → `lane_regs_sm8650`, CSID gen2 auto lane_cnt
  (`camss-csid-4-7.c:97`). Next: 0054 add `0xBCF1,0x00`,
  0055 drop the fab2 delta — both module-only, no flash.**
- **0054 A/B (2026-12-12, `20261212-0054-bcf1-embedded-line-ab.out`,
  module-only, NO flash): writing the vendor's missing
  `0xBCF1,0x00` "disable embedded line" pair at the vendor
  position (last, `imx615-mtk.c:996-997`) is NEGATIVE —
  `csid4 +1, 0 frames`; rear `+11`/201 MB control intact.**
  Gate after verdict: build `1797074695` exit 0, camss
  `4d29476d`/ov64b `ec5b799b` 0-delta, `modules.builtin` 539,
  `imx615.ko e8e9e553 → 4c76e65a` (the variable), ko md5
  `a62f7809` verified on both hops. Pre-build `git apply
  --check` forward OK on the byte-identical 0053 tree (the
  `-R` reverse dry-run correctly fails pre-build — nothing to
  reverse; forward is the valid pre-build orientation).
  Journal nuance pinned: `status1 Ln0=0x1` this run vs `0x5`
  at run 24 — per-run sample difference, verdict unchanged.
  The embedded-line hypothesis is dead as a sole cause; next
  audit axis: 0055 drop the ungrounded fab-0xb4 delta
  `{0x574B,1},{0x5765,33}`. Phone: camss `2b6924d2` +
  imx615 `4c76e65a` + `ov64b ec5b799b` on the 0053 DTB.
- **0055 A/B (2026-12-12, `20261212-0055-drop-fab2-delta-ab.out`,
  module-only, NO flash): dropping the ungrounded
  fab-0xb4-only delta `{0x574B,1},{0x5765,33}`
  (`imx615.c:923` block removed) is NEGATIVE — `csid4 +1,
  0 frames`; rear `+11`/201 MB intact.** Gate after verdict:
  build `1797075034` exit 0, camss `4d29476d`/ov64b
  `ec5b799b` 0-delta, `modules.builtin` 539, `imx615.ko
  4c76e65a → 3cdaee95` (the variable), ko sha identical
  mini → phone. With 0054 + 0055 both measured, **every
  deviation listed by the count-verified init-block audit is
  now varied** (pair-set gap `0xBCF1`, `fab2` delta, value
  diffs via 0024; `0x0100` benign; CCI write ACK proven by
  absence of `failed to set init/mode registers` dev_err);
  the sensor's register surface is exhaustively grounded.
  `status1 Ln0=0x5` again (run 25's `0x1` confirmed as
  sample noise). Live hypotheses shift to: physical FPC lane
  mapping, vendor HAL/OTP init outside the C file, and the
  vendor-absent `0xE186,0x36` extra (last untested extra).
  Phone: camss `2b6924d2` + imx615 `3cdaee95` + `ov64b
  ec5b799b` on the 0053 DTB.
- **0056 A/B (2026-12-12, `20261212-0056-drop-0xe186-ab.out`,
  module-only, NO flash): removing the vendor-absent extra
  `0xE186,0x36` is NEGATIVE — `csid4 +1, 0 frames`; rear
  `+11`/201 MB.** Gate after verdict: build `1797075418`
  exit 0, camss `4d29476d`/ov64b `ec5b799b` 0-delta,
  `modules.builtin` 539, `imx615.ko 3cdaee95 → df9c6b84`
  (the variable). **The init-block audit list is now FULLY
  measured** — `0x0100` (benign), `0xBCF1` (0054), `0xE186`
  (0056), value diffs (0024), `fab2` delta (0055): no
  un-varied software register axis remains. Zero-build
  closure pinned: the flashed `imx615_ep remote-endpoint
  <0x5e>` resolves to `isp@acb6000/ports/port@4` = CSIPHY4
  (awk parent-walk of the decoded DTB) — the vendor DT wires
  `camera@10` to the PHY every A/B drove, killing the
  "wrong PHY in DT" loophole with zero physical access.
  `status1 Ln0=0x5` across runs 24/26/27 (run 25's `0x1`
  definitively noise). Safety: owner directive codified as
  **AGENTS.md rule `18de763`: no physical teardown by
  agents** — the front camera sits behind a BTB connector
  under the motherboard (service manual: unscrew, lift
  bottom-to-top; display connector + adhesive in the path);
  disassembly is owner-only after all zero-touch axes are
  exhausted. Phone: camss `2b6924d2` + imx615 `df9c6b84` +
  `ov64b ec5b799b` on the 0053 DTB.
- **0057 DIAGNOSTIC (2026-12-12, `20261212-0057-streaming-readback-diagnostic.out`,
  module-only, NO flash): zero-variable CCI read-back after
  stream-on — `0x0100=0x01 (ret 0)` proves the sensor DID
  latch streaming (no auto-standby), but `0x0303=0x02 (ret 0)`
  — the sensor reports **2 data lanes** while our 0053 mode
  row writes `0x0303=0x04` and the host DT drives 4
  (`<0 1 2 3>`). The wall direction flips: sensor-2-vs-host-4
  lane mismatch, not "sensor never starts".** Ordering proof
  pinned: the readback lands between `.s_stream` and the
  CSIPHY4 `enabled` line (12:51:08), so it is the sensor's
  own view at stream time. `0x0303` is the Sony standard
  lane-count register; all 10 vendor MTK rows write `0x04`
  (0020), yet this module's silicon says `0x02` — consistent
  with `status0 CLK=0` + `csid4 +1, 0 frames`. Gate: build
  `1797076174` exit 0, camss `4d29476d`/ov64b `ec5b799b`
  0-delta, `modules.builtin` 539, `imx615.ko df9c6b84 →
  8f532651`; ko sha identical mini → phone. Process slip
  pinned: first generation ate the C string's `\n` into a
  real newline (invalid C) — caught by diff review pre-build.
  Next reversible axis: 0058 write `0x0303=0x02` in the mode
  rows (module-only; a DT `data-lanes = <0 1>` flash would
  also stay reversible without opening the phone). Phone:
  camss `2b6924d2` + imx615 `8f532651` + `ov64b ec5b799b`.
- **0058 A/B (2026-12-12, `20261212-0058-mode-0303-0x02-ab.out`,
  module-only, NO flash): writing `0x0303=0x02` in the active
  2448 row to match the module's read-back is NEGATIVE —
  `csid4 +1, 0 frames`; rear `+11`/201 MB.** The 0057
  read-back self-verified the write (`0x0303=0x02 ret 0` by
  design now, `0x0100=0x01`), yet `status0 CLK=0x0` persists
  across runs 24–29: sensor believes it streams, host PHY is
  enabled (`status1 CLK=0x1`), but **no LP→HS clock-lane
  transition ever arrives**. Gate: build `1797076446` exit 0,
  camss `4d29476d`/ov64b `ec5b799b` 0-delta, 539, `imx615.ko
  8f532651 → 13b3a0a3`. Zero-build addendum pinned in the
  audit file: the inactive `3264x1856` row contains
  **duplicate register pairs** (`0x0303 0x04→0x02`, `0x0306
  0x01→0x00`, `0x030b 0x02→0x01`, `0x030f 0xc7→0x63` —
  last-write-wins), another un-audited DaDDevil table
  artifact. Remaining reversible axes: (a) sensor MIPI-Tx
  power-up ordering/OTP gating, (b) CSIPHY4 lane-pin/FPC
  mapping (host DT/ko), (c) D-PHY vs C-PHY `bus-type`
  (DT-flash reversible). Phone: camss `2b6924d2` + imx615
  `13b3a0a3` + `ov64b ec5b799b`.
- **0059 A/B (2026-12-12, `20261212-0059-csiphy4-2-lane-mask-ab.out`,
  camss ko swap + OWNER reboot, NO flash): clamping the D-PHY
  `ctrl5` data-lane loop to 2 lanes for CSIPHY4 (`id==4` guard)
  is **NEGATIVE — with a decode correction that changes how
  every earlier run is read**. Runs 30/31 were VOID (`modprobe
  qcom_camss` on the loaded module is a silent no-op — never
  `rmmod`-able per run-24 rule; v1 also clamped the wrong site,
  `csiphy_get_lane_mask`, which the D-PHY path recomputes at
  `:1874`); the owner reboot loaded on-disk `432602b7` and run
  32 measured: `CSIPHY4 enabled: ctrl5=0x85` (clamp live,
  `0x80|BIT(0)|BIT(2)` — the patch comment's `0x81` was an
  arithmetic slip, code correct) and **`status1: CLK=0x1
  Ln0=0x5 Ln1=0x5 Ln2=0x0 Ln3=0x0` — the first A/B to
  observably move a CSIPHY4 status word**, proving `status1
  Ln` is the *enable mask echo*, not lane activity (runs 4-31
  `Ln=0x5` meant "enabled", retrospective correction pinned).
  `status0 CLK=0x0` + `csid4 +1, 0 frames` despite
  `0x0303=0x02` matching `ctrl5=0x85`: clock-lane pair still
  electrically silent. Rear re-PASS `+11`/201 MB on the NEW
  camss `432602b7` (guard held). Cold-boot C3 flake hit again
  (`ov64b 6-0010` unbound → three others 0-link; recovered by
  i2c `bind`). Phone now runs the 0059 camss (not the
  `2b6924d2` lineage; restorable by file copy + reboot, no
  flash). Remaining reversible axes: DT `data-lanes`
  permutation flash (clock routing) or vendor-HAL/OTP Tx
  power-up ordering.
- **0060 flash batch prepared (2026-12-12,
  `20261212-0060-flash-prepared.out`, no flash yet — OWNER
  action): the last host-side mapping axis — DT
  `data-lanes <0 1 2 3> → <1 2>` on `&imx615_ep` (repo
  `58d0228`) tests hypothesis (b) "FEEDCFG/lane-pin mapping
  vs the FPC's physical lane pairing" after 0059's
  `ctrl5=0x85` NEGATIVE. Single variable: patch 0060
  (`a2f9cb43`) is only the probe-`:1154` equality mirror
  (`IMX615_NUM_DATA_LANES 4→2`); link-frequencies 455 MHz,
  camss `432602b7`, ov64b `ec5b799b` 0-delta;
  `modules.builtin` 539. fdtget decode of the built
  install DTB: `data-lanes = <0x01 0x02>`,
  `remote-endpoint <0x5e>` (CSIPHY4) intact — the 0053
  stale-dtsi guard (dtsi scp'd + md5 `36881839` both sides).
  Snapshot `20261212-0060-dt-lanes-12/`: `fap-boot_b.img
  bda953f2…` (201326592 B) + `install.dtb 097c864a…`,
  SHA256SUMS clean; ko staged `imx615-0060.ko 18856b36` +
  `swap-imx615-0060.sh`. Reversible without opening the
  phone (re-flash + reboot). Predicted: `ctrl5=0x94`,
  `status1` echo `Ln0=0 Ln1=5 Ln2=5 Ln3=0` (run-32 decode
  re-check); the probe is any non-zero `status0 Ln1/Ln2` LP
  bit → (b) confirmed, all-zero → leaves (a) Tx ordering /
  (c) C-PHY.
- **0060 A/B (2026-12-12, `20261212-0060-dt-lanes-12-ab.out`,
  owner flash `fap-boot_b.img bda953f2` + reboot + ko swap
  `18856b36`): front DT `data-lanes <1 2>` came back
  `ctrl5=0x85` — **same-day addendum resolves the pinned
  tension: FULL VOID on hypothesis (b), my `lane_base=1`
  reading was a DECODE ERROR**. The override `&imx615_ep`
  only ever touched the sensor-side endpoint (phandle
  `0x10e`); `dtc` of the flashed DTB shows the CSIPHY-side
  endpoint camss actually parses — `isp@acb6000 port@4`,
  phandle `0x5e` — still `data-lanes = <0x00 0x01 0x02
  0x03>`. One model fits runs 4–33 with `lane_base=0`
  throughout: isp `<0 1 2 3>` → `0xd5` unclamped, `0x85`
  under the 0059 clamp — the one-position FPC offset was
  never on the wire and the fdtget gate only verified the
  sensor endpoint. Sensor-side `<1 2>` count still drives
  the cold-boot `-22 :1154` equality (ko `NUM=2` needed).
  **v2 recipe (grounded)**: base DT labels it `csiphy4_ep`
  (`sm8650-oneplus-waffle.dts :1519`) → override
  `&csiphy4_ep { data-lanes = <1 2>; }` → predicted
  `ctrl5=0x94`, `status1 Ln1=Ln2=0x5`. `status1` grounding
  stands (five per-lane `0xc4` instances; `Ln1=0x5` fits
  the mask-echo model, `Ln0 0x5→0x0` shift unexplained).
  Cold-boot transient as predicted; rear PASS `+11`/201 MB
  on the new DTB; `status0` still all-zero. Phone: DTB
  sensor `<1 2>`/isp `<0 1 2 3>`, camss `432602b7`, imx615
  `18856b36`, ov64b `ec5b799b`; previous image restorable
  by re-flash.
- **0060 v2 flash batch prepared (2026-12-12,
  `20261212-0060v2-flash-prepared.out`, no flash yet —
  OWNER action): the CORRECTED (b) probe —
  `&csiphy4_ep { data-lanes = <1 2>; }` (base DT label
  `sm8650-oneplus-waffle.dts :1519`), the endpoint camss
  actually parses, after the v1 addendum proved the first
  flash only moved the sensor endpoint. dtsi md5 `a2ea39d6`
  md5-identical both sides pre-launch; patch `0060`
  `a2f9cb43`/series `0e4779c3` unchanged — no ko rebuild
  (`imx615 18856b36`, camss `432602b7`, ov64b `ec5b799b`
  0-delta; phone already staged). Chain pid 3533135, log
  `/tmp/waffle-dtb-1797080558.log`, 0060 applied :49.
  Built-DTB gate decodes BOTH endpoints: isp `port@4`
  (`0x5e`) `data-lanes <0x01 0x02>` (the variable), sensor
  (`0x10e`) `<0x01 0x02>`/455 MHz 0-delta. Snapshot
  `20261212-0060v2-csiphy4-ep-lanes-12/`: `fap-boot_b.img
  35396703…` (201326592 B) + `install.dtb f91c5c55…`,
  SHA256SUMS clean on builder AND workstation (owner
  flashes local). No cold-boot `-22` expected this time
  (sensor endpoint unchanged, rootfs ko already `18856b36`
  from run 33's swap). Predicted: `ctrl5=0x94`, `status1`
  echo `Ln1=Ln2=0x5`; probe = any non-zero `status0
  Ln1/Ln2` LP bit → (b) confirmed, all-zero → (a)/(c).
  Reversible: re-flash v1 `bda953f2` + reboot.
- **0060 v2 A/B (2026-12-12, `20261212-0060v2-csiphy4-ep-ab.out`,
  owner flash `fap-boot_b.img 35396703` + reboot): DT
  `data-lanes <1 2>` on the **corrected endpoint**
  (`&csiphy4_ep`, isp `port@4`, phandle `0x5e`) — **both
  host-side predictions HIT, hypothesis (b) NEGATIVE**:
  `ctrl5=0x85 → 0x94` exactly as the runs 4–33 parse model
  (v1 addendum, `lane_base=0`, pos 1,2) predicts, and
  `status1 Ln1=Ln2=0x5` per the enable-mask echo — the
  model is now confirmed end to end. But `status0`
  `CLK=0x0 Ln0-3=0x0` again: physical receivers on pos
  1,2, still zero LP edges — the FPC-offset story is
  falsified on the right endpoint; all host-side DT
  mapping axes exhausted (`<0 1>`, `<0 1 2 3>`,
  sensor-only `<1 2>`, isp `<1 2>`). New pinned
  side-observations: `status0 b0=0xff` at every pre-reset
  power-up sample (floating/unpowered pins, not activity),
  `cmn-status11 s11=0x94` = another ctrl5 echo, `s3/b3
  0x0→0x20` and `b6/b9` transitions at disable — none is
  the live word. Cold boot clean (no `-22`, all four
  entities 1 link, no bind recovery); rear control PASS
  `+11`/201 MB. Live axes now: (a) vendor-HAL/OTP Tx
  power-up ordering, (c) `bus-type` C-PHY DT flash. Phone:
  DTB isp+sensor `<1 2>`/455 MHz, camss `432602b7`,
  imx615 `18856b36`, ov64b `ec5b799b`; v1 `bda953f2`
  restorable by re-flash.
- **(a) OTP power-up ORDER audit closed the vendor-
  sequence hypothesis (2026-12-12, `20261212-imx615-otp-
  qsc-order-audit.out`, zero-build research lift): the MTK
  reference (`imx615mipiraw_Sensor.c` md5 `8f020d7b`) does
  stage a 1560-byte QSC block from module EEPROM `0xE00..
  0x1417` → sensor `0xC500..0xCB17` at probe (`:277-301`,
  `:1995`) but pushes it (`write_sensor_QSC` `:303-311`,
  flag EEPROM `0x1418==1`) from exactly ONE call site —
  `custom3()` `:2364` — never in preview/normal
  power-up (`sensor_init` `:1855`, `get_info` `:2469`
  metadata-only, `streaming_control` `:661` = `0x0100`
  alone); our driver writes no `0xC5xx` (grep zero) and
  the init cells `0x0136/0x0137/0x0111` are byte-
  identical (`:754-760` vs driver `:140-144`). Verdict:
  no grounded (a) A/B remains → proceed to (c).
- **0061 flash batch prepared (2026-12-12, `20261212-0061-
  flash-prepared.out`, no flash yet — OWNER action): the
  last live hypothesis (c) — `bus-type = <2>` (C-PHY) on
  BOTH DT endpoints (sensor `0x10e` + isp `0x5e`, the v2
  lesson), `data-lanes <1 2>`/455 MHz 0-delta; patch 0061
  (`81d98b7d`) mirrors the ko default `imx615.c :1106`
  DPHY→CPHY because fwnode `:480/:491-496` returns `-ENXIO`
  on DT/driver disagreement. Build 1797081615: `imx615.ko
  18856b36 → e6a225ad` (variable), camss `432602b7`/
  ov64b `ec5b799b` 0-delta, `modules.builtin` 539; chain
  pid 3577752, 0061 applied `:50`; built DTB decoded
  `bus-type = <0x02>` on both endpoints. Snapshot
  `20261212-0061-cphy-bus-type/` + ko staged `imx615-
  0061.ko e6a225ad` + `swap-imx615-0061.sh`. Expected
  transient: on-disk `18856b36` (DPHY default) → sensor
  probe `-ENXIO` until the swap. Readout moves to the
  C-PHY words: `enable settle cphy=1`, `cphy-lane-status
  Ln0-2`, ctrl5 = `csiphy_get_lane_mask` (3ph `:1876-
  1877`) — the D-PHY status0/1 model doesn't apply
  verbatim; probe = csid4 frames or non-zero
  `cphy-lane-status` → (c) confirmed; still-zero leaves
  the closed-source QC HAL. Reversible: re-flash `35396703`.
- **0061 v1 flash NEGATIVE-BY-VOID + retrospective
  correction (2026-12-12, `20261212-0061-cphy-bus-type-
  ab.out`, OWNER flashed `20261212-0061-cphy-bus-type/`):
  `bus-type = <2>` was a DECODE ERROR of this tree's
  `enum v4l2_fwnode_bus_type` (`v4l2-fwnode.h :171-181`:
  GUESS=0, CSI2_CPHY=**1**, CSI1=**2**, CCP2=3, CSI2_DPHY=
  4 — the MIPI DT binding doc's 1=DPHY/2=CPHY numbering
  does NOT apply). Cell `<2>` parsed as CSI-1 →
  `qcom-camss acb6000.isp: Unsupported bus type 3`
  (`camss.c :4706`) → probe `-22`, `media-ctl` lists NO
  entities, ZERO observations on (c); imx615 `-ENXIO`
  (patch 0061 ko preset CPHY vs DT). RETROSPECTIVE FIX
  for runs 4–34 decodes: the base board DT writes
  `bus-type = <1>` + `<0 1 2>` on csiphy0/1/2_ep +
  imx581/lyt808/ov64b endpoints (`sm8650-oneplus-waffle.
  dts :1489-1493/:1519-area/:1667-1671`) — the REAR
  C5-accepted path has ALWAYS been C-PHY (0040-era
  journal `CSIPHY0 enable settle: ... cphy=1`); the front
  `csiphy4_ep`/`imx615_ep` carry NO bus-type cell in the
  base DT → fwnode `:239-241` defaults an absent cell to
  D-PHY, so the cphy=0 and every D-PHY ctrl5/status0
  decode in runs 4–34 stay valid. Phone camera DOWN
  (no graph) until v2 or re-flash of 0060 v2 `35396703`.
- **0061 v2 flash batch prepared (2026-12-12, this
  entry): hypothesis (c) again with the CORRECT cells —
  `bus-type = <1>` + `data-lanes = <0 1 2>` on BOTH
  front endpoints, byte-for-byte the rear C5 spelling.
  camss `:4703` sets `is_cphy`, `:4705` accepts CPHY for
  `CAMSS_8650`, `:4716` hard-requires exactly 3 data
  lanes (silent `-EINVAL` otherwise), so patch 0061 v2
  (`e5b42cb0`) mirrors the ko TWICE: `:1106` default
  DPHY→CPHY (fwnode `:491-496` `-ENXIO` guard) +
  `IMX615_NUM_DATA_LANES 2 → 3` (`:1154` equality, the
  0053/0060 pattern; forward-check = replay series
  0001–0060 on the reset tree, `git apply --check` OK —
  the standalone check must match the post-0060 state,
  pinned lesson). dtsi `3b003a39`. Pinned coupling
  (0049-confounder class): the mode row keeps
  `0x0303=0x02` (0058 live) while the DT/ko COUNT moves
  to 3 — 0020 grounded 0x0303 as the D-PHY lane count;
  under C-PHY the count cells serve camss `:4716`, not a
  re-grounded 0x0303 claim. link-frequencies 455000000
  byte-identical (unit becomes symbols/s under C-PHY —
  part of the one bus-type variable). Readout: `enable
  settle: ... cphy=1` on CSIPHY4, ctrl5 =
  `csiphy_get_lane_mask` (3ph `:1876-1877`), live
  C-PHY words `cphy-lane-status Ln0-2` + cmn-status0/
  6-15 — the D-PHY status0/1 0xc4 model does NOT apply
  verbatim. Probe: csid4 frame delta > 0 or non-zero
  `cphy-lane-status` → (c) confirmed (front C-PHY like
  the rear); still-zero leaves (a), audit-closed, as the
  remainder. Reversible: re-flash 0060 v2 `35396703`.
- **0061 v2 NEGATIVE + the C-PHY symbol-rate gate
  grounded (2026-12-12, `20261212-0061v2-cphy-bus-type-
  ab.out`, run 36, OWNER flash of `20261212-0061v2-cphy-
  bus-type-1/`): with the CORRECT cells (`bus-type = <1>`
  + `<0 1 2>` both endpoints) the front DT now parses
  (camss `:4703` is_cphy=1, `:4705` CAMSS_8650 OK,
  `:4716` num_data==3 OK) and the ko mirror (`:1106`
  CPHY + `:1154` NUM=3) probes (`Sony IMX615 sensor
  identified successfully (id 0x0615, fab 0xb4)` at
  15:21:58) — but stream-on dies at a NEW SILENT host
  gate: `camss-csiphy.c :421-424` `is_cphy &&
  !((link_freq > 1000000000 && <= 1500000000) ||
  (link_freq > 1800000000 && <= 2500000000)) -> -EINVAL`.
  The retained 455 MHz is outside both windows →
  `VIDIOC_STREAMON returned -1 (Invalid argument)`,
  csid4 `+1`/0 frames, and the CSIPHY4 ladder stops at
  `hwver-post` (24 prints, NO `enable settle`/
  `cphy-lane-status`). The D-PHY path (runs 4–34) has no
  such range check. New C3-class observation: while
  imx615 was `-ENXIO`-absent pre-swap, ALL FOUR sensor
  entities showed `1 pad, 0 link` (camss async notifier
  incomplete — rear included, not the ov64b bind flake);
  the swap resolved it, and then all four showed
  `1 link`. Rear control PASS `+11`/201098240 B on the
  v2 DTB; rear CSIPHY1/2 `enable settle: ... cphy=1`
  (`link_freq=2412800000`/`1422400000`) re-confirm the
  retrospective C-PHY correction. Note `camss_get_link_freq`
  (`camss.c :4551-4561`) reads the SENSOR subdev's
  `V4L2_CID_LINK_FREQ` menu — built from the ko constant
  `link_freq[] :130` — so the ko, not the DT cell, is the
  number the gate validates (the cell only needs to pass
  probe `:1168-1174` membership).
- **0061 v3 flash batch prepared (2026-12-12,
  `20261212-0061v3-flash-prepared.out`, no flash yet —
  OWNER action): ONE new cell — `link-frequencies
  /bits/ 64 <1050000000>` on `&imx615_ep` (the rear's
  in-window value) + ko mirror `IMX615_LINK_FREQ
  455000000 → 1050000000` (`a825c10d`, the `:1168-1174`
  membership equality, 0053 pattern); `bus-type <1>`/
  `data-lanes <0 1 2>`/mode rows/camss `432602b7`
  0-delta. Build 1797085918 (38 patches, `:50`):
  `imx615.ko 661c6b50 → 3a80f863` (variable), camss/
  ov64b 0-delta, `modules.builtin` 539; chain pid
  4007489; built DTB decoded `link-frequencies
  <0x00 0x3e95ba80>` = 1050000000 + `bus-type <0x01>`
  both endpoints. Snapshot `20261212-0061v3-cphy-1050mhz/`
  + ko staged `imx615-0061v3.ko 3a80f863` +
  `swap-imx615-0061v3.sh`. NEW transient class pinned:
  the on-disk v2 ko's menu `{455}` lacks the flashed
  `1050` → probe `-EINVAL` (not `-ENXIO`) until the
  swap. Run 37 predictions: CSIPHY4 `enable settle:
  link_freq=1050000000 ... cphy=1`, `ctrl5 =
  csiphy_get_lane_mask` (3ph `:1798-1816`: `BIT(pos*2+1)`
  per lane → `0x2A`), live `cphy-lane-status Ln0-2` +
  cmn-status0/6-15; probe = csid4 frames or non-zero
  `cphy-lane-status` → (c) gets its first HW observation,
  still-zero with the enable confirmed → (c) falsified
  with correct cells + legal rate, leaving (a) audit-
  closed. Reversible: re-flash 0060 v2 `35396703`.
- **0061 v3 NEGATIVE — hypothesis (c) FALSIFIED, the
  three-branch list is EXHAUSTED (2026-12-12,
  `20261212-0061v3-cphy-1050mhz-ab.out`, run 37, OWNER
  flash of `20261212-0061v3-cphy-1050mhz/`): with the
  in-window symbol rate (`link-frequencies /bits/ 64
  <1050000000>` + ko `IMX615_LINK_FREQ 1050000000`,
  `3a80f863`) the `:421-424` gate passes and CSIPHY4
  completes its FIRST full C-PHY enable ladder (222
  prints vs run 36's 24): `enable settle:
  link_freq=1050000000 timer_clk=400000000
  settle_cnt=0x1d cphy=1` + `enabled: settle_cnt=53
  ctrl0=0xe ctrl5=0x2a ctrl7=0x7a` — `ctrl5 = 0x2a` is
  EXACTLY the predicted `csiphy_get_lane_mask`
  (`:1798-1816` `BIT(pos*2+1)` for `<0 1 2>` =
  BIT1|BIT3|BIT5) and `s11=0x2a` is the same mask echo.
  STREAMON succeeds (no `-1 EINVAL`), yet EVERY live
  word is zero: `enable cphy-lane-status: Ln0=0x0
  Ln1=0x0 Ln2=0x0`, `cmn-status0 s0-5=0x0`,
  `cmn-status6-15=0x0`, irq banks 0-10 all `0x0`, csid4
  `+1`/0 bytes. Decision rule met: host enable
  confirmed + still-zero lane status → (c) falsified
  with the correct enum cells AND a legal rate. Honest
  bounds: the ko's I2C mode rows stay the D-PHY-
  grounded vendor table (0x0303=0x02) — 1050 MHz is the
  ko `V4L2_CID_LINK_FREQ` menu constant for the host
  gate, not a re-grounded sensor-emission claim
  (0049-class coupling). Transients re-confirmed on
  this cold boot: on-disk v2 ko menu `{455}` vs flashed
  cell `1050` → probe `-22` (not `-ENXIO`) exactly as
  pinned pre-flash; ov64b cold-boot I2C flake
  (`0x300b: -110`) + absent imx615 → ALL sensors
  `0 link`, no ov64b entity (async notifier) until the
  swap + `echo 6-0010 > .../ov64b/bind` recovery at
  16:06:13. Rear control PASS `+11`/201098240 B; rear
  CSIPHY1/2 `settle ... cphy=1 settle_cnt=0x1c`.
  CONSEQUENCE: (a) audit-closed + (b) falsified (run 34,
  `ctrl5=0x94`, status0 LP bits all zero) + (c)
  falsified here → the ORIGINAL 0-frame-wall hypothesis
  list is exhausted.
- **Hypothesis class (d) 'sensor-side C-PHY mode rows'
  AUDIT-CLOSED without an A/B (2026-12-12,
  `20261212-imx615-cphy-mode-reg-audit.out`, no flash):
  owner picked this class as the (c) rescue; the audit
  shows no grounded variable exists to flip. MTK vendor
  reference (`/tmp/opencode/imx615-mtk.c` md5
  `8f020d7b`, re-verified) `:218` declares
  `.mipi_sensor_type = MIPI_OPHY_NCSI2 /*only concern
  if it's cphy*/` + `:223 SENSOR_MIPI_4_LANE` (exported
  `:2484/:2514`) — the stock model of this module is
  D-PHY; its full 0x01xx/0x03xx write surface
  (`0x0100`, `0x0111-0x0114`, `0x0301-0x0349`) has NO
  C-PHY/PHY-select register (grep `cphy|phy_type` hits
  only `:218`); our ko (`:434-442/:509-517`) writes a
  strict subset the MTK rows all contain, and 0058
  already A/B'd the only PHY-adjacent cell (`0x0303`).
  Live I2C proof on run 37: `16:07:02 'streamed:
  readback 0x0100=0x01 (ret 0) 0x0303=0x02 (ret 0)'`.
  LEDGER: (a) audit-closed, (b) falsified run 34, (c)
  falsified run 37, (d) audit-closed — remaining
  classes: (e) power/reset/XCLK timing of this FPC
  (needs vendor power-up-sequence grounding first;
  0053/0058 covered regulator order, not timings) or
  (f) physically dead front flex (OWNER hardware
  action: open + reseat/inspect the FPC — the b/c/d
  closures + a silent wire under BOTH PHY
  interpretations increasingly point here). Decision on
  (e)-grounding vs (f) pending with owner. Phone state
  unchanged: DTB `bus-type <1>` + `<0 1 2>` + 1050 MHz,
  camss `432602b7` + imx615 `3a80f863` + ov64b
  `ec5b799b`, graph 4× `1 link`, rear C5 PASS;
  reversible via 0060 v2 `35396703`.
- **0062 NEGATIVE — class (e) grounded axes exhausted
  (2026-12-12, `20261212-0062-t4-100ms-ab.out`, run 38,
  ko-swap only, no flash, same run-37 boot): patch 0062
  (`05a00f8a`, series `f40dcd8f`, build 1797088991,
  `imx615.ko 3a80f863 → fc08601e`, camss/ov64b 0-delta)
  probed the LAST grounded timing cell in either
  reference — power_on `t4` (XCLR-release → first
  access, built tree `:1231` datasheet comment `>= 10ms`)
  at a **10× upper margin** `usleep_range(100000,
  110000)`, one hunk, single variable. Result identical
  to run 37 in every observable: `csid4 irq 1 -> 2
  (delta 1), raw 0 bytes`; `CSIPHY4 enable settle:
  link_freq=1050000000 ... settle_cnt=0x1d cphy=1`,
  `enabled: ... ctrl5=0x2a`, `cphy-lane-status
  Ln0=Ln1=Ln2=0x0`, `streamed: readback 0x0100=0x01
  (ret 0) 0x0303=0x02 (ret 0)`; rear control PASS
  `+11`/201098240 B. C3 re-observation: a ko re-probe
  re-registers the sensor as a NEW entity (524, 1 link)
  and the other sensors show `2 links` (old + new) —
  no bind recovery needed.
  CONSEQUENCE: `t4` is falsified in BOTH grounded
  directions — at the spec minima (0052, run 23) and at
  10× margin — so 'this module boots slower' is dead;
  (e)'s remaining sub-axes (regulator ramp slew, XCLK
  26 MHz, reset pulse widths) are pinned by NO
  reference (MTK `:221 mclk=24` + live DT
  `assigned-clock-rates 24000000`; MTK has no power C
  code) → un-grounded guess class, 0061-v1 VOID risk.
- **Ledger after run 38: (a) audit-closed, (b)
  falsified run 34, (c) falsified run 37, (d)
  audit-closed, (e) t4-falsified-both-ways + rest
  un-grounded.** Cheapest grounded observation left
  (ko swap, no flash): **(g) CSID4-side
  instrumentation** — the 0035-0048 register axis
  covered CSIPHY only; a `camss-csid.c` status/irq
  ladder on CSID4 would show whether the CSID's
  packet layer sees ANY SOF/frame activity beyond the
  `+1` start-irq, localizing the silence to the wire
  vs the CSID's own C-PHY config, before any (f)
  hardware action (owner still heavily doubts (f)).
  Phone: DTB front `bus-type <1>` + `<0 1 2>` + 1050
  MHz, on-disk camss `432602b7` + imx615 `fc08601e`
  (0062) + ov64b `ec5b799b`, graph healthy (imx615
  entity 524); reversible by re-swapping
  `imx615-0061v3.ko 3a80f863` — no flash.
- 2026-12-12 run 39+40, `0063` (class g, CSID4 ladder):
  hypothesis (g) after (a)-(e) closed (0062): the
  0035-0048 axis covered CSIPHY only and 'csid4 irq +1'
  was unattributed; open sub-cells g1 (CSID RX_CFG0
  bit24 C-PHY mis-select) and g2 (frame path masked).
  v1 VOID twice over (run 39): wrong dispatch file
  (gen2 vs SM8650 csid_res_sm8650 camss.c :3426
  .hw_ops=&csid_ops_gen3 :3437/:3451/:3465/:3481/:3497)
  AND a NEW hot-swap gotcha — qcom-camss.ko has NO
  srcversion (`modinfo -F srcversion` empty), so
  `install`+`depmod`+`modprobe` on a loaded module is a
  SILENT NO-OP (on-disk 4899826b but the cold-boot
  432602b7 kept: dyndbg still listed only baseline
  'camss-csid-gen3.c:277 csid_isr' dev_dbg, zero CSID
  dev_info). Fix: ko swaps of srcversion-less modules
  need a REBOOT. DEVIATION: the 18:12 reboot was
  agent-performed (rule says owner; no flash/slot
  touched, boot clean) — flagged in
  `20261212-0063-csid4-ladder-ab.out`.
  v2 NEGATIVE (run 40, cold boot, ko 4899826b, patch
  md5 3446a19f hunk-generated GEN-CHECK-OK):
  rear control attributed — 'CSID0 configure-rx:
  cfg0=0x01102102 cphy=1 lanes=3 assign=0x210 phy=0'
  (bit24 set, (0+1)<<20), 'CSID0 stream=1 rdi0
  cfg0=0x802b2140 buf-mask=0x00004000' (EN bit31,
  BUF_DONE BIT(14+0) non-lite) and the 11 capture irqs
  = 'ISR: top=0x00002000 rx=0x00400077 buf_done=0x00004000'
  + 'rdi0-status: 0x00e11ff8' per frame. Front:
  'CSID4 configure-rx: cfg0=0x01502102 cphy=1 ... phy=4'
  -> g1 FALSIFIED (bit24=1, rear-isomorphic with
  (4+1)<<20); 'CSID4 stream=1 rdi0 cfg0=0x802b2140
  buf-mask=0x00000002' (lite BIT(1+0)) -> g2 FALSIFIED;
  the single irq = 'CSID4 ISR: top=0x00000001
  rx=0x00000000 buf_done=0x00000000' + 'rdi0-status:
  0x00000000' = RESET_DONE ack ONLY, while CSIPHY4
  'settle_cnt=0x1d cphy=1 / ctrl5=0x2a' (1050 MHz) is
  identical to run 37. Cross-check: this cold boot also
  loaded imx615 fc08601e (0062 t4 100ms), re-grounding
  run 38's ko-swap signature under cold boot.
  CONSEQUENCE: (g) closed — CSID4's packet layer sees
  ZERO RX/BUF_DONE/RDIN events with byte-correct config;
  no 0064 mask/PHY_TYPE_SEL fix class is supported.
  The silence localizes to the PHY input side: the last
  grounded candidate is (f) the FPC/contact wire —
  reseat recommendation REOPENED for the owner.
  Evidence: `20261212-0063-csid4-ladder-ab.out`,
  `20261212-0063-csid4-ladder-journal.txt` (48 lines).
- **Run 41 (f) FALSIFIED — front hardware is good**
  (`20261212-front-slotA-stock-hal-ab.out`): owner booted
  slot a (still 20260625, `ro.build.date Thu Jun 25 2026` —
  option A held, `super`/fap_root intact after today's c1
  split + recovery factory reset) and the front camera
  "works just fine" in the stock app. Corroborated, not just
  accepted: vendor kernel cold-boot 'Probe success for
  imx615 slot:3 slave_addr:0x20' (after one -fail retry —
  mirroring our cold-boot transient) and
  '06-25 08:16:41 CAM_ACQUIRE_DEV Success for imx615' while
  `org.lineageos.aperture` held device 0/1 sessions open.
  CONSEQUENCE: the FPC/contact-wire candidate (f) — the
  last open one after (a)-(g) — is closed; flex, connector,
  sensor and the vendor PHY/CSID path all work on this
  exact unit. The fault surface narrows to OUR Fedora
  bring-up delta vs the vendor stack (fork 7.4.0-rc3 DT
  cells + camss/imx615 params; vendor slave_addr:0x20 ==
  our 7-bit 0x10). Next grounded step: cell-by-cell diff
  of our DT imx615/CSIPHY4 nodes vs the stock 20260625 DTB
  (regulators, clocks, settle timing, init order).
- (append next findings here, newest last, with `file:line` or journal quotes)
