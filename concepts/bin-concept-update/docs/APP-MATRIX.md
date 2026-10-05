---
doc_id: UPD-103
title: "APP-MATRIX — the Update room behavior contract"
status: canonical
authority: the room's behavior contract; the catalogs in schemas/ win on rows, MASTER.md on invariants
layer: product
tags: [app-matrix, golden-path, functions, types, absence, checksum, guide, investor, lp]
summary: "What the owner and each reader understand per frame and the outcome each serves, the golden and stop paths, every function with purity, refusals and purpose, every type and absence code, every checksum event, and the 28 guide cards."
references: [UPD-000, UPD-102, UPD-104, UPD-206, UPD-403, UPD-404]
---

# APP-MATRIX — bin-concept-update

## Utility
An investor update whose every figure traces to a certificate over a pinned export, whose canvas cannot drift from its certificates, whose restatements are visible versions instead of silent edits, and whose KPIs reach every investor and every fund's LP report without being retyped.

Success, for the people who use it, is the north star in README (UPD-000) and PRD (UPD-102) §What success looks like: the founder seals in minutes and can defend every number; the investor trusts each figure without chasing it and sees every contradiction before it is a surprise; the LP gets a roll-up nobody retyped; the fund's memory compounds period over period. Every row below says, in its *So that* column or clause, which of those outcomes it serves. The spec in each row is unchanged.

