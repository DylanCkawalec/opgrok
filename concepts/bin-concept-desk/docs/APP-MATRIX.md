# APP-MATRIX — bin-concept-desk

## Utility
A note whose numbers can each be traced to a certificate, or are printed as Absence.

## Graph lineup
The input ERD is `inputs/erd.graph.json`, a byte copy of `APPENDIX/desk/docs/graph.json` (sha256 recorded in `CONCEPT.json`). Eight nodes (seven kinds + `n.gap`), three edges (`e.states` spine, `e.gates` gate, `e.sourced` support).

## What the owner understands
Which figures are facts (certified by the binary), which are refuted, which are open, and which are only generated hints.

## Golden path — view, no price
Bind issuer and cut-off; lock the metric (certified by `desk.c1`); write the view; scanNumerals refuses the unlocked 1,500,000 (`desk.c3` is refuted); mark `price_unlocked`; print the not-seen list; compile; commit.

## Golden path — model lock
Not on the fixture: no model file is locked, so the price row is Absence.

## Functions
Proposed generalized server-side methods (see `openapi.yaml`): `face`, `probes`, `route`, `intake_block`, `answer_save`, `pure` (scanNumerals, price gate, period gate, clock), `helper` (PCVC-tagged lookup), `compile`, `commit`, `verify`, `memory_read`, `memory_write`, `trace`.

## Types
`measureRole`, `claimRole`, absence codes and bans are as in `schemas/entities.csv` and `schemas/graph.schema.json`. A probe is a typed question (`schemas/question.schema.json`).

## Checksum events
Each event of the room maps to a sealed artifact: claim certificate (`certificate_sha256`), envelope (`content_hash`), pack (`certificateSha256`).

## AI in the loop
PCVC-tagged points (non-core, helper or generative sources) are listed in `schemas/probe-routing.json`:

| PCVC-tagged point | kind | probes | could be served instead by | saved writes |
|---|---|---|---|---|
| lookupFiling (EDGAR) | lookup | p.09, p.10 | deterministic: a sha256-pinned EDGAR snapshot as a Mode 1 feed | 0 |
| Mode 3 not-seen hint | generative | none (targets `n.gap`, `n.model`) | none: the not-seen list is the owner's | 0 |

No desk probe routes to Mode 3 (baseline APP-MATRIX "AI in the loop": no model call between the view and the note).

## Assumptions the system will not fill
No default price, no default "we saw everything", no assumed period.

## Guide — the 24 questions

| # | Question | Required | Entities | Relation | default PCVC |
|---|---|---|---|---|---|
| 1 | Issuer | yes | company | STATES | never |
| 2 | As-of | yes | process | GATES | never |
| 3 | Question the note answers | yes | claim | STATES | never |
| 4 | Metric | no | measure | STATES | never |
| 5 | Period of metric | yes | measure | GATES | never |
| 6 | Model lock | no | model | SOURCED_FROM | never |
| 7 | Recommendation | yes | claim | STATES | never |
| 8 | What was not seen | yes | absence | GATES | never |
| 9 | Channel check | no | claim, person | STATES | never |
| 10 | Public filing via PCVC | no | evidence | CORRELATES_TO_PUBLIC | draft |
| 11 | Contradiction with filing | no | claim | CONTRADICTS | never |
| 12 | Cut-off | yes | process | GATES | never |
| 13 | Audience | yes | process | LABELS_AS | never |
| 14 | Position size | no | measure | GATES | never |
| 15 | Catalyst | no | claim | GATES | never |
| 16 | Kill criterion | no | claim | GATES | never |
| 17 | Source register | yes | evidence | SOURCED_FROM | never |
| 18 | Open item | no | absence | GATES | never |
| 19 | Price target | yes | measure | SOURCED_FROM | never |
| 20 | Base vs downside | no | measure | STATES | never |
| 21 | Subsection: revenue definition | no | measure | LABELS_AS | never |
| 22 | Subsection: consensus source | no | measure | CORRELATES_TO_PUBLIC | never |
| 23 | Subsection: blotter line | no | measure | SOURCED_FROM | never |
| 24 | Subsection: what would falsify | no | claim | GATES | never |

## Process, as a story
The owner states five claims. On the fixture the binary certifies three (`desk.c1` metric, `desk.c2` filing date, `desk.c4` graph sound), refutes one (`desk.c3`: the view cites 1,500,000, the locked figure is 1,250,000), and leaves `desk.c5` inconclusive (no channel-lock row in the pinned data). It seals a pack that a browser app could show and a private shelf could import.

## Final layer
The profile's private memory: the pack graph's Saved nodes and edges, namespaced by app (`tracn.desk`), collapse `(app, kind, key)`.
