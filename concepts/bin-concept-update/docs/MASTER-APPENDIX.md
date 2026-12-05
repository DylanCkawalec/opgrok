---
doc_id: UPD-010
title: "MASTER-APPENDIX — Update registry, ties, provenance, glossary"
status: canonical
authority: the registry of every Update doc; "canonical" means authoritative within this concept only
layer: navigation
tags: [registry, tie-graph, provenance, glossary]
summary: "Every file with its id and role, which doc to consult when interpreting another, what the pack proves and how, and the precise meaning of every term."
references: [UPD-000, UPD-020, UPD-100, UPD-104]
---

# MASTER-APPENDIX — Update

How to use: §A to find a file, §B to know what else to read, §C to see what the evidence proves, §D for a term. "Canonical" means authoritative within this concept, not in TRACN production.

## A. Registry
| ID | File | Layer · status | Tags |
|---|---|---|---|
| UPD-000 | [README.md](README.md) | entry · canonical | entry, north star, aha story, golden path, run, verify |
| UPD-001 | [DRIVE-INDEX.md](DRIVE-INDEX.md) | navigation · supporting | drive, reading order |
| UPD-002 | [DRIVE-MASTER.md](DRIVE-MASTER.md) | navigation · short card | drive, card |
| UPD-010 | [MASTER-APPENDIX.md](MASTER-APPENDIX.md) | navigation · canonical | registry, ties, glossary |
| UPD-020 | [SEARCH-MATRIX.md](SEARCH-MATRIX.md) | navigation · canonical | lookup, drift |
| UPD-030 | [QUALITY-REVIEW.md](QUALITY-REVIEW.md) | lineage · review | rubric, before/after |
| UPD-100 | [MASTER.md](MASTER.md) | law · canonical | charter, invariants with so-that outcomes |
| UPD-101 | [BRIEFING.md](BRIEFING.md) | product · supporting | owner briefing, success for the founder |
| UPD-102 | [PRD.md](PRD.md) | product · canonical | product intention, north star N1–N7, success measures S1–S15, road to success, slots, acceptance |
| UPD-103 | [APP-MATRIX.md](APP-MATRIX.md) | product · canonical | behavior contract, so-that outcomes |
| UPD-104 | [SYMBOLS.md](SYMBOLS.md) | law · canonical | notation |
| UPD-200 | [LOOP.md](LOOP.md) | runtime · supporting | tools, routes, proof, gate terms with outcomes |
| UPD-201 | [SMOKE.md](SMOKE.md) | evidence · canonical | smoke paths |
| UPD-202 | [PACK.md](PACK.md) | evidence · canonical | pack members, verify |
| UPD-203 | `../REVIEW.md` (beside docs/) | lineage · supporting | keep / drop |
| UPD-204 | [PASS-LOG.md](PASS-LOG.md) | evidence · log | dated passes |
| UPD-205 | [IMPLEMENTATION.md](IMPLEMENTATION.md) | runtime · proposal | API plan |
| UPD-206 | [MODULES.md](MODULES.md) | runtime · canonical | library API |
| UPD-207 | [JUDGES.md](JUDGES.md) | evidence · review | four-judge panel (thesis, investor, focus, logic) |
| UPD-207 | [api requirement.txt](api%20requirement.txt) | runtime · supporting | keys |
| UPD-208 | [PIPE-FIT.md](PIPE-FIT.md) | runtime · proposal | request path hop by hop, contracts, write and failure maps, PCVC impact, open deltas |
| UPD-210 | [schemas/BINARY.md](schemas/BINARY.md) | runtime · canonical | binary behavior |
| UPD-211 | [schemas/PROBES-AND-PCVC.md](schemas/PROBES-AND-PCVC.md) | runtime · canonical | probes, helper (PCVC-tagged) |
| UPD-300 | [openapi.yaml](openapi.yaml) | api · proposal | operations |
| UPD-400 | [design/Visible-and-Dealum-to-TRACN.md](design/Visible-and-Dealum-to-TRACN.md) | design · memo | incumbents → TRACN |
| UPD-401 | [design/ERD.md](design/ERD.md) | design · generated | ERD |
| UPD-402 | [design/UX-WIRE.md](design/UX-WIRE.md) | design · canonical | screens, views |
| UPD-403 | [design/BEHAVIOR.md](design/BEHAVIOR.md) | design · canonical | states, actions, errors |
| UPD-404 | [design/state-machine.md](design/state-machine.md) | design · canonical | axioms → theorems |
| UPD-405 | [design/ToolDoc.tla.md](design/ToolDoc.tla.md) | design · model | TLA |
| UPD-406 | [design/wireframe.html](design/wireframe.html) | design · supporting | six frames |
| UPD-410 | [design/frames/README.md](design/frames/README.md) | design · evidence | frame captures |
| UPD-500 | [schemas/ask.schema.json](schemas/ask.schema.json) | contract · schema | ask |
| UPD-501 | [schemas/bans.json](schemas/bans.json) | contract · catalog | bans |
| UPD-502 | [schemas/certificate.schema.json](schemas/certificate.schema.json) | contract · schema | certificate |
| UPD-503 | [schemas/claim-certificate.schema.json](schemas/claim-certificate.schema.json) | contract · schema | claim-certificate |
| UPD-504 | [schemas/entities.csv](schemas/entities.csv) | contract · catalog | entities |
| UPD-505 | [schemas/envelope.schema.json](schemas/envelope.schema.json) | contract · schema | envelope |
| UPD-506 | [schemas/graph.schema.json](schemas/graph.schema.json) | contract · schema | graph |
| UPD-507 | [schemas/guide.catalog.json](schemas/guide.catalog.json) | contract · catalog | guide |
| UPD-508 | [schemas/intake.schema.json](schemas/intake.schema.json) | contract · schema | intake |
| UPD-509 | [schemas/investor-question.schema.json](schemas/investor-question.schema.json) | contract · schema | investor-question |
| UPD-510 | [schemas/kpi-catalog.schema.json](schemas/kpi-catalog.schema.json) | contract · catalog | kpi-catalog |
| UPD-511 | [schemas/kpi.catalog.json](schemas/kpi.catalog.json) | contract · catalog | kpi |
| UPD-512 | [schemas/lp-rollup.schema.json](schemas/lp-rollup.schema.json) | contract · schema | lp-rollup |
| UPD-513 | [schemas/narrative-draft.schema.json](schemas/narrative-draft.schema.json) | contract · schema | narrative-draft |
| UPD-514 | [schemas/packet-schema.json](schemas/packet-schema.json) | contract · schema | packet-schema |
| UPD-515 | [schemas/prediction.schema.json](schemas/prediction.schema.json) | contract · schema | prediction |
| UPD-516 | [schemas/probe-routing.json](schemas/probe-routing.json) | contract · catalog | probe-routing |
| UPD-517 | [schemas/probes.catalog.json](schemas/probes.catalog.json) | contract · catalog | probes |
| UPD-518 | [schemas/question.schema.json](schemas/question.schema.json) | contract · schema | question |
| UPD-519 | [schemas/relations.catalog.csv](schemas/relations.catalog.csv) | contract · catalog | relations |
| UPD-520 | [schemas/roles.catalog.csv](schemas/roles.catalog.csv) | contract · catalog | roles |
| UPD-521 | [schemas/slots.catalog.csv](schemas/slots.catalog.csv) | contract · catalog | slots |
| UPD-522 | [schemas/update-intake.schema.json](schemas/update-intake.schema.json) | contract · schema | update-intake |
| UPD-523 | [schemas/update-packet.schema.json](schemas/update-packet.schema.json) | contract · schema | update-packet |
| UPD-524 | [schemas/update-stop.schema.json](schemas/update-stop.schema.json) | contract · schema | update-stop |
| UPD-525 | [schemas/update-view.schema.json](schemas/update-view.schema.json) | contract · schema | update-view |
| UPD-526 | [schemas/visibility.catalog.csv](schemas/visibility.catalog.csv) | contract · catalog | visibility |
| UPD-527 | [schemas/questions.catalog.json](schemas/questions.catalog.json) | contract · catalog | question-callback v1.1 (28 questions) |
| UPD-528 | [schemas/guide-catalog.schema.json](schemas/guide-catalog.schema.json) | contract · schema | guide catalog (help cards, not questions) |
| UPD-529 | `schemas/answers/*.schema.json` (12 files) | contract · schema | answer shapes per input kind |

