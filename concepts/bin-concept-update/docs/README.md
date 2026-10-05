---
doc_id: UPD-000
title: "bin-concept-update — Update (app 7) as a binary concept"
status: canonical
authority: entry point; MASTER.md (UPD-100) is the charter, SEARCH-MATRIX.md (UPD-020) the lookup
layer: entry
tags: [update, investor-update, lp-report, binary-concept, synthetic, north-star, aha-story]
summary: "What Update is, what success looks like for each reader, a worked Q3 story, the golden path in one screen, where everything lives, how to run it and how to verify it."
references: [UPD-001, UPD-010, UPD-020, UPD-100, UPD-102, UPD-103, UPD-206]
---

# bin-concept-update — Update (app 7) as a binary concept

**What did the company do this period, and which figures can an investor trust?**

After the VDR closes a round, the founder owes investors a monthly or quarterly update and every fund owes its LPs a portfolio report. Today both are an email with a KPI table nobody can check, retyped once by the founder and again by each fund. **Update compiles one sealed update packet** (JSON + CSV + PDF with charts) from the same Current Context the VDR used, and projects the same certified figures into a **view per reader**: the founder, each investor of record, each fund's LP roll-up, and an observer. Nobody retypes a figure, and a figure that changed is printed as a change, never edited.

In plain words: the **VDR** is the virtual data room the round closed in; **Current Context** is the room's graph of figures, each with its evidence; a **certificate** is a check that a figure equals what a pinned export (a file fixed by its sha256) says. The incumbent is the hand-typed update email, often sent from an investor-update tool such as Visible, and each fund's own LP report, built on portfolio tools such as Dealum ([design/Visible-and-Dealum-to-TRACN.md](design/Visible-and-Dealum-to-TRACN.md)). The founder is asked only what nobody else can answer: 5 of the 28 questions (the cut-off, the contradiction acknowledgements and the three asks). The other 23 answer themselves from memory, certificates and circuits, and the founder confirms or adds to them ([schemas/questions.catalog.json](schemas/questions.catalog.json)).

Workspace memory after the seal: *Ferrow Systems Inc. (SYNTHETIC), 2026-Q3, quarterly, sealed v1, 17 of 17 required, 4 contradictions kept with their deltas, 20 of 20 canvas values equal their certificates, 3 holders, 3 asks (one carried from Q2).*

Every figure here is **SYNTHETIC**: a fictional company (Ferrow Systems Inc.) and three fictional holders (Larkspur Seed Fund I, Cobalt Ridge Ventures II, Harbor Angels 2026). No xAI call was made; Mode 3 is a labelled replay fixture.

## What success looks like

Update succeeds when everyone who touches an investor update ends the period with less work and more trust than an email gives them. These are the end states it is built toward. Each one names the behavior that produces it and the place it is proved today, on the synthetic fixtures. [PRD.md §Success measures](PRD.md) (UPD-102) says plainly which measures are measured today and which are still targets.

