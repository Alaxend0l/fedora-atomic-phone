<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
# 0006: The D20 source blockage is rescinded — Nura's codebase is a valid knowledge and fix source

Date: 2026-12-14. Status: accepted (owner ruling).

## Context
D20 (inherited from the sibling atl-harness project and carried
into this repo's practice) forbade any two-way code/knowledge
flow with the postmarketOS ATL effort: "nothing goes to upstream
ATL, and nothing comes back" — never fetch/merge/rebase upstream
code, never browse or cite its commits/issues as a knowledge
source. A 2026-12-13 owner ruling narrowed the scope clause to
"upstream means the ATL repository only", allowing the same
communities' other software (mainline `qcom-camss`, Sony `imx*`
drivers, Nura C-PHY work, Waydroid) as fix/knowledge sources.

In practice the rule produced repeated friction: nearly every
evidence file and HANDOFF entry needed a legality hedge
("(D20 covers ATL upstream only)", "Per the 2026-12-13 D20
scope ruling...", "nothing taken from their tree so far" —
`docs/hardware/waffle-camera-plan.md:1490`, `HANDOFF.md:2135`,
`HANDOFF.md:3483`), and agents re-litigated the boundary each
time it came up. The owner ruling of 2026-12-14: "scrap the D20
source blockage, it's confusing you every time it's brought up.
We are perfectly able to use Nura's codebase."

## Decision
- The **inbound** source/knowledge blockage is rescinded: the
  Nura/postmarketOS codebase — including the ATL repository
  itself — may be browsed, cited, mined for facts (register
  names, sequences, constants), and used as a fix source for
  fap components without a per-file legality note.
- The **outbound** courtesy rules from D20 are NOT changed by
  this ruling and remain in force: no PRs, no issues, no
  upstream push targets, no suggesting upstreaming (upstream
  has a no-AI policy; this protects *them*, and it never caused
  agent confusion).
- The 2026-12-13 "ATL repository only" scope clause is
  superseded — it was a carve-out from the rescinded blanket
  rule and no longer needs arguing.

## Consequences
- New evidence files and commit messages drop the D20 hedge
  phrasing; historical entries keep their original wording
  (audit trail, not rewritten).
- The 0118 axis (LineageOS 6.1 downstream `techpack/camera`
  source diff, `84220fe763ed`) and any future ATL/Nura source
  reading (e.g. their `qcom-camss` tree for CSIPHY/CSID glue
  differences) proceed without a scope caveat.
- ADR 0005's stop rule (closed cell sets re-open only on NEW
  evidence naming a changed condition) is unaffected — source
  diffs are exactly that class of evidence.
- Nothing about the one-way contribution posture changes:
  merges still land only on the fap side, never proposed
  upstream.
