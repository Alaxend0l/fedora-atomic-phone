<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
# OnePlus 12 camera: put Qualcomm's OTA camera system on the FAP kernel

**Status:** proposed implementation plan, 2026-12-28.  
**Decision to implement:** use the OnePlus 12 OTA's camera stack as the production stack. Do not make our Rust `ICameraProvider` the replacement for Qualcomm's camera system.  
**Final acceptance app:** Open Camera (`net.sourceforge.opencamera`) running under ATL on `oneplus12`, with live preview, still capture, video, lens selection and manual controls all using real frames from the phone.

## 1. The decision

Yes: **deploy the OTA camera blob bundle on our kernel.** Treat the OTA as the reference Android device and the FAP kernel as its new hardware kernel. Do not try to prove success by making a different, mainline-CAMSS-only camera system and then asking the OTA CamX stack to drive it through a hand-written Rust adapter.

The OTA already answers the difficult product questions:

- which physical sensor is exposed as which Android camera ID;
- which CamX sensor module and mode row must be selected;
- which CSIPHY/CSID/VFE path and format each stream needs;
- when the sensor must be power-cycled, re-probed and re-mode-set;
- how AE/AWB, zoom, focus, JPEG, ZSL and video are sequenced;
- which buffers Android receives and when each buffer must be returned;
- which QTI Binder provider and gralloc/allocator services Android must see.

Our job is to make that exact bundle work with the FAP kernel and Fedora host. We are **porting the OTA camera system**, not inventing a replacement for it.

This also makes the open-source work useful in the right place:

- `qualcomm/camera-service` supplies the maintainable **Linux QMMF server and client SDK**.
- `OnePlusOSS/.../camera-kernel` supplies the maintainable **downstream kernel driver source**.
- The OTA supplies the **device-specific CamX policy and Android provider integration** that those open-source repositories cannot reconstruct by themselves.

## 2. Deploy one matched OTA bundle, not a mixture of parts

Extract the camera payload from the same M9 OTA already pinned by probe 0148:

- OTA `super.img`: `ec05dcc9cfee2e4d9fdcf01cfe06b330b3836709deb5cbc80135e921e693b3ea`.
- OTA `vendor_dlkm_a.img` → `lib/modules/camera.ko`: MD5 `83f36d51e21b02d87b97280663c25328`, 17,340,608 bytes.
- The same OTA's `vendor_a` and `odm_a` camera files, init rules, VINTF fragments, SELinux rules and sensor configuration.

Record every file's original partition, absolute path, size and hash in `camera-bundle.manifest`. Preserve the relative `/vendor`, `/odm`, `/system` and `/dev` relationships when installing it into the FAP rootfs. Do not rename the QTI provider to `internal/0` merely to make our Rust test pass; reproduce the OTA's actual `vendor_qti/0` contract first.

The bundle has four cooperating parts:

| Part | What to take from the OTA | What the FAP side must supply |
|---|---|---|
| Kernel hardware driver | Use the OTA's downstream `camera.ko` as the **golden binary and behavioral oracle**. Build the production module from the matching open techpack source, changing only the FAP 7.4 ABI/DT integration needed to load it | A FAP kernel with the correct SM8650/waffle DT, clocks, regulators, GPIOs and memory reservations. Do not assume the OTA 6.1 binary will load into the 7.4 kernel: vermagic, structure layouts and exported-symbol ABIs must be checked explicitly |
| CamX/CHI engine | The OTA's `libcamx_hardware` camera module and all dependent CamX/CHI/IPA/JPEG/IFE libraries | A host runtime that can load the Android ARM64 shared objects with the OTA's VNDK and library search path |
| Per-sensor policy | `com.qti.sensor.*.so`, CamX XML/configuration, `imx615_*.pb`, rear sensor binaries, EEPROM/ACTUATOR/AWB tuning blobs | The correct sensor-to-CSID mapping and the vendor power/mode sequences, including the front camera's two CamX slot instances |
| Android provider | `vendor.qti.camera.provider-service_64` and its QTI Camera3/HAL3 libraries | A real Android servicemanager and Binder domain in which that provider can register and serve callbacks |

The last row is essential. Copying only `camera.ko` and the CamX libraries leaves us with a working Linux capture engine but no guarantee that Open Camera will see a usable Camera2 device.

## 3. Target architecture