## Graph lineup
The input ERD is `inputs/erd.graph.json`, written by `inputs/make_inputs.py` (synthetic, deterministic; nothing copied from a baseline room). Canonical period 2026-Q3: 55 nodes (14 kinds), 82 edges. Spine: the Saved SOURCED_FROM, DERIVED_FROM, ROLLS_FORWARD, RECONCILES and CONTRADICTS edges between ledger KPIs and sealed figures. Support: the Saved MEASURED_IN, CONTAINS, ANSWERS, ASKS, OCCURRED_IN, ROLLS_UP, HOLDS and reporting edges. Gap: `n.gap.customers`. Omit: every Draft id (the founder's statements, the draft export, the narrative, the open question). Collapse is `(app, kind, key)`; the key is the kind's collapse fields joined with `~` ([design/ERD.md](design/ERD.md)).

## What the owner understands, frame by frame
| Frame | The owner can say | Motion | So that |
|---|---|---|---|
| 01 empty | "This is the Q3 room for Ferrow; nothing is bound yet." | bind period, cadence, cut-off, audience | the founder starts from a clear, named room instead of a blank email |
| 02 filling | "The ledger is locked; these KPIs computed themselves; these are still Needs evidence." | drop or lock an export; mark an Absence | the founder sees at once what is already done and what still needs a file |
| 03 proposal | "The helper drafted prose; three sentences were dropped because their figures cite nothing." | accept or ignore Draft prose | the founder gets help with prose without inheriting an unchecked number |
| 04 absence | "NRR is not tracked, and that is a complete answer; customers is missing evidence." | type an Absence with its code | a missing figure is an honest, complete answer rather than a hole investors have to ask about |
| 05 ready | "17 of 17 required, four contradictions acknowledged, cross-check 20 of 20." | Build | the founder knows the packet is defensible before pressing Build |
| 06 pack | "Sealed v1; this is exactly what each investor and each LP will see." | Seal; open a reader view | the founder knows exactly what each reader will see before anything goes out |

## What each reader understands
| Reader | Can say | Cannot do | So that |
|---|---|---|---|
| Investor of record | "Cash is $4,802,900 [cert-…]; the Q2 figure was $5,762,000 and the founder acknowledged the $50,000 difference. My stake is 17.0% FD." | see another holder, see founder blockers, edit anything | they can rely on each figure and its history without asking for the source |
| LP of a fund | "My fund's row: $1,500,000 invested, 8.5% FD, MRR $163,400 certified; 4 contradictions and 7 gaps exist." | see asks, questions or narrative | their fund's report needs no retyping and shows that open issues exist |
| Observer | "These are the certified KPIs and the kept contradictions." | see holdings or asks | they can follow the company's progress without seeing anything private |

## Golden paths
**A. Sealed with kept contradictions (canonical, `inputs/`).**
1. `room.bind`: company, period 2026-Q3, quarterly cadence, cut-off 2026-10-02, audience investors of record. — *so that every later check knows the period, the clock and the readers.*
2. `export.lock`: the ledger export by sha256 (full owner only). — *so that the ledger is the one figure of record for the period.*
3. `derive`: MRR $163,400, ARR $1,960,800, revenue $479,400, growth 15.2%, cash $4,802,900, T3M burn $303,033.33, runway 15.8 months, headcount 22. — *so that no KPI is typed by hand.*
4. `certify`: 83 claims; 81 certified, 1 refuted (the draft's runway 18.0), 1 inconclusive (September customers). — *so that every figure has a verdict an investor can look up.*
5. `reconcile`: four mismatches become CONTRADICTS edges: runway stated 18.0 vs computed 15.8; sealed Q2 June cash $5,762,000 vs bank $5,712,000 (−$50,000); sealed Q2 runway 20.8 vs restated 20.6; VDR ARR $1,560,000 vs live 12 × MRR $1,488,000 (−$72,000). — *so that differences with the past surface now, not in a later surprise.*
6. `acknowledge` ×4: both figures print; nothing is averaged. — *so that each difference reaches investors with the founder's word beside it.*
7. `absence`: NRR `not_tracked`; customers stays Needs evidence (optional slot). — *so that a missing figure is stated, not guessed.*
8. `helper.draft`: ten sentences; numerals.scan keeps seven. — *so that the founder gets drafted prose whose every figure is certified.*
9. `crosscheck`: 20 canvas values, 0 mismatches. — *so that the canvas investors read is the canvas that was checked.*
10. `compile` → SEALED, 17/17 required. — *so that the packet is sealed only when it is defensible.*
11. `views`: founder, 3 investors, 2 LPs, observer; each `is_subset` of the packet. — *so that each reader gets exactly their part, ready to send.*

**B. Happy** (`scenarios/happy`): no mismatches, customers evidenced, sealed with zero CONTRADICTS. — *so that the common case, where nothing disagrees, seals with no extra steps.*
**C. Monthly** (`scenarios/monthly`): period 2026-09, MoM growth, trailing three-month burn, node ids `n.kpi.m09.*`; sealed 78/78. — *so that a seed-stage founder who reports monthly gets the same guarantees.*
**D. Restated** (`scenarios/restated`): v1 of 2026-Q3 overstated cash by $45,000 (a deposit returned unpaid); v2 pins v1's sha256, prints cash and runway restatements, both acknowledged; sealed v2. — *so that a correction strengthens the record instead of rewriting it.*

## Stop paths
| Path | Mutation | Blockers | So that (next step) |
|---|---|---|---|
| `unacked` | the four contradictions without acknowledgements | 4 × `slot.19_conflicts.acknowledged:` | no contradiction reaches an investor without the founder's acknowledgement; next: acknowledge each edge as full owner |
| `gap` | the September bank statement is missing | cash and runway Needs evidence, roll-forward refuted (3) | a missing statement is never papered over; next: attach the September bank statement |
| `drift` | one canvas value (`n.kpi.q3.cash`) edited by $1,000 in a scratch copy | `crosscheck: n.kpi.q3.cash …` (and c75 letter-numerals refuted) | a canvas that differs from its certificate never prints; next: fix the graph value, never the certificate |
| `forged` | `restate.cash` acknowledged by `investor_relations`, notes re-pinned | `permissions: restate.cash …` | only the accountable owner can accept a restatement; next: the full owner writes the note |

None of them averages, guesses, or carries a figure forward.

## Functions
Purity: **pure** = bytes in, bytes out, no clock, no file system; **effect** = reads or writes the store.

| Function | Module | Purity | Awaits | Writes | Refuses | So that |
|---|---|---|---|---|---|---|
| `derive(Inputs)` | `kpi::derive` | pure | pinned ledger rows | derived rows (circuit@hash) | an unknown period form; a missing month; float math | KPIs compute themselves, identically every time |
| `cross_check(erd, certified)` | `crosscheck` | pure | certified claim values | mismatches | a canvas value ≠ its certified value; a lock with no certificate | the canvas cannot drift from what was certified |
| `supersede(req, old, period, kpis, acked)` | `history` | pure | pinned old bytes | version, restatements | wrong hash, other period, unsealed old packet, unacknowledged restatement | a correction keeps the old figure on the record |
| `ask_lifecycle(id, status, carried, closed, prior)` | `history` | pure | — | — | a state outside the lifecycle; carried without carriedFrom; open with closedIn | investors can follow each ask to its outcome |
| `view(packet, role, viewer, catalog)` | `views` | pure | a sealed packet | a reader view | a section the catalog hides; another holder's row | each reader gets their part and nothing else |
| `is_subset(view, packet)` | `views` | pure | — | — | any value not in the packet | a view can be sent with proof it adds nothing |
| `seed(vdr, cadence)` | `onboard` | pure | a sealed VDR artifact | Draft prefill | an unsealed artifact; an unknown cadence | the first update starts mostly filled from the data room |
| `packet_pdf / packet_csv / lp_rollup` | `project` | pure | a packet | bytes | a figure that is not Saved | one sealed packet serves the PDF, the spreadsheet and the LP report with no retyping |
| `scan_sentence / scan_draft` | `kpi::scan` | pure | Saved displays | kept/rejected | a numeral not equal to a cited Saved display | helper prose never carries an unchecked number |
| `resolve(routing, evidence)` | `probes` | pure | certificates | probe resolution | a probe without a route | most hidden checks answer themselves before the founder is asked |
| `compile(room, store, schemas, now)` | `compile` | effect | feeds, intake, ERD | certificates, packet or STOP, views | every blocker in BEHAVIOR §H | the packet seals only when it is defensible, and otherwise says exactly what is left |

The proposed server methods ([openapi.yaml](openapi.yaml), [IMPLEMENTATION.md](IMPLEMENTATION.md)) wrap these: `face`, `probes`, `route`, `room.bind`, `export.lock`, `answer.save`, `derive`, `reconcile`, `acknowledge`, `ask.update`, `question.answer`, `helper.draft`, `compile`, `commit`, `supersede`, `views.get`, `onboard`, `verify`, `memory.read`, `memory.write`, `trace`.

## Types
| Type | Values |
|---|---|
| `trustState` | `Saved`, `Draft`, `Needs evidence`, `Absence` |
| `coverage` | `proposal`, `no-finding`, `limitation`, `truncation`, `failure` (never paints Saved) |
| `verdict` | `certified`, `refuted`, `inconclusive` |
| `period` | `YYYY-QN` or `YYYY-MM`; token `qN` / `mMM` |
| `cadence` | `quarterly`, `monthly` |
| `kpiRole` | `mrr`, `arr`, `revenue`, `growth`, `cash`, `burn`, `runway`, `headcount`, `customers`, `nrr`, `rollforward` |
| units | USD integer cents (displayed in dollars), `pct` tenths, `months` tenths, `count` |
| `askStatus` | `open`, `in_progress`, `fulfilled`, `withdrawn`, `carried` |
| `askType` | `intro`, `hire`, `help` |
| `conflictKind` | `stated_vs_computed`, `restatement_vs_last_sealed_update`, `update_vs_vdr_packet` |
| `packetStatus` | `sealed`, `stopped` (a later version makes it superseded in history) |
| `readerRole` | `founder`, `investor`, `lp`, `observer` |
| `visibility` | `full`, `own`, `pointer`, `count`, `hidden` |
| `holderKind` | `fund`, `angel` |

**Absence codes:** `needs_evidence`, `not_tracked`, `not_marked`, `not_assessed`, `insufficient_history`, `default_alive`. An undeclared conflict is a compile error, not a passing absence.

## Checksum events
| Event | Payload hashed | Fail | So that |
|---|---|---|---|
| Mode 2 derivation | envelope over inputs and outputs; every derived row names `circuit@hash12` | `VERIFY FAIL: derived table drift` | anyone can re-derive the KPIs and get the same rows |
| Claim certificate | `certificate_sha256` over the canonical certificate | a certificate that does not verify (I2) | each verdict can be checked by a stranger |
| Cross-check | `readiness.crossCheck` inside the packet hash | `crosscheck:` blocker | the seal itself records that the canvas matched |
| Numerals scan | envelope (kept/rejected sentences) | a kept sentence with an uncited figure | the record shows which helper sentences were kept and why |
| Packet | `contentHash` over the canonical packet | `STOP.json` with blockers | a reader can confirm they hold the sealed bytes |
| View | `packet.contentHash` + `visibility.sha256` of the catalog | `is_subset` failure (build error) | a reader can confirm their view came from that packet |
| Supersession | `supersedes.contentHash` = sha256 of the old bytes | `history:` blocker | version n+1 provably replaces version n of the same period |
| Pack | `certificateSha256` over 4 members | `verify-pack` fails; tamper copy fails closed | tampering is detected, never silently accepted |

## AI in the loop
| helper (PCVC-tagged) point | kind | probes | could be served instead by | saved writes |
|---|---|---|---|---|
| lookupFxReference | lookup | p.12 | a sha256-pinned reference-rate file as a Mode 1 feed; the owner still locks the rate | 0 |
| lookupPublicPointer | lookup | p.27 | a sha256-pinned snapshot of the public page as a Mode 1 feed | 0 |
| lookupBenchmark | lookup | p.38 | a sha256-pinned benchmark table as a Mode 1 feed (context, never a KPI) | 0 |
| Mode 3 highlights draft | generative | p.31 | one template sentence per Saved KPI rendered by Mode 2 | 0 |
| Mode 3 lowlights draft | generative | p.32 | one sentence per CONTRADICTS edge and per Needs-evidence gap | 0 |

No KPI probe routes to Mode 3 or to an external source. Owner-origin probes are never searched or generated.

## Assumptions the system will not fill
No default cash, no carried-forward figure, no estimated runway, no blended figure between a sealed packet and the ledger, no assumed burn definition (operating net burn is an owner lock), no GP mark, no plan assessment, no holding typed by hand (holdings come from the sealed VDR artifact), no silent restatement.

## Guide — the 28 questions
Full cards (why, answer shape, example, rules, pitfalls) are in [schemas/guide.catalog.json](schemas/guide.catalog.json).

| # | Question | Required | One line | Who moves | Done when | Helper may |
|---|---|---|---|---|---|---|
| 1 | Company | yes | Which company is this update about? | owner | issuerId on company via REPORTS | none |
| 2 | Period | yes | Which period does this update cover? | owner | periodId on period via REPORTS | none |
| 3 | Cadence | yes | How often do you update investors? | owner | cadence on process via GATES (monthly | quarterly) | none |
| 4 | Cut-off | yes | What is the cut-off date? | owner | cutoff on process via GATES | none |
| 5 | Audience | yes | Who receives the packet? | owner | audience on process (investors_of_record | lp_rollup) | none |
| 6 | MRR at period end | yes | What was MRR at period end? | owner | kpi mrr Saved via SOURCED_FROM billing export | none |
| 7 | ARR (12 x MRR) | yes | What is ARR? | owner | kpi arr Saved via DERIVED_FROM mrr | none |
| 8 | Revenue for the period | yes | What revenue did you recognise this period? | owner | kpi revenue Saved via SOURCED_FROM GL close | none |
| 9 | MRR growth (QoQ, or MoM in a monthly room) | no | How fast did MRR grow? | owner | kpi growth Saved via DERIVED_FROM mrr (two periods) or absenceCode no_prior_period | none |
| 10 | Bank cash at period end | yes | How much cash is in the bank at period end? | owner | kpi cash Saved via SOURCED_FROM bank statement | return a public pointer as Draft |
| 11 | Net burn (T3M mean) | yes | What is net burn? | owner | kpi burn Saved via SOURCED_FROM bank flows; definition printed | none |
| 12 | Runway (months) | yes | How many months of runway? | owner | kpi runway Saved via DERIVED_FROM cash and burn, or absenceCode default_alive | none |
| 13 | Cash roll-forward ties | yes | Does cash roll forward from the last period? | owner | ROLLS_FORWARD current cash -> prior cash with zero residual | none |
| 14 | Headcount | yes | How many people at period end? | owner | kpi headcount Saved via SOURCED_FROM HRIS export | none |
| 15 | Customers | no | How many paying customers? | owner | kpi customers Saved via SOURCED_FROM CRM export, or Needs evidence on the gap shelf | none |
| 16 | Net revenue retention | no | What is net revenue retention? | owner | kpi nrr Saved or absenceCode not_tracked | none |
| 17 | Reconciliation to the last sealed update | yes | Do the figures in your last sealed update still hold? | owner | every sealed prior KPI RECONCILES or CONTRADICTS its restated ledger figure | none |
| 18 | Reconciliation to the VDR packet | yes | Do the figures still match the sealed VDR room? | owner | every VDR KPI RECONCILES or CONTRADICTS the ledger at the VDR as-of | none |
| 19 | Every contradiction acknowledged | yes | Have you acknowledged every contradiction? | owner | every CONTRADICTS edge carries an owner acknowledgement; both figures print | none |
| 20 | Key milestones | no | What happened this period? | owner | milestone date on milestone via OCCURRED_IN | return a public pointer as Draft |
| 21 | Ask: introductions | no | Who should investors introduce you to? | owner | ask type intro via ASKS | none |
| 22 | Ask: hires | no | Which hire can investors help with? | owner | ask type hire via ASKS | none |
| 23 | Ask: help | no | What other help do you need? | owner | ask type help via ASKS | none |
| 24 | Highlights (prose) | no | What went well? | helper drafts, owner keeps | sentences pass numerals.scan: every figure quotes a cited Saved node | draft prose that quotes certified nodes |
| 25 | Lowlights (prose) | no | What went badly? | helper drafts, owner keeps | sentences pass numerals.scan: every figure quotes a cited Saved node | draft prose that quotes certified nodes |
| 26 | Investor questions | no | What did investors ask, and what did you answer? | owner | each question answered once via ANSWERS, or open | none |
| 27 | LP roll-up row | no | What does each LP's report row say? | owner | certified KPIs ROLLS_UP into the LP row; fund marks stay Absence until the GP locks them | return a public pointer as Draft |
| 28 | Source register | yes | Where did every figure come from? | owner | every source pinned by sha256; ledger locked by the owner | none |

## Process, as a story
The founder of Ferrow Systems (SYNTHETIC) closes Q3 2026. The room was seeded from the sealed VDR artifact, so the three holders of record and their stakes are already there. The exports go in pinned; the draft says runway is 18 months. The binary computes 15.8 from the bank statement and the trailing three-month burn, refutes the draft, and keeps the contradiction. It also finds that the Q2 update sealed in July counted an uncleared deposit, and that the VDR packet showed contracted ARR where the room defines ARR as live MRR × 12. Neither sealed figure is touched; each mismatch is an edge the founder acknowledges and each investor sees. Of 83 claims, 81 certify, 1 is refuted (the draft runway), 1 is inconclusive (September customers). Every canvas value equals its certificate. The packet seals; each investor gets a view with only their own stake, each fund's LP row fills from the same certified nodes with the GP mark left as a typed Absence. A week later a deposit bounces: the founder seals v2, which pins v1 and prints the restatement instead of editing it.

## Final layer
The profile's private memory: the pack graph's Saved nodes and edges, namespaced by app (`tracn.update`), collapse `(app, kind, key)`. The next period's room recalls this packet by content hash as its "last sealed update" (`ferrow-sealed-update-<token>`).