Evidence (`out/`) is not registered by id: it is regenerated by `build.sh` and indexed by `out/INDEX.json` and `CHECKSUMS.sha256`.

## B. Tie graph
"A → B" means: consult B when interpreting A.

- README (000) → MASTER (100) → SYMBOLS (104)
- README §What success looks like (000) → PRD §What success looks like and §Success measures (102) → the outputs each measure names (`out/usefulness/`, `out/INDEX.json`, `out/smoke/`, `out/packet/`)
- PRD §The road to success (102) → SEARCH-MATRIX §8 (020) (the gate each step needs)
- PRD (102) → slots.catalog.csv, visibility.catalog.csv, roles.catalog.csv
- APP-MATRIX (103) → MODULES (206) → `crate/src/lib.rs`
- BEHAVIOR (403) → state-machine (404) → SMOKE (201)
- UX-WIRE (402) → visibility.catalog.csv → `views.rs`
- ERD (401) → graph.schema.json, relations.catalog.csv, bans.json (it is generated from them)
- openapi (300) → IMPLEMENTATION (205) → the product schemas
- PACK (202) → certificate.schema.json → `verify-pack`
- SEARCH-MATRIX (020) → every catalog (it is a lookup over them)
- Visible-and-Dealum memo (400) → PRD (102) (the memo explains, the PRD rules)
- QUALITY-REVIEW (030) → every doc (it scores them)