```text
Open Camera in ATL / Waydroid
  Camera2 API
      │
      ▼
AOSP cameraserver in that Android runtime
      │  Android Camera3 requests, results and buffer returns
      ▼
OTA's Qualcomm QTI ICameraProvider
  vendor.qti.camera.provider-service_64
  ICameraProvider/vendor_qti/0 (or the exact instance used by the OTA)
      │
      │  Qualcomm Camera3 adaptor, not our Rust camera model
      ▼
qti-cam-server from qualcomm/camera-service
  qmmf_recorder.service
      │  QMMF RPC/Binder client-server boundary
      ▼
One shared Qualcomm camera session engine
  - enumerates logical and physical cameras
  - selects CamX sensor slot and mode row
  - programs sensor power/init/mode registers
  - configures techpack CSIPHY → CSID → IFE/VFE
  - runs CamX AE/AWB/zoom/focus/JPEG processing
  - arbitrates native Linux and Android clients
      │
      ▼
OTA downstream camera.ko techpack running on the FAP kernel
      │
      ▼
SM8650 CSIPHY → CSID → IFE/VFE → DMA-buf frames
```

There are deliberately **two camera front ends**, but only one hardware/session owner:

1. **Android front end:** AOSP `cameraserver` plus the OTA's QTI `ICameraProvider`. This is what Open Camera already expects.
2. **Linux front end:** the QMMF `RecorderClient` SDK used by Kamoso/GStreamer and our small capture test. This is what Nura-style native Linux camera applications need.

Both front ends call the same `qti-cam-server`. Neither is allowed to open the techpack's camera device independently and issue a second, incompatible stream configuration.

### Where the Rust daemons fit

The Rust `waydroid-host-sm` and `waydroid-camera-provider` should be removed from the production boot path:

- `waydroid-camera-provider` must not register `ICameraProvider`. The OTA's QTI provider must register it.
- `waydroid-host-sm` is not needed to invent camera metadata or capture results. The real host Android servicemanager already exists in the Halium vendor domain; use it.
- Retain the Rust Binder codec only as a test client for inspecting `ICameraProvider` and `qmmf_recorder.service` transactions. It is a diagnostic tool, not the camera driver.

If ATL cannot load the QTI provider directly, the remaining Rust/JNI code should be only an **ATL Camera2-to-QTI/QMMF adapter**. It must forward every operation and every buffer return. It must not synthesize capture results.

## 4. The ten implementation steps

### Step 1 — Freeze the reference image and write the camera manifest

Use the already-working slot-A boot as the reference, but take the camera payload from the pinned M9 OTA, not from whatever happens to be installed in slot A today.

Deliver:

- the OTA hashes above;
- `camera-bundle.manifest` listing every required library, provider binary, sensor module, `.pb`/`.bin` tuning file, init script, VINTF entry and SEpolicy rule;
- a dependency closure check using `readelf -d`, not just a list of files whose names contain `camera`.

**Gate:** a second agent can reconstruct the complete camera image from the manifest without booting slot A again.

### Step 2 — Prove the OTA blob on its own 6.1 kernel first

Before modifying the FAP driver, make a **blob-only reference boot**: use slot A's 6.1 kernel and its OTA `camera.ko`, but install the complete OTA CamX/QTI userspace bundle extracted in step 1. Keep the OTA QTI provider talking directly to CamX for this test; do not add the Rust provider or the new QMMF daemon yet.

This separates two questions that the old plan kept mixing:

- Is the OTA userspace bundle sufficient when it is given the kernel driver it was built for? It must be.
- What must change when that same userspace bundle is moved to the FAP 7.4 kernel? Only the kernel ABI, DT and integration differences should remain.

Do not start by applying the old 0001–0148 mainline-CAMSS patch series. Those experiments explain why the mainline driver is not a drop-in substitute; they are not the production driver port.

**Gate:** with the Rust provider and Rust host service manager disabled, Aperture/Open Camera on this reference boot produces a changing front-camera preview and a non-empty JPEG. The OTA QTI provider reports the OTA camera IDs, and the techpack log shows the front camera really streaming on CSID2 with the OTA's 716.3 MB/s lane rate and 3280-pixel mode rows.

### Step 3 — Port that exact techpack driver and DT to the FAP 7.4 kernel

Build `camera.ko` from the OTA-matched downstream `camera-kernel` source against the FAP 7.4 kernel. Use the extracted OTA module only as the golden comparison; do not expect its 6.1 ELF to load unchanged into 7.4.

At the same time, transcribe the live slot-A camera DT rather than retaining our simplified front-only DT:

- all four sensor modules and their CCI/CSI-PHY/CSID assignments;
- vendor regulator names, order, voltages, loads and power-up/down sequencing;
- 19.2 MHz sensor/CCI clocks and the 400 MHz CSIPHY4 timer clock seen in the working trace;
- reset/MCLK GPIO request tables and the required power-down gap;
- per-module orientation, EEPROM/actuator/flash references and reserved CMA memory;
- the techpack's expected camera device nodes and ioctl interface, not merely a set of pretty `/dev/videoN` capture nodes.

