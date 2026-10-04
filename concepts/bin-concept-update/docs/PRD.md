---
doc_id: UPD-102
title: "Update — plan and PRD"
status: canonical
authority: product law for the Update room; MASTER.md (UPD-100) wins on invariants, slots.catalog.csv wins on slot rows
layer: product
tags: [prd, slots, acceptance, investor, lp, cadence, supersession, asks, onboarding]
summary: "The problem worth solving, who it is for, every slot with its completion rule, the reader experiences, and the acceptance gates before anyone calls Update integrable."
references: [UPD-100, UPD-103, UPD-205, UPD-400, UPD-401, UPD-403]
---

# Update — plan and PRD

## User problem worth validating
After a round closes, the founder owes investors an update every month or quarter, and every fund owes its LPs a portfolio report. Both are hand-written. The KPI table in the email cannot be checked: nobody can tell which figure came from the bank statement, which was typed from memory, which was quietly restated since the last update, or whether the ARR in this update is the ARR the VDR packet showed at the close. Each fund then retypes the same figures into its LP report, and the error travels three times.

The bet: **a founder will send a sealed packet instead of an email if it costs less effort than the email**, because the figures compute themselves from the exports the founder already has, and **an investor will prefer it** because every figure names its certificate and every change prints as a change.

## Solution
Update compiles the update as a **sealed packet**, a deterministic projection of the same Current Context the VDR used. One Mode 2 crate (`opgrok-concept-update-kpi`) computes every derived KPI from the owner's pinned exports, at either cadence: burn, runway, growth (QoQ or MoM), the period roll-up, the cash roll-forward, and three reconciliations (the founder's stated figures, the last sealed update, the sealed VDR packet). One Mode 1 binary (`bin-concept-update`, a library plus a CLI) certifies each checkable claim against those pinned files, projects trust onto the ERD, **cross-checks every canvas value against its certificate**, gates the face, and writes the packet (JSON, CSV, PDF with charts), one **view per reader**, the LP roll-up, and a sealed pack.

## Who, and what each one gets
| Reader | Gets | Never gets |
|---|---|---|
| Founder (`full_owner`) | the full packet, every blocker, the STOP record, the history chain | a figure no certificate backs |
| Investor of record (`investor.<holder>`) | KPIs, trends, contradictions with both figures, answered questions, **own** open questions, asks, **own** holding | another holder's holding, founder blockers, slot internals |
| LP of a fund (`lp.<fund>`) | KPIs, trends, the fund's own roll-up row, counts of conflicts and gaps | asks, questions, narrative, another fund's row |
| Observer | KPIs, trends, contradictions, answered questions | holdings, asks, open questions |

Who sees what is **derived** from `schemas/visibility.catalog.csv` (24 sections × 4 roles); there is no share toggle. Who may write what is `schemas/roles.catalog.csv` (9 roles × 11 capabilities), and the compile enforces the owner-only writes (ack, restate, supersede, lock).

