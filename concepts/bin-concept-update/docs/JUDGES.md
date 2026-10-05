---
doc_id: UPD-207
title: "JUDGES: Update (app 7)"
status: canonical
authority: the four-judge panel record for bin-concept-update (skill context-tool-judge-panel); the concept counts as done only when the last run passes all four
layer: evidence
tags: [judges, thesis, investor, focus, logic, question-callback, review]
summary: "Two dated runs of the thesis, investor, focus-and-clarity and logic-and-contract judges, with every finding, its fix (commit) or justification, and a score against the best APPENDIX baseline app."
references: [UPD-000, UPD-102, UPD-205, UPD-204, UPD-521, UPD-527]
---

# JUDGES: Update

The four-judge panel for `concepts/bin-concept-update` (plan 04 §4, skill `context-tool-judge-panel`).
Each judge reads only this concept's docs and outputs (`docs/`, `docs/out/`, `inputs/`), never the
builder's notes, and gives findings, not just a score. Each judge was written as a separate pass over
those files, without the other judges' findings in view. The concept passes only when all four pass.
Failing judges are re-run after the fixes, and each run has its own dated block.

Baseline for scores: the best APPENDIX app on that dimension (1 to 5), read from
`/workspace/bot/APPENDIX-baseline/APPENDIX` (read-only). The VDR room is the only baseline with a
running app (release 0.1.0); the five room apps (correction, desk, dispute, preprint, prior) are
specifications.

## Run 1: 2026-10-04 18:40 PT, commit 7509592 (build f898470, Drive verified 18:32:53 PT)

| Judge | Verdict | Score vs best baseline | Open findings |
|---|---|---|---|
| Thesis | pass | 4 / 5 vs 4 / 5 (vdr) | 1 |
| Investor | fail | 2 / 5 vs 2 / 5 (vdr) | 4 |
| Focus and clarity | fail | 3 / 5 vs 4 / 5 (desk) | 2 |
| Logic and contract | fail | 2 / 5 vs 4 / 5 (vdr) | 5 |

Run 1 findings, in short. Thesis: the incumbent is named only in `design/Visible-and-Dealum-to-TRACN.md`,
not on the README's first screen. Investor: there is no answer to "why now", "who pays and how much",
"what is defensible" or "why is this not an incumbent feature". Focus: the README's first screen uses VDR,
Current Context and certificate without saying what they are; PRD §Questions presents all 28 questions as
"the face" without saying which ones the founder is actually asked. Logic: there is no
`docs/schemas/questions.catalog.json`. `guide.catalog.json` and `probes.catalog.json` give 7 errors each
under question-callback v1 and v1.1 (`modes/schemas/VALIDATION-v1.1.md`). IMPLEMENTATION R-UPD-1 says a
replayed key with another body is 422, where the contract says 409 `token_replayed`. Idempotency-Key and 428
have no Reuse row, so it is unclear whether they come from room-kernel. The G6 wording read "29 plus
`/health` and `/mcp`" in three docs. Each finding is carried into Run 2 with its fix.

## Run 2: 2026-10-04 18:45 PT, commits e7c6fee, 51a1724, a1ea136 (one rebuild after them)

| Judge | Verdict | Score vs best baseline | Open findings |
|---|---|---|---|
| Thesis | pass | 4 / 5 vs 4 / 5 (vdr) | 0 |
| Investor | pass | 3 / 5 vs 2 / 5 (vdr) | 0 blocking (2 unproven items stated as unproven) |
| Focus and clarity | pass | 4 / 5 vs 4 / 5 (desk) | 0 |
| Logic and contract | pass | 4 / 5 vs 4 / 5 (vdr) | 0 blocking (1 non-blocking: no server enforces the contract yet) |

### 1. Thesis judge
Asks: is the problem real and painful, is the incumbent named correctly, does the deliverable beat the
incumbent's (specifically how), and is "What success looks like" concrete and tied to real behaviors?