Keep the mainline `fap-cameras.dtsi` nodes as a separate native-CAMSS view if useful. Do not silently rewrite the vendor nodes to match mainline's expectations.

**Gate:** on the actual FAP 7.4 boot, the source-built techpack module loads, CamX probes every sensor at the OTA's addresses, and Aperture/Open Camera reproduces slot A's CSID2 front-camera stream and 3280×2464/3280×1856 mode rows. `media-ctl -p` and the techpack logs show the same sensor → CSIPHY → CSID → VFE route and lane assignment for every lens.

### Step 4 — Build `qti-cam-server` from `qualcomm/camera-service`

Pin the camera-service source at commit `5ef4cb390bacb6d338e6c16bded26a95107f6f07` and build all four outputs:

- `qti-cam-server`;
- `libqmmf_recorder_service`;
- `libqmmf_camera_adaptor`;
- `libqmmf_recorder_client` plus the QMMF metadata/memory libraries.

Use `config/pineapple` only as the starting platform recipe. Confirm its CAMX API, ION/GBM, flush and rescaler flags against the OTA's SM8650 CamX build; add a `waffle` target if they differ.

Run the daemon in the **Halium host Android domain**, using the OTA's Android `libbinder`, `libcutils`, `libutils` and `libhardware`. In that build it registers `qmmf_recorder.service` on the host Binder domain and loads the OTA camera module through `hw_get_module`. This is a Linux daemon, but it deliberately uses Android's Binder and VNDK rather than emulating them in Rust.

**Gate:** with Waydroid stopped, a standalone Linux QMMF client can enumerate the cameras and receive a continuous preview plus JPEG capture from `qti-cam-server`.

### Step 5 — Turn the OTA QTI provider into the Android frontend of that service

Keep the OTA's `vendor.qti.camera.provider-service_64`; do not replace it with our Rust provider. Configure/rebuild its backend so that:

- `getCameraIdList` and `getCameraCharacteristics` come from QMMF;
- `open()` creates a QMMF camera context;
- Camera3 stream creation becomes QMMF video tracks/snapshot streams;
- `submitRequest()` becomes the QMMF repeating/capture request;
- `processCaptureResult()` and `notify()` come from QMMF callbacks;
- `returnStreamBuffer(s)()` returns the same DMA-buf to `qti-cam-server`.

If the OTA provider already contains this QMMF backend, enable it rather than writing a new one. If it only contains the direct-CamX backend, port the small backend adapter using `common/cameraadaptor`; do not rewrite the whole provider in Rust.

**Gate:** logcat shows the QTI provider calling `qmmf_recorder.service`, and `qti-cam-server` logs the corresponding `StartCamera`, stream configuration and capture requests. Waydroid's `dumpsys media.camera` now describes the cameras that `qti-cam-server` actually opened.

### Step 6 — Remove the Rust provider from the boot path

Disable both production units and their registration paths:

- `waydroid-camera-provider.service` must not claim `ICameraProvider/internal/0` or `vendor_qti/0`;
- `waydroid-host-sm` must not be required to manufacture a second host servicemanager for camera traffic;
- the 0015/0016 host-AIDL libbinder patches may remain **only** to forward the real QTI provider and its callbacks into Waydroid.

This is a deployment correction, not a request to delete the useful Binder tests.

**Gate:** `service list` shows the OTA QTI provider and `qmmf_recorder.service`; it does not show our Rust provider as the camera provider. Killing the Rust daemons does not change Open Camera's behavior.

### Step 7 — Make ATL use the same provider, not a parallel camera implementation

In ATL, load the OTA QTI provider and its ARM64 CamX dependency closure in the same way as in Waydroid. ATL's Java Camera2 implementation should call that provider through Android Binder, just as it calls Android's other hardware services.

If ATL's current Camera2 implementation cannot host that native provider, put a thin native adapter between ATL and the host QTI provider. Its only new responsibilities are ATL-specific Binder routing, surface/gralloc integration and lifecycle forwarding.

**Gate:** Open Camera under ATL, not merely Aperture under Waydroid, reaches `CameraCaptureSession` with the expected preview/still/video outputs and returns every buffer after each frame.

### Step 8 — Add camera ownership and recovery

Make `qti-cam-server` the arbiter for all three clients:

- native Kamoso/QMMF preview;
- Waydroid Open Camera;
- ATL Open Camera.

When one starts a session, the other clients must stop their repeating requests and release their streams before the new mode is installed. On provider or daemon death, all clients must receive an error, re-enumerate and reopen; no client may keep displaying the last frame as though capture were still live.

