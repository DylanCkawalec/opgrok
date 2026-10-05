# JUDGES: Cap

The four-judge panel for `concepts/bin-concept-cap` (plan 04 §4, skill `context-tool-judge-panel`).
Each judge reads only this concept's docs and outputs (`docs/`, `docs/out/`, `inputs/`, `crate/` tests), never the
builder's notes, and gives findings, not just a score. Each judge was written as a separate pass over those
files, without the other judges' findings in view (one reviewer, four passes; no separate reviewer agent was
available). The concept passes only when all four pass. Failing judges are re-run after the fixes, and each
run has its own dated block. The verdict is taken from the last run.

Baseline for scores: the best APPENDIX app on that dimension (1 to 5), read from
`/workspace/bot/APPENDIX-baseline/APPENDIX` (read-only). The VDR room is the only baseline with a running app
(release 0.1.0); the five room apps (correction, desk, dispute, preprint, prior) are specifications. Baseline
scores: Thesis 4 (vdr), Investor 2 (vdr: it asks "why now" of the founder's deck, not of itself), Focus and
clarity 4 (desk), Logic and contract 4 (vdr: its idempotency rule runs in a real app with tests).

## Run 1: 2026-10-04 19:10 PT, commit 7e1bc6c5 (build of 18:53 PT, Drive last verified 18:26:57 PT)

| Judge | Verdict | Score vs best baseline | Open findings |
|---|---|---|---|
| Thesis | fail | 3 / 5 vs 4 / 5 (vdr) | 2 |
| Investor | fail | 2 / 5 vs 2 / 5 (vdr) | 5 |
| Focus and clarity | fail | 2 / 5 vs 4 / 5 (desk) | 4 |
| Logic and contract | fail | 3 / 5 vs 4 / 5 (vdr) | 2 |

Run 1 findings, in short. Thesis: the README names Carta and Pulley only in a "why now" line and never says
how Cap's deliverable beats theirs (that is in INCUMBENT.md §3 only); the concept's docs have no "What success
looks like" with measures (the S1–S14 table stayed in the research brief, and the README's North-star table has
no measure column). Investor: "why now" (Pulley shutting down) and the wedge (INCUMBENT.md §3) are answered;
"who pays and how much", "what is defensible", "why not a Carta feature", "how fast is the aha" and "what
must be true / what is unproven" are not answered in any concept doc. Focus: the README's last section says
the scaffold stubs are listed in `SCAFFOLD-TODO.md` and APPENDIX parity is NOT READY (both stale: the file is
gone and parity is READY 16/16); PRD §Question inventory says `slots.catalog.csv` is still a scaffold stub (it
has 12 slots); the first screen uses FD, SAFE, 409A, Absence, VDR, Mark and SOI without saying what they are;
N7 prints "8.5 / 17.0 / 2.3" with no unit or subject. Logic: the question contract passes (below), but no doc
ties the product theorems (the six plants, the control, the FD and pool identities, the bans) to the 41 crate
tests, and nothing says which fixtures a server-side TypeScript port must pass or how exact rationals carry
over. Each finding is carried into Run 2 with its fix.

Logic checks in Run 1 (unchanged in Run 2):

| Check | Result | Evidence (command and output digest) |
|---|---|---|
| Catalog validates against the schema | pass | `.venv/bin/python modes/schemas/tools/validate_question_callback.py --report concepts/bin-concept-cap/docs/schemas/questions.catalog.json` → `RESULT: PASS` (negative regression set included) |
| m2.question.conform (ID, axioms 1-5, routes, entities, schemas) | pass | `opgrok-m2 question-conform --concept concepts/bin-concept-cap` → `PASS 8 questions, 4 user-visible, 10 deliverable fields; ID A1 A2 A3 A4 A5 R E S PASS` (1 warning: no smoke registry) |
| Crate tests | pass | `cargo test --release -p opgrok-concept-cap` → 34 + 3 + 4 = 41 passed, 0 failed |
| Trust story | pass | every question has a `source_class` (1 existing-memory, 4 first-party-core owner answers, 2 external-driver extracts, 1 deterministic); graph nodes carry `trust` (Saved / Needs evidence / Absence / Draft) and certified values link a certificate in `docs/out/certificates/`; nothing in Cap is generated prose that can reach Saved |

Context given to every judge for Run 2 (not a blocker for counting): the lineup review of 2026-10-04,
folded into the research pack as `plans/research/cap/LINEUP-2026-10-04.md` and into the concept as
`docs/LINEUP-CONTEXT.md`: investor-read scope (ownership per holding plus the liquidation-preference stack),
"Pulley shuts down 2026-12-08 with a Carta migration path, and migrating does not validate the cap table",
and the three differentiators (a sealed packet verifiable outside the vendor, typed Absence, cross-app
reconciliation into Mark, Waterfall and Syndicate; Waterfall 32 is in wave 1 and builds on Cap).

