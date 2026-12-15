# SPDX-License-Identifier: AGPL-3.0-or-later
# 0185 v2 A/B — lyt808 link_freq 705000000: CSIPHY1 locks, CSID1 RX block
# goes live (+22722 irqs, rx BIT12) but RDI stores 0 bytes (2026-12-15,
# boot 102, ko `87d2c62b`, series 129) — FIRST large positive movement on
# a failing rear sensor since the campaign began.

## Result (see `20261215-0185v2-run187-lyt808-link-freq-705000000-rx-live.out`)

- Write-path proof: `CSIPHY1 enable settle: link_freq=705000000 … cphy=1`
  (03:39:39) — the menu idx 1 constant reached the live legacy stream-on path.
- **lyt808 `csid1 irq 4 -> 22726 (delta 22722)`** — vs `+1` on every run
  0160-0184. The CSIPHY C-PHY link now trains and the CSID RX block
  interrupts continuously: `top=0x00000004 rx=0x00001000` (21840 identical
  ISRs; first frame also `0x29000`/`0x1001` variants).
- Still `raw 0 bytes`: `buf_done=0x00000000`, `rdi0-status=0x00000000`,
  and the 0168 CAMIF byte counters `520/524` stay 0 — payload never lands.
- Controls intact: ov64b `+11`/201098240 B (`top=0x2000 rx=0x400077
  buf_done=0x4000` per frame), imx581/imx615 untouched `+1`.

## Interpretation

Two distinct failure layers are now separated by evidence:

1. **Link bring-up layer (FIXED by 0185)**: at the fork's `2412800000`
   the RX block produced ZERO rx irqs (+1 = RESET_DONE only) — the PHY/
   RX never decoded the sensor's actual C-PHY timing. At `705000000`
   (0159-named `685700000` raised past the fork's silent `(700M,1.5G]`
   guard, `camss-csiphy.c :454-457`) the RX decodes packets and floods
   `CSID_CSI2_RX_IRQ_STATUS (0x9C) BIT12`, which is inside the written
   `rx-mask=0x01bfb800` (bits 11,12,13,15,16-21,23,24) and forwards as
   `top=0x4`. The healthy ov64b never asserts any in-mask bit (its
   `0x400077` = bits 0,1,2,4,5,6,22 are all outside the mask) — BIT12
   is a gen3 error/status class the failing rate used to never reach.
2. **RDI/CAMIF storage layer (still open)**: bytes `0x520/0x524 = 0`,
   `buf_done` silent — the frame-end/store stage remains the same stall
   0163/0164 localized (RDI commit), now downstream of a live RX.

So the rate input was a REAL structural blocker (the guard band + wrong
menu constant), exactly the "fundamentally wrong" class the user asked
about — but not the last one. Next single-variable candidates, ranked:

- **0186**: relax the `:455-457` guard floor in `qcom-camss.ko` and
  mirror the exact 0159-named `685700000` (v1's word, 350Msps row) —
  705 MHz is a 3% guard-band compromise, not the vendor word.
- RDI store path words not yet named for a streaming-but-0-byte CSID1
  (0174 `frm_drop 0x540/0x544=0` already closed; `0x508=0x000004`
  cntr-arm cell and `0x214/0x218`-style subsample cells are unexplored).

## Files / chain

- Patch: `0185-media-i2c-lyt808-link-freq-menu-705000000-A-B.patch`
  (`a14e483`), build `1797302298` exit 0, `applied: 0185` = 1.
- ko 4-hop md5 `87d2c62b327ffb96353a7fc030bfba54` (55360 B): container
  `out-waffle-full` -> mini `/tmp/opencode` -> phone `/home/phone` ->
  `/lib/modules` (`swap-lyt808-0185.sh` `cf1697f5`, no reboot: sensor
  kos are rmmod-able, camss `f29898bf` untouched).
- v1 evidence: `20261215-0185v1-lyt808-link-freq-685700000-guard-einval-findings.md`
  (silent band guard, `STREAMON -1 (Invalid argument)`, no settle label).