Reading: README §first screen, §What success looks like, §The aha; PRD §User problem worth validating, §What
success looks like, §Success measures; `design/Visible-and-Dealum-to-TRACN.md` §Synopsis.

- **Problem.** Real and specific: the KPI table in an update email cannot be checked, restatements are silent,
  and each fund retypes the figures into its LP report, "and the error travels three times" (PRD). The worked
  Q3 story shows each failure on one fixture: a typed 18.0-month runway against 15.8 from the bank statement,
  June cash printed before a deposit cleared, VDR ARR that counted signed-not-live contracts.
- **Beats the incumbent.** Specifically: every FACTS line names a certified certificate (8 of 8), the canvas
  cannot drift from its certificate (20 of 20, `smoke drift` stops on a $1,000 edit), contradictions print
  with both figures and the delta before sealing (4 of 4), and the LP row fills from the same nodes (9 Saved,
  3 typed Absences, 0 typed by hand).
- **Success.** Concrete and honest: each end state names its behavior and its measure, and PRD §Success
  measures separates Measured (on fixtures) from Target (S8 timing, S13, S15).

| # | Finding | Where | Fix or justification | Status |
|---|---|---|---|---|
| T1 | The incumbent (hand-typed email, investor-update tools such as Visible, fund portfolio tools such as Dealum) is named only in a design memo, not where a newcomer starts | README first screen | README now names the incumbent in its second paragraph and links the memo | fixed (a1ea136) |
| T2 | All success numbers come from one synthetic company | README §What success looks like | Justified: the README and PRD say so on every row ("on the synthetic fixtures", S13 Target "one company in the fixtures"); no claim of adoption is made | justified |

### 2. Investor judge
Asks: why now, why this wedge, who pays and how much, what is defensible, why this isn't just an incumbent
feature, how fast the first customer's aha arrives, and what is still unproven.

| # | Question | Answered where (doc and section) | Finding | Fix or justification | Status |
|---|---|---|---|---|---|
| I1 | Why now? | PRD §Investor questions | Run 1: not answered. Now: the VDR room already seals the close (S6, 13 of 17 prefilled), plus a dated outside change (ILPA Reporting Template and Performance Template, released January 2025, Reporting Template expected from Q1 2026; source linked) with its limits stated (fund-level, voluntary, not portfolio KPIs) | Added with source | fixed (a1ea136) |
| I2 | Why this wedge? | PRD §Investor questions; README §The aha | The post-close reconciliation against the VDR figures is the wedge; the story shows it | Added the explicit row | fixed (a1ea136) |
| I3 | Who pays, how much? | PRD §Investor questions | Run 1: not answered. Now: the payer is a stated hypothesis (the company, plus a fund for the LP side) and the price is explicitly not set, because no pricing research exists for this concept | Justified: stating a price without research would invent a fact. It is listed as unproven, which is the honest answer an investor can act on | justified |
| I4 | What is defensible? | PRD §Investor questions | The compounding sealed history per company (S14), not the mechanisms, which can be copied | Added; marked "argued, not measured" | fixed (a1ea136) |
| I5 | Why not an incumbent feature? | PRD §Investor questions | An email tool can add a source column but lacks the sealed VDR artifact and prior packet by hash | Added; marked "argued, not measured" | fixed (a1ea136) |
| I6 | First aha, how fast? | PRD §Investor questions; README §The aha | The aha is at the first Build (4 contradictions printed with deltas). Minutes are not measured; S8 is a proxy | Justified: time-to-aha is a Target tied to Acceptance gate 1 (a timed session with a real founder) | justified |
| I7 | What must be true, what is unproven? | PRD §Investor questions; §The road to success | Four conditions listed, each with its status (founder preference, investor use of certificates, live feeds, identity) | Added | fixed (a1ea136) |

