# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0132 (2026-12-14, boot 47, run 94): CSID-side named-cell
# A/B #2 - drop the is_lite early return so CSID4-lite writes
# CSID_IO_PATH_CFG0 (0x4*id) at csid_wrapper_base. HARD CRASH -
# first in-loop kernel hard reset of the A/B series. VERDICT:
# hypothesis UNTESTABLE at 0x4*id on SM8650 - root cause pinned
# to the DT csid_wrapper reg size 0xC (ids 0-2 only); the
# lite-skips of mainline AND techpack are corroborated as
# correct; IO_PATH_CFG0-for-lite CLOSED as untestable-with-
# sources, next 0133 = PHY never-written cells.

== Scope ==================================================
0132 = 0131 series + replace the `if (csid->res->is_lite)
return;` in `__csid_configure_wrapper`
(`camss-csid-gen3.c:164`) with the rear-path write
`OUTPUT_IFE_EN|INTERNAL_CSID` (0x101) at
`csid_wrapper_base + CSID_IO_PATH_CFG0(csid->id)` +
inline `0132 IO_PATH_CFG0` readback. Patch `ff17b3a` md5
`59f43f45`, series `f736587d` 83 entries; build
`1797242877` exit 0, `applied: 0132` 83/83, volume
`qcom-camss.ko 0f34f1065ef48fddf5991cfda9cc3955`
(hop-verified, HANDOFF `8a14ccb`).

== Boot 47 sequence (before the crash) ===================
Fresh boot (`up 0 min`, RTC 11:11:35), cold boot clean
(imx615 3-0010 id 0x0615 + ov64b 6-0010 id 0x6442, no
-110). Front ko gate PASSED first (`3280x1856
crop:(0,608)/6560x3712`). Rear gate
`20261214-0132-run94-reargate.out` md5 `fd8f2027` (the
known `V0=[/dev/video0]` variant, third occurrence) =
**C5 control PASSED with 0132 live**: ov64b +11/201098240
B, lyt808/imx581 +1/0 B - the wrapper write at 0x0/0x4 is
a proven no-op on the full CSIDs.

== The crash (11:12:08-09) ================================
`20261214-0132-run94-io-path-cfg0.out` md5 `2b48595c` =
the 0113 stream capture TRUNCATED at 188 bytes: printed
`V0=/dev/video0 SEN=imx615 3-0010` + `BEFORE: csid0=11
... csid4=1`, then ssh died (no AFTER/window/raw lines).
`20261214-0132-run94-boot47-journal.out` md5 `1d8c4f5e`
(persistent journal, boot -1 = crashed boot 47):
- `CSID0 0132 IO_PATH_CFG0(0x0): wrote 0x101 read 0x101`
  x2 (11:11:48/11:11:52, rear gate sessions)
- `CSID1 0132 IO_PATH_CFG0(0x4): wrote 0x101 read 0x101`
  x2 (11:11:54/11:12:08, 0113 pre-stream setup)
- **NO `CSID4 0132 IO_PATH_CFG0(0x10)` line EVER** - the
  journal's last kernel lines are the CSIPHY1 disable
  sites at 11:12:09, mid-sequence, then hard stop.
- No panic/Oops/Unable-to-handle line in the journal;
  `/sys/fs/pstore/` EMPTY (no ramoops console). Kernel
  cmdline carries `panic=5 oops=panic`, yet nothing was
  flushed = consistent with a synchronous external abort
  (bus error) on an unmapped offset killing the SoC
  before any print.
- Phone self-rebooted to boot 48: post-crash kos on disk
  unchanged (`0f34f106`/`7e9c998c`/`e82325d0`), filesystem
  intact (all /home/phone helpers persisted), RTC back at
  Nov 05 01:00 default (hard reset marker).