## Run 2: 2026-10-04 19:17 PT, after commit 7e1bc6c5 plus the fixes below (one rebuild at 19:15 PT, 56 s, S0 10/10, question-conform PASS, verify-pack ok, tamper fails closed)

| Judge | Verdict | Score vs best baseline | Open findings |
|---|---|---|---|
| Thesis | pass | 4 / 5 vs 4 / 5 (vdr) | 0 |
| Investor | pass | 3 / 5 vs 2 / 5 (vdr) | 0 blocking (price and adoption stated as unproven) |
| Focus and clarity | pass | 4 / 5 vs 4 / 5 (desk) | 0 |
| Logic and contract | pass | 4 / 5 vs 4 / 5 (vdr) | 0 blocking (2 non-blocking: no smoke registry yet; no server enforces the contract yet) |

### 1. Thesis judge
Asks: is the problem real and painful, is the incumbent named correctly, does the deliverable beat the
incumbent's (specifically how), and is "What success looks like" concrete and tied to real behaviors?

Reading: README first screen, §The aha, §What success looks like; PRD §Problem, §Sealed artifact, §Success
measures; INCUMBENT.md §3; LINEUP-CONTEXT.md; `docs/letter.pdf`.

- **Problem.** Real and dated: every reader retypes the cap table, "fully diluted" moves with its denominator,
  and Pulley customers must migrate by 2026-12-08, which copies the table without validating it. The Ferrow
  story shows each failure on one fixture: an exercise typed as 50,000 instead of 60,000, a strike of $0.28
  under a $0.31 409A, an unapproved grant, and a sheet that silently converts a SAFE (19.76% vs 16.99%).
- **Incumbent.** Carta (leader, SEC transfer agent) and Pulley (shutting down, Carta migration path), with
  sourced features and pricing in INCUMBENT.md; now named on the README's first screen.
- **Beats the incumbent.** Specifically: each holder row carries a signed-document hash or a typed Absence
  (S2 100%), FD is computed and never typed (S5 0), the packet is verifiable outside the vendor
  (`verify-pack`, tamper fails), and the two investor-read sections lead letter.pdf (OWNERSHIP PER HOLDING,
  PREFERENCE STACK; checked in the PDF text).
- **Success.** README §What success looks like and PRD §Success measures separate Measured (on the fixture)
  from Target, row by row.

| # | Finding | Where | Fix or justification | Status |
|---|---|---|---|---|
| T1 | The README named Carta / Pulley only in a "why now" line and never said how Cap's deliverable beats theirs | README first screen | README now has "What it does" and "Why it beats the incumbent" before anything else: migration copies, Cap validates; the three differentiators | fixed |
| T2 | No "What success looks like" with measures in the concept docs (S1–S14 stayed in the brief) | README, PRD | README §What success looks like (6 rows) and PRD §Success measures (13 rows, Measured vs Target, with the evidence file for each) | fixed |
| T3 | Investor-read scope (lineup context): ownership per holding and the preference stack were figures inside FACTS, not sections | letter.pdf, packet-schema.json | Both are now the first two sections of letter.pdf, the preview and `packet-schema.json` `sections`; every figure in them must be certified or the build stops (same rule as FACTS) | fixed |
| T4 | All results come from one synthetic company | README, PRD | Justified: every Measured row says "on the SYNTHETIC Ferrow fixture"; nothing claims adoption | justified |

### 2. Investor judge
Asks: why now, why this wedge, who pays and how much, what is defensible, why this isn't just an incumbent
feature, how fast the first customer's aha arrives, and what is still unproven.

