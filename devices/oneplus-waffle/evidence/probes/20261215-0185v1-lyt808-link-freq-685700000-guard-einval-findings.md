# SPDX-License-Identifier: AGPL-3.0-or-later
# 0185 v1 A/B — lyt808 link_freq menu 685700000: STREAMON -1 (EINVAL) from a
# SILENT fork C-PHY band guard (2026-12-15, boot 102, ko `224ae288`, series 129)

## Hypothesis (from the user's "fundamentally wrong" framing)

0184 closed the last named register cell with readback proof, so the only
proven-divergent axis left is the RATE INPUT feeding those cells. Forensic
trace: the `CSIPHYn enable settle: link_freq=1050000000/2412800000/1422400000`
labels come from the sensor drivers' own `V4L2_CID_LINK_FREQ` int-menu
constants (`camss.c :4561 v4l2_get_link_freq` reads the subdev control;
`ov64b.c :58`, `lyt808.c :59`, `imx581.c :59`), NOT the DT — the DT
`link-frequencies` cell only gates probe (`lyt808_check_hwcfg :1508-1513`
compares the flashed cell to `LYT808_LINK_FREQ`). That corrects the 0111
"DT mirror" premise: the mirror point is agent-side (`lyt808.ko` hot-swap).
0159 names lyt808 `datarate=685700000` (350Msps table row) — a 3.5x outlier
vs the fork's `2412800000`.

## Patch (v1)

`0185-media-i2c-lyt808-link-freq-menu-685700000-A-B.patch` (PREP `4b3843c`):
add `LYT808_LINK_FREQ_VENDOR 685700000LL` as menu idx 1 (`link_freq[]`
:115-117), point both modes' `link_freq_idx` at it (:1045/:1060), keep
`LYT808_LINK_FREQ` for the hwcfg DT compare. Build `1797301716` exit 0,
`applied: 0185` = 1; ko `out-waffle-full/drivers/media/i2c/lyt808.ko`
55360 B md5 `224ae2884bc54534b970ee401337cb22`, 4-hop chain to `/lib/modules`
(sha256 `5ece81084e70`) via `swap-lyt808-0185.sh` (`cf1697f5`; sensor kos are
rmmod-able, no reboot needed, camss `f29898bf` untouched). Probe alive:
`lyt808 5-001a: Sony LYT808 identified (id 0x9186)` 03:29:50.

## Result — NEW signature, then exact root cause

`rear-verify-sfmt.sh` x2 (03:30, 03:36): control ov64b `+11`/201098240 B,
imx581/imx615 unchanged, but **lyt808 `VIDIOC_STREAMON returned -1 (Invalid
argument)`** — with the SAME run still printing full `CSID1 configure-rx/
stream=1/ISR` labels at 03:30:07 (CSID clamps negatives at `camss-csid.c
:551-552`), while `CSIPHY1` shows power/reset site labels
(`power-pm/site-1..5/reset-assert/reset-release/site-9/hwver-*`, 03:30:07)
and then NOTHING: no `mux-pre` (`camss-csiphy.c :469`), no `enable settle:`
(:1928). The stop point is the SILENT band guard:

```
camss-csiphy.c csiphy_stream_on_legacy :454-457 (0069 lineage):
if (cfg->csi2->lane_cfg.is_cphy &&
    !((link_freq > 700000000LL && link_freq <= 1500000000LL) ||
      (link_freq > 1800000000LL && link_freq <= 2500000000LL)))
        return -EINVAL;   /* no dev_err */
```

Control group rules out confounders: identical swap flow + ko chain for
ov64b/imx581 (untouched drivers) passed at 1050/1422.4 MHz, both inside the
band; only the 685.7e6 mirror violates it.

## Consequence — a "fundamentally wrong" structural candidate

The vendor's named 350Msps row (0159: `datarate=685700000`) sits BELOW the
fork's invented 700 MHz C-PHY floor: the guard makes the vendor's own rate
UNREACHABLE for lyt808 at stream-on, an input-level asymmetry the named-cell
campaign could never see. 0185 v2 (`a14e483`) mirrors the guard-passing
minimum 705000000 instead (one-variable discipline). If v2 is NEG, 0186 =
relax the `:455-457` band in the camss ko and mirror 350000000 (the exact
0159-named bucket).

## Files

- v1 patch: superseded by `0185-…-705000000-A-B.patch` (rename in `a14e483`).
- v2 gate capture follows in `20261215-0185v2-*` (separate findings).
- Live-path proof labels: `CSIPHY1 … site-N …` sequence ending before
  `mux-pre`/`enable settle:` (journal -b 0, 03:30:07).
