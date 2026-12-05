---
doc_id: UPD-401
title: "ERD - Update (app 7)"
status: generated
authority: generated from the grammar by inputs/make_erd_md.py; do not edit by hand (build.sh fails on drift with --check)
layer: design
tags: [erd, grammar, kinds, relations, collapse, share, bans]
summary: "The class diagram of one update room, generated from graph.schema.json, entities.csv, relations.catalog.csv and bans.json, with instance counts from the scenario graphs."
references:
  - UPD-402 design/UX-WIRE.md
  - UPD-020 SEARCH-MATRIX.md
  - UPD-210 schemas/BINARY.md
---

# ERD — Update (app 7)

This file is **generated** by `inputs/make_erd_md.py` from `schemas/graph.schema.json`, `schemas/entities.csv`, `schemas/relations.catalog.csv` and `schemas/bans.json`. `build.sh` runs `make_erd_md.py --check` and fails when this file and the grammar disagree. The instance graph is `out/graph.json`: 55 nodes and 82 edges in the canonical (contradiction) scenario. All data in it is SYNTHETIC.

```mermaid
erDiagram
  company ||--o{ period : REPORTS
  period ||--|| process : GATES
  investor }o--|| company : HOLDS
  packet }o--|| period : COVERS
  packet ||--o{ kpi : CONTAINS
  kpi }o--|| period : MEASURED_IN
  kpi }o--o{ evidence : SOURCED_FROM
  kpi }o--o{ kpi : DERIVED_FROM
  kpi ||--o| kpi : ROLLS_FORWARD
  statement }o--|| kpi : STATES
  statement }o--o{ kpi : RECONCILES
  statement }o--o{ kpi : CONTRADICTS
  question }o--o| kpi : ANSWERS
  question }o--|| process : RAISED_IN
  ask }o--|| investor : ASKS
  milestone }o--|| period : OCCURRED_IN
  narrative }o--o{ kpi : CITES
  kpi }o--o{ lp_report : ROLLS_UP
  lp_report }o--|| investor : REPORTS_TO
  kpi }o--o| gap : BLOCKED_BY
  process ||--o| packet : SUPERSEDES
```

RECONCILES and CONTRADICTS also join a kpi to a kpi (a sealed prior figure, or the VDR ARR, against the ledger figure). Mermaid shows one pair of ends for each.

## Kinds (14)

`collapses on` is the key that merges two rows into one node; the node's `key` is those values joined with `~`. `share` is derived from the kind and the role views (`schemas/visibility.catalog.csv`); there is no share toggle. `pcvc` says what a helper may do with the kind.

| Kind | Collapses on | Fam | Share | Properties | helper (PCVC-tagged) | Count (canonical) |
|---|---|---|---|---|---|---|
| company | issuerId | fact | workspace | issuerId, legalName, workingName | nothing | 1 |
| process | roomId | classification | workspace | roomId, cadence, cutoff, audience, period, fxRate | p.12 FX reference as a Draft pointer (fxRate stays owner-locked) | 1 |
| period | periodId | classification | workspace | periodId, start, end, kind | nothing | 3 |
| kpi | kpiRole + period + source | measurement | workspace | kpiRole, period, source, unit, value, lockId, display, definition, absenceCode, certificateId | nothing. Value only from a certificate or an envelope | 22 |
| statement | kpiRole + period + author | assertion | workspace | kpiRole, period, unit, statedValue, author | nothing | 9 |
| evidence | sha256 | evidence | workspace | filename, sha256, origin, asOf, lockId | nothing | 3 |
| packet | contentHash | pointer | pointer | packetKind, roomId, asOf, contentHash, version | nothing (read-only memory) | 2 |
| question | questionId | assertion | workspace | questionId, text, askedBy, status, answer, firstAnswered, quote, sourceSha256 | nothing | 3 |
| ask | askType + target | classification | workspace | askType, text, status, target, openedIn, carriedFrom, closedIn, outcome | nothing | 3 |
| milestone | milestoneId | assertion | workspace | milestoneId, text, date, pointerUri | p.27 public pointer, Draft | 2 |
| narrative | period | assertion | workspace | period, prose, sentences, cites, scan | p.31 / p.32 prose, Draft, generated, no numeral of its own | 1 |
| lp_report | holderId + period | pointer | pointer | holderId, period, fields, reportedValue, benchmark, absenceCodes | p.38 benchmark, context only | 1 |
| investor | holderId | pointer | pointer | holderId, fundName, investedCapital, ownershipFd, instrument, holderKind | nothing | 3 |
| gap | slot + period | gap | workspace | slot, period, reason, absenceCode | nothing | 1 |

## Relations

There are 21 allowed verbs and 4 forbidden verbs.

