# APP-MATRIX — bin-concept-update

## Utility
An investor update whose every figure traces to a certificate over a pinned export, whose restatements are visible edges instead of silent edits, and whose KPIs roll up into the fund's LP report without being retyped.

## Graph lineup
The input ERD is `inputs/erd.graph.json`, written by `inputs/make_inputs.py` (synthetic, deterministic; nothing copied from a baseline room). Fixture period 2026-Q3: 53 nodes (14 kinds), 80 edges (20 verbs). Spine: the Saved SOURCED_FROM, DERIVED_FROM, ROLLS_FORWARD, RECONCILES and CONTRADICTS edges between ledger KPIs and sealed figures. Support: the Saved MEASURED_IN, CONTAINS, ANSWERS, ASKS, OCCURRED_IN, ROLLS_UP and reporting edges. Gap: `n.gap.customers`. Omit: every Draft id (the founder's statements, the draft export, the narrative, the open question).

## What the owner understands
Which figures are Saved (certified), which disagree with a sealed packet and by how much, which are still Needs evidence, which are typed Absence, and which sentences are only helper prose.

## Golden path — sealed with kept contradictions (the fixture)
Bind company, period 2026-Q3, quarterly cadence, cut-off 2026-10-02, audience investors of record. Lock the ledger export by sha256. Mode 2 re-derives the KPI table: MRR $163,400, ARR $1,960,800, revenue $479,400, growth 15.2%, cash $4,802,900, T3M burn $303,033.33, runway 15.8 months, headcount 22. Mode 1 certifies each against the pinned bytes. Three reconciliations find four mismatches and each becomes a CONTRADICTS edge: the draft says runway 18.0 (computed 15.8, claim `update.c26` refuted); the sealed Q2 packet printed June cash $5,762,000 (bank statement $5,712,000, delta -$50,000) and so runway 20.8 (restated 20.6); the VDR packet printed ARR $1,560,000 (contracted) where live MRR x 12 at 2026-03-31 was $1,488,000 (delta -$72,000). The owner acknowledges all four; both figures print. September customers have no CRM row: claim `update.c04` is inconclusive, the slot is optional, so customers print as Needs evidence and the packet still seals. NRR is a typed Absence (`not_tracked`). The helper drafts ten sentences; numerals.scan keeps seven and rejects three. Compile; commit.

## Golden path — happy
Same company, no mismatches: every reconciliation matches, customers are evidenced, the packet seals with zero CONTRADICTS edges (scenario `inputs/scenarios/happy`).

## Stop paths
`unacked`: the same four contradictions without acknowledgements -> STOP with 4 blockers. `gap`: the September bank statement is missing -> cash and runway are Needs evidence and the roll-forward is refuted -> STOP with 3 blockers. Neither path averages, guesses, or carries a figure forward.

## Functions
Proposed generalized server-side methods (see [openapi.yaml](openapi.yaml)): `face`, `probes`, `route`, `intake_block`, `answer_save`, `derive` (the KPI circuits), `reconcile`, `acknowledge`, `ask`, `question`, `pure` (numerals.scan, quote.in_bytes, period and cut-off gates), `helper` (pcvc lookup and prose draft), `compile`, `commit`, `verify`, `lp_rollup`, `memory_read`, `memory_write`, `trace`.

## Types
`kpiRole`, units (USD integer cents, tenths of a percent, tenths of a month, counts), absence codes (`needs_evidence`, `not_tracked`, `not_marked`, `not_assessed`, `insufficient_history`, `default_alive`), and bans are in [schemas/entities.csv](schemas/entities.csv), [schemas/kpi.catalog.json](schemas/kpi.catalog.json), [schemas/graph.schema.json](schemas/graph.schema.json) and [schemas/bans.json](schemas/bans.json). A probe is a typed question ([schemas/question.schema.json](schemas/question.schema.json)); an investor Question and an Ask have their own schemas.

## Checksum events
Each event of the room maps to a sealed artifact: Mode 2 derivation (envelope `content_hash`, named on every derived row as `circuit@hash12`), claim certificate (`certificate_sha256`), numerals scan (envelope), packet (`contentHash` over the canonical packet), pack (`certificateSha256`).

## AI in the loop
pcvc points (non-core, helper or generative sources) are tagged in [schemas/probe-routing.json](schemas/probe-routing.json) and detailed in [schemas/PROBES-AND-PCVC.md](schemas/PROBES-AND-PCVC.md):

| pcvc point | kind | probes | could be served instead by | saved writes |
|---|---|---|---|---|
| lookupFxReference | lookup | p.12 | a sha256-pinned reference-rate file as a Mode 1 feed; the owner still locks the rate | 0 |
| lookupPublicPointer | lookup | p.27 | a sha256-pinned snapshot of the public page as a Mode 1 feed | 0 |
| lookupBenchmark | lookup | p.38 | a sha256-pinned benchmark table as a Mode 1 feed (context, never a KPI) | 0 |
| Mode 3 highlights draft | generative | p.31 | one template sentence per Saved KPI rendered by Mode 2 | 0 |
| Mode 3 lowlights draft | generative | p.32 | one sentence per CONTRADICTS edge and per Needs-evidence gap from their typed fields | 0 |

No KPI probe routes to Mode 3 or to an external source. Owner-origin probes are never searched or generated.

## Assumptions the system will not fill
No default cash, no carried-forward figure, no estimated runway, no blended figure between a sealed packet and the ledger, no assumed burn definition (operating net burn is an owner lock), no GP mark, no plan assessment.

## Guide — the 28 questions

| # | Question | Required | Entities | Relation | default pcvc |
|---|---|---|---|---|---|
| 1 | Company | yes | company | REPORTS | never |
| 2 | Period | yes | period | REPORTS | never |
| 3 | Cadence | yes | process | GATES | never |
| 4 | Cut-off | yes | process | GATES | never |
| 5 | Audience | yes | process | GATES | never |
| 6 | MRR at period end | yes | kpi | SOURCED_FROM | never |
| 7 | ARR (12 x MRR) | yes | kpi | DERIVED_FROM | never |
| 8 | Revenue for the period | yes | kpi | SOURCED_FROM | never |
| 9 | MRR growth QoQ | no | kpi | DERIVED_FROM | never |
| 10 | Bank cash at period end | yes | kpi | SOURCED_FROM | never |
| 11 | Net burn (T3M mean) | yes | kpi | SOURCED_FROM | never |
| 12 | Runway (months) | yes | kpi | DERIVED_FROM | never |
| 13 | Cash roll-forward ties | yes | kpi | ROLLS_FORWARD | never |
| 14 | Headcount | yes | kpi | SOURCED_FROM | never |
| 15 | Customers | no | kpi | SOURCED_FROM | never |
| 16 | Net revenue retention | no | kpi | MEASURED_IN | never |
| 17 | Reconciliation to the last sealed update | yes | packet | RECONCILES, CONTRADICTS | never |
| 18 | Reconciliation to the VDR packet | yes | packet | RECONCILES, CONTRADICTS | never |
| 19 | Every contradiction acknowledged | yes | kpi | CONTRADICTS | never |
| 20 | Key milestones | no | milestone | OCCURRED_IN | never |
| 21 | Ask: introductions | no | ask | ASKS | never |
| 22 | Ask: hires | no | ask | ASKS | never |
| 23 | Ask: help | no | ask | ASKS | never |
| 24 | Highlights (prose) | no | narrative | CITES | pcvc_generative |
| 25 | Lowlights (prose) | no | narrative | CITES | pcvc_generative |
| 26 | Investor questions | no | question | ANSWERS | never |
| 27 | LP roll-up row | no | lp_report | ROLLS_UP | never |
| 28 | Source register | yes | evidence | SOURCED_FROM | never |

## Process, as a story
The founder of Ferrow Systems (SYNTHETIC) closes Q3 2026. Their exports go in pinned; their draft says runway is 18 months. The binary computes 15.8 from the bank statement and the trailing three-month burn, refutes the draft, and keeps the contradiction. It also finds that the Q2 update they sealed in July counted an uncleared deposit, and that the VDR packet at the close showed contracted ARR where the room defines ARR as live MRR x 12. Neither sealed figure is touched; each mismatch is an edge the founder acknowledges and the investor sees. Of 76 claims, 74 certify, 1 is refuted (the draft runway), 1 is inconclusive (September customers). The packet seals; the fund's LP row fills from the same certified nodes, with the GP mark and the plan assessment left as typed Absence.

## Final layer
The profile's private memory: the pack graph's Saved nodes and edges, namespaced by app (`tracn.update`), collapse `(app, kind, key)`. The next period's room recalls this packet by content hash as its "last sealed update".