Score note: 3 / 5 because pricing and adoption are unproven; no APPENDIX baseline answers these questions
for its own product (the VDR room asks "why now" of the founder's deck, `vdr/docs/10-vdr-tab/contracts/probes.catalog.json`, not of itself), so the baseline scores 2 / 5.

### 3. Focus and clarity judge
Asks: any over-generalization, listy sprawl or unexplained jargon; anything shown to the user that should be
hidden logic; can a newcomer tell what the app does from the README's first screen?

| # | Finding | Where | Fix or justification | Status |
|---|---|---|---|---|
| F1 | VDR, Current Context and certificate are used on the first screen without a definition | README lines 14–20 | README now has a one-paragraph "In plain words" definition of all three | fixed (a1ea136) |
| F2 | PRD §Questions presents 28 questions as "the face" without saying which the founder is asked; a reader could expect 28 prompts | PRD §Questions; README | The question catalog sets who answers each question from the probe routes: 5 are user-visible (cut-off, acknowledgements, three asks), 23 are answered by memory, certificates, circuits or the helper and shown as results to confirm or enrich. Stated in README and PRD | fixed (e7c6fee, a1ea136) |
| F3 | The ledger lock is an owner-only write but not a user-visible question | `questions.catalog.json` `update.q.28_sources_register`; PRD §Questions | Justified: its probes route to a Mode 1 certificate first (the hash check), so axiom 5 keeps it hidden; the founder makes the lock as part of dropping the export (golden path step 2), and the lock arrives with `owner-lock` precedence. PRD says this in one sentence | justified |
| F4 | README §Navigate to has 21 rows | README | Justified: it is a lookup table placed after the story and the golden path, not on the first screen | justified |
| F5 | Hidden logic shown to the user | PRD §Questions (41 probes), `schemas/probes.catalog.json` | None found on the user's side: probes are documented for builders and never shown as prompts (`guide.catalog.json` cards carry help text only, now with their own schema saying so) | no finding |

A newcomer reading the first screen now learns: what question the app answers (line 14), what it produces
(one sealed packet and a view per reader), who the incumbent is, what the three terms mean, and that the
founder is asked only 5 things.

### 4. Logic and contract judge
Asks: does every question in `docs/schemas/questions.catalog.json` pass
`modes/schemas/question-callback.schema.json` and `m2.question.conform` (no orphan or unreachable question);
does every axiom lead to a theorem tied to a test; does the logic port to server-side TypeScript with the
fixtures as acceptance tests; are certified, generated and user-claimed values always distinguishable?

| Check | Result | Evidence (command and output digest) |
|---|---|---|
| Catalog validates against the schema | pass | `.venv/bin/python modes/schemas/tools/validate_question_callback.py --report concepts/bin-concept-update/docs/schemas/questions.catalog.json` → `PASS …questions.catalog.json: 0 error(s)`, regression set as expected, `RESULT: PASS` (schema sha256 `2cf1ba84…`, v1.1) |
| m2.question.conform (axioms 1-5, routes, entities) | pass (stand-in) | No `m2.question.conform` circuit exists in the repo yet. Update's stdlib stand-in `python3 inputs/check_questions.py` → `28 questions, 5 user-visible, 17 deliverable fields; A1 A2 A3 A4 A5 R E S: PASS; 7/7 negative cases caught`; run by `build.sh` on every build |
| Every theorem has a test | pass | Contract axioms A1–A5 → `check_questions.py` checks plus 7 negative mutations (orphan, parent without spawn, generated reaching Saved, edited context, visible computed KPI, unknown operationId, unknown entity). Product invariants MASTER 4.1–4.12 each name what holds them (smoke paths, `crosscheck`, `views::is_subset`, `m2.*` circuits, c74–c83) and MASTER §5 maps each joint to its test |
| Fixtures usable as TypeScript acceptance tests | pass | `inputs/fixtures/questions.tokens.json`: per question the context values read from `inputs/erd.graph.json` (sha256 pinned), ctx16, nonce8 and the full token at ccv 1; canonical JSON is sorted keys, no whitespace, UTF-8, so a TypeScript port recomputes the same bytes. The 8 smoke paths and 143 schema instances are the room-level acceptance set |
| Trust story (certified, generated, claim) holds | pass | Each question has a `source_class`: 17 deterministic (certificates or circuits), 4 existing-memory, 5 first-party-core (owner), 2 generated (prose). Generated questions can only go Draft → Needs evidence (`evidence refuted`) and are never user-visible; `pcvcSavedWrites` 0; numerals.scan drops any sentence whose figure is not a cited Saved node |

| # | Finding | Where | Fix or justification | Status |
|---|---|---|---|---|
| L1 | No question catalog in the question-callback format; questions were never written under the contract | `docs/schemas/` | `inputs/make_questions.py` generates `questions.catalog.json` (28 questions, spec v1.1, routes that exist in `openapi.yaml`), 12 answer schemas (`schemas/answers/`, a value or a typed Absence) and the token fixture, all from `slots.catalog.csv`, `probe-routing.json` and `guide.catalog.json`; `build.sh` runs it | fixed (e7c6fee, 51a1724) |
| L2 | `guide.catalog.json` and `probes.catalog.json` give 7 errors each under v1 and v1.1 | `modes/schemas/VALIDATION-v1.1.md` | Justified as non-question catalogs, each with a schema of its own: the guide is help text per slot (new `schemas/guide-catalog.schema.json`, 1 instance, 0 errors); the probes are hidden checks (`schemas/question.schema.json`, `supergrok-tracn.question.v1`, 41 of 41, 0 errors). Both are now validated in `validate_schemas.py` (143 instances, 0 errors). The questions live in `questions.catalog.json` | justified (51a1724) |
| L3 | IMPLEMENTATION R-UPD-1 said a replayed key with another body is 422; the contract says 409 `token_replayed`; `openapi.yaml` said the same and set `minLength 16` instead of the contract's pattern | `IMPLEMENTATION.md` R-UPD-1, `openapi.yaml` `IdempotencyKey` | Both now say 200 stored / 409 `token_replayed` / 428 missing, with the pattern `^[A-Za-z0-9._~-]{8,128}$`; `update.ask_update` gains its 428 | fixed (51a1724) |
| L4 | Idempotency-Key and 428 had no Reuse row, which left open whether they came from room-kernel | IMPLEMENTATION §Reuse | New row G1: **proposed gap, not reused**; room-kernel at 3863cca has neither and enforces only `expectedCcv` → 409 (`app.ts:305`, `:412`, `:623`); draft issue text given | fixed (51a1724) |
| L5 | G6 wording "29 plus `/health` and `/mcp`" | IMPLEMENTATION §Interface, PIPE-FIT §8 item 6, PASS-LOG row 26 | All three now read "29 routes in total, including `/health` and `/mcp`" | fixed (51a1724) |
| L6 | Routes for system-answered questions first pointed at pure producers (`update.derive`, `update.route`, `update.helper`), which take no Idempotency-Key or ccv | `questions.catalog.json` | They now point at the write that records the answer, `update.intake_block` (Idempotency-Key, If-Match, 409/422/428); the producers stay pure | fixed (e7c6fee) |
| L7 | Nothing enforces the contract at runtime: Update has no server, and room-kernel lacks Idempotency-Key and 428 | IMPLEMENTATION RU-1, G1 | Justified: the catalog and fixtures are the acceptance tests the server must pass when RU-1 lands; the gap is a drafted issue, not a claim | open (non-blocking) |

Score note: 4 / 5. The contract is complete and machine-checked with negative cases. It is not served: the
VDR baseline runs its idempotency rule in a real app (`vdr/docs/10-vdr-tab/TRACN-IMPLEMENTATION.md`, intake
row with `tests/intake.test.ts`), so it also scores 4 / 5, for the opposite reason.

## Verdict
All four pass: yes. Run 2 passes Thesis, Investor, Focus and clarity, and Logic and contract. The open items
are stated as unproven (price, adoption, time-to-aha) or as non-blocking production gaps (L7), each with
where it is tracked.