## C. Provenance and pack check
| Manifest claim | Observed | Finding |
|---|---|---|
| 4 pack members verify | `verify-pack` | pass (graph.json, graph-rag.json, letter.pdf, sources/source.json) |
| tamper copy fails closed | `tamper/graph.json` | fails with 2 reasons |
| 83 claim certificates verify and match the pack record | I2, `verify-pack` | pass |
| packet files match `sources/source.json` | `verify-pack` | pass |
| every view is a subset of the packet | `views::is_subset` at build | pass for 7 views (canonical) |
| derived table equals its pin | `derive` (Mode 2) | pass, 7 circuits |
| ERD doc equals the grammar | `make_erd_md.py --check` | pass |

Do not alter a historical artifact to make a check pass: a failing check is fixed at its source (inputs, grammar, or code) and the evidence is rebuilt.

## D. Glossary
| Term | Precise meaning here |
|---|---|
| North star | the end states Update is built toward, per reader (PRD N1–N7); each names the behavior that produces it |
| Success measure | a metric over an output the build already writes (PRD S1–S15), marked Measured (produced on the fixtures today) or Target (needs real users, more companies or a server) |
| Usefulness | the share of ERD elements (nodes + edges) backed by a certified certificate; 123 of 137 on the canonical room |
| Time-to-seal proxy | owner-only decisions and hand-typed KPI figures per sealed period; not a timing |
| Room | one company × one period × one version; not a TRACN Workspace |
| Period | `YYYY-QN` or `YYYY-MM` |
| Cadence | quarterly or monthly; chosen at onboarding |
| Cut-off | the date after which nothing is locked |
| Current Context (CC) | the pinned feeds + intake + ERD the compile reads |
| ccv | the Current Context version a write expects (API only) |
| Ledger export | the owner's pinned monthly rows (bank, billing, GL, HRIS, CRM); the figure of record |
| Draft figure | what the founder typed; a statement node, checked, never trusted |
| KPI | a kpi node with `value`, `unit`, `lockId` |
| Lock | `p.lockId`: the claim that must certify the node's value |
| Claim | a checkable sentence with a kind (dataset_equals, rule_holds, grammar_conforms, graph_structure) |
| Certificate | Mode 1's verdict on one claim over pinned bytes |
| Saved | every covering certificate is certified |
| Needs evidence | a covering certificate is inconclusive or refuted |
| Absence | a typed, complete "no value" (with a code) |
| Contradiction | a CONTRADICTS edge: two figures that disagree, both printed with the delta |
| Acknowledgement | a full-owner note accepting a kept contradiction or a restatement |
| Restatement | a changed Saved KPI between a superseded version and this one |
| Supersession | sealing version n+1 of a period that pins version n's bytes |
| Cross-check | canvas `p.value` = certified value, exact integers |
| Gate | the 8-term readiness conjunction |
| STOP | the record written when the gate is false |
| Packet | the sealed JSON (and its CSV/PDF projections) |
| View | the packet narrowed by role × section |
| Holder | an investor of record from the sealed VDR artifact |
| LP roll-up | one fund's row: holding + certified KPIs + typed Absences for the GP mark |
| Ask | a typed request to investors with a lifecycle |
| Question (Type A) | an investor's in-room question, answered once, remembered |
| Slot (Type B) | a face question the founder fills |
| Probe | a hidden check with one route |
| Route | the ordered rungs a probe tries |
| helper (PCVC-tagged) | a non-core source; Draft coverage or Draft prose only |
| numerals.scan | the rule that keeps a sentence only if each figure equals a cited Saved display |
| Mode 1 / 2 / 3 / 4 | certify / pure compute / generate (replay here) / readiness against a baseline |
| Pack | the 4 sealed members + CERTIFICATE.json |
| Shelf | the profile's private memory, namespaced `tracn.update` |
| Onboarding | seeding a room from a sealed VDR artifact |
| Frame | a captured screen state (01–06) |

## E. Integration sources
| Source | Used for | How |
|---|---|---|
| `APPENDIX/desk/docs` | layout parity (P1–P3) | read-only; tree hash before = after (M4-RO) |
| `vdr/docs` | patterns adopted (QUALITY-REVIEW §c) | read; nothing copied |
| `inputs/datasets/ferrow-vdr-deal-artifact.json` | onboarding and VDR reconciliation | SYNTHETIC; pinned by sha256 |
