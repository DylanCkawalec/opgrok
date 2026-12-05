# Cap certificate packet — plan and PRD

Source: `plans/research/cap/` (accepted brief, 2026-10-04 PT). Fixture Ferrow Systems Inc. is **SYNTHETIC**. Decisions D1–D8 are in `plans/research/cap/DECISIONS.md`.

## Problem

A cap table is retyped by every reader: the founder's spreadsheet, the deck, the VDR deal artifact, the fund's SOI. Each copy can drift from the signed documents, and "fully diluted" changes with its denominator. Pulley is shutting down (https://techcrunch.com/2026/09/16/pulley-a-carta-rival-is-shutting-down/), so founders are migrating cap tables now, and exports can drop history or terms (RISKS.md §2 item 9).

## Solution

A sealed **Cap certificate packet** per as-of date: every holder row is locked to a signed document or a typed Absence; fully diluted is computed by `cap.fd.compute` only (ban `TYPE_FD`) and printed with `fdBasis` and `asOf`; SAFEs and notes are listed unconverted with their terms and convert only inside an owner-locked scenario (ban `CONVERT_SILENT`). Contradictions are shown, never averaged (ban `AVERAGE`).

## Who

Founder (owner), investor of record (reader), fund analyst (reader), LP (through the fund's Update `lp_report`), company counsel (evidence steward). See README.md North star N1–N7.

## Entity matrix

16 node kinds (`docs/schemas/entities.csv`, `graph.schema.json`): company, holder, security_class, holding, instrument, round, pool, grant, approval, valuation (the brief's `valuation_409a`; MAPPING kinds take no digits), scenario, evidence, statement, packet, question, gap.

## Relations

17 verbs (`docs/schemas/relations.catalog.csv`): HOLDS, OF_CLASS, ISSUED_IN, GRANTED_FROM, GRANTED_TO, APPROVED_BY, PRICED_UNDER, RANKS_ABOVE, CONVERTS_INTO (scenario only), MODELED_IN, SOURCED_FROM, RECONCILES, CONTRADICTS, BLOCKED_BY, SUPERSEDES, CONTAINS, ANSWERS.
7 forbidden (`docs/schemas/bans.json`): AVERAGE, WRITE_PUBLIC, RESTATE_SILENT, ESTIMATE (carried from Update), CONVERT_SILENT, TYPE_FD, VALUE_OPINION (new for Cap).

## Questions

8 questions, 4 visible (`docs/schemas/questions.catalog.json`, schema v1.1, route `POST /api/cap/rooms/:id/answer`):

| # | qid | Who | Visible | Absence code |
|---|---|---|---|---|
| q1 | cap.q.issuer | system | hidden | issuer_unresolved |
| q2 | cap.q.ledger_lock | user | visible | ledger_unpinned |
| q3 | cap.q.instrument_terms | connector | hidden | terms_extract_missing |
| q4 | cap.q.pool | system | hidden | pool_plan_missing |
| q5 | cap.q.valuation_409a | connector | hidden | valuation_409a_absent |
| q6 | cap.q.board_approval | user | visible (per uncovered grant) | board_approval_absent |
| q7 | cap.q.contradiction_ack | user | visible (per legal-record contradiction) | contradiction_open |
| q8 | cap.q.conversion_scenario | user | visible, offered, never required | no_scenario_locked |

Target on Ferrow: at most 5 prompts (S1).

## PCVC in the loop

None in v1. Every MAPPING row feeds none; person holders, grants, approvals and scenarios are private-only; `pcvcSavedWrites` 0. Three Entity Intelligence definitions are missing and are proposed to tracn-api as deltas Δ1–Δ3 (PIPE-FIT.md §8, decision D6); Δ4 and Δ5 were withdrawn on review because organization.036 and organization.009 cover them.

## Readiness

Inherits DoD G1–G8: APPENDIX parity READY; MAPPING 100%; room-kernel `verifyPackZip` passes; PCVC schema; PIPE-FIT filled; Reuse table; naming; PCVC impact declared. Current status: PASS-LOG.md.

## Sealed artifact

The Cap certificate packet leads with the investor-read scope: **ownership per holding** (fully diluted, computed, dated) and the **preference stack** (rank, class, amount, from extracts only), as the first two sections of letter.pdf and of `packet-schema.json`. Then: summary, ledger rows with evidence, FD table (computed), unconverted instruments with terms, preference stack (D1: stack only, payouts stay in app #32 Waterfall), pool identity, grant/409A/approval findings, contradictions, and an optional labelled scenario. Every page footer: "Reconciliation of company records against documents locked by the owner on <date>. Not legal, tax or valuation advice. Not the company's stock ledger."

## Shared with VDR

Cap reconciles the VDR deal artifact's printed holder FD % within 0.05 pp (D5; Larkspur 0.0041, Cobalt 0.0082, Harbor 0.0344 pp on the fixture) and supersedes Update's carried values with dated ones (SUPERSEDES, never silent: ban RESTATE_SILENT).

## Success measures

Measured = on the SYNTHETIC Ferrow fixture, by `build.sh`, the crate tests (`cargo test --release -p opgrok-concept-cap`, 41 tests) and the S0 suite. Target = not measured yet (needs a real founder, a real fund or a served room).

| # | Reader | Measure | Status | Result |
|---|---|---|---|---|
| S1 | Founder | Visible prompts answered | Measured | 5 at most: ledger lock ×1, contradiction ack ×2 (P1 ledger, P2 strike; `docs/out/circuits/ferrow-q3.as-uploaded.json`), board approval ×1 (g.5), optional scenario ×1. 4 of 8 question types never prompt |
| S2 | Founder | Holder rows with evidence or a typed Absence | Measured | 100%: every `holding` node has SOURCED_FROM or is a gap (`n.gap.seed1-pref` Needs evidence, `n.gap.g5-approval` Absence) |
| S3 | Counsel | Terms certified only against an owner-locked extract | Measured | 100%; the missing Seed-1 preference page prints Needs evidence (P5) |
| S4 | Founder | Planted errors caught | Measured | 6 of 6 (P1–P6) + control C1 passes |
| S5, S6 | Founder, investor | Typed FD figures; silent conversions | Measured | 0 and 0 (`TYPE_FD`, `CONVERT_SILENT`, `m2.ban.scan` in S0) |
| S7 | Investor | Investor row recomputes from the pinned ledger | Measured | 100% `dataset_equals` (pack `verify-pack`, tamper fails) |
| S8 | Investor, fund | PDF numerals that trace to a computed or extracted value | Measured | 100% (`m2.numerals.scan`, S0 10/10) |
| S9 | Founder | Upload to sealed packet (founder think time excluded) | Measured on the box; Target with a founder | 56 s for the whole `build.sh` rebuild from the fixture to the sealed, verified pack, including 6 browser frames (2026-10-04 19:15 PT) |
| S10 | Fund, TRACN | VDR holder FD % within 0.05 pp | Measured | 3 of 3 (0.0041, 0.0082, 0.0344 pp) |
| S11 | TRACN | Downstream apps reading Cap values without retyping | Target | 4 handoffs declared (Update, Mark, Board, VDR); none served |
| S12 | LP | Look-through = fund share × certified FD % | Target | No LP report is built from Cap yet |
| S13 | TRACN | Private-memory rows written to Neo4j | Measured | 0 (`pcvcSavedWrites` 0, every MAPPING row feeds none) |

## Investor questions

| Question | Answer | Status |
|---|---|---|
| Why now? | Pulley is shutting down (TechCrunch, 2026-09-16) with a Carta migration partnership, and its customers must move their records before 2026-12-08. Migrating does not validate the cap table: rows still do not tie to signed documents or board approvals, and that gap is Cap's pitch (LINEUP-CONTEXT.md). Every migration is a moment when a cap table is re-exported and can silently lose history or terms (RISKS.md §2 item 9). | sourced |
| Why this wedge? | The one artifact every reader consumes is the cap table of record (auditors, investors, fund admin; INCUMBENT.md §3). Reconciling the export against the signed documents is a separate, manual step at the incumbents (KoreInside, NASPP). Cap does only that step and is useful whichever vendor the founder lands on. | sourced (incumbent gap), argued (fit) |
| Who pays, how much? | Hypothesis: the company pays per sealed packet or per as-of date, and a fund pays for portfolio-wide certified ownership (N4). Carta prices per stakeholder with an annual minimum (carta.com/pricing). Cap's price is **not set**: no pricing research exists for this concept. | unproven |
| What is defensible? | The compounding, sealed history per company: each packet supersedes the last by hash (SUPERSEDES, never silent), and Update, Mark, Board and VDR read the same certified number. Cap's ownership and preference stack are the inputs of Mark (9; the 2025 IPEV guidelines need the stack for non-pari-passu structures), Waterfall (32, wave 1) and Syndicate (25). The mechanisms (sums, the FD identity, conversion math) can be copied; the history and the cross-app reuse cannot be copied quickly. | argued, not measured |
| Why is this not a Carta feature? | Carta and Pulley are the system of record and SEC-registered transfer agents; certifying their own export against documents they also hold is checking their own work, and it does not help a founder moving between them. Incumbents now ship human sign-off and change logs, so Cap does not compete on that; it competes on a packet verifiable outside the vendor, typed Absence and cross-app reconciliation. Cap reads any export and never writes the legal record (RISKS.md §1). | argued, not measured |
| First aha, how fast? | At the first build: the 8,050,000 vs 8,060,000 common-share contradiction with the exercise notice that disagrees, and Cobalt at 16.99% instead of the sheet's 19.76%. On the box the whole rebuild takes under 2 minutes (S9); time-to-aha with a real founder is a Target. | measured on fixture; Target live |
| What has to be true, and what is unproven? | (1) Founders will upload the signed documents, not only the export (unproven). (2) Investors and funds accept a certificate in place of their own retyping (unproven; S11, S12 are Targets). (3) Pulley's export format can be read (open research, D8). (4) The gateway registers `cap` with its 7 bans (IMPLEMENTATION R3, R4) and room-kernel gains Idempotency-Key replay and 428 (IMPLEMENTATION G1). (5) tracn-api decides the deltas Δ1–Δ3 (PIPE-FIT §8). | listed with status |

## Theorems and their tests

Contract axioms A1–A5 (question callback contract) are checked by `opgrok-m2 question-conform` and by `modes/schemas/tools/validate_question_callback.py` with its negative set. The product theorems below are Cap's own; each is a Mode 2 circuit in `crate/src/circuits/` with tests in the same file, and `crate/tests/ferrow.rs` runs the whole fixture (as uploaded, then after q7).

| # | Theorem | Plant / control | Tests |
|---|---|---|---|
| T1 | Ledger rows sum to the ledger total, and each row matches its signed document | P1 | `ledger::p1_planted_exercise_typo_is_a_contradiction`, `ledger::control_superseded_row_passes` |
| T2 | FD = issued + options outstanding + unissued pool, computed only, and blocked while the ledger is unreconciled | control (17,655,555) | `fd::control_fd_is_17_655_555_with_exact_percentages`, `fd::p1_blocks_fd_until_the_ledger_reconciles` |
| T3 | Pool identity: reserved = outstanding + exercised + available, and no exercise exceeds vested | control | `pool::control_ferrow_pool_identity_holds`, `pool::mutated_stated_available_breaks_identity`, `pool::mutated_exercise_beyond_vested_fails` |
| T4 | A grant's strike is not below the 409A FMV in effect at grant | P2 | `valuation::p2_g4_strike_below_fmv_is_the_only_contradiction`, `valuation::control_strike_at_fmv_passes` |
| T5 | A 409A in effect is younger than 12 months and predates no material event (flag, not opinion) | P3 | `valuation::p3_g3_reliance_flag_only`, `valuation::stale_by_age_flags_and_a_fresh_409a_clears_p3` |
| T6 | Every grant has a board consent or a typed Absence | P4 | `approval::p4_g5_has_no_consent`, `approval::control_attached_consent_passes_and_a_wrong_consent_does_not` |
| T7 | The preference stack comes only from extracts; a missing page is Needs evidence | P5 | `pref::p5_seed1_row_needs_evidence_and_total_matches`, `pref::control_uploaded_page_clears_p5` |
| T8 | No conversion outside a locked scenario; a sheet that silently converts is a contradiction | P6 | `statement::p6_sheet_silently_converts_the_bridge_safe`, `statement::control_a_sheet_that_matches_passes`, `convert::unlocked_scenario_refuses_convert_silent`, `convert::locked_series_a_scenario_matches_the_brief`, `convert::control_seed_close_conversion_matches_floor_rule`, `convert::mutated_recorded_conversion_is_a_contradiction`, `convert::note_interest_q3_is_77_days_3164_38`, `convert::note_without_day_count_blocks`, `civil::day_counts` |
| T9 | Issued (and, in a scenario, converted) shares never exceed authorized per class | control | the 5 `authorized::*` tests |
| T10 | Cap reconciles the VDR's printed FD % within 0.05 pp | C1 | `vdr::c1_control_passes_with_the_brief_deltas`, `vdr::mutated_printed_value_is_a_contradiction`, `vdr::open_ledger_blocks_the_control` |
| T11 | Every PDF numeral traces to a computed or extracted value; no banned verb is printed | S8, S6 | `m2.numerals.scan`, `m2.ban.scan` (S0 suite, `docs/out/mode2/SUITE.json`) |
| T12 | The pack is deterministic and tamper-evident | — | `ferrow::deterministic_json`, `derive::derived_table_is_deterministic_and_keyed`, `pdf::deterministic_paged_and_readable`, `bin-concept-cap verify-pack` (tamper fails) |

## Server-side TypeScript port

The logic is pure functions over the fixture: no I/O, no clock (the as-of date is an input), exact rationals (`crate/src/q.rs`: a normalized `i128` numerator/denominator, no floats; display rounding only at print, half up on the magnitude). A TypeScript port uses `bigint` numerator/denominator pairs with the same floor rule for share counts and the same print rounding. Its acceptance tests are the files the Rust build already produces: `inputs/fixtures/cap-ferrow-q3.json` (inputs and `expected`, every value as an exact fraction string), `docs/out/circuits/ferrow-q3.as-uploaded.json` and `ferrow-q3.after-q7.json` (every circuit verdict and finding code), and `inputs/fixtures/questions.tokens.json` (question tokens at ccv 1). A port passes when it reproduces those files byte for byte in canonical JSON.

## Drive layout to push

`bin-concept-cap/` on Drive mirrors this concept folder through `tools/drive_sync_plan.py` (plan → upload → record → verify; CHECKSUMS last).

## Refuses

- Typing an FD %.
- Converting a SAFE or note outside a locked scenario.
- Calling a cap table "valid", "compliant", "clean" or "the official stock ledger".
- Giving a 409A or tax opinion.
- Writing private memory to Neo4j.
- Identifying a holder by name.

## Documentary state machine

Question trust states: Draft → Saved on owner lock; Draft → Needs evidence when there is no source; Saved → Saved on supersede. Seal blockers: a required question not Saved and not a typed Absence; a generated value without owner confirmation.

## What this drive must contain before build

The owner-locked ledger export, charter extract, SAFE and note extracts, equity plan and grant documents, 409A reports and board consents (all sha256-pinned), plus the founder's spreadsheet as a `statement`. On the SYNTHETIC fixture these are modelled in `inputs/fixtures/cap-ferrow-q3.json`.

## Question inventory (seed for slots.catalog.csv)

The 8 qids above; `docs/schemas/slots.catalog.csv` holds the 12 slots they fill (`inputs/make_catalogs.py`).

## Property dictionary

Per-kind properties are in `docs/schemas/graph.schema.json` `nodeProperties` / `edgeProperties`, each with its MAPPING row in `docs/pcvc/MAPPING.json`.