| For | Success looks like | Produced by | Shown today |
|---|---|---|---|
| **The founder** | The quarterly update takes minutes, because most of it is already filled. The sealed data room supplies who the company is and who holds it; the locked exports supply every KPI. The founder makes a handful of decisions and seals. | Onboarding from the VDR (`onboard`, PRD §Onboarding) → **first update mostly prefilled**. Mode 2 KPI circuits (`kpi::derive`) → **no KPI typed by hand**. The gate lists exactly what is left (PRD §Readiness). | 13 of 17 required slots are filled for the founder (3 prefilled as Draft from the VDR, 8 KPIs and 2 reconciliations computed). The Q3 room needed 5 owner-only decisions: 1 ledger lock and 4 acknowledgements. No session has been timed yet. |
| **The founder** | Every number is defensible. When an investor asks where a figure came from, the answer is one lookup: a certificate over a pinned export. | Mode 1 certificates (MASTER 4.1); the cross-check (MASTER 4.2) → **the canvas cannot drift**; `trace <id>`. | 81 of 83 claims certified; the other two are shown, not hidden. 20 of 20 canvas values equal their certificates. |
| **The investor** | They trust every figure without chasing it. Each figure names its certificate, and nothing is averaged or quietly edited. | FACTS lines that carry certificate ids (`project::packet_pdf`); the AVERAGE and RESTATE_SILENT bans (MASTER 4.3) → **no blended figures**. | All 8 FACTS lines in the sealed PDF name their certificate, and parity check Q3 checks that each named certificate verifies and is certified. |
| **The investor** | They see contradictions before they become surprises. A figure that disagrees with the last update or the data room prints both values and the delta, with the founder's acknowledgement, in the same packet. | The contradiction gate (slot 19; PRD §Readiness term 2; MASTER 4.6) → **no surprise restatements**. Supersession instead of edits (MASTER 4.8) → **corrections stay on the record**. | 4 of 4 seeded mismatches caught in Q3. `smoke unacked` stops until each is acknowledged; `smoke restated` prints 2 of 2 restatements. |
| **The LP** | A portfolio roll-up with no retyping. The fund's row fills from the same certified nodes the investors saw. | The LP roll-up (`project::lp_rollup`; slot 27; PRD §Sealed artifact) → **no retyping**. | Larkspur's row: 9 of 12 fields Saved, each with its certificate; the other 3 are typed Absences for the GP's own marks. None is typed by hand. |
| **The LP** | Figures are comparable across companies: the same definitions, field names and units. | The KPI catalog with printed definitions (`schemas/kpi.catalog.json`); an ILPA-analog field name on every roll-up field. | One company in the fixtures, so cross-company comparison is still a target. |
| **The fund** | Reporting compounds into private memory. Each sealed packet becomes what the next one reconciles against; answered questions are remembered; asks carry forward with their history. | The profile shelf `tracn.update` (APP-MATRIX §Final layer); the two legal starts (MASTER §3); `history::ask_lifecycle`. | The Q3 room recalls the sealed Q2 packet by hash and reconciles against it; 2 answered questions are remembered; 1 ask is carried from Q2. |

## The aha: Ferrow closes Q3

Every fact in this story is read from the SYNTHETIC fixtures in `inputs/` and the outputs in `out/`. Nothing was added for the telling.

Ferrow Systems closed its seed round in a data room sealed at 2026-03-31. When the founder opens the Q3 2026 room, the issuer, the cadence and the three holders of record are already there, carried from the sealed VDR artifact: Larkspur Seed Fund I at 8.5% fully diluted, Cobalt Ridge Ventures II at 17.0%, and Harbor Angels 2026 at 2.3%. The founder locks the ledger export and sets the cut-off to 2026-10-02. MRR, ARR, revenue, growth, cash, burn, runway and headcount compute themselves.

The founder's draft says runway is 18.0 months, typed as an estimate. Update works runway out from the evidence instead: bank cash of $4,802,900 at 2026-09-30, over a trailing three-month burn of $303,033.33 a month, gives 15.8 months. The draft figure is refuted (claim c26), and the room keeps the difference as a contradiction (`e.c.st.runway`, −2.2 months) instead of quietly picking one. It finds three more. The sealed Q2 update printed runway of 20.8 months, where the restated Q2 figure is 20.6. It printed June cash of $5,762,000, where the June bank statement says $5,712,000, because a deposit had not cleared. And the data room showed ARR of $1,560,000 (contracted, including signed-not-live), where 12 × live MRR at the same date is $1,488,000.

The room will not seal until the founder deals with each one. The founder restates on the evidence: the bank and ledger figures are the figures of record, the 18.0 estimate stays visible as the draft it was, and all four differences are acknowledged, so each prints with both values and the delta. When Cobalt Ridge asks whether the restated June cash balance is final, the answer cites the June bank statement and explains the uncleared deposit. The helper's draft prose had also said "Runway is roughly 18 months"; numerals.scan dropped that sentence because its figure is not the certified one.

Then Build: 17 of 17 required slots, 4 of 4 contradictions acknowledged, 20 of 20 canvas values equal to their certificates. The packet seals as version 1, and the room writes a view for each reader. Each investor sees only their own stake. Larkspur's LP row fills from the same certified figures, with the GP's mark left as a typed Absence. Every figure printed as a fact names a certified certificate. The one figure that could not be checked, September customers (no CRM export was attached), prints as Needs evidence rather than as a number.

The aha for the investor is not the chart. It is that the runway they read is the runway the bank statement supports, and that the three older figures that changed are in front of them, explained, before they had to ask. (Nothing is emailed from this concept: the views are files, and delivery is on the road ahead in [PRD.md §The road to success](PRD.md).)

## The golden path (one period, one screen)

