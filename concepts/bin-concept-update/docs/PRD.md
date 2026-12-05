---
doc_id: UPD-102
title: "Update — plan and PRD"
status: canonical
authority: product law for the Update room; MASTER.md (UPD-100) wins on invariants, slots.catalog.csv wins on slot rows
layer: product
tags: [prd, north-star, success-measures, slots, acceptance, investor, lp, cadence, supersession, asks, onboarding, road-to-success]
summary: "The product intention and what success looks like for each reader, the problem worth solving, who it is for, every slot with its completion rule, the reader experiences, the acceptance gates, the success measures (measured vs target), and the road to success."
references: [UPD-000, UPD-020, UPD-100, UPD-103, UPD-200, UPD-201, UPD-204, UPD-205, UPD-400, UPD-401, UPD-403, UPD-512]
---

# Update — plan and PRD

## Product intention
Update turns the investor update from a hand-typed email into a sealed packet that fills itself from two things the company already has: its own exports, and the data room its investors relied on at the close. The intention is simple to state. After a round closes, every figure an investor reads can be traced to its evidence, every change from what they saw before is shown, explained and acknowledged, and the same certified figures reach each fund's LP report without anyone typing them again. The aim is that the founder spends minutes on it, not an afternoon, and stands behind every number. This is app 7 of the TRACN private-memory rooms: it reads the same Current Context the VDR room sealed and keeps it honest every period after.