## Entity matrix
Fourteen kinds from `schemas/entities.csv`: company, process (the update room), period, kpi, statement (what the founder's draft says), evidence (a pinned export), packet (a prior sealed packet: the VDR deal artifact, the last update, or the version this one supersedes), question, ask, milestone, narrative, lp_report, investor (one per holder of record), and the gap node. Collapse keys, fam, share and properties are generated into [design/ERD.md](design/ERD.md) from [schemas/graph.schema.json](schemas/graph.schema.json). The canonical instance graph has 55 nodes and 82 edges.

## Relations
21 allowed verbs: REPORTS, GATES, HOLDS, COVERS, CONTAINS, MEASURED_IN, SOURCED_FROM, DERIVED_FROM, ROLLS_FORWARD, STATES, RECONCILES, CONTRADICTS, ANSWERS, RAISED_IN, ASKS, OCCURRED_IN, CITES, ROLLS_UP, REPORTS_TO, BLOCKED_BY, SUPERSEDES. Forbidden: AVERAGE (two figures are never blended), WRITE_PUBLIC, RESTATE_SILENT (a sealed figure is never edited; a restatement is a superseding version plus a printed restatement), ESTIMATE (no helper-made figure enters the graph). A relation is **complete** when both ends resolve, its lock (if the catalog names one) is a certified claim, and its trust is no higher than its weakest end.

## Cadence
`YYYY-QN` (quarterly) or `YYYY-MM` (monthly), chosen at onboarding. The same circuits run on both: a monthly bucket is one month, burn is the trailing three-month mean ending in that month, growth is MoM (`growth.mrr_mom`) instead of QoQ, and there is no quarter total. KPI node ids carry the period token (`n.kpi.q3.*`, `n.kpi.m09.*`), and slot elements are templates (`{cur}`, `{prior}`) so one packet schema serves both. Proved by `smoke monthly` (2026-09, sealed, 78/78 certified).

## Questions (the face)
28 questions, 17 required ([schemas/slots.catalog.csv](schemas/slots.catalog.csv)). R = required for the seal. `complete when` is the exact rule the gate applies.

| # | Slot | R | Entities | Sufficient relation | Complete when | Default pcvc |
|---|---|---|---|---|---|---|
| 1 | `slot.01_company.issuer` | R | company | REPORTS | issuerId on company via REPORTS | never |
| 2 | `slot.02_period.period` | R | period | REPORTS | periodId on period via REPORTS | never |
| 3 | `slot.03_cadence.cadence` | R | process | GATES | cadence on process via GATES (monthly | quarterly) | never |
| 4 | `slot.04_cutoff.cutoff` | R | process | GATES | cutoff on process via GATES | never |
| 5 | `slot.05_audience.audience` | R | process | GATES | audience on process (investors_of_record | lp_rollup) | never |
| 6 | `slot.06_mrr.mrr` | R | kpi | SOURCED_FROM | kpi mrr Saved via SOURCED_FROM billing export | never |
| 7 | `slot.07_arr.arr` | R | kpi | DERIVED_FROM | kpi arr Saved via DERIVED_FROM mrr | never |
| 8 | `slot.08_revenue.revenue` | R | kpi | SOURCED_FROM | kpi revenue Saved via SOURCED_FROM GL close | never |
| 9 | `slot.09_growth.growth` |  | kpi | DERIVED_FROM | kpi growth Saved via DERIVED_FROM mrr (two periods) or absenceCode no_prior_period | never |
| 10 | `slot.10_cash.cash` | R | kpi | SOURCED_FROM | kpi cash Saved via SOURCED_FROM bank statement | never |
| 11 | `slot.11_burn.burn` | R | kpi | SOURCED_FROM | kpi burn Saved via SOURCED_FROM bank flows; definition printed | never |
| 12 | `slot.12_runway.runway` | R | kpi | DERIVED_FROM | kpi runway Saved via DERIVED_FROM cash and burn, or absenceCode default_alive | never |
| 13 | `slot.13_rollforward.rollforward` | R | kpi | ROLLS_FORWARD | ROLLS_FORWARD current cash -> prior cash with zero residual | never |
| 14 | `slot.14_headcount.headcount` | R | kpi | SOURCED_FROM | kpi headcount Saved via SOURCED_FROM HRIS export | never |
| 15 | `slot.15_customers.customers` |  | kpi | SOURCED_FROM | kpi customers Saved via SOURCED_FROM CRM export, or Needs evidence on the gap shelf | never |
| 16 | `slot.16_nrr.nrr` |  | kpi | MEASURED_IN | kpi nrr Saved or absenceCode not_tracked | never |
| 17 | `slot.17_prior.reconcile` | R | packet | RECONCILES|CONTRADICTS | every sealed prior KPI RECONCILES or CONTRADICTS its restated ledger figure | never |
| 18 | `slot.18_vdr.reconcile` | R | packet | RECONCILES|CONTRADICTS | every VDR KPI RECONCILES or CONTRADICTS the ledger at the VDR as-of | never |
| 19 | `slot.19_conflicts.acknowledged` | R | kpi | CONTRADICTS | every CONTRADICTS edge carries an owner acknowledgement; both figures print | never |
| 20 | `slot.20_milestones.milestones` |  | milestone | OCCURRED_IN | milestone date on milestone via OCCURRED_IN | never |
| 21 | `slot.21_asks.intro` |  | ask | ASKS | ask type intro via ASKS | never |
| 22 | `slot.22_asks.hire` |  | ask | ASKS | ask type hire via ASKS | never |
| 23 | `slot.23_asks.help` |  | ask | ASKS | ask type help via ASKS | never |
| 24 | `slot.24_narrative.highlights` |  | narrative | CITES | sentences pass numerals.scan: every figure quotes a cited Saved node | pcvc_generative |
| 25 | `slot.25_narrative.lowlights` |  | narrative | CITES | sentences pass numerals.scan: every figure quotes a cited Saved node | pcvc_generative |
| 26 | `slot.26_questions.questions` |  | question | ANSWERS | each question answered once via ANSWERS, or open | never |
| 27 | `slot.27_lp.rollup` |  | lp_report | ROLLS_UP | certified KPIs ROLLS_UP into the LP row; fund marks stay Absence until the GP locks them | never |
| 28 | `slot.28_sources.register` | R | evidence | SOURCED_FROM | every source pinned by sha256; ledger locked by the owner | never |

41 hidden probes, one route each ([schemas/probe-routing.json](schemas/probe-routing.json)):

| Route (rungs in order) | Probes |
|---|---|
| core memory, owner note | 10 |
| owner note | 7 |
| Mode 1, owner note | 7 |
| Mode 1, Mode 2, owner note | 4 |
| core memory, Mode 2, owner note | 3 |
| Mode 2, owner note | 3 |
| core memory, external (pcvc lookup), owner note | 3 |
| core memory, Mode 1, owner note | 2 |
| owner note, Mode 3 (pcvc generative, prose only) | 2 |

Where each probe resolved on the canonical fixture (`out/probe-resolution.json`): owner note 18, core memory 7, Mode 2 7, Mode 1 3, draft external 3 (coverage only), draft generated 2 (prose only), Needs evidence 1 (p.19 customers). Investor **Questions** (Type A, in-room, asked by a named holder) are different objects from the face's slots (Type B): see [design/Visible-and-Dealum-to-TRACN.md](design/Visible-and-Dealum-to-TRACN.md) section 7.

## Asks lifecycle
An ask is `open → in_progress → fulfilled | withdrawn`, or `carried` into the next period. A carried ask names `carriedFrom` (it must equal the last sealed period); a fulfilled or withdrawn ask names `closedIn`; an open, in-progress or carried ask may not. Anything else is a `slot.21_asks:` blocker. Proved by `history::ask_lifecycle`, claim c57, `tests/library.rs::ask_lifecycle_rules`.

## History and supersession
A sealed packet is never edited. A correction is a **new version of the same period** that pins the old packet's bytes by sha256 (`supersede.content_hash`), states a reason, and prints every changed Saved KPI as a **restatement** (was, now, delta). Each restatement must be acknowledged by the full owner, or the room stops. The packet carries `version`, `supersedes`, `restatements` and the `history` chain, and the PDF prints a HISTORY section. Proved by `smoke restated` (v2, cash and runway restated, both acknowledged) and the `history:` blockers.

## Onboarding from the VDR room
`bin-concept-update onboard --vdr <sealed deal artifact> --cadence quarterly|monthly` reads a **sealed** VDR artifact (gate passed), and writes a room seed: the issuer, the first period after the VDR as-of date at that cadence, the holders of record with their holdings as Draft prefill, and the list of what the founder still owes (the ledger export, the cut-off). An unsealed artifact is refused. Nothing is copied from the VDR room as Saved: every prefill is Draft until a claim certifies it against the pinned VDR bytes.

## PCVC in the loop
pcvc is the point where the app reaches for a non-core source. It returns coverage or Draft prose, never Saved, and never a number. Five pcvc points: three lookups (FX reference rate p.12, public milestone pointer p.27, peer benchmark p.38) and two generative (highlights p.31, lowlights p.32). numerals.scan keeps a generative sentence only when every figure in it equals the display of a cited Saved node; quote.in_bytes keeps answers verbatim. See [schemas/PROBES-AND-PCVC.md](schemas/PROBES-AND-PCVC.md).

## Readiness
The packet seals when **all** of these hold, and otherwise the binary writes `STOP.json` with every blocker:
1. every required slot is Saved (every covering certificate certified) or a typed Absence;
2. every CONTRADICTS edge is acknowledged by the full owner;
3. the cross-check finds 0 mismatches between canvas values and certified values;
4. every owner-only note (ack, restate, supersede, lock) was written by `full_owner`;
5. every ask is inside its lifecycle; every answer's figures cite nodes;
6. a superseding version pins the right bytes and every restatement is acknowledged;
7. the period-end chart bars equal the certified KPIs;
8. the graph_structure claim is certified and the cut-off is set.

## Sealed artifact
Founder side: `out/packet/update-packet.json`, `.csv`, `.pdf` (FACTS, TRENDS with vector bar charts of cash and MRR, HISTORY, CONTRADICTIONS, NEEDS EVIDENCE AND ABSENCE, ASKS, QUESTIONS, narrative). Reader side: `out/packet/views/{founder, investor.<holder>, lp.<fund>, observer}.json` (each a proven subset of the packet), `lp-rollup.json`, `.csv`. Pack: `graph.json`, `graph-rag.json`, `letter.pdf`, `sources/source.json` sealed by `CERTIFICATE.json`. Same Current Context + same packet-schema hash → same bytes.

## Target app shape
- **Browser:** a Vue app (screens: intake, rail, canvas, guide, conflicts, history, build, reader views), API-only: it holds no key and no authority and shows what the API returns.
- **Hidden logic:** probes, the KPI circuits, numerals.scan, quote.in_bytes, the cross-check, the gate, compile, views, supersession and commit live behind the API in a shared package: the library these binaries prove ([MODULES.md](MODULES.md)).
- **Light server:** private-memory assistance only: read and write the profile shelf, namespaced `tracn.update`; recall the last sealed packet and the VDR packet by hash; remember answered Questions.
- **Never in the browser or on Linux:** an xAI call.

## Acceptance before calling it integrable
| # | Gate | Held here by | Still outside |
|---|---|---|---|
| 1 | **Product**: a founder seals a period in one sitting; an investor reads a view and can name the certificate of any figure | golden path (README), `smoke happy`, views | a usability session with a real founder and a real investor |
| 2 | **API + ERD**: every operation has a schema, statuses and idempotency; the ERD is generated | `openapi.yaml`, IMPLEMENTATION.md, `make_erd_md.py --check` | a running API and database |
| 3 | **PCVC**: the helper never writes a number or a Saved node | `pcvcSavedWrites` 0, numerals.scan, c77–c81 | a live helper behind the routing |
| 4 | **Web + output**: the PDF and the views say only what the packet says | `is_subset` per view, chart check, `m2.letter.subset` | the Vue app |
| 5 | **Security + recovery**: owner-only writes, reader isolation, supersession instead of edits | permissions blocker, `smoke forged`, `smoke restated`, visibility catalog | real auth, RLS, signer identity |

## Refuses
A figure that no certificate backs; a canvas value that differs from its certificate; an AVERAGE of two figures; editing a sealed figure (RESTATE_SILENT); a helper-made figure (ESTIMATE, a forecast node, origin pcvc or model); a narrative sentence whose figure is not the display of a cited Saved node; a hedge token in a letter line; a source dated after the cut-off; an owner-only note written by anyone else; a view that shows a reader something the catalog hides; a supersession whose pinned hash does not match.

## Documentary state machine
Unbound → Filling → Proposal (helper Draft) → Conflict (CONTRADICTS kept) → Absence → Ready → Sealed, or Stopped; Sealed → Superseded when a later version of the same period seals. See [design/state-machine.md](design/state-machine.md).