== Root cause (pinned offline, no further runs needed) ===
`sm8650.dtsi:5453` (volume tree): `camss: isp@acb6000`
first reg entry = `csid_wrapper` `0xacb6000` **size 0xC**
= offsets 0x0..0xB mapped only. The 0132 write at
`CSID_IO_PATH_CFG0(4) = 0x4*4 = 0x10` lands OUTSIDE the
devm-mapped region -> bus abort -> silent hard reset.
Corroboration from both references:
- mainline `camss-csid-gen3.c` has the `is_lite` early
  return (the line 0132 dropped) - ids 3/4 never write it;
- techpack 6.1 full-780 table `io_path_cfg0_addr = {0x0,
  0x4, 0x8}` (`cam_ife_csid780.h:1386-1390`) and 880
  (`cam_ife_csid880.h:1426-1430`) - **no entry for id 3+
  in ANY SoC table**; lite780 has `.need_top_cfg = 0`
  (:1054) short-circuiting `cam_ife_csid_ver2_program_top`
  (`cam_ife_csid_hw_ver2.c:4973-4977` 'top not
  supported');
- qcom,sm8650-camss binding (kernel.org): 3 x CSID +
  2 x CSID-lite; the wrapper names no lite slot.
So the fork's `0x4*csid` formula extrapolates beyond the
only source-named addrs (0x0/0x4/0x8), and the A/B
question 'does lite need IO_PATH_CFG0?' is UNTESTABLE
with current sources - no named address exists for id 4.

== Verdict ================================================
0132 named-cell A/B - CRASH (hypothesis untestable):
- CSID0/CSID1 readbacks prove the write itself is correct
  and harmless at the source-named offsets (rear C5
  control held +11/201098240 B with 0132 live).
- CSID4-at-0x10 = out-of-region bus abort: the
  mainline `is_lite` skip and the techpack
  `need_top_cfg = 0` skip are CORROBORATED as correct for
  SM8650 - **IO_PATH_CFG0-for-lite CLOSED as
  untestable-with-sources** (not falsified: the cell may
  exist at an unknown addr, but no source names it, and
  extending the DT reg size would be an unsourced guess
  at hardware layout + an owner-flash-blocked change).
- First hard crash of the A/B series: pinned as the
  cost of extrapolating `0x4*id` past the 3 named slots.
  NEW PITFALL: before writing any wrapper/global reg at a
  computed id-scaled offset, check the DT reg SIZE for
  that region (0xC here) - a bus abort gives NO panic
  line, NO pstore, only a silent reset + RTC-at-epoch.
- Live ko stays `0f34f106` on disk (revert backup
  `qcom-camss-0131-live.ko 6e54adc9` + chain ready): the
  front 0113 stream remains UNSAFE until 0133 supersedes
  it; rear gate + ko gate are safe with this ko. Boot 48
  is a normal clean boot, no owner flash needed.
- Next 0133: return to the PHY never-written cells
  (techpack `csiphy_common_reg_2_3_0[]` :30-33
  `0x1084=0x00 0x108C=0x00`, then `0x0E94/0x0EA0/0x0E90/
  0x0E98` combo, `0x0094/0x00A0/0x0090/0x0098` family A)
  - all at source-named offsets on the executed 2ph
  front path, no id-scaled extrapolation risk. The
  0131b `0xA4 = 0xFFFFFFF` clear-all refinement stays
  recorded.

== State ==================================================
Live kos: qcom-camss `0f34f106` (0132, front-stream
UNSAFE), imx615 `7e9c998c`, ov64b `e82325d0`. Revert:
`qcom-camss-0131-live.ko 6e54adc96d6e50cca2fd5d6d8acac7b1`
+ chain 0130 `83973fa4`/0128 `a4fe9798`/0127 `2eb31de2`/
0126 `5147b6e5`/0125 `067d4bed`/0124 `c9ab2714`/0123
`eff1b677`/0122 `514d4bfe`/0121 `8e1bec8b`/0120
`54250b8e`/0119 `12647141`/0118 `08c1b5c7` + imx615
chain. Boot 48 (`4ebc9620`, 11:13:39) clean; crashed boot
47 = journal boot `-1` (`aacc7697`, 11:10:48..11:12:09).
