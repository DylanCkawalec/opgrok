---
doc_id: DESK-207
title: "JUDGES — Desk Note (bin-concept-desk)"
status: proposal
authority: skill context-tool-judge-panel; template concepts/bin-concept-template/docs/JUDGES.md.tmpl
layer: review
tags: [judges, thesis, investor, focus, logic]
summary: "Four-judge panel for the Desk Note parity rebuild: Run 1 (Thesis, Investor, Focus fail; Logic pass with findings), fixes, Run 2 (all four pass)."
references: [DESK-205, DESK-208]
---

# JUDGES: desk

The four-judge panel for `bin-concept-desk` (plan 04 §4, skill `context-tool-judge-panel`). Each judge read only this concept's docs and outputs (README, PRD, APP-MATRIX, PIPE-FIT, IMPLEMENTATION, `schemas/`, `out/`), not the builder's notes, and gave findings, not only a score. The concept passes only when all four pass. Failing judges were re-run after the fixes; each run has its own block.

Baseline for scores: the best APPENDIX app on that dimension (1 to 5), read from `/workspace/bot/APPENDIX-baseline/APPENDIX` (read-only). Desk is a parity rebuild of registry app 3, so `APPENDIX/desk` is also its own floor.

Panel note: the four judges were run in sequence by the executor agent acting as reviewer (no separate reviewer process was available on the box); each judge pass used only the files listed above.

## Run 1: 2026-10-04 19:13 PT, commit 73920651

| Judge | Verdict | Score vs best baseline | Open findings |
|---|---|---|---|
| Thesis | fail | 2 / 5 vs 4 / 5 (vdr) | 2 |
| Investor | fail | 1 / 5 vs 2 / 5 (vdr) | 4 |
| Focus and clarity | fail | 2 / 5 vs 4 / 5 (desk) | 3 |
| Logic and contract | pass | 4 / 5 vs 4 / 5 (vdr) | 2 (non-blocking) |

### 1. Thesis judge
| # | Finding | Where | Fix or justification | Status |
|---|---|---|---|---|
| T1 | The incumbent is not named anywhere in README or PRD; the registry names Bipsync and SS&C Tamale RMS as the planner's assignment. | PRD.md, README.md | Run 2: PRD §Incumbent and deliverable names both, says the assignment is the planner's and the feature set is unverified. | fixed (c207328f) |
| T2 | No "what success looks like": the PRD problem is an engineering statement; nothing ties the deliverable to observable behavior. | PRD.md §Problem | Run 2: PRD §What success looks like lists five fixture behaviors, each with its certificate or check (desk.c1, c3, c9, c10, c11, I4). | fixed (c207328f) |

### 2. Investor judge
| # | Question | Answered where (doc and section) | Finding | Fix or justification | Status |
|---|---|---|---|---|---|
| I1 | Why now? | nowhere | missing | PRD §Investor questions: the sealed-pack format, stated as an argument, not market data | fixed (c207328f) |
| I2 | Why this wedge? | APP-MATRIX golden path (implicit) | not stated as a wedge | PRD §Investor questions: the price row rule | fixed (c207328f) |
| I3 | Who pays, how much? | nowhere | missing | PRD: buy-side research teams; no price stated; marked unproven | fixed (c207328f) |
| I4 | What is defensible? | nowhere | missing | PRD: certificates + `submits_to` reuse (Comps, Thesis), marked partly proven | fixed (c207328f) |
| I5 | Why not an incumbent feature? | nowhere | missing | PRD §Incumbent and deliverable: three specific differences (numeral refused, contradiction kept, pack verifies outside the vendor) | fixed (c207328f) |
| I6 | First aha, how fast? | nowhere | missing | PRD: the first compile that refuses an unlocked numeral; fixture only | fixed (c207328f) |
| I7 | What must be true, what is unproven? | nowhere | missing | PRD: two assumptions, both stated as untested with users | fixed (c207328f) |

