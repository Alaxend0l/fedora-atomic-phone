# SPDX-License-Identifier: AGPL-3.0-or-later
# 0184 A/B — live-site C-PHY settle 0x020C=0x8A for lyt808: CONCLUSIVE NEG,
# but 0179/0180 settle closure formally REOPENED-then-CLOSED with cell proof
# (2026-12-15, run 186, boot 102, series 128, ko `f29898bf`/`d02e5fed7258`)

## Question

The `+1`/0 B signature (user: "failing across multiple sensors = fundamentally
wrong") prompted a forensic re-read of `csiphy_lanes_enable` instead of another
named-cell guess. The re-read found that the 0179 (`1064856`) and 0180
(`a7afc1e`) per-PHY `settle_cnt` overrides at `:1918` are **dead on arrival for
C-PHY**: the `if (c->is_cphy)` re-derivation at `:1931-1937` overwrites
`settle_cnt` with the link-freq bucket word (0x35/0x22/0x2e) AFTER the
override and BEFORE `csiphy_gen2_config_lanes` writes the `0x020C`
SETTLE_CNT_LOWER cell (`val = settle_cnt` `:1775`, call `:2185`).

## Confounder evidence (pre-0184)

Boot 101 (0183 ko `4bd005e7`) labels: `CSIPHY0/1/2 enable settle:
settle_cnt=0x24/0x3f/0x18` (the :1918 override ran) yet
`CSIPHY0/1/2 enabled: settle_cnt=53/34/46` = 0x35/0x22/0x2e (the bucket
re-derivation won) — identical on every healthy boot since 0179. Same
confounder class as 0178's wrong-file lesson: a label proving the line ran does
NOT prove the register cell received the value.

## Patch (single variable)

`0184-media-camss-csiphy-3ph-perphy-cphy-settle-live-site-A-B.patch`
(commit `31944a2`, hunk `@@ -1928,13 +1928,24 @@`, in-container
`git apply --check` APPLY-OK): at the LIVE re-derivation site, after the bucket
chain, write the per-PHY words named by the 0159 BW-walk rows
(`data_rate_settings_2_3_0`, `cam_csiphy_2_3_0_hwreg.h`):
CSIPHY0 `0x35` (1p2Gsps `0x020C=0x35`, ov64b control), CSIPHY1 `0x8a`
(350Msps `0x020C=0x8A`, lyt808), CSIPHY2 `0x2e` (1p5Gsps `0x020C=0x2e`,
imx581). Front CSIPHY4 keeps the bucket chain. The fork's bucket chain already
agreed with the vendor for the control (1050 MHz <= 1200 -> 0x35) and imx581
(1422.4 -> 0x2e); only lyt808 diverged (DT mirror 2412.8 MHz > 1800 -> 0x22 vs
named 0x8a, 2.8x more settle spacing).

## Build + swap chain

- First launch `1797300643` VOID — the pinned rsync-mirror pitfall recurred
  (mini-vm mirror `series` lacked 0184; `applied: 0184` = 0 despite exit 0).
  Re-rsynced `kernels/qcom-sm8650/patches/` (128 entries, `grep -c "^0"` = 128,
  `uniq -d` empty) and relaunched.
- Build `1797300749` exit 0, `applied: 0184` = 1, `128 patches`.
- ko from the pinned authoritative artifact `/work/out-waffle-full/drivers/
  media/platform/qcom/camss/qcom-camss.ko` (1040648 B): 4-hop md5 chain
  mini-vm `f29898bfce6245e86831199ecdfe9fa9` -> workstation
  `f29898bf...` -> phone `/home/phone` `f29898bf...` -> `/lib/modules` after
  reboot `f29898bf...` (sha256 prefix `d02e5fed7258`).
- `swap-camss-0184.sh` (`b611484f`, sed of the 0183 template); **reboot
  required**: the swap's `modprobe qcom_camss` is a no-op while the old module
  is loaded (run-24 lesson forbids `rmmod camss`), so the first post-swap gate
  pass (boot 101) still exercised 0183 in RAM — caught because the label showed
  `enabled: settle_cnt=34`, not 138. Agent-side reboot (safety rules), new boot
  102 `uptime -s 2026-12-15 03:16:37`.

## Gate + cell-level readback (boot 102)

- `rear-verify-sfmt.sh` (`b5500c47`) run 1: ov64b control `+11`/201098240 B,
  lyt808 `+1`/0 B, imx581 `+1`/0 B, imx615 `+1`/0 B + STREAMON -1.
- Run 2 capture `20261215-0184-run186-cphy-settle-0x8a.out`
  (md5 `21a7d2265302f295b51654b268b1d991`) — byte-identical reargate family to
  the 0163-0171/0178-0180/0183 healthy captures.
- **Override reached the cell this time** (readback gate):
  `CSIPHY1 enabled: settle_cnt=138` (0x8a) and
  `CSIPHY1 enable cphy-rate: ... settle0c=0x8a` (24 post-write samples);
  `CSIPHY0 enabled: settle_cnt=53` (0x35), `CSIPHY2 ... 46` (0x2e).

## Verdict

**CONCLUSIVE NEGATIVE with positive write-path proof.** The vendor's named
350Msps settle spacing (0x8a, 2.8x the fork's 0x22) at the proven live site
does not move lyt808/imx581 off `+1`/0 B, and the named 0x35/0x2e words are
value-identical no-ops for the control/imx581 — the C-PHY settle axis is now
closed WITH cell proof (the 0179/0180 closures were confounded but their
conclusion stands: the cells always held bucket words 0x35/0x22/0x2e, which
0184 confirms are not the blocker).

## Consequence for the route ranking

The named-register exhaustion claim survives with one correction: 0179/0180
never wrote the C-PHY 0x020C cell, and 0184 has now written the named words
there with readback proof. The `+1`/0 B delta remains the *rate inputs*
(0181 control-kill + DT mirror 2412.8 MHz) or a non-named/structural axis:
next agent-side candidate is the fork rear sensor drivers' `pixel_rate` mode
menus (`drivers/media/i2c/lyt808.c`, `imx581.c`; feed
`camss_get_link_freq` `camss-csiphy.c :150`) re-derived from the 0159 named
datarates, or the owner-gated 0111 DT link-freq/settle mirror.