| # | Question | Answered where | Finding | Fix or justification | Status |
|---|---|---|---|---|---|
| I1 | Why now? | PRD §Investor questions; README | Pulley shuts down 2026-12-08 with a Carta migration path; migrating does not validate | Already answered in Run 1; now carries the lineup wording | fixed |
| I2 | Why this wedge? | PRD §Investor questions; INCUMBENT.md §3 | The cap table of record is the one artifact every reader consumes, and reconciliation against signed documents is a separate manual step at the incumbents | Added the explicit row | fixed |
| I3 | Who pays, how much? | PRD §Investor questions | Run 1: not answered. Now: payer hypothesis (company per packet or as-of date; fund for portfolio-wide ownership), Carta's per-stakeholder pricing as reference, Cap's price explicitly not set | Justified: no pricing research exists for Cap; stated as unproven rather than invented | justified |
| I4 | What is defensible? | PRD §Investor questions | Compounding sealed history plus cross-app reuse (Mark, Waterfall, Syndicate read Cap's number) | Added; marked "argued, not measured" | fixed |
| I5 | Why not an incumbent feature? | PRD §Investor questions | The incumbents are the system of record checking their own work, and human sign-off is now table stakes; Cap competes on outside-the-vendor verification, typed Absence and cross-app reconciliation | Added; marked "argued, not measured" | fixed |
| I6 | First aha, how fast? | PRD §Investor questions; README §The aha | The aha is the first build's contradictions; the whole rebuild takes 56 s on the box (S9) | Justified: time-to-aha with a real founder is a Target | justified |
| I7 | What must be true, what is unproven? | PRD §Investor questions | Five conditions, each with its status (documents uploaded, certificates accepted, Pulley export readable, gateway and room-kernel gaps, tracn-api deltas) | Added | fixed |

Score note: 3 / 5 because price and adoption are unproven; the baseline scores 2 / 5 (it does not answer
these questions for its own product).

### 3. Focus and clarity judge
Asks: any over-generalization, listy sprawl or unexplained jargon; anything shown to the user that should be
hidden logic; can a newcomer tell what the app does from the README's first screen?

| # | Finding | Where | Fix or justification | Status |
|---|---|---|---|---|
| F1 | README §Documentation completion said stubs are in `SCAFFOLD-TODO.md` and parity is NOT READY (both stale) | README | Replaced by §What success looks like and a pointer to PASS-LOG and `just gates cap` | fixed |
| F2 | PRD said `slots.catalog.csv` is a scaffold stub (it holds 12 slots) | PRD §Question inventory | Corrected | fixed |
| F3 | FD, SAFE, 409A, Absence, certificate, VDR, Mark and SOI used on the first screen without definition | README | "In plain words" paragraph defines all eight | fixed |
| F4 | N7 printed "8.5 / 17.0 / 2.3" with no unit or subject | README N7 | Now names the three investors, the unit and the as-of date | fixed |
| F5 | Hidden logic shown to the user | questions.catalog.json, probes | None: 4 of 8 question types are visible, and only when evidence cannot settle them (S1 ≤ 5 prompts on Ferrow); probes are builder documentation, never prompts | none found |

A newcomer reading the first screen now learns what Cap does, what it leads with (ownership per holding and
the preference stack), why it beats a Carta or Pulley export, what the terms mean, and that the founder is
asked at most 5 things.

### 4. Logic and contract judge
Asks: does every question pass the question callback contract (no orphan or unreachable question); does
every axiom lead to a theorem tied to a test; does the logic port to server-side TypeScript with the fixtures
as acceptance tests; are certified, generated and user-claimed values always distinguishable?

Checks: the table in Run 1 (schema validator PASS, `m2.question.conform` PASS on ID, A1–A5, R, E, S; 41 crate
tests pass; trust story holds), re-run after the 19:15 PT rebuild with the same results.

| # | Finding | Where | Fix or justification | Status |
|---|---|---|---|---|
| L1 | No doc tied the product theorems to tests | PRD | PRD §Theorems and their tests: T1–T12, each with its plant or control and the named tests (41 crate tests, S0 circuits, verify-pack) | fixed |
| L2 | Nothing said what a server-side TypeScript port must pass | PRD | PRD §Server-side TypeScript port: pure functions, exact `i128` rationals → `bigint` pairs, same floor and half-up print rule; acceptance = the fixture's `expected`, the two circuit reports and the question tokens, byte for byte in canonical JSON | fixed |
| L3 | `question-conform` warns "no smoke registry; smoke names not checked" | `docs/SMOKE.md` | Non-blocking: Cap has no served smoke path yet, and inventing a registry would claim smoke tests that do not exist | open (non-blocking) |
| L4 | Nothing enforces Idempotency-Key replay or 428 at runtime | IMPLEMENTATION G1 | Non-blocking: recorded as a proposed room-kernel gap, never as reuse; the catalog and token fixture are the acceptance tests the server must pass | open (non-blocking) |

Score note: 4 / 5. The contract is complete and machine-checked, and every theorem names its tests; it is not
served yet. The VDR baseline also scores 4 / 5, for the opposite reason: its idempotency rule is served in a real app with a test.

## Verdict
All four pass: yes. Run 2 passes Thesis, Investor, Focus and clarity, and Logic and contract. The open items
are stated as unproven (price, adoption, time-to-aha with a real founder) or as non-blocking production gaps
(L3, L4).
