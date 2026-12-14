# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0120 (2026-12-14, boot 36, run 83): OBSERVATIONAL gen2
# enable-cell readback - STRUCTURAL FINDING: CSIPHY4 never logs
# the line; it executes the gen1 (3ph) else-branch, so 0119's
# 0x108C write (gen2 branch only) was DEAD CODE for the front
# -> 0119 NEGATIVE SUPERSEDED (VOID-front).

== Scope ==================================================
Read-only `dev_info` added to `csiphy_lanes_enable` INSIDE
the `if (csiphy_is_gen2(...))` branch, after the 0119
`writel_relaxed(0x01, ... + 0x8c)`: logs `ctrl0(0x000)
ctrl5(0x014) ctrl6(0x018) ctrl7(0x01C) c84(0x084) c8c(0x08C)`
readbacks for every gen2 PHY. Purpose: name the fork's live
`0x1014 lane_enable` value vs techpack `0xd5` (0118/0119
open candidate). Patch `7549308` md5 `76ec14bd`, series
`40ae23d0` 72 entries; build `1797233196` exit 0,
`applied: 0120` line 72/72, source dev_info @2122; volume
`qcom-camss.ko 54250b8e5b28dc82224ac30dafcd8037`
(hop-verified, HANDOFF `78fe22b`). 0119's `0x108C=0x01`
cell stays live underneath; revert `qcom-camss-0119-live.ko
12647141` + `qcom-camss-0118-live.ko 08c1b5c7`.

== Boot 36 verification ===================================
`uptime -s` 2026-11-05 00:59:55 with `up 0 min` - fresh boot,
RTC STALE at boot (known pattern; journal kernel lines carry
`Nov 05` until NTP corrects, sudo lines show real `Dec 14`
wall clock). Disk kos: qcom-camss `54250b8e` (NEW), imx615
`7e9c998c` (0117), ov64b `e82325d0`; helpers re-scped
(tmpfs): `0113-stream d59dfe8a`, `/tmp/ov64b-recover.sh
3064cce0`, `/tmp/0116-gate.sh 06d6b374`. Cold boot clean:
`imx615 3-0010: id 0x0615, fab 0xb4` + `ov64b 6-0010:
id 0x6442` (Nov 05 01:00:02), no `-110`, no `Failed to start`.

== ko-authenticity gate (FIRST) ===========================
`/tmp/0116-gate.sh`: `SEN=imx615 3-0010`, `--set-format
3280x1856` exit 0, `--get-format` ACTIVE `SRGGB10_1X10/
3280x1856 crop.bounds:(0,0)/6560x4928 crop:(0,608)/6560x3712`.

== Rear gate (C5 before readout) ==========================
`20261214-0120-run83-reargate.out` md5 `0584d47a` - BYTE-
IDENTICAL to run 82's `20261214-0119-run82-reargate.out`
(same md5; script output is deterministic, no timestamps):
ov64b 6-0010 csid0 `0 -> 11` (delta 11), raw 201098240 B;
lyt808 +1/0 B; imx581 +1/0 B. Host ko `54250b8e` validated.

== STRUCTURAL FINDING =====================================
`journalctl -b 0 | grep '0120 gen2 cells'` (raw
`20261214-0120-run83-gen2-cells-diag.out` md5 `92e5bd8c`):
- CSIPHY0 08:29:52: `ctrl0=0x1 ctrl5=0x2a ctrl6=0x1
  ctrl7=0x7a c84=0x0 c8c=0x1`
- CSIPHY1 08:29:57: identical values
- CSIPHY2 08:30:13: identical values
- **CSIPHY4: NO LINE - the dev_info never executed**, while
  the 0048 sites prove `csiphy_lanes_enable` DID run for
  CSIPHY4 during the stream (`pre-enable`/`site-10
  csiphy_stream_on_legacy`/`pre-enable2`/`site-11`/
  `post-enable`/`site-12`, all `b0=0xff`, 08:30:46).
- Built-source control flow (`awk '/static void
  csiphy_lanes_enable/,/^}/'` on the replayed volume tree):
  `if (csiphy_is_gen2(csiphy->camss->res->version)) { ...
  writel(0x01, +0x8c); 0120 dev_info ... } else { writel
  ctrl6 PWRDN_B / ctrl7 0x02 / ctrl0 0x00 /
  csiphy_gen1_config_lanes(...) }` then `for (i = 11;
  i < 22; i++) writel(0, CTRLn(i))` (= the 0x102C..0x1054
  zeroing 0118 named). CSIPHY4 takes the **gen1 else-branch**
  (fork binds SM8650 CSIPHY4 to `csiphy_ops_3ph_1_0`,
  0118 `camss.c:3321`); CSIPHY0/1/2 take the gen2 branch.

== Cross-validation of the gen2 branch ====================
Fork CSIPHY0 live `ctrl5=0x2a ctrl7=0x7a ctrl0=0x1 c8c=0x1`
matches the techpack's WORKING rear C-PHY log values exactly
(`0x2a`, 0110 `lineage-dmesg.txt:1641`) - the fork's gen2
lane_enable computation is correct on the path that uses
it. (c8c=0x1 here = 0119's gen2 write in effect on the rear,
which still gates C5 exact - no regression.)

== Verdict =================================================
0120 OBSERVATIONAL, POSITIVE as instrumentation: it named
the branch CSIPHY4 actually executes. Consequences:
1. **0119 SUPERSEDED - VOID for the front path**: its
   `0x108C=0x01` lived only in the gen2 `if` branch, which
   CSIPHY4 never enters. The ko was authentic (rear C5 exact
   on `12647141`) but the A/B variable never executed for
   the sensor under test - 4th phantom-build-class event
   (cf. run 77 VOID). The `0x108C` cell is RE-OPENED as an
   0118-named candidate for the gen1 path.
2. The 0118 techpack-vs-fork comparison must target the
   **gen1 3ph-1-0 branch** (`CTRLn` macro = `offset +
   0x4*n`: ctrl4=0x1010, ctrl5=0x1014, ctrl6=0x1018,
   ctrl7=0x101C) - the `0x1014` readback candidate still
   has NO live CSIPHY4 value.
3. Next: 0121 = move the `0x108C 0x00 -> 0x01` write to the
   gen1 else-branch (after `csiphy_gen1_config_lanes`) +
   gen1 cell readbacks, single named cell on the executed
   path.

== State ==================================================
Live kos: qcom-camss `54250b8e` (0120 diag over 0119 cell),
imx615 `7e9c998c`, ov64b `e82325d0`. Revert:
`qcom-camss-0119-live.ko 12647141`, `qcom-camss-0118-live.ko
08c1b5c7`, `imx615-0116-live.ko 73af1bca`, `imx615-0115-
live.ko eceb6d44`, `imx615-0113-live.ko 78b43bd3`, phantom
`imx615-0114-void.ko d3ae74fa`.