### 3. Focus and clarity judge
| # | Finding | Where | Fix or justification | Status |
|---|---|---|---|---|
| F1 | The README's first screen is harness identity and "binary concept" mechanics; a newcomer cannot tell what the app does for an analyst. | README.md top | Run 2: two plain paragraphs first ("What it does", "What the analyst sees"), identity table after. | fixed (c207328f) |
| F2 | Jargon without explanation: Mode 1, Mode 2, ERD, PCVC, Absence. | README.md, PRD.md | Run 2: one-line definitions under the opening paragraphs. | fixed (c207328f) |
| F3 | The docs never say when the analyst is asked. The catalog has 0 callback questions, which reads as "the analyst is never asked". | README.md, PRD.md | Run 2: README "What the analyst sees" and PRD §Who answers explain the order (core memory, circuits, lookup, then the analyst's note) and why the contract marks no slot owner-only. | fixed (c207328f) |

### 4. Logic and contract judge
| Check | Result | Evidence (command and output digest) |
|---|---|---|
| Catalog validates against the schema | pass | `.venv/bin/python modes/schemas/tools/validate_question_callback.py concepts/bin-concept-desk/docs/schemas/questions.catalog.json` → PASS, 0 errors |
| m2.question.conform (axioms 1-5, routes, entities) | pass | `target/debug/opgrok-m2 question-conform --concept concepts/bin-concept-desk` → PASS: 24 questions, 0 user-visible, 6 deliverable fields; ID, A1–A5, R, E, S PASS |
| Every theorem has a test | pass | 12 intake claims → 12 claim certificates (`out/INDEX.json`): 9 certified, 2 refuted (c3 on purpose; c12 inherited), 1 inconclusive (c5); refusal fixtures `inputs/fixtures/{after-cutoff,average-edge,bare-numeral}.graph.json` |
| Fixtures usable as TypeScript acceptance tests | pass | `inputs/fixtures/questions.tokens.json` (tokens recompute byte for byte under room-kernel canonical JSON, A4) + the three refusal graphs; `verify_pack_port.py` out ok / tamper fails |
| Trust story (certified, generated, claim) holds | pass | certificates carry `provenance`; 1 prediction (Mode 3 replay) never saved (`generatedSavedWrites` 0, Q3); helper returns stay Draft (`pcvcSavedWrites` 0) |

| # | Finding | Where | Fix or justification | Status |
|---|---|---|---|---|
| L1 | Routing put p.25 `sourceRegister` on `n.evidence` and p.28 `openItem` on `n.gap`; the graph and MAPPING carry `sourceRegister` on `n.process` and the gap's `items`. | schemas/probe-routing.json | Run 2: routing fixed to match the graph and MAPPING; catalog regenerated; conform PASS. | fixed (c207328f) |
| L2 | `desk.c12.grammar-full` is refuted and `desk.c5.channel-lock` is inconclusive. | out/INDEX.json | Justified: c12's defects are the baseline's (APPENDIX parity Q7: 3 inherited, 0 new, D-1..D-8); c5 has no channel lock in the synthetic fixture. Neither is shown as a fact. Non-blocking. | justified |
| L3 | Three face slots (recommendation, contradiction_with_filing, what_would_falsify) have no probe, so they cannot be callback questions. | schemas/questions.catalog.json | Justified: they are written by `room.compile` from the owner's intake and gated by c9, c3 and CONTRADICTS kept; a probe per slot is a baseline change (tracn-private-apps), recorded in PASS-LOG. Non-blocking. | justified |
| L4 | No server enforces Idempotency-Key or 428; room-kernel has neither. | openapi.yaml, IMPLEMENTATION Reuse G1 | Justified: declared as contract, listed as a proposed gap. Non-blocking. | justified |

## Run 2: 2026-10-04 19:15 PT, commit c207328f

Thesis, Investor and Focus re-run on the fixed docs; Logic re-checked after the routing fix (catalog validates, conform PASS).

| Judge | Verdict | Score vs best baseline | Open findings |
|---|---|---|---|
| Thesis | pass | 4 / 5 vs 4 / 5 (vdr) | 0 |
| Investor | pass | 3 / 5 vs 2 / 5 (vdr) | 0 blocking (who pays and user acceptance stated as unproven) |
| Focus and clarity | pass | 4 / 5 vs 4 / 5 (desk) | 0 |
| Logic and contract | pass | 4 / 5 vs 4 / 5 (vdr) | 0 blocking (L2–L4 justified, non-blocking) |

| # | Finding | Where | Fix or justification | Status |
|---|---|---|---|---|
| T3 | The incumbent comparison rests on the planner's assignment; no product page is cited. | PRD §Incumbent | Stated in the PRD as unverified; non-blocking. | justified |
| I8 | Who pays and how much is unproven. | PRD §Investor questions | Stated as unproven with no price; non-blocking. | justified |
| F4 | The README still carries the long harness Foundation table after the first screen. | README.md | Kept: it is the parity map for reviewers, below the user-facing opening. Non-blocking. | justified |
| L5 | The registry's `key_questions` mark issuer, as-of and question as user-visible; the catalog (axiom 5) marks them hidden because each routes through core memory first. | plans/tracn-100-registry.json | The catalog follows the contract; the registry is regenerated by `plans/tools/build_2530.py` (planner's file, not edited here). Non-blocking. | justified |

## Verdict
All four pass: yes (Run 2).
