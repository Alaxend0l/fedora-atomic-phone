# SPDX-License-Identifier: AGPL-3.0-or-later
# Probe 0087 (2026-12-13, run 55, boot 7): the D-PHY premise from
# 0086 tested at the CSIPHY layer - NEGATIVE as configured, with the
# journal naming WHY: the CSID decodes the protocol from a SEPARATE
# DT parse (camss.c :4703, ISP-node port bus-type=<1>), which 0087
# did not touch. 0088 candidate named. Also: boot-7 fap-home
# corruption incident (the named c1 alignment candidate MATERIALIZED).

== Staging (patch -> ko) =================================================
Patch `0087-media-camss-csiphy-csiphy4-2ph-ops-A-B.patch` md5 a385c970
(committed e98950f): hunk diff-generated on the 0001-0079-replayed
mini-vm tree (`@@ -3400,7 +3400,7 @@`, tabs exact), forward
`git apply --check` APPLY-OK there, md5 identical both sides; series
md5 7cb3da41 (49 entries).
Build `atlh waffle-build --detach` -> /tmp/waffle-kernel-1797163804.log
+ .status, `waffle-wait` verdict exit 0; build marker
`stage/kernel-source` = `waffle-voice 9359fc74... + kernels/qcom-sm8650/
patches (49 patches)` confirms replay count. Ko
`out-waffle-full/.../qcom-camss.ko` md5 **dd4cc426** (mtime 07:10 EST
= 13:10 CET, this build).
Phone staging (slot B back, boot 6): /home/phone/qcom-camss-0087.ko
dd4cc426 md5-verified both sides; prior live ko saved as
/home/phone/qcom-camss-0079-live.ko (**fccb8c3e**); file-copy swap to
`/lib/modules/7.4.0-rc3-fap-waffle+/kernel/drivers/media/platform/
qcom/camss/qcom-camss.ko` (the real load path - NOT /usr/local/...;
modinfo -n names it). Single variable intact: live imx615.ko
**6c384e11**, ov64b.ko **e82325d0** untouched.

== BOOT 7 INCIDENT: fap-home corruption MATERIALIZED (named) ============
Owner reboot 13:16:34 -> black screen reported. Remote diagnosis:
- `journalctl -b -p err`: `systemd-fsck@dev-disk-by-label-fap-home:
  fsck failed with exit status 4` REPEATEDLY (13:16:23..13:18:52+):
  `fap-home contains a file system with errors, check forced.` +
  `fap-home: Directory inode 14417975, block #0, offset 0: directory
  corrupted` (exit 4 = errors left unrepaired; fsck cannot fix a
  MOUNTED-fs race at boot).
- The retry storm spawned hundreds of transient units ->
  `pam_systemd ... Varlink call io.systemd.Login.CreateSession failed:
  io.systemd.Login.UnitAllocationFailed` for sddm-autologin -> the
  graphical session was delayed ~2 min = the black screen. It
  recovered by itself: session 74 seat0/tty1, sddm active,
  card1-DSI-1 connected, backlight 615. NOT a 0087 regression:
  qcom-camss loaded clean (dd4cc426, dummy-regulator lines only).
- Consequence: **fap-home did NOT mount this boot** - /home/phone is
  the empty root-fs scaffold (inode 1359, Nov 20 timestamps); every
  /home/phone script and ko backup is invisible while the partition
  sits unmounted (data intact on disk). `/home/phone/0087-front-
  stream-cells.sh` pushed on boot 6 was GONE; run scripts and raw
  outputs re-pushed/written under /tmp instead.
- Recovery of the byte-exact rear gate: `rear-verify-sfmt.sh`
  restored from the workstation backup
  `~/Develop/fap-backups/20261212-phone-home/phone/rear-verify-sfmt.sh`
  md5 **b5500c47** (pushed to /tmp, md5-verified on the phone) -
  the fap-home backup tar saved the gate.
- This is the named corruption-risk candidate from the ledger
  (c1 `fap_home` start `64039788` = 81,920 B off a 256-LBA boundary)
  now REALIZED: a real ext4 directory-inode corruption. Agent did
  NOT fsck the unmounted partition unprompted (disk write = owner
  call); the owner authorized it the same day ("write the disk") -
  repair executed and pinned in `20261213-0089-fap-home-fsck-repair.md`
  (`e2fsck -f -y` exit 1, corrupted dir was a
  `/phone/.cache/mesa_shader_cache/84` cache subdir, one orphan to
  lost+found, no data loss; `/home` remounted live, all /home/phone
  files byte-exact). Named pitfall: the retrying `activating (start)`
  `systemd-fsck@…` unit itself holds the device EBUSY -
  `systemctl stop` it before any manual e2fsck.

