---
doc_id: UPD-000
title: "bin-concept-update — Update (app 7) as a binary concept"
status: canonical
authority: entry point; MASTER.md (UPD-100) is the charter, SEARCH-MATRIX.md (UPD-020) the lookup
layer: entry
tags: [update, investor-update, lp-report, binary-concept, synthetic]
summary: "What Update is, the golden path in one screen, where everything lives, how to run it and how to verify it."
references: [UPD-001, UPD-010, UPD-020, UPD-100, UPD-102, UPD-103, UPD-206]
---

# bin-concept-update — Update (app 7) as a binary concept

**What did the company do this period, and which figures can an investor trust?**

After the VDR closes a round, the founder owes investors a monthly or quarterly update and every fund owes its LPs a portfolio report. Today both are an email with a KPI table nobody can check, retyped once by the founder and again by each fund. **Update compiles one sealed update packet** (JSON + CSV + PDF with charts) from the same Current Context the VDR used, and projects the same certified figures into a **view per reader**: the founder, each investor of record, each fund's LP roll-up, and an observer. Nobody retypes a figure, and a figure that changed is printed as a change, never edited.

Workspace memory after the seal: *Ferrow Systems Inc. (SYNTHETIC), 2026-Q3, quarterly, sealed v1, 17 of 17 required, 4 contradictions kept with their deltas, 20 of 20 canvas values equal their certificates, 3 holders, 3 asks (one carried from Q2).*

Every figure here is **SYNTHETIC**: a fictional company (Ferrow Systems Inc.) and three fictional holders (Larkspur Seed Fund I, Cobalt Ridge Ventures II, Harbor Angels 2026). No xAI call was made; Mode 3 is a labelled replay fixture.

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
| Probes | [schemas/probes.catalog.json](schemas/probes.catalog.json), [probe-routing.json](schemas/probe-routing.json) | 41 hidden checks, one route each |
| Guide | [schemas/guide.catalog.json](schemas/guide.catalog.json) | 28 cards: oneLine, why, answerShape, example, rules, pitfalls, whoMoves, doneWhen |
| Graph grammar | [schemas/graph.schema.json](schemas/graph.schema.json), [entities.csv](schemas/entities.csv) | 14 kinds, properties, collapse keys, verbs, ends, bans |
| Product schemas | update-intake, update-packet, update-stop, update-view, investor-question, ask, narrative-draft, lp-rollup, kpi-catalog | 9, JSON Schema 2020-12; 101 instances validate (with the pack certificate), openapi checked |
| Runtime | `crate/` (lib + bin `bin-concept-update`, Mode 1), `kpi/` (Mode 2 crate) | 9 library modules; 178 workspace tests |

## Run

```sh
export PATH="$HOME/.cargo/bin:$PATH"
env -u XAI_API_KEY concepts/bin-concept-update/build.sh                 # inputs, ERD drift check, derive, build, smoke, S0, frames
env -u XAI_API_KEY concepts/bin-concept-update/build.sh --baseline <APPENDIX>   # + Mode 4 against a read-only baseline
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
| Mode 4 | `build.sh --baseline …` | READY, 16 of 16 |

Trust is Saved, Draft, Needs evidence, or Absence. Coverage is proposal, no-finding, limitation, truncation, or failure, and never paints Saved. The cut-off is the clock. The ledger export is the figure of record; a sealed figure is never edited, only superseded by a new version that prints the restatement. A picture that says 17 of 17 required while a canvas value differs from its certificate is wrong; the cross-check exists so it cannot.