| Verb | Ends | Lock | Rule | Properties | Count (canonical) |
|---|---|---|---|---|---|
| REPORTS | company to period | owner note | Both ends must exist. | periodId | 3 |
| GATES | period to process | owner note | Cut-off gates the room. | cutoff, cadence, audience | 1 |
| HOLDS | investor to company | sealed VDR memory | Carried from the VDR packet; never re-typed. | investedCapital, ownershipFd, instrument | 3 |
| COVERS | packet to period | sealed packet hash | A sealed packet covers one period. | contentHash | 2 |
| CONTAINS | packet to kpi | sealed packet hash | A sealed figure as it was sealed. | slotId | 6 |
| MEASURED_IN | kpi to period | certificate | Both ends must exist. | period, unit | 10 |
| SOURCED_FROM | kpi to evidence | certificate over a pinned export | The export is pinned by sha256. | sha256, row | 11 |
| DERIVED_FROM | kpi to kpi | Mode 2 envelope + certificate | The circuit is named on the row. | circuit, envelopeHash | 6 |
| ROLLS_FORWARD | kpi to kpi | Mode 2 envelope + certificate | Zero residual or the residual prints. | residual | 1 |
| STATES | statement to kpi | founder draft | Draft until a certificate agrees. | statedValue | 9 |
| RECONCILES | kpi or statement to kpi | Mode 2 envelope + certificate | Reported and ledger figures agree (delta 0). | reported, ledger, delta, averaged | 3 |
| CONTRADICTS | kpi or statement to kpi | Mode 2 envelope + certificate; owner acknowledgement | Both figures print with the delta. averaged false. Never silently edited. | reported, ledger, delta, averaged, acknowledged | 4 |
| ANSWERS | question to kpi | owner note | Answered once; remembered. | answer, firstAnswered | 2 |
| RAISED_IN | question to process | owner note | Both ends must exist. | askedBy | 3 |
| ASKS | ask to investor | owner note | Typed ask. | askType | 3 |
| OCCURRED_IN | milestone to period | owner note | Dated inside the period. | date | 2 |
| CITES | narrative to kpi | numerals.scan | Draft prose cites Saved nodes only. | sentence | 5 |
| ROLLS_UP | kpi to lp_report | certificate | Certified kpis only. | field | 6 |
| REPORTS_TO | lp_report to investor | owner note | Both ends must exist. | period | 1 |
| BLOCKED_BY | kpi to gap | owner note | A gap blocks a slot until evidence lands. | reason | 1 |
| SUPERSEDES | process to packet | owner note (full_owner) + pinned packet hash | A new version of the same period supersedes a sealed packet; both stay on the record; every restatement prints with the delta and needs an acknowledgement. | contentHash, reason, version | 0 |

Forbidden verbs (`schemas/bans.json`, enforced by `m2.ban.scan`):

- AVERAGE. Two figures are never blended.
- WRITE_PUBLIC. The room never writes to a public source.
- RESTATE_SILENT. A sealed figure is never edited; a restatement is a CONTRADICTS edge.
- ESTIMATE. No helper-made figure enters the graph.

`bans.json` also forbids the kinds `estimate`, `forecast`, the properties `average`, `blended`, `estimate`, `projection`, the origins `model`, `pcvc` on a Saved node, and the hedge tokens `approximately`, `roughly`, `estimated`, `guaranteed`, `projected` in any text property. The refusal fixtures in `inputs/fixtures/` fail closed; certified rule_holds claims c77 to c82 record each refusal.

## Instance graphs by scenario

| Scenario | Period | Nodes | Edges | Saved | Draft | Needs evidence | Absence |
|---|---|---|---|---|---|---|---|
| contradiction (canonical, inputs/) | 2026-Q3 | 55 | 82 | 40 | 12 | 2 | 1 |
| gap | 2026-Q3 | 55 | 82 | 41 | 12 | 1 | 1 |
| happy | 2026-Q3 | 54 | 81 | 41 | 12 | 0 | 1 |
| monthly | 2026-09 | 54 | 81 | 41 | 12 | 0 | 1 |
| restated | 2026-Q3 | 55 | 83 | 42 | 12 | 0 | 1 |
| unacked | 2026-Q3 | 55 | 82 | 40 | 12 | 2 | 1 |

Declared trust is what the generator writes; `bin-concept-update compile` recomputes trust from certificates and writes it to `out/graph.json` (a declared-Saved element with no certified certificate is downgraded to Needs evidence). In the canonical scenario the declared counts are 40 Saved, 12 Draft, 2 Needs evidence and 1 Absence.

## What carries a lock, and how it is cross-checked

Every kpi node with a value has `value`, `unit` and `lockId`; `lockId` is the claim that must certify the value. `compile` prints a FACTS line only from a certified claim, and the **cross-check** (`crate/src/crosscheck.rs`) compares every canvas `p.value` with the value its lock claim certified, as exact integers (cents, tenths, counts). A mismatch, or a lock claim that is not certified, is a `crosscheck:` blocker and the room stops. The packet records `readiness.crossCheck` (checked, matched, mismatches). The smoke `drift` path edits one canvas value in a scratch copy and proves the room stops.

