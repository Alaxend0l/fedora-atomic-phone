# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0160 A/B - CONCLUSIVE NEG (2026-12-14, run 116, boot 70):
# clearing the NAMED RDI_CFG0_TIMESTAMP_STB_SEL (bit8) on the
# 0159-ranked split #1 of the working-stack cfg0 delta does NOT
# change the rear +1/0 B signature; control ov64b/csid0 stays
# byte-identical PASS. Next: the unnamed bit9 half (0161).

== Hypothesis (from 0159) ======================================
The WORKING techpack logs RDI_0 cfg0 = 0x2b2240 for EVERY
sensor/stream (lyt808 0x2b2240, imx581 0x2b2240/0x8342240,
ov64b tele 0x2b2240/0x9ab2240, imx615 0x2b2240) -> bits[11:8]
= 0x2: bit8=0 AND bit9=1. Our failing 0x802b2140 has bit8=1
(NAMED RDI_CFG0_TIMESTAMP_STB_SEL = BIT(8), written
unconditionally at camss-csid-gen3.c:199 pre-patch) and
bit9=0. Split #1 = clear bit8 alone (named cell).

== Build (mini-vm, atlh waffle-build) ==========================
Series 104, log /tmp/waffle-kernel-1797264476.log: 104
`applied:` lines incl. `0160-media-camss-csid-gen3-rdi-cfg0-stb-sel-clear-bit8-A-B.patch`,
build exit 0 (waffle-wait verdict 0), kernel waffle-voice
9359fc7486. Fresh ko read from the MODULE-INSTALL tree
`/work/out-waffle-full/drivers/media/platform/qcom/camss/qcom-camss.ko`
(mtime 16:08, `strings | grep -c '0160 CFG0'` = 1) -> md5
`0a94beaf920d8599e0c651f24ec11af7`, sha256 `f7cc9ac33ef5`.
md5 chain verified at /tmp (mini-vm), /tmp/opencode
(workstation), /home/phone (phone), /lib/modules (post-boot).

== PITFALLS pinned this run (3 new) ============================
1. STALE PARTS ARTIFACT: `fap-waffle-build.sh kernel --full`
   runs ONLY the kernel stage (compile + `Modules install`
   into /work/out-<tree>-<mode>). `parts/modules-*.tar.gz`,
   BUILDINFO and boot_b/ are written by the SEPARATE `images`
   stage - the tarball on disk was Dec 13 (00:27, '42
   patches' BUILDINFO), so extracting qcom-camss.ko from it
   produced a stale 4441000a ko WITHOUT the 0160 string
   (`strings` count 0) and one wasted swap+gate cycle.
   Correct extraction: `podman run -v waffle-build:/work ...
   cat /work/out-waffle-full/drivers/media/platform/qcom/camss/qcom-camss.ko`
   THEN `strings ko | grep -c '<tag>'` >= 1 before shipping.
2. SWAP WITHOUT RMMOD NEEDS REBOOT: swap-camss-0160.sh
   follows the run-24 pattern (unbind 4 sensors, install
   ko, modprobe, rebind - never rmmod). The IN-MEMORY
   module stays the boot-time one; journal kept showing
   the old 0x802b2140 + no 0160 line until the AGENT-side
   `reboot` (up 0 min + RTC + ko md5 verified post-boot).
3. fap-home FSCK FAILURE AT BOOT: boot 70 journal showed
   `fap-home contains a file system with errors, check
   forced` + `systemd-fsck@...fap-home: Failed with result
   'exit-code'` x2 -> with `nofail` fstab, /home was NOT
   mounted and /home/phone appeared as an empty root-owned
   stub (scripts/kos 'missing'). Fix (agent-side,
   non-destructive): `e2fsck -y /dev/disk/by-label/fap-home`
   (ref-count + unattached-inode fixes, PASS 5 clean after)
   + `mount LABEL=fap-home /home` -> all files present,
   `df` 224G/64G used. Watch for this after forced
   reboots; `ls /home/phone/*.sh` before gate runs.

== Gate results (run 116, boot 70) =============================
`/home/phone/rear-verify-sfmt.sh` (ov64b 56a18a72cfb0),
reargate.out md5 676b970d (second identical run; first run
17:16 in journal):
| sensor (bus, csid)     | irq delta | raw bytes  | verdict |
| ov64b 6-0010 csid0     | +11       | 201098240  | PASS (C5 control, byte-identical to 0159-era) |
| lyt808 5-001a csid1    | +1        | 0          | NEG (unchanged) |
| imx581 4-001a csid2    | +1        | 0          | NEG (unchanged) |
| imx615 3-0010 csid4    | +1        | 0          | NEG (front, out of re-scope) |
Journal proof (cfg0-stb-sel-0-journal.out md5 a88bb518):
`CSID0/1/2 0160 CFG0_STB_SEL(0x8): cleared read cfg0=0x002b2040`
(pre-enable readback, bit8=0, bit9=0) and
`CSID0/1/2 stream=1 rdi0 cfg0=0x802b2040 rx-mask=0x01bfb800
buf-mask=0x00004000 rdi-ctrl=0x00000001 top-mask=0x00002001`
(EN bit31 set; only bit8 differs from the 0159-era baseline
0x802b2140). One cell changed; everything else identical.

== LATCH map update ============================================
RDI_CFG0 (0x504+0x100*rdi) bit8 RDI_CFG0_TIMESTAMP_STB_SEL:
0x0 (0x002b2040 at configure, 0x802b2040 at stream) vs
0x2140-bit8-set = NO signature change on csid1/2/4 (+1/0 B)
and NO regression on the csid0 control (same 201098240 B).
Named-cell axis: bit8 is NOT required for streaming and NOT
the blocker for the +1/0 B class. bits[11:8]=0x2 remains
only as a PAIR (bit8=0 + bit9=1); the bit9 half is unnamed
in the fork (no define between STB_SEL BIT(8) and
DECODE_FORMAT shift 12) -> next A/B 0161: `val |= BIT(9)`
on top of 0160 -> stream cfg0 0x802b2240 = EXACT vendor
bits[11:8] (one added variable on the bit8=0 base).

== Next (ranked) ===============================================
1. 0161: 0160 + `val |= BIT(9)` in __csid_configure_rdi_stream
   -> readback must show cfg0=0x002b2240 at configure /
   0x802b2240 at stream; A/B lyt808/csid1 + imx581/csid2
   with ov64b/csid0 control.
2. If 0161 NEG: the 0159 CSID-INSTANCE axis (vendor never
   uses csid1/4; only csid0/csid2 stream there) - diff DT
   resource cells csid1/csid4 vs csid0.
3. Waydroid route (0159->0160 numbering collision note: the
   probe series number 0160 is used here; the Waydroid plan
   items in the 0158 record keep their own 0159-0162 labels).
