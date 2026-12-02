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
| **Vendor downstream (corrected 2026-12-02)** | `OnePlus-12-Development/android_kernel_oneplus_sm8650@lineage-23.2` does **not** carry `drivers/media/i2c/imx615.c` (API listing, 163 entries, pinned at `evidence/probes/20261202-github-onedev-lineage232-i2c-listing.json`). The driver's own comment (`imx615.c:540-547`) cites the real reference: `OnePlusOSS/android_kernel_oneplus_mt6893@oneplus/MT6893_R_11.0` `imx615_mipi_raw/imx615mipiraw_Sensor.c: normal_video_setting` — not found at the probed QC/MTK paths (all 404, §7). `android_device_oneplus_waffle` (`extract-files.py`: `com.qti.sensor.lyt808` + ArcSoft libs) | GitHub, read-only |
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
  starts **disabled**; userspace must enable the chosen path.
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
`normal_video_setting` file is **open** (probed paths 404) — C2 proceeds with
the measured values and treats lane-count semantics as a variable.

### C2 — Module-only A/B loop (no flash)

Rebuild → handoff copy → `sudo install` + `depmod` → `unbind`/`bind` →
`media-ctl` setup (§3) → stream. One variable per A/B, both sides on the same
boot, every result pinned (negatives too), mirroring the USB-C matrix:

1. corrected stream-on register sequence from the C1 diff (blocker 4.2);
2. longer post-reset delay / datasheet `t4` (blocker 4.1, cold boot needs an
   owner reboot to test each variant);
3. mode row / lower `link-frequencies`;
4. 3-lane `data-lanes` variant if the vendor DT says so.

Gate each rebuilt tree with rule 2 (`modules.builtin fd87ccfa…` 539, 0-delta
vs the installed root, only `imx615.ko` differing in the handoff).

### C3 — DTB/bootargs changes (needs rule-4 gate + rule-6 snapshot + owner flash)

Only if C1/C2 point at the DT: bootargs `imx615.dyndbg=+p i2c_qcom.dyndbg=+p`
to trace the **cold** first probe (the geni traces so far are warm-only),
`data-lanes` correction, or `vdd-csiphy35-*` supplies on the camss node.
Same one-hunk-diff gate as the `&camss` fix.

### C4 — First frame declared

Criteria, in order: `CSID4 ISR buf_done>0`; `--stream-to` file non-zero bytes
at `3264x2448 pRAA`; `--stream-count=3` with 3 distinct buffers;
`v4l2-ctl --list-formats-ext` recorded. Then stage 2 begins.

### C5 — libcamera and tuning

Install `libcamera`/`qcam` on the root (storage write → `installroot` or
approved file copy). Known prior art: even on old OnePlus devices libcamera
detects sensors but lacks **calibrated tuning files**
(`docs/hardware/n100-cameras.md`, fajita port) — budget for that gap before
Fossify-under-ATL is declared working.

## 6. How other projects stand (external prior art, searched 2026-12-02)

| Project | Device/SoC | Camera state | Relevance |
|---|---|---|---|
| postmarketOS wiki **OnePlus 15** (`oneplus-infiniti`, SM8850) | 8 Elite | "probes successfully through Qualcomm CAMSS, **but image streaming is not working**" | **identical blocker to §4.2 on a newer chip** — nobody has published the fix |
| `RubyLegend/opd2403-postmarketos` | OnePlus Pad 2, SM8650 | "🟥 Not Started — CamSS, requires libcamera" | same SoC family, nobody has a frame |
| `XpowerYT/waffle-linux-lab` | **OnePlus 12 `waffle`** | Phase 16: first native boot not yet attempted (6.1.177 vendor build) | far behind; watch for boot-chain notes |
| `OnePlus-12-Development/*` | OnePlus 12 downstream | vendor driver + `lyt808` ArcSoft blob list | C1 source; shows the closed tuning stack |
| `aman-dobriyal/waffle-camera` (owner-shared 2026-12-02) | OnePlus 12 `waffle`, **Android** (crDroid 14+) | Phase 0 alpha: CameraX preview + JPEG + lens flip on the **Camera2 HAL**, no kernel/CAMSS code | Android-side only (HAL above the closed QC stack); its sensor table confirms front IMX615 32 MP — not our wall, but a cross-check of sensor identity |
| `zakusworo/oneplus-fajita-postmarketos` | older OnePlus | libcamera detects, **no tuning file** | the far-end gap for C5 |

Conclusion: no public OnePlus 12 (or SM8650-family) camera frame exists yet;
our §3 recipe and §4 split are likely the first written-down map on this
SoC, which is exactly why every negative result gets pinned.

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
- (append next findings here, newest last, with `file:line` or journal quotes)