## What success looks like
The north star is a reporting loop in which nobody has to take a figure on faith. Each end state below is concrete, names the behavior that produces it, and points to its measure in [§Success measures](#success-measures). The README (UPD-000) tells the same thing as a worked Q3 story.

| # | For | End state | Behavior that produces it | Doc IDs | Measures |
|---|---|---|---|---|---|
| N1 | Founder | The quarterly update takes minutes because most of it is already filled. | Onboarding from the VDR → first update mostly prefilled; Mode 2 circuits → no KPI typed by hand; the gate lists exactly what is left | §Onboarding, §Readiness; MASTER §3; APP-MATRIX (UPD-103) golden path A | S6, S7, S8 |
| N2 | Founder | Every number is defensible: one lookup from figure to certificate to pinned export. | Mode 1 certificates; trust projection; cross-check; `trace` | MASTER 4.1, 4.2; LOOP (UPD-200) `update.trace` | S1, S2, S3 |
| N3 | Investor | They trust every figure without chasing it. | FACTS lines carry certificate ids; AVERAGE, RESTATE_SILENT and ESTIMATE are refused | MASTER 4.3, 4.4; §Refuses | S2, S11 |
| N4 | Investor | They see contradictions before they become surprises. | Contradiction gate → no surprise restatements; supersession → corrections stay on the record | §Readiness terms 2 and 6; §History and supersession; MASTER 4.6, 4.8 | S4, S5 |
| N5 | LP | A portfolio roll-up with no retyping. | LP roll-up from the same certified nodes → no retyping; reader views → each fund sees its own row | §Sealed artifact; slot 27; MASTER 4.9 | S9, S10 |
| N6 | LP | Figures are comparable across companies. | One KPI catalog with printed definitions; ILPA-analog field names on the roll-up | `schemas/kpi.catalog.json`; `lp-rollup.schema.json` (UPD-512) | S13 |
| N7 | Fund | Reporting compounds into private memory. | Each sealed packet is recalled by hash as the next period's reconciliation target; Questions are remembered; asks carry forward | MASTER §3; APP-MATRIX §Final layer; §Asks lifecycle | S14 |

## User problem worth validating
After a round closes, the founder owes investors an update every month or quarter, and every fund owes its LPs a portfolio report. Both are hand-written. The KPI table in the email cannot be checked: nobody can tell which figure came from the bank statement, which was typed from memory, which was quietly restated since the last update, or whether the ARR in this update is the ARR the VDR packet showed at the close. Each fund then retypes the same figures into its LP report, and the error travels three times.

The bet: **a founder will send a sealed packet instead of an email if it costs less effort than the email**, because the figures compute themselves from the exports the founder already has, and **an investor will prefer it** because every figure names its certificate and every change prints as a change.

## Investor questions
The questions a seed or Series A investor would ask, answered from this concept's evidence. Where the answer is not known, it says so.

| Question | Answer | Status |
|---|---|---|
| Why now? | Inside TRACN: the VDR room already seals the close's Current Context, so the first update after a close starts from sealed bytes, not a blank email (S6: 13 of 17 required slots filled for the founder). Outside, dated: ILPA released an updated Reporting Template and a new Performance Template in January 2025, and the Reporting Template is expected from the Q1 2026 reporting period for funds still in their investment period ([ilpa.org, ILPA Reporting Template](https://ilpa.org/industry-guidance/templates-standards-model-documents/ilpa-templates-hub/ilpa-reporting-template/)). That raises the bar for fund-level quarterly reporting. It covers fund fees, expenses and performance, not portfolio-company KPIs, and adoption is voluntary. Update's LP roll-up uses ILPA-analog field names; it is not an ILPA template. | Answered |
| Why this wedge? | The period right after a close. The investor has just relied on the VDR figures, so the first update is a reconciliation against them: the ARR the data room showed against 12 × live MRR, the last printed runway against the restated one. A hand-typed email cannot show that reconciliation. | Answered (README §The aha) |
| Who pays, and how much? | Hypothesis: the company pays for the room as part of TRACN, because the founder saves the time; a fund may pay for the LP roll-up side. **No price is set.** No pricing research has been done for this concept, so no number is stated. | **Unproven** |
| What is defensible? | The history compounds per company. Each sealed packet is recalled by hash as the next period's reconciliation target (S14), and the sealed VDR artifact is the first. The certificates and the reader views (S10) are mechanisms, and anyone can copy those. A competitor without the sealed history has nothing to reconcile against. | Argued, not measured |
| Why is this not just a feature of the incumbent? | An update tool can add a "source" column. The reconciliation needs the sealed VDR artifact and the last sealed packet, by hash, in the company's private memory (APP-MATRIX §Final layer). Those live in TRACN's rooms, not in an email tool. | Argued, not measured |
| What is the first customer's aha, and how fast does it come? | In the first room after the close: at the first Build, the room prints the 4 contradictions (runway, June cash, Q2 runway, VDR ARR) with both figures and the deltas, before any investor asks. How fast in minutes is not measured: S8 is a proxy (5 owner decisions, 0 KPIs typed). | Mechanism shown on fixtures; time is a target |
| What has to be true, and what is still unproven? | (1) A founder sends a sealed packet when it costs less effort than an email: untested (S8 timing, Acceptance gate 1). (2) Investors read and value the certificates: untested (S15). (3) Live bank and billing feeds exist: not built (§The road to success). (4) Real identity behind owner-only writes: not built (U01). | **Unproven**, listed |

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

Who answers each question is set in [schemas/questions.catalog.json](schemas/questions.catalog.json) (question-callback contract v1.1), from the probe routes. Five are put to the founder because only the owner can answer them: the cut-off (slot 4), the contradiction acknowledgements (slot 19) and the three asks (slots 21–23). The other 23 are answered by memory, certificates, circuits or the helper. The founder sees each as a result to confirm or enrich, never as a blank question. The ledger lock (slot 28) is an owner-only write, but it is not a separate question: the founder makes it as part of dropping the export (golden path step 2), and a certificate checks its hash.

| # | Slot | R | Entities | Sufficient relation | Complete when | Default helper (PCVC-tagged) |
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
| core memory, external (helper lookup, PCVC-tagged), owner note | 3 |
| core memory, Mode 1, owner note | 2 |
| owner note, Mode 3 (helper generative, PCVC-tagged, prose only) | 2 |

Where each probe resolved on the canonical fixture (`out/probe-resolution.json`): owner note 18, core memory 7, Mode 2 7, Mode 1 3, draft external 3 (coverage only), draft generated 2 (prose only), Needs evidence 1 (p.19 customers). Investor **Questions** (Type A, in-room, asked by a named holder) are different objects from the face's slots (Type B): see [design/Visible-and-Dealum-to-TRACN.md](design/Visible-and-Dealum-to-TRACN.md) section 7.

## Asks lifecycle
An ask is `open → in_progress → fulfilled | withdrawn`, or `carried` into the next period. A carried ask names `carriedFrom` (it must equal the last sealed period); a fulfilled or withdrawn ask names `closedIn`; an open, in-progress or carried ask may not. Anything else is a `slot.21_asks:` blocker. Proved by `history::ask_lifecycle`, claim c57, `tests/library.rs::ask_lifecycle_rules`.

## History and supersession
A sealed packet is never edited. A correction is a **new version of the same period** that pins the old packet's bytes by sha256 (`supersede.content_hash`), states a reason, and prints every changed Saved KPI as a **restatement** (was, now, delta). Each restatement must be acknowledged by the full owner, or the room stops. The packet carries `version`, `supersedes`, `restatements` and the `history` chain, and the PDF prints a HISTORY section. Proved by `smoke restated` (v2, cash and runway restated, both acknowledged) and the `history:` blockers.

## Onboarding from the VDR room
`bin-concept-update onboard --vdr <sealed deal artifact> --cadence quarterly|monthly` reads a **sealed** VDR artifact (gate passed), and writes a room seed: the issuer, the first period after the VDR as-of date at that cadence, the holders of record with their holdings as Draft prefill, and the list of what the founder still owes (the ledger export, the cut-off). An unsealed artifact is refused. Nothing is copied from the VDR room as Saved: every prefill is Draft until a claim certifies it against the pinned VDR bytes.

## PCVC in the loop
The helper (PCVC-tagged) is the point where the app reaches for a non-core source. It returns coverage or Draft prose, never Saved, and never a number. Five helper (PCVC-tagged) points: three lookups (FX reference rate p.12, public milestone pointer p.27, peer benchmark p.38) and two generative (highlights p.31, lowlights p.32). numerals.scan keeps a generative sentence only when every figure in it equals the display of a cited Saved node; quote.in_bytes keeps answers verbatim. See [schemas/PROBES-AND-PCVC.md](schemas/PROBES-AND-PCVC.md).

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

## Success measures
Each measure maps an output the build already writes to the outcome it stands for. **Measured** means the number below was produced by this concept's build on the SYNTHETIC fixtures and can be re-run. **Target** means the measure is defined but needs something that is not here yet (real users, more companies, a server). A measured number on fixtures shows that the mechanism works; it is not evidence of adoption.

| ID | Outcome (north star) | Metric | Today | Where it is written | Status |
|---|---|---|---|---|---|
| S1 | Every number defensible (N2) | Usefulness: share of ERD elements (55 nodes + 82 edges) backed by a certified certificate | 0.898 (123 of 137); backed vs generated 0.953 | `out/usefulness/tracn.update.json`; parity check Q2 | Measured |
| S2 | Every number defensible (N2, N3) | Claims certified / refuted / inconclusive | 81 / 1 / 1 of 83. Both exceptions are intended and printed: c26 (the draft's 18.0-month runway) is refuted, c04 (September customers, no CRM export) is inconclusive | `out/INDEX.json`, `out/certificates/` | Measured |
| S3 | The canvas cannot drift (N2) | Canvas values equal to their certified value | 20 of 20; `smoke drift` stops on a $1,000 edit | packet `readiness.crossCheck`; `out/smoke/SMOKE-RESULTS.json` | Measured |
| S4 | No surprise restatements (N4) | Seeded mismatches caught and printed with both figures and the delta | 4 of 4 in Q3; 2 of 2 restatements printed and acknowledged in v2 (`restated`) | packet `conflicts[]`, `restatements[]` | Measured |
| S5 | The gate holds (N4) | Smoke paths that end as designed (4 seal, 4 must stop), byte-stable across two runs | 8 of 8 | `out/smoke/SMOKE-RESULTS.json`; SMOKE (UPD-201) | Measured |
| S6 | First update mostly prefilled (N1) | Required slots filled for the founder (prefilled as Draft or computed) | 13 of 17: 3 from the VDR seed (issuer, period, cadence), 8 KPI slots and 2 reconciliations computed by Mode 2 | `schemas/slots.catalog.csv`, `out/onboarding/`, `inputs/datasets/update-kpi-derived.v1.csv` | Measured (counted from the catalog and fixtures) |
| S7 | Most checks answer themselves (N1) | Hidden probes resolved by core memory, a Mode 1 certificate or a Mode 2 circuit, with no owner note | 17 of 41 (core memory 7, Mode 2 7, Mode 1 3) | `out/probe-resolution.json` | Measured |
| S8 | The update takes minutes (N1) | Proxy for time-to-seal: owner-only decisions per sealed period, and KPI figures the founder must type | 5 decisions (1 ledger lock, 4 acknowledgements); 0 KPI figures (the draft is optional) | `inputs/sources/ferrow-room-notes.v1.csv` (`source = full_owner`) | Measured proxy. **Target:** about ten minutes to seal in a timed session with a real founder (Acceptance gate 1) |
| S9 | No retyping for LPs (N5) | LP roll-up fields filled from certified nodes, against fields typed by hand | 9 Saved fields, each naming its certificate, plus 3 typed Absences (GP mark, assessment, TTM revenue); 0 typed | `out/packet/lp-rollup.json` | Measured |
| S10 | Each reader sees only their part (N5) | Reader views proven to be subsets of the sealed packet | 7 of 7 (founder, 3 investors, 2 LPs, observer) | `views::is_subset` at build; `out/packet/views/` | Measured |
| S11 | No helper-made number (N3) | Saved writes by the helper (PCVC-tagged) or Mode 3; helper sentences kept by numerals.scan | 0 Saved writes; 7 of 10 replay sentences kept (the 3 dropped include "Runway is roughly 18 months") | packet `pcvcSavedWrites`, `narrative.rejected` | Measured |
| S12 | Same context, same bytes (all) | Consecutive rebuilds at the fixed point are byte-identical | yes (see PASS-LOG, UPD-204) | PASS-LOG; QUALITY-REVIEW (UPD-030) | Measured |
| S13 | Comparable across companies (N6) | Roll-ups from two or more companies with the same definitions and field names | one company in the fixtures | — | **Target** |
| S14 | Memory compounds (N7) | Periods that reconcile against the prior sealed packet by hash; Questions answered once and remembered | Q3 reconciles to sealed Q2 (c48); 2 of 3 Questions answered and remembered, 1 open | packet `history[]`, `questions[]` | Measured on two periods. **Target:** a multi-period, multi-company shelf |
| S15 | Investors trust without chasing (N3) | Share of investors in a session who can name the certificate behind any figure they are shown | not run | — | **Target** (Acceptance gate 1) |

## The road to success
The open gaps are listed here as the steps between this concept and the end states above. None of them is hidden, and none is solved by a fixture or by prose. Their IDs are the drift register in [SEARCH-MATRIX.md](SEARCH-MATRIX.md) §8.

| Step | Gap today | What closing it makes possible |
|---|---|---|
| Real auth and a server | U01 (the note's `source` column is trusted as its author), U02 (views are files), U06 (the cross-check runs at compile, not on every write) | N2–N5 for real readers: views served per session, owner-only writes enforced by identity, drift refused on every write |
| A live helper | U04 (Mode 3 is a replay fixture), U05 (the monthly room drops 7 of 10 replay sentences) | Highlights and lowlights drafted for the founder, still filtered by numerals.scan (N1) |
| Live feeds | bank and billing feeds are not built; fixtures only | The update that truly fills itself each period (N1) |
| Signed artifacts | U03 (the VDR artifact is trusted by hash, not by signer) | Onboarding an investor can verify end to end (N2) |
| Reader notification | U07 | Readers hear about a superseding version the day it seals (N4) |
| Model-checked behavior | U09 (TLA+ `ToolDoc.tla.md` is written but not checked by TLC) | The state machine proved beyond the tests that already hold it |
| A one-pass fixed point | U13 (certificate c76 binds the previous build's `out/sources/source.json`, so outputs settle on the second build after a change) | A rebuild that is byte-identical on the first pass |
| SQL, FX, accessibility, real frames | U08, U11, U12, U10 | A database generated from the grammar, multi-currency KPIs (N6), an accessible PDF, frames from the real app |

## Refuses
A figure that no certificate backs; a canvas value that differs from its certificate; an AVERAGE of two figures; editing a sealed figure (RESTATE_SILENT); a helper-made figure (ESTIMATE, a forecast node, origin `pcvc` or `model`); a narrative sentence whose figure is not the display of a cited Saved node; a hedge token in a letter line; a source dated after the cut-off; an owner-only note written by anyone else; a view that shows a reader something the catalog hides; a supersession whose pinned hash does not match.

## Documentary state machine
Unbound → Filling → Proposal (helper Draft) → Conflict (CONTRADICTS kept) → Absence → Ready → Sealed, or Stopped; Sealed → Superseded when a later version of the same period seals. See [design/state-machine.md](design/state-machine.md).
