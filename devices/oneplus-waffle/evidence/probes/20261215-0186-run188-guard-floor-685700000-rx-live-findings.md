# SPDX-License-Identifier: AGPL-3.0-or-later
# 0186 A/B — camss C-PHY guard floor 700M->300M + lyt808 menu EXACT 0159
# word 685700000: vendor rate now live on the wire, lyt808 CSID1 stays
# RX-live (+18980/+19427); the RDI/CAMIF store layer is the SOLE
# remaining rear blocker (2026-12-15, run 188, boot 103, series 130,
# camss ko `94904bc9`, lyt808 ko `224ae288`)

## Hypothesis

0185 v1 proved the fork-invented band guard (`csiphy_stream_on_legacy
:454-457`, floor `700000000`, 0069 lineage) silently blocks the exact
0159-named word `685700000`; 0185 v2 proved the rate axis live at the
guard-passing approximation `705000000` (csid1 `+22722`). 0186 removes
the guard delta (floor `300000000`) and re-mirrors the exact vendor
word, so the whole rate-input chain (menu constant -> guard -> CSIPHY
`enable settle` -> clock rates -> CSID) matches the 0159 reference at
the named-word level.

## Patch + build chain

- `0186-camss-cphy-guard-floor-300m-lyt808-685700000-A-B.patch`
  (PREP `cda6cc6`): one logical variable (guard band admits the vendor
  word) across two files — camss floor `700000000 -> 300000000`
  (upper `1500000000` and the `1.8G-2.5G` band untouched; 0069 comment
  replaced with the 0186 rationale) + lyt808 `LYT808_LINK_FREQ_VENDOR
  705000000 -> 685700000` (menu idx 1; `LYT808_LINK_FREQ` kept for the
  `check_hwcfg :1509` DT compare so probe survives).
- `git apply --check` APPLY-OK in-container on the post-0185 series
  tree (context columns `cat -A`-verified: `:456` is 1 tab + 6 spaces —
  an initial 2-tab draft failed `patch does not apply`).
- Build `1797302962` exit 0, `applied: 0186` = 1; ko extraction from
  pinned `out-waffle-full`: qcom-camss 1040648 B md5
  `94904bc936799cf327ae5226f8215b58`, lyt808 55360 B md5
  `224ae2884bc54534b970ee401337cb22` (byte-identical to 0185 v1's
  `685700000` ko — expected, same source constant).
- 4-hop md5 chain mini -> /tmp/opencode -> /home/phone -> /lib/modules
  (`swap-camss-0186.sh` `5aa93116`, `swap-lyt808-0186.sh` `532287ab`;
  sha256 prefixes `d130b713`/`5ece8108`), then agent-side **reboot**
  (boot 103; camss is not rmmod-able — the 0184 hot-swap-!= -live
  pitfall), post-boot md5 re-verified before gating (a `$(uname -r)`
  local-expansion scare re-checked with a quoted `bash -c`).

## Result (`20261215-0186-run188-reargate.out` + journal)

- Write-path proof: `CSIPHY1 enable settle: link_freq=685700000
  timer_clk=400000000 settle_cnt=0x3f cphy=1` (03:52:21) — the exact
  0159-named word crosses the relaxed guard and reaches the live
  legacy stream-on path; probe alive on every boot (`identified` labels).
- lyt808: run 1 `csid1 irq 0 -> 18980`, run 2 `18980 -> 38407` —
  reproducible RX-live, identical ISR signature to 0185 v2: 18981 ISRs
  `top=0x00000004 rx=0x00001000 buf_done=0x00000000 en_vc=0x1`,
  `rdi0-status=0x00000000`, 0168 CAMIF `520/524=0x000000`.
- Control untouched: ov64b `11 -> 22` (delta 11)/201098240 B — its
  1050 MHz sits inside both the old and new band, so the guard change
  cannot affect it (pre-registered control logic held); imx581
  `1 -> 2`, imx615 `1 -> 2` + `STREAMON -1 (Broken pipe)` (drivers
  untouched). The byte-identical reargate family (21a7d226/7b0aa69b)
  is broken only by the intentionally-moved lyt808 line.

## Verdict

**NEG for frames, POS for the rate layer: the 0159-named rate input
chain is now fully mirrored (guard + menu + labels) and lyt808 holds a
live C-PHY link at the vendor word.** The failing layer is isolated to
the CSID **RDI store path**: RX decodes and floods 0x9C BIT12 (in
`rx-mask=0x01bfb800`), yet `buf_done` (0x8C BIT14), `rdi0-status`
(0xEC) and CAMIF byte counters (0x520/0x524) stay 0 — the same
frame-end/store stall 0163/0164 localized, now studied with a
streaming-but-0-byte CSID1 (a strictly better baseline than `+1` for
the next probes).

## Next candidates (ranked, single-variable)

1. RDI store-path cells unexplored on a live RX: `0x508=0x000004`
   (0168 cntr-arm neighbor), `0x514/0x518`-style irq-subsample cells
   (cf. custom_csid480 `0x314/0x318` pattern), and the 0x9C BIT12
   meaning (error/status class only assertable post-lock).
2. `settle_cnt=0x3f` at the `enable settle` label (0184 proved the
   bucket site writes 0x35 for <=1200M; re-check the *legacy* settle
   cell `0x020C` value at the v1 word).
3. imx581 menu mirror `2400000000` (0159 row; needs the same guard
   band? 2400 MHz is inside `(1.8G,2.5G]` — no camss change needed).
