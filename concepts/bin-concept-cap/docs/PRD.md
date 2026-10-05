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

The Cap certificate packet: summary, ledger rows with evidence, FD table (computed), unconverted instruments with terms, preference stack (D1: stack only, payouts stay in app #32 Waterfall), pool identity, grant/409A/approval findings, contradictions, and an optional labelled scenario. Every page footer: "Reconciliation of company records against documents locked by the owner on <date>. Not legal, tax or valuation advice. Not the company's stock ledger."

## Shared with VDR

Cap reconciles the VDR deal artifact's printed holder FD % within 0.05 pp (D5; Larkspur 0.0041, Cobalt 0.0082, Harbor 0.0344 pp on the fixture) and supersedes Update's carried values with dated ones (SUPERSEDES, never silent: ban RESTATE_SILENT).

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

The 8 qids above; `slots.catalog.csv` is still a scaffold stub.

## Property dictionary

Per-kind properties are in `docs/schemas/graph.schema.json` `nodeProperties` / `edgeProperties`, each with its MAPPING row in `docs/pcvc/MAPPING.json`.