| # | The founder does | The room shows next | Proof |
|---|---|---|---|
| 1 | Opens the room from the sealed VDR artifact (`onboard --vdr`) | Draft prefill: issuer, first period, cadence, 3 holders with their certified holdings | `out/onboarding/room-seed.{quarterly,monthly}.json` |
| 2 | Binds period, cadence and cut-off; drops the ledger export and locks its sha256 | Slots 01–05 go Saved; the ledger is the figure of record | claims c50 cut-off, c51 issuer, c52 ledger lock, c62 cadence, c63 audience |
| 3 | Nothing: seven Mode 2 circuits derive MRR, ARR, revenue, growth, cash, burn, runway, headcount, customers, NRR | Each KPI is Saved with its certificate, or Needs evidence | claims c01–c17; `out/mode2/`, `inputs/datasets/update-kpi-derived.v1.csv` |
| 4 | Types draft figures (optional) | Each is checked: agrees, or a CONTRADICTS edge with both figures and the delta | `e.c.st.runway` (stated 18.0 vs computed 15.8 months) |
| 5 | Acknowledges each contradiction against the last sealed update and the VDR packet | Slot 19 resolves; nothing is averaged | `e.c.q2.cash`, `e.c.q2.runway`, `e.c.vdr.arr` |
| 6 | Answers investor questions, updates asks (open / in progress / carried / fulfilled / withdrawn) | Questions are remembered; carried asks name the period they came from | slot 21, slot 26, `ask_lifecycle` |
| 7 | Presses Build | The gate: 17/17 required, every conflict acknowledged, cross-check 0 mismatches, permissions clean | `readiness` in the packet |
| 8 | Seals | Packet JSON/CSV/PDF (FACTS, TRENDS charts, HISTORY, CONTRADICTIONS, ASKS) + one view per reader | `out/packet/`, `out/packet/views/` |
| 9 | Next period, or a correction | A new room for the next period, or a **superseding version** that pins the old bytes and prints every restatement | `smoke restated` (v2, 2 restatements acknowledged) |

## Navigate to

| If you need… | Go to |
|---|---|
| What success looks like, and how it is measured | §What success looks like above; [PRD.md](PRD.md) §Success measures (UPD-102) |
| The open gaps, framed as the road to success | [PRD.md](PRD.md) §The road to success; [SEARCH-MATRIX.md](SEARCH-MATRIX.md) §8 (U01–U13) |
| The charter: what holds, numbered, and what is still outside | [MASTER.md](MASTER.md) (UPD-100) |
| A quick lookup of any slot, relation, role, view, blocker, or drift item | [SEARCH-MATRIX.md](SEARCH-MATRIX.md) (UPD-020) |
| Every file with its id, the tie graph, the glossary | [MASTER-APPENDIX.md](MASTER-APPENDIX.md) (UPD-010) |
| The owner briefing (problem, what you do, what you get) | [BRIEFING.md](BRIEFING.md) (UPD-101) |
| Product law: slots, acceptance gates, investor and LP experience | [PRD.md](PRD.md) (UPD-102) |
| The room behavior contract: frames, functions, types, events | [APP-MATRIX.md](APP-MATRIX.md) (UPD-103) |
| Symbols used everywhere | [SYMBOLS.md](SYMBOLS.md) (UPD-104) |
| The library API another app can lift | [MODULES.md](MODULES.md) (UPD-206) |
| The API the target app pins, with statuses and headers | [IMPLEMENTATION.md](IMPLEMENTATION.md) (UPD-205), [openapi.yaml](openapi.yaml) |
| States, actions, error copy | [design/BEHAVIOR.md](design/BEHAVIOR.md), [design/state-machine.md](design/state-machine.md) |
| Screens and the reader views | [design/UX-WIRE.md](design/UX-WIRE.md), [design/frames/README.md](design/frames/README.md) |
| The ERD (generated, drift-checked) | [design/ERD.md](design/ERD.md) |
| The incumbent shape (Visible, Dealum) renamed into TRACN | [design/Visible-and-Dealum-to-TRACN.md](design/Visible-and-Dealum-to-TRACN.md) |
| How the binary behaves | [schemas/BINARY.md](schemas/BINARY.md), [schemas/PROBES-AND-PCVC.md](schemas/PROBES-AND-PCVC.md) |
| What the pack seals and how to verify it | [PACK.md](PACK.md) |
| What runs and what it proved | [SMOKE.md](SMOKE.md), [PASS-LOG.md](PASS-LOG.md) |
| This version against the baseline docs, scored | [QUALITY-REVIEW.md](QUALITY-REVIEW.md) (UPD-030), and `REVIEW.md` beside `docs/` (UPD-203) |