**Gate:** alternate Kamoso ↔ Waydroid ↔ ATL lens changes and captures repeatedly without a reboot. There is only one active techpack session at a time, and switching does not require reflashing the kernel.

### Step 9 — Turn the working FAP module into a clean, reproducible driver

The module used in steps 3–8 must already be built from `vendor/qcom/opensource/camera-kernel` at the OTA-matched `AU_TECHPACK_CAMERA.LA.4.0.R2` source; the extracted OTA `camera.ko` has done its job as the golden reference and is no longer needed at runtime.

Perform a clean rebuild using the 6.1 LineageOS tree at `84220fe763ed` to recover the exact downstream source/ABI, then apply only the FAP 7.4 integration patches. Compare the rebuilt module's register tables and behavior with the OTA binary. Probe 0148 already establishes zero table drift for the important CSIPHY/CSID families, so remaining work should be kernel ABI, DT and build integration—not another 100 unguided register guesses.

Remove diagnostic patches that merely imitate a different driver or suppress logs. Keep only changes that are required for the FAP kernel, the waffle DT, or a demonstrated techpack behavior difference.

**Gate:** a clean container rebuild produces the production `camera.ko`, and that module—not the extracted OTA binary—passes every Open Camera, QMMF-client and client-switching test. Any remaining behavioral difference gets its own named A/B patch and evidence entry.

### Step 10 — Finish the native Linux path and record the final architecture

Run Kamoso through the same QMMF service instead of letting it independently drive the mainline CAMSS nodes. Keep mainline `qcom-camss` as the open-source reference implementation and, optionally, as a separate libcamera fallback. Do not allow both drivers to program the same CSIPHY/CSID/VFE session.

Finally, mark ADR 0007 and the old Rust-provider sections of `waffle-camera-plan.md` superseded, link this plan from `docs/hardware/README.md`, and preserve the old notebook as the diagnostic evidence log.

**Gate:** one documented boot produces all three working front ends from the same camera-service session engine, and a clean rebuild from the two open-source repositories reproduces the OTA behavior.

## 5. Acceptance criteria

A step is not complete because Android reports “3 cameras.” It is complete only when all of these are true:

1. `dumpsys media.camera` lists the OTA's expected physical/logical camera IDs and characteristics.
2. The QTI provider, not the Rust daemon, answers `ICameraProvider` calls.
3. Open Camera's preview changes when the scene or selected lens changes.
4. A still capture returns a valid, correctly oriented JPEG and its metadata belongs to the same capture request.
5. Video recording produces a playable file with continuous frames, not a frozen preview followed by an empty file.
6. Zoom, exposure, focus and lens switching alter the actual CamX/techpack stream configuration.
7. ATL can stop Open Camera and immediately start Kamoso, then return to ATL, without a reboot or a second competing `camera.ko` session.
8. The rebuilt source `camera.ko` passes the same tests as the extracted OTA binary.

## 6. Why this is shorter than the Rust route

The OTA blob removes the need to reimplement the parts that are hardest to get right:

- CamX sensor-slot and mode selection;
- power sequencing and cold-probe recovery;
- CSIPHY/CSID/IFE command sequencing;
- AE/AWB convergence and zoom/focus behavior;
- ZSL and offline JPEG processing;
- Camera3 partial results, capture callbacks and buffer ownership;
- QTI provider registration and Android/VNDK compatibility.

The open-source repositories then let us **rebuild and repair that exact system**. They do not need to become a second, independently designed camera system.

## 7. Evidence to keep attached to this plan

- `devices/oneplus-waffle/evidence/probes/20261213-0110-lineageos-observation-findings.md`: slot A proves that the same front sensor can stream with the vendor stack and supplies the named DT/CamX parameters.
- `devices/oneplus-waffle/evidence/probes/20261214-0148-obs-ota-camera-ko-table-parity-findings.md`: the OTA's own `camera.ko` and its register tables are available offline and match the source generation.
- `devices/oneplus-waffle/evidence/probes/20261214-0159-refstack-imx615-csid2-findings.md`: the working reference stream is CSID2 with 1,435 SOF/EOF events, not our CSID4 configuration.
- `devices/oneplus-waffle/evidence/research/20261213-ecosystem-camera-strategies.md`: the ecosystem comparison; its earlier “vendor blob is not viable” conclusion must be revisited now that the goal is to run the **whole OTA camera stack**, not just its closed CamX policy on our mainline driver.
- `devices/oneplus-waffle/evidence/probes/20261218-0216-no-soong-libbinder-ab-findings.md`: why more Rust Binder debugging is not the fastest route to a working camera.
- https://github.com/qualcomm/camera-service: the Linux QMMF server, Camera3 adaptor, client SDK and DMA-buf integration to build and deploy.