== Run 55 result: NEGATIVE as configured, journal names the gap ========
Output 20261213-0087-run55-front-2ph-ab.out. Rear gate FIRST on the
same boot: EXACT C5 - ov64b csid0 `+11`/201098240 B, lyt808/imx581/
imx615 `+1`/0 B (fresh counters 0-based).
Front: DELTA csid4 = **1**, raw **0 B** - the old signature. BUT the
journal proves the 2ph ops DID run:
  `CSIPHY HW Version = 0x00` - the 2ph driver's OWN dev_dbg
  (camss-csiphy-2ph-1-0.c :46 readl(CAMSS_CSI_PHY_HW_VERSION=0x188)),
  captured live via dyndbg `file camss-csiphy-2ph-1-0.c +p` (the
  print string is `CSIPHY HW Version`, NOT `CSIPHY 3PH HW Version` -
  a named discriminator that the 2ph ops were in play).
  The 0048 site lines still read `b0=0xff` - now fully explained:
  the shared csiphy_set_power_legacy/csiphy_stream_on_legacy dumps
  poke the 3ph status offset (base+0x10B0) which a 2ph block does
  not implement (0xff).
  imx615 streamed readback 0x0100=0x01 0x0303=0x02 (ret 0) - sensor
  unchanged, still 0x0303=0x02 (2-lane?? see caveat below).
The missing half, NAMED: `CSID4 configure-rx: cphy=1 lanes=3
assign=0x210` - the CSID still decodes C-PHY. Cause found in the
replayed tree: `camss.c :4703 lncfg->is_cphy = vep.bus_type ==
V4L2_MBUS_CSI2_CPHY` parses the **ISP node's own port endpoints**
(fap-full.dts :4467/:4478/:4489 `bus-type = <0x1>` under
isp@acb6000 ports 0..3/4), NOT the sensor endpoint (which carries
no bus-type at all, vendor `qcom,cam-sensor3` endpoint likewise
bare at vendor-slotA.dts :7673-7676). One parse feeds BOTH the
CSID
`configure-rx cphy=` cell and the CSIPHY clock-rate selection
(:162 `lane_cfg.is_cphy ? link_freq/14 : link_freq/4`). 0087
flipped only `csiphy_res_sm8650[4].hw_ops` - a design flaw in THIS
patch (named): hw_ops selects register semantics, but bus_type
selects the wire protocol at CSID + clock math.
Sensor-side caveat (deferred, second variable): the live imx615
mode still programs `0x0303=0x02` (2 data lanes per patch 0020's
`data-lanes-minus-one` reading) while the DT endpoint says
`data-lanes=<0 1 2 3>` and the vendor says 4 lanes / 716.3 Mbps -
lane-count coherence is a separate variable.

== Fresh pitfalls pinned (script bugs, run 55 first attempt) ===========
1. `devmem` does NOT exist on the fap phone image (no busybox
   either) - all CSIPHY/CSID cell readbacks come from ko-side
   prints; a 2ph cell dump (LNn_CFG2=0x004+0x40n, GLBL_* per
   :17-28) needs a 0088-style dump print, not a shell script.
2. `/proc/interrupts` column 1 is the IRQ NUMBER, not the count -
   naive `awk '{print $1}'` printed 232..236 constants; 0075's
   `for(i=2;i<=9;i++)s+=$i` sum is the count (the committed
   0087 script now copies 0075 mechanics verbatim).
3. V0 must be resolved by scanning /sys/class/video4linux/*/name ==
   msm_vfe0_video0 (a media-ctl grep picked /dev/video2 -> EPIPE);
   and the link-clear [0] pass + rdi0 set-format matter.
4. Multi-line sudo bash -c quoting breaks on nested quotes - use
   the heredoc `cat <<'EOF' | ssh ... "cat > /tmp/x.sh"` pattern.

== 0088 candidate (named, ko-only, single variable) ====================
Force the protocol at the ONE parse site: camss.c :4703
`lncfg->is_cphy = false` for the port-4/CSID4 interface (or gate on
`csd->interface.csiphy_id == 4`), keeping 0087's hw_ops flip -
then CSID4 configure-rx flips to `cphy=0 lanes=4 assign=0x3210`
(matching the vendor's 0x3210 exactly) and csiphy :162 uses the
D-PHY `link_freq/4` clock math. Ko-only, no DTB reflash (the DTB
alternative - bus-type=<2> on ISP port endpoints - needs an owner
flash of the dtb partition; prefer the ko path). Pair with the
imx615 0x0303 lane-count question as a SEPARATE next variable.

== Verdict ==============================================================
0087 NEGATIVE (as configured): CSIPHY4 ran 2ph ops (HW Version
0x188 -> 0x00; 3ph 0xff status reads now explained) but CSID4 kept
decoding C-PHY from camss.c :4703's bus-type parse, so the front
signature stayed `+1`/0 B. The 0086 premise survives with a
NAMED missing half -> 0088 (:4703 is_cphy=0 for CSID4, ko-only).
Rear gate exact C5 on the same boot. Boot-7 fap-home corruption
incident pinned separately - an owner fsck decision is now open.