## Foundation

| Layer | File | Count |
|---|---|---|
| Face | [schemas/slots.catalog.csv](schemas/slots.catalog.csv) | 28 questions, 17 required, each with `complete_when` |
| KPI catalog | [schemas/kpi.catalog.json](schemas/kpi.catalog.json) | 11 rows (10 KPIs + the cash roll-forward) |
| Relations | [schemas/relations.catalog.csv](schemas/relations.catalog.csv) | 21 allowed (incl. SUPERSEDES), 4 forbidden (AVERAGE, WRITE_PUBLIC, RESTATE_SILENT, ESTIMATE) |
| Bans | [schemas/bans.json](schemas/bans.json) | 4 verbs, 2 kinds, 4 properties, 2 origins, 5 letter tokens |
| Roles | [schemas/roles.catalog.csv](schemas/roles.catalog.csv) | 9 roles × 11 boolean capabilities, with the rule that enforces each |
| Visibility | [schemas/visibility.catalog.csv](schemas/visibility.catalog.csv) | 24 packet sections × 4 reader roles (full, own, pointer, count, hidden) |
| Packet face | [schemas/packet-schema.json](schemas/packet-schema.json) | 28 slots with element templates (`{cur}`, `{prior}`) so any cadence reuses them |
| Questions | [schemas/questions.catalog.json](schemas/questions.catalog.json) (question-callback v1.1; `inputs/make_questions.py`, `inputs/check_questions.py`) | 28 questions with callback token, route, trust transitions, failures and tests; 5 user-visible; axioms 1–5 checked |
| Probes | [schemas/probes.catalog.json](schemas/probes.catalog.json), [probe-routing.json](schemas/probe-routing.json) | 41 hidden checks, one route each |
| Guide | [schemas/guide.catalog.json](schemas/guide.catalog.json) | 28 cards: oneLine, why, answerShape, example, rules, pitfalls, whoMoves, doneWhen |
| Graph grammar | [schemas/graph.schema.json](schemas/graph.schema.json), [entities.csv](schemas/entities.csv) | 14 kinds, properties, collapse keys, verbs, ends, bans |
| Product schemas | update-intake, update-packet, update-stop, update-view, investor-question, ask, narrative-draft, lp-rollup, kpi-catalog | 9, JSON Schema 2020-12; 101 instances validate (with the pack certificate), openapi checked |
| Runtime | `crate/` (lib + bin `bin-concept-update`, Mode 1), `kpi/` (Mode 2 crate) | 9 library modules; 178 workspace tests |

## Run

```sh
export PATH="$HOME/.cargo/bin:$PATH"
env -u XAI_API_KEY concepts/bin-concept-update/build.sh                 # inputs, ERD drift check, derive, build, smoke, S0, frames
env -u XAI_API_KEY concepts/bin-concept-update/build.sh --baseline <APPENDIX>   # + the APPENDIX parity check against a read-only baseline
target/debug/bin-concept-update compile --scenario concepts/bin-concept-update/inputs/scenarios/monthly --store /tmp/m
target/debug/bin-concept-update onboard --vdr concepts/bin-concept-update/inputs/datasets/ferrow-vdr-deal-artifact.json --cadence monthly --out /tmp/seed.json
target/debug/bin-concept-update trace <claim-or-cert-id>
```

## Verify

| Check | Command | Expect |
|---|---|---|
| Pack and tamper | `bin-concept-update verify-pack` | 4 members verify; `tamper/graph.json` fails closed |
| Smoke | `bin-concept-update smoke` | 8 paths PASS: happy, contradiction, unacked, gap, monthly, restated, drift, forged; deterministic bytes |
| ERD drift | `python3 inputs/make_erd_md.py --check` | `ERD.md matches the grammar` |
| Schemas | `python3 inputs/validate_schemas.py` | 0 errors |
| Library | `cargo test -p opgrok-concept-update` | unit + `tests/library.rs` (a foreign app lifting the API) |
| APPENDIX parity check | `build.sh --baseline …` | APPENDIX parity READY, 16 of 16 (not PCVC Mode 4) |

Trust is Saved, Draft, Needs evidence, or Absence. Coverage is proposal, no-finding, limitation, truncation, or failure, and never paints Saved. The cut-off is the clock. The ledger export is the figure of record; a sealed figure is never edited, only superseded by a new version that prints the restatement. A picture that says 17 of 17 required while a canvas value differs from its certificate is wrong; the cross-check exists so it cannot.
