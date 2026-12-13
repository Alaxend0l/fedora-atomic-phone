# SPDX-License-Identifier: AGPL-3.0-or-later
# Research note 0082 (2026-12-13, owner question: "how do UBPorts
# and postmarketOS/Nura handle it?") - the three ecosystem
# strategies for cameras on Android hardware under Linux, and what
# each implies for the waffle front imx615 wall. D20 boundary:
# cited as public comparison points the owner asked about - not
# used as a design knowledge source for ATL fixes, no code
# fetched or merged.

== Strategy 1: UBPorts / Halium - reuse the vendor's closed HAL ===
Model (ubports.com/halium, docs.halium.org): run a minimal
Android distribution inside an LXC container on top of the
GNU/Linux core; libhybris lets Linux userspace (Qt/ubuntu-touch
camera app, later Android Camera2 NDK backends) call the OEM's
PROPRIETARY HAL blobs (camera, sensors, RIL). The camera HAL is
the vendor's closed CAMX/CHI userspace, which talks to the
vendor's DOWNSTREAM camera KMD on the vendor boot/vendor
partition - not to mainline camss.
Costs visible in the community's own words: a stack 'includes
Linux kernel + Android HAL + libhybris + camera + sensors',
video recording needed 'a set of custom patches on the Android
side (which isn't easy to forward-port)'.
Implication for waffle: not viable for our goals - the blob
route requires shipping the vendor's downstream kernel +
closed CAMX stack alongside (or instead of) our fap kernel,
and contributes nothing measurable to the mainline-style
front-camera wall we're debugging.

== Strategy 2: postmarketOS/Nura - mainline driver + libcamera ===
Model (wiki.postmarketos.org/wiki/Camera - Nura is the
rebranded postmarketOS): the SAME driver family as our fork -
upstream qcom-camss (docs.kernel.org/admin-guide/media/
qcom_camss.html) + libcamera userspace whose simple pipeline
handler 'automatically detected the qcom-camss media graph'
and adds software-ISP processing; userspace apps megapixels /
Plasma Camera. Documented recent wins on Qualcomm mainline:
- Fairphone 4 (Qualcomm): 'all 3 cameras supported, main rear,
  ultra-wide...' (Luca Weiss, Nura developer).
- Fairphone 6 (SM7635/milos): OV13B10 -> CSIPHY v2.2.1 ->
  CSID665 -> TFE665 -> DDR 'full capture pipeline'.
- PinePhone-class: sunxi IFE bridge, no blobs.
- D-PHY MSM8998-era devices: downstream-adjacent ports.
TIMELINESS SIGNAL (public news, Dec 2026): Nura developers
(David Heidelberg, Petr Hodina) announced 'we've got C-PHY mode
working on Qualcomm devices!' - i.e. mainline C-PHY capture was
NOT working on the common driver family until essentially this
month. That is the same wall our runs 44-53 characterize
(cphy=1, settle/assign cells proven, rx=0), from a different
project with the same kernel driver lineage. It corroborates
(externally, without being a knowledge source per D20) that
mainline C-PHY modeling gaps are real and recent everywhere -
our zero-packet signature is not obviously a fork-local
regression.
Own-tree cross-check (no upstream browse): our waffle DT
csiphy4_ep uses D-PHY-style 'data-lanes = <0 1 2 3>' (:1519-
1520) while the probe prints cphy=1 lanes=3 assign=0x210 -
patch 0059 v2 already compensates the lane mask in code. The
C-PHY endpoint DT spelling (clock-lanes absence, odd lane
positions) inside v4l2-fwnode's is_cphy detection chain stays
a named local inspection item.

== Strategy 3: Waydroid MAINLINE - generic v4l2 HAL (0077-0081) ==
Already pinned: ro.hardware.camera=v4l2 external HAL reading
passed-through /dev/videoN (0 devices today, matching open
upstream bug #2365), or host-AIDL ICameraProxy via
/system/etc/hostaidls.conf (no daemon packaged). This is the
'comparison point' the owner opened.

== Comparison table for the waffle goal ==========================
                  UBPorts/Halium     Nura/pOS mainline     Waydroid MAINLINE
camera stack      vendor CAMX blob   qcom-camss+libcamera  v4l2 external HAL
kernel driver     vendor downstream  upstream camss (same  host's camss
                  KMD                as our fork)          (/dev/videoN)
C-PHY capture     works (vendor      working since ~this   n/a (0 devices
                  closed stack)     month, per news)      first
code freedom      none (blobs)       full (like ours)      full
sm8650 imx615     needs vendor boot  our exact problem     blocked upstream-
                  partition                                wide 0-devices bug

Takeaway: our fork's approach (upstream camss, from-scratch
gap work per D27) is the same strategy Nura uses and the only
one that keeps code freedom without vendor partitions; the
December 2026 external C-PHY milestone says the whole ecosystem
is at the frontier of exactly the wall our ledger documents.
The Waydroid comparison point (0077) is constrained by a
separate upstream gap (#2365/missing provider binary, 0081).

== Addendum (2026-12-13, owner ruling) =====================================
D20's no-code/no-knowledge flow binds to the **ATL repository
only** (the hard fork for Andrun, per atl-harness
docs/decisions.md D20 scope clause). Nura/postmarketOS' other
software - the Linux kernel qcom-camss driver included - IS a
legitimate knowledge AND fix source for non-ATL components like
the fap kernel patch series. This note's earlier "not used as a
design knowledge source" framing was an over-broad reading;
measurements and citations unchanged.
