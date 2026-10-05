---
doc_id: UPD-030
title: "Quality review: Update against VDR and the five rooms"
status: canonical
authority: self-review of this concept only; the APPENDIX baseline is read-only and is not edited
layer: review
tags: [review, rubric, baseline, gaps, steal]
summary: "A scored critical review of every Update document against the strongest baseline documents, the ideas taken from VDR and the rooms, and the app-quality gaps. Part 1 is the review before any edit; Part 2 is the re-score after the fixes; Part 3 covers the north-star, story and constructive-framing pass, with a readability re-score."
references:
  - UPD-000 README.md
  - UPD-102 PRD.md
  - UPD-020 SEARCH-MATRIX.md
  - UPD-203 ../REVIEW.md
  - UPD-205 IMPLEMENTATION.md
  - UPD-206 MODULES.md
---

# Quality review: Update (app 7)

Part 1 was written on 4 October 2026, between 08:11 and 08:24 PT, before any file changed. Part 2 is the re-score after the fixes, written at 09:20 PT the same day after the last full build. Part 3, written at about 13:50 PT, covers the pass that added what success looks like, the Q3 story and the success measures. Every quote below is from a file read in full, with its line numbers. **B** means `/workspace/bot/APPENDIX-baseline/APPENDIX` (read-only).

## Part 1: before

### What was read, in full

- **Update** (`concepts/bin-concept-update/`):
  - `docs/`: README, PRD, MASTER, BRIEFING, APP-MATRIX, LOOP, PACK, SMOKE, PASS-LOG, `api requirement.txt`, `openapi.yaml`.
  - `docs/design/`: ERD, BEHAVIOR, UX-WIRE, state-machine, ToolDoc.tla, `frames/README`, `Visible-and-Dealum-to-TRACN`.
  - `docs/schemas/`: BINARY, PROBES-AND-PCVC, and every catalog header.
  - The concept root `REVIEW.md`.
  - The code layout: `crate/src/*.rs` and `kpi/src/*.rs`, with every `pub` item listed.
- **VDR** (`B/vdr/docs/`):
  - Top level: README (VDR-000), DRIVE-INDEX (001), DRIVE-MASTER (002), MASTER-APPENDIX (010), SEARCH-MATRIX (020).
  - `00-charter/`: MASTER (100) and `deal-components.json` (101).
  - `10-vdr-tab/`: INDEX (200), README (201), LOOP (202), SMOKE (203), PRD (204), REVIEW (205), PACK (206), VDR-APP (207), TRACN-IMPLEMENTATION.
  - `design/`: README (400), ERD (401), UX-WIRE (402), BEHAVIOR (403), state-machine (404), `frames/README` (410), Deal-artifacts-tracn.
  - `contracts/`: `vdr-object.template.md`, the slots, roles and relations catalogs, `postgres.entities`, `dummy-pcvc`, `deal-artifact`, `cache`, `fixture-spine`, `packet-schema`, and the guide and probes catalogs.
- **Desk and preprint** (`B/desk/docs`, `B/preprint/docs`), end to end: README, PRD, MASTER, BRIEFING, APP-MATRIX, LOOP, PACK, SMOKE, PASS-LOG, `api requirement`, and `design/*`.
- **Plans**: `B/SCHEMA-ERD-FRONTIER-PLAN.md`, in full. `B/five-rooms-execution-plan.md` in full for these parts: the symbol card, the ladder, how to read, the mismatches, Phase 0, the shared checks, Wave 1 (correction), Wave 2 (desk), Wave 4 (preprint), Phase H and the refusals. Waves 3 and 5 follow the same template and were read by heading.

### Scale

Each cell is a score from 1 to 5:

- **1**: absent.
- **2**: named but not specified.
- **3**: specified in prose, with gaps.
- **4**: specified in tables, with one or two gaps.
- **5**: every state, field, error and absence is defined, and every rule is tied to a check.

The column codes are:

| Code | Dimension | What it asks |
|---|---|---|
| **P** | product clarity | Would a founder or investor want it? Is the golden path obvious, and is the artifact compelling? |
| **S** | spec precision | Is every state, transition, field, error and absence code defined? |
| **M** | modularity | Are the grammar, helpers, compile and projections cleanly separated, with reusable pieces and an API surface? |
| **F** | framework consistency | Does it use the shared trust states, the Question/FAQ split, the PCVC rules, the Current Context projection, the room/tab structure and private-memory surfacing? |
| **T** | testability | Is every rule backed by a circuit, certificate or test? |
| **H** | human readability | Is it easy for a person to read? |

### (a) Rubric per Update document (before)

| Doc | P | S | M | F | T | H | Evidence |
|---|---|---|---|---|---|---|---|
| `README.md` | 4 | 3 | 3 | 4 | 4 | 4 | L3, the core question, is strong. L13-38 is a full Foundation table. There is **no YAML front matter or doc id** (VDR-000 has both), no golden path, no Run or Verify section, and no "Workspace memory after commit" line (desk and preprint README L4 have one). |
| `PRD.md` | 4 | 3 | 3 | 4 | 3 | 4 | L3-4 states the problem well ("the error travels"). Questions (L21-36) gives only route-set counts. There is **no per-slot table** (# \| Slot \| Required \| Entities \| Sufficient relation \| Complete when), which preprint PRD has. There is no property dictionary and no "acceptance before integrable" gate (VDR-204). Cadence, investor experience, history, asks and onboarding are each a single word or missing. |
| `MASTER.md` | 3 | 2 | 2 | 4 | 2 | 4 | The invariant (L27) is three sentences. The VDR charter (VDR-100 §4) has 12 numbered invariants, each with **"Still outside"**, a precedence order, and a "What the tests hold, and what they do not" table. MASTER has none of these. |
| `BRIEFING.md` | 3 | 2 | 2 | 4 | 2 | 4 | Equal to the desk and preprint briefings. "How it is used" (L12-13) is `build.sh`, not a founder's day or an investor's read. |
| `APP-MATRIX.md` | 5 | 3 | 2 | 4 | 3 | 4 | The golden path (L12-13) quotes real figures and is the most compelling artifact narrative in the corpus. But L9-10 "What the owner understands" is one sentence (preprint has Frame \| The owner can say \| Motion). L21-22 Functions is a name list (preprint has Function \| Purity \| Awaits \| Writes \| Refuses). L24-25 Types points at files instead of listing enums. L27-28 Checksum events is prose (preprint has Event \| Payload \| Fail). The guide (L46-77) has no Who-moves or Done-when column. There is no investor or LP "understands" table. |
| `LOOP.md` | 3 | 3 | 3 | 4 | 5 | 4 | L5-19 Room tool \| Binary today \| Mode \| Proof is **stronger than desk and preprint LOOP**, which prove nothing. It has no Route, Effect or constraint columns and no exact gate conjunction (VDR-202 has "What the sealed gate checks"). The L23 property sequence is the build pipeline, not the owner's steps. |
| `PACK.md` | 3 | 3 | 3 | 4 | 4 | 3 | There is no member tree, no bullet list of verify checks (VDR-206 has both), no parent or supersession chain (frontier §2.3 `parentCertificateSha256`), and no import-into-a-new-room rule. |
| `SMOKE.md` | 3 | 4 | 3 | 4 | 4 | 4 | L5-20 gives the exact command chain, and L26-51 gives four scenarios with evidence. This is **stronger than the desk and preprint SMOKE**, which say "does not run yet". It is weaker than VDR-203 §H, which names a test file per check, and §E, which has role-force negative tests. There is no monthly scenario. |
| `PASS-LOG.md` | 2 | 3 | 2 | 4 | 3 | 4 | Dated passes. Equal to the rooms. |
| `api requirement.txt` | 3 | 4 | 3 | 4 | 3 | 4 | Required / Not required / Optional / On Linux. Equal to desk. |
| `openapi.yaml` | 2 | 2 | 3 | 3 | 2 | 3 | There are 19 operations. Each response is a description only: no `requestBody`, no `$ref` to the 8 product schemas, no error body, no `Idempotency-Key`, `expectedCcv` or `If-Match`, and no 403, 404 or 428. TRACN-IMPLEMENTATION specifies all of these per operationId. |
| `design/ERD.md` | 3 | 4 | 3 | 4 | 2 | 4 | The Kinds table (L35-50: Collapses on \| Fam \| Share \| helper (PCVC-tagged) \| Count) equals desk's "Spine and collapse". **L3 falsely says "It is generated from `inputs/make_catalogs.py`"**: no script writes ERD.md. VDR-401 is generated and fails on drift (`--check`). L84 admits that compile does not cross-check `p.value`. |
| `design/BEHAVIOR.md` | 3 | 3 | 2 | 4 | 3 | 4 | Act \| Who \| Result has 13 rows (desk has 8). VDR-403 has five owner goals, a room-state table, a slot-state machine, action catalog B1-B21 (API writes, PCVC), a "PCVC may not" list, scenarios and an error copy table. BEHAVIOR has none of these. |
| `design/UX-WIRE.md` | 3 | 2 | 2 | 4 | 2 | 4 | Trust pills (L5-10) and "no use average control" (L16) are good. There are no comprehension rules, chip colours, progress line or Build-bar copy (disabled, enabled, running, done), and no "What we refuse to put on the screen" list (VDR-402 has all of these). The investor and LP views get one sentence (L26). |
| `design/state-machine.md` | 3 | 4 | 3 | 4 | 3 | 4 | The transitions (L10-25) cover conflict, absence and stopped, which is richer than desk. The invariants (L31-36) name no claim or test, except C-CU2. There is no superseded state, restatement path or next-period open. |
| `design/ToolDoc.tla.md` | 2 | 4 | 3 | 4 | 2 | 3 | It honestly says "TLC has not been run". It is stronger than desk's list of names. |
| `design/frames/README.md` | 3 | 3 | 3 | 4 | 4 | 4 | The frames are generated from the build, which is honest provenance. It lacks desk's per-frame narrative paragraphs and VDR-410's "Contract interpretation" column. |
| `design/Visible-and-Dealum-to-TRACN.md` | 5 | 3 | 3 | 4 | 3 | 4 | It mirrors Deal-artifacts-tracn, but the rename table (§3) has no **"Must not be treated as"** column. §4 systems is a list, not Owns \| Does not own. §5 stages lack Before / Event / After / fence. §6 windows lack Writes \| Does not write. The §13 solidity checklist is 8 of 11. |
| `schemas/BINARY.md` | 3 | 4 | 3 | 4 | 4 | 4 | It is clear about constraints and outputs. It has **no module or API-surface section**: nothing says which crate function another app can lift. |
| `schemas/PROBES-AND-PCVC.md` | 3 | 5 | 4 | 5 | 5 | 4 | Its 40-row Probe \| Origin \| Property \| Order \| Resolved at \| State \| helper (PCVC-tagged) table, with resolution evidence, is **stronger than any baseline probe doc**. |
| `REVIEW.md` (concept root) | 3 | 3 | 2 | 3 | 4 | 4 | It lists 13 honest gaps. It compares against desk only, not VDR, and has no Keep / Drop structure (VDR-205). |
| Contracts (`schemas/*.csv`, `*.json`) | 3 | 3 | 3 | 4 | 4 | 3 | `guide.catalog.json` cards have the desk shape (`slot`, `prompt`, `ownerTypes`, `helperMay`, `helperMayNot`, `absence`). VDR-311 has `oneLine`, `why`, `answerShape`, `example`, `rules` and `pitfalls`. `roles.catalog.csv` is three prose columns, where VDR-302 is a boolean capability matrix. There is no visibility catalog. |
| *Search matrix, appendix registry and glossary, Drive index and master, implementation handoff, module map* | 1 | 1 | 1 | 1 | 1 | 1 | **Absent.** VDR has VDR-020, VDR-010, VDR-001, VDR-002 and TRACN-IMPLEMENTATION. |
| Code (`crate/`, `kpi/`) | – | – | 3 | – | 4 | – | `kpi/` is a clean pure library (`derive`, `math`, `rows`, `scan`, all `pub`). `crate/src/compile.rs` is 1,400 lines that mix the gate, the projection, CSV, PDF layout and the LP roll-up. There is no Rust grammar module. The packet schema binds instance ids (`n.kpi.q3.*`), so the face cannot serve a second period shape. |

### Rubric per dimension (before)

| Dimension | Update | Best baseline | Baseline evidence |
|---|---|---|---|
| Product clarity | **4** | 5 | Deal-artifacts-tracn (stages with Before / Event / After / fence; "Three windows, two exits"); VDR-402 "what amazing means here". Update's golden path is concrete, but the investor and LP side is one sentence and monthly cadence is not exercised. |
| Spec precision | **3** | 5 | VDR-403 action catalog B1-B21 and error copy table; TRACN-IMPLEMENTATION operation table with statuses 200/400/403/404/409/422/428 and `expectedCcv`. |
| Modularity | **3** | 4 | Frontier plan §2.1: one grammar feeds five consumers (collapse, edge trust, lineup, RAG, SQL, ERD); VDR-401 ERD is generated with `--check`. |
| Framework consistency | **4** | 5 | VDR doc ids, front matter and references on every file; the VDR-020 search matrix; the VDR-010 glossary ("Term \| precise meaning; TRACN distinction"); the five-rooms symbol card. |
| Testability | **4** | 5 | VDR-203 §H names a test file per check, plus role-force tests; VDR-401 ERD drift check. (Desk and preprint score 2: "This folder does not run them yet".) |
| Readability | **4** | 4 | VDR prose is plain and consistent. Desk and preprint score 3: they paste the same Property sequence, Lineup and Checksum paragraphs into 6 to 7 files each. |

### (b) Side by side with the best baseline doc of each type

| Update doc | Best baseline of that type | Verdict | Why |
|---|---|---|---|
| README | VDR-000 README | **weaker** | No front matter, no Authority section, no Navigate-to table, no Run section. Update's Foundation table is stronger. |
| PRD | preprint PRD + VDR-204 | **weaker** | No per-slot table, no property dictionary, no acceptance gates. Its problem statement is stronger than both. |
| MASTER | VDR-100 charter | **weaker** | No invariant list, no "Still outside", no precedence, no tests-hold table. |
| BRIEFING | desk / preprint BRIEFING | equal | Same five sections. |
| APP-MATRIX | preprint APP-MATRIX | **weaker** on spec, **stronger** on product | Its golden path is the best narrative in the corpus, but the Functions, Types, Checksum-events and Guide tables are thinner. |
| LOOP | VDR-202 LOOP | **weaker** on spec, **stronger** on proof | It has a Proof column but no routes or gate conjunction. |
| PACK | VDR-206 PACK | **weaker** | No member tree, no verify list, no chain. |
| SMOKE | VDR-203 §H | **weaker** | Its checks run (unlike desk and preprint), but there are no per-test file names, no role-force tests and no monthly scenario. |
| openapi.yaml | TRACN-IMPLEMENTATION operation table | **weaker** | Description-only responses. |
| ERD | VDR-401 ERD | **weaker** | Hand-written, and it claims to be generated. |
| BEHAVIOR | VDR-403 BEHAVIOR | **weaker** | No owner goals, room states, action catalog or error copy. |
| UX-WIRE | VDR-402 UX-WIRE | **weaker** | No comprehension rules, bar copy or refuse list. |
| state-machine | VDR-404 | **stronger** on transitions, **weaker** on the deduction chain | It has more states but no axioms → theorems linked to checks. |
| ToolDoc.tla | desk / preprint ToolDoc | **stronger** | A real TLA module, honestly not model-checked. |
| frames README | VDR-410 frames README | equal / weaker | Its provenance is stronger, but it has no contract-interpretation column. |
| product memo | Deal-artifacts-tracn.md | **weaker** | It is missing the four structural tables named in (a). |
| BINARY | no baseline equivalent | n/a | — |
| PROBES-AND-PCVC | VDR-310 probes catalog | **stronger** | It shows resolution evidence per probe. |
| REVIEW | VDR-205 REVIEW | **weaker** | No Keep / Drop. |
| Catalogs | VDR contracts | **weaker** | Thin guide cards, prose roles, no visibility catalog. |
| *(absent)* | VDR-020, VDR-010, VDR-001, VDR-002, TRACN-IMPLEMENTATION | **missing** | — |

### (c) Ideas to steal

| # | Idea | Source | How it maps into Update |
|---|---|---|---|
| 1 | YAML front matter (`doc_id`, `status`, `authority`, `tags`, `summary`, `references`) on every doc | `B/vdr/docs/**` (VDR-000 … VDR-410) | `UPD-xxx` ids on every Update markdown doc; the registry lives in the appendix |
| 2 | Search matrix: tag → owner, authority, slot, relation and role matrices, and a drift register with a "gate before any production claim" column | `B/vdr/docs/SEARCH-MATRIX.md` | New `SEARCH-MATRIX.md` (UPD-020), with the register U01…Unn |
| 3 | Appendix: file registry, tie graph and glossary ("Term \| precise meaning; TRACN distinction") | `B/vdr/docs/MASTER-APPENDIX.md` | New `MASTER-APPENDIX.md` (UPD-010) |
| 4 | Charter: numbered invariants, each with "Still outside", and a "what the tests hold / do not" table | `B/vdr/docs/00-charter/MASTER.md` | `MASTER.md` becomes the charter; each invariant names its claim or test |
| 5 | Behavior: owner goals, room-state table, action catalog (Owner does \| Screen shows \| API writes \| PCVC), "PCVC may not", error copy | `B/vdr/docs/10-vdr-tab/design/BEHAVIOR.md` | `BEHAVIOR.md` upgraded to U1…Un plus an error copy table keyed to blocker codes |
| 6 | Implementation handoff: Plan-ID metadata, already-true baseline, operation table with headers and statuses, Must-Land ids, deferred supersession | `B/vdr/docs/10-vdr-tab/TRACN-IMPLEMENTATION.md` | New `IMPLEMENTATION.md`; `openapi.yaml` gets request bodies, errors, `Idempotency-Key` and `expectedCcv` |
| 7 | Review and supersession: "rejected status on events a later accepted answer replaces"; `parentCertificateSha256` chaining | TRACN-IMPLEMENTATION "Deferred"; `B/SCHEMA-ERD-FRONTIER-PLAN.md` §2.3 | The packet gets `version`, `supersedes` and `history[]`; a `restated` scenario; the pack certificate carries a parent |
| 8 | Slot/FAQ overlay: Type B slot → promote → Type A question; module → slot family → FAQ class → default PCVC | `B/vdr/docs/10-vdr-tab/design/Deal-artifacts-tracn.md` | Investor Questions (Type A) mapped to slot families in APP-MATRIX and the guide, with their FAQ class |
| 9 | Rich guide cards (`oneLine`, `why`, `answerShape`, `example`, `rules`, `pitfalls`) | `B/vdr/docs/10-vdr-tab/contracts/guide.catalog.json` (VDR-311) | `make_catalogs.py` emits them for all 28 Update slots |
| 10 | Role capability matrix (boolean `may_*` columns) | `B/vdr/docs/10-vdr-tab/contracts/roles.catalog.csv` (VDR-302) | `roles.catalog.csv` becomes a matrix; a `visibility.catalog.csv` drives the investor and LP views |
| 11 | Derived share ("There is no share toggle"; `share` = workspace \| profile-only \| pointer from slot + role) | `B/preprint/docs/LOOP.md`, `design/ERD.md` | The views projection applies the visibility catalog; there is no toggle |
| 12 | Generated ERD with `--check` drift failure | `B/vdr/docs/10-vdr-tab/design/ERD.md` | `make_catalogs.py` writes `design/ERD.md`; `build.sh` fails on drift |
| 13 | Symbol card (TRUST, COVERAGE, CLOCK, RATIO, PACK, CERT, SHELF, LINEUP, NODE, EDGE, SHARE, WRITE{expectedCcv}, GATE, FOUND≠stated≠acknowledged) | `B/five-rooms-execution-plan.md` | An Update symbol card in README and MASTER |
| 14 | Frontier criteria (a stranger can verify the pack, see the schema hashes, see the origin of every source, reload collapse rows and RAG chunks) | `B/SCHEMA-ERD-FRONTIER-PLAN.md` §4 | A frontier table in PACK, each row tied to a check |
| 15 | Owner briefing as a pack member, and the Drive index and master card | `B/vdr/docs/10-vdr-tab/evidence/packs/*/owner-briefing.md`; `B/vdr/docs/DRIVE-INDEX.md`, `DRIVE-MASTER.md` | New `DRIVE-INDEX.md` and `DRIVE-MASTER.md`; BRIEFING rewritten as an owner briefing |
| 16 | Frame table: The owner can say \| Motion; Functions: Purity \| Awaits \| Writes \| Refuses; Checksum events: Payload \| Fail | `B/preprint/docs/APP-MATRIX.md`, `B/desk/docs/APP-MATRIX.md` | APP-MATRIX upgraded, with an investor and LP "can say" table |
| 17 | Two legal starts: a blank room, or import of a sealed pack as a **new** room | `B/vdr/docs/00-charter/MASTER.md` §3; `PACK.md` | `bin-concept-update onboard` seeds a room from the sealed VDR deal artifact |
| 18 | Keep / Drop review | `B/vdr/docs/10-vdr-tab/REVIEW.md` | `REVIEW.md` restructured |
| 19 | Deduction chain (axioms → postulates → theorems) | `B/vdr/docs/10-vdr-tab/design/state-machine.md` | `state-machine.md` theorems, each tied to a claim or test |
| 20 | "What we refuse to put on the screen"; Build-bar copy for each state | `B/vdr/docs/10-vdr-tab/design/UX-WIRE.md` | `UX-WIRE.md` upgraded |

### (d) Real app-quality gaps (before)

| Gap | State before | Why it matters |
|---|---|---|
| Monthly cadence | Not exercised: every scenario is quarterly (REVIEW gap 6; memo §11.4). The circuits, the packet schema elements (`n.kpi.q3.*`) and compile (`n.kpi.q{q}.{k}`) are quarter-bound. | Visible recommends monthly updates at seed. A seed founder cannot use the app. |
| Charts in the PDF | None: the PDF is text-only base-14 (REVIEW gap 9). | An update without a cash and MRR trend reads like a ledger, not an update. |
| Compile cross-check of graph values against certificates | None (REVIEW gap 7; ERD L84). The canvas `p.value` could drift from the certified figure unseen. | The investor sees the canvas. |
| Investor-side experience | One sentence (UX-WIRE L26). There is no investor view artifact and no "what the investor can say". | Half the users. |
| Multi-investor and LP views | One holder; one `lp-rollup.json`. | Every real cap table has several holders. |
| Permissions and visibility | Roles are prose. Nothing enforces what an investor, LP or observer may see. | A packet sent to an LP must not carry founder-only Draft text. |
| Update history and supersession | Implicit: the last sealed update is memory. There is no version, no `supersedes`, no history chain and no restatement of a sealed packet for the same period (openapi L27 only says "a new version is a new room"). | Restatements happen, and the record must show them. |
| Asks lifecycle | Status is the free text "open". There is no lifecycle, no carry-over and no fulfilment. | Asks are the investor's main lever. |
| Onboarding from an existing VDR room | Implicit memory recall. There is no seeding command or document. | It is the first-run experience after a close. |
| Generated ERD | Claimed, but not true (ERD L3). | It is a false statement in the spec. |
| Module and API surface | Undocumented. `compile.rs` is a monolith. | Another app cannot lift the pieces. |

## Part 2: after

Every number in this part comes from a command that was run on the box on 4 October 2026, at or after the 09:08 PT full build. None of it comes from the APPENDIX baseline, which was not edited (`diff -r APPENDIX.orig APPENDIX` is empty).

### What was run, and what it printed

| Check | Command | Result |
|---|---|---|
| Full build | `env -u XAI_API_KEY build.sh --baseline …/APPENDIX` | exit 0 |
| APPENDIX parity check | inside `build.sh` | **APPENDIX parity READY, 16 of 16** (P1–P3, I1–I5, Q1–Q7, M4-RO); Q4: 108 local links resolve |
| Certificates | Mode 1 | 83 claims: 81 certified, 1 refuted (c75, intended), 1 inconclusive (intended) |
| Cross-check | compile | 20 of 20 canvas values equal their certified figure |
| Packet | compile | sealed `sha256:23b6b7c8…`; 17/17 required; 4 contradictions, 7 gaps carried |
| Circuits | S0 suite (Mode 2) | 10 of 10 PASS; usefulness 0.898 (123 of 137 sentences backed) |
| Smoke | `smoke` | **8 of 8 PASS**: happy, contradiction, unacked, gap, monthly, restated, drift, forged; each scenario byte-stable across two runs |
| Schemas | `validate_schemas.py` | 101 instances against 10 schemas, 0 errors; openapi: 26 operations, 0 problems |
| ERD | `make_erd_md.py --check` | `ERD.md matches the grammar` |
| Rust tests | `cargo test --workspace` | **178 passed, 0 failed** (156 before) |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| Format | `cargo fmt --all --check` | clean |
| Gate | `opgrok-mode-gate check`, plain and with `SUPERGROK_BASELINE_DIR` | PASS both (R14 checked) |
| Roadmap | `roadmap-md --check` | in sync |
| Python tests | `tests/test_opgrok.py` | 61 passed |
| Determinism | rebuilds hashed over 111 files under `out/` (packet, certificates, `CERTIFICATE.json`, graphs, letter, views, onboarding, sources) | With inputs, docs and HEAD unchanged, consecutive builds are **byte-identical** (builds 2 = 3 = 4, and the final pair; see PASS-LOG). The first build after a change that moves the packet bytes differs from the next build in exactly one certificate (c76) and so in `CERTIFICATE.json`. The cause is a fixed-point dependency, explained under gaps. |

### (a) Rubric per Update document (after)

Same scale and columns as Part 1. "Before" is the Part 1 row, in P·S·M·F·T·H order.

| Doc | Before | P | S | M | F | T | H | What changed (evidence) |
|---|---|---|---|---|---|---|---|---|
| `README.md` (UPD-000) | 4·3·3·4·4·4 | 5 | 4 | 4 | 5 | 5 | 5 | Front matter; golden path; Navigate-to table; Run and Verify sections with the exact commands. |
| `PRD.md` (UPD-102) | 4·3·3·4·3·4 | 5 | 5 | 4 | 5 | 4 | 4 | Per-slot table; Cadence; Asks lifecycle; History and supersession; Onboarding; "Acceptance before calling it integrable"; Refuses. |
| `MASTER.md` (UPD-100) | 3·2·2·4·2·4 | 5 | 5 | 4 | 5 | 5 | 4 | Rewritten as a charter: precedence, two legal starts, 12 invariants each with "Still outside", and a "What the tests hold, and what they do not" table naming the test or claim. |
| `BRIEFING.md` (UPD-101) | 3·2·2·4·2·4 | 5 | 3 | 3 | 5 | 3 | 5 | Now an owner briefing: the ten-minute period, what each reader gets, restatement. It is not yet a pack member (gap). |
| `APP-MATRIX.md` (UPD-103) | 5·3·2·4·3·4 | 5 | 5 | 4 | 5 | 4 | 4 | Frame table (The owner can say \| Motion); a reader table; Functions (Purity \| Awaits \| Writes \| Refuses); typed enums; Checksum events (Payload \| Fail); guide with Who moves and Done when; slot → FAQ overlay. |
| `LOOP.md` (UPD-200) | 3·3·3·4·5·4 | 4 | 5 | 4 | 5 | 5 | 4 | "What the sealed gate checks", stated as an exact conjunction. |
| `PACK.md` (UPD-202) | 3·3·3·4·4·3 | 4 | 5 | 4 | 5 | 5 | 4 | Member tree; `verify-pack` checks; version chain (`version`, `supersedes`, `history[]`); frontier table with a check per row; import rule. |
| `SMOKE.md` (UPD-201) | 3·4·3·4·4·4 | 4 | 5 | 4 | 5 | 5 | 4 | 8 paths, including monthly, restated, drift (cross-check) and forged (role-force); a regression table naming the test file for each rule. |
| `PASS-LOG.md` (UPD-204) | 2·3·2·4·3·4 | 3 | 4 | 3 | 5 | 4 | 4 | Phase 1 and Phase 2 rows with results. |
| `api requirement.txt` | 3·4·3·4·3·4 | 3 | 4 | 3 | 4 | 3 | 4 | Unchanged (no front matter is possible in a `.txt`). |
| `openapi.yaml` (UPD-300) | 2·2·3·3·2·3 | 4 | 5 | 4 | 5 | 5 | 4 | 26 operations, each with an `operationId`, request bodies and `$ref`s to the product schemas, an error body, 403/404/409/422/428 where they apply, `Idempotency-Key` on writes and `expectedCcv`. Checked mechanically by `validate_schemas.py`. |
| `design/ERD.md` (UPD-401) | 3·4·3·4·2·4 | 4 | 5 | 5 | 5 | 5 | 4 | Now generated by `inputs/make_erd_md.py`; `build.sh` fails on drift (`--check`). The false "generated" claim is now true. |
| `design/BEHAVIOR.md` (UPD-403) | 3·3·2·4·3·4 | 5 | 5 | 4 | 5 | 4 | 4 | Owner goals; room and slot states; action catalog U1–U22 (API write \| PCVC); "PCVC may not"; scenarios; error copy keyed to blocker prefixes. |
| `design/UX-WIRE.md` (UPD-402) | 3·2·2·4·2·4 | 5 | 5 | 3 | 5 | 3 | 5 | Comprehension rules; chips and progress line; Build-bar copy per state; reader views; refuse list. |
| `design/state-machine.md` (UPD-404) | 3·4·3·4·3·4 | 4 | 5 | 4 | 5 | 5 | 4 | Axioms A1–A5 → theorems T1–T7, each linked to a test or a smoke path; supersession and restatement; smoke paths shown as runs of the machine. |
| `design/ToolDoc.tla.md` (UPD-405) | 2·4·3·4·2·3 | 3 | 5 | 4 | 5 | 3 | 4 | Superseded state and a binary mapping. TLC has still not been run (U09). |
| `design/frames/README.md` (UPD-410) | 3·3·3·4·4·4 | 4 | 4 | 3 | 5 | 4 | 4 | Contract-interpretation column; frames regenerated from this build. |
| `design/Visible-and-Dealum-to-TRACN.md` (UPD-400) | 5·3·3·4·3·4 | 5 | 5 | 4 | 5 | 4 | 4 | "Must not be treated as" column; Owns \| Does not own; stages with Before / Event / After / fence; windows with Writes \| Does not write; slot/FAQ overlay in §7. |
| `schemas/BINARY.md` (UPD-210) | 3·4·3·4·4·4 | 4 | 5 | 5 | 5 | 5 | 4 | §7b Modules, the library under the binary, with its public API. |
| `schemas/PROBES-AND-PCVC.md` (UPD-211) | 3·5·4·5·5·4 | 3 | 5 | 4 | 5 | 5 | 4 | Probe table now generated; front matter added. |
| `REVIEW.md` (UPD-203) | 3·3·2·3·4·4 | 4 | 4 | 3 | 5 | 4 | 5 | Keep / Drop (old → now) / Still outside, compared against VDR. |
| Contracts (`schemas/*`) | 3·3·3·4·4·3 | 4 | 5 | 4 | 5 | 5 | 4 | Rich guide cards for all 28 slots; boolean `may_*` role matrix (only `full_owner` may lock); new `visibility.catalog.csv` and `update-view.schema.json`; every instance validated. |
| `SEARCH-MATRIX.md` (UPD-020) | absent | 4 | 5 | 5 | 5 | 4 | 4 | New. Query → owner, tag, authority, slot, relation and visibility matrices; blocker-prefix table; drift register U01–U13. |
| `MASTER-APPENDIX.md` (UPD-010) | absent | 3 | 5 | 5 | 5 | 4 | 4 | New. Registry of every UPD id, tie graph, provenance, glossary. |
| `SYMBOLS.md` (UPD-104) | absent | 4 | 5 | 4 | 5 | 3 | 5 | New. The Update symbol card. |
| `IMPLEMENTATION.md` (UPD-205) | absent | 4 | 5 | 5 | 5 | 4 | 4 | New. Decisions first, already true (with evidence), operations table generated from openapi, Must land, Deferred. |
| `MODULES.md` (UPD-206) | absent | 4 | 5 | 5 | 5 | 5 | 4 | New. Module map and "what another app lifts", backed by `crate/tests/library.rs`. |
| `DRIVE-INDEX.md`, `DRIVE-MASTER.md` (UPD-001, 002) | absent | 4 | 4 | 4 | 5 | 3 | 5 | New. Reading order and the master card. |
| Code (`crate/`, `kpi/`) | –·–·3·–·4·– | – | – | 5 | – | 5 | – | `compile.rs` went from about 1,400 to 1,188 lines. The crate is now a library (`opgrok_concept_update`: `compile`, `crosscheck`, `history`, `views`, `onboard`, `project`, `pdf`, `probes`, `preview`) plus a thin binary. `tests/library.rs` (5 tests) uses only the public API, as a foreign app would. `kpi` derives monthly and quarterly periods (`kpi/tests/monthly.rs`). |

### Rubric per dimension (before → after)

| Dimension | Before | After | Best baseline | Verdict and evidence |
|---|---|---|---|---|
| Product clarity | 4 | **5** | 5 | **Equal.** Golden path plus per-reader views (founder, 3 investors, 2 LPs, observer); monthly cadence runs; restatement path; onboarding from the VDR artifact; the PDF has TRENDS bars where the period-end bar is the certified KPI. |
| Spec precision | 3 | **5** | 5 | **Equal.** U1–U22 action catalog with error copy; 26 typed operations with statuses and idempotency, checked by machine; charter invariants with "Still outside"; enums and blocker prefixes tabled. |
| Modularity | 3 | **5** | 4 | **Above.** A library split with a public API exercised by a foreign-app test; the ERD generated from the grammar with a drift check; the operation table generated from openapi; MODULES.md. |
| Framework consistency | 4 | **5** | 5 | **Equal.** Front matter and a UPD id on every markdown doc; registry, glossary, search matrix and symbol card; derived share via the visibility catalog, with no toggle. |
| Testability | 4 | **5** | 5 | **Equal, and stronger in one place:** every theorem and invariant names its test; the role-force (`forged`) and drift smokes run; 178 Rust tests. VDR names its test files but does not run them in this repository; Update's run here. |
| Readability | 4 | **4** | 4 | **Equal.** Plain prose; SEARCH-MATRIX §0 names one owner doc per question, so other docs link instead of re-pasting. Not scored 5: the markdown set grew from 20 to 28 files, and BINARY and the memo are still long. |

Every dimension now reaches at least the best baseline score.

### (b) Side by side, after

| Update doc | Best baseline | Before | After |
|---|---|---|---|
| README | VDR-000 | weaker | **equal** (adds a Verify section) |
| PRD | preprint PRD + VDR-204 | weaker | **equal** |
| MASTER | VDR-100 | weaker | **equal** |
| APP-MATRIX | preprint APP-MATRIX | mixed | **stronger** |
| LOOP | VDR-202 | mixed | **stronger** (gate conjunction plus a Proof column) |
| PACK | VDR-206 | weaker | **equal** (the owner briefing is not a member yet) |
| SMOKE | VDR-203 §H | weaker | **stronger** (the paths run; role-force included) |
| openapi + IMPLEMENTATION | TRACN-IMPLEMENTATION | weaker | **equal** (adds a mechanical check) |
| ERD | VDR-401 | weaker | **equal** |
| BEHAVIOR | VDR-403 | weaker | **equal** |
| UX-WIRE | VDR-402 | weaker | **equal** |
| state-machine | VDR-404 | mixed | **stronger** (every theorem tied to a test) |
| product memo | Deal-artifacts-tracn | weaker | **equal** |
| REVIEW | VDR-205 | weaker | **equal** |
| Catalogs | VDR contracts | weaker | **equal** |
| SEARCH-MATRIX, MASTER-APPENDIX, DRIVE-* | VDR-020, 010, 001, 002 | missing | **equal** |

### (c) Top 10 ideas stolen, and where they landed

| # | Idea | Source (B = baseline) | Landed in |
|---|---|---|---|
| 1 | Front matter and doc ids on every doc | `B/vdr/docs/**` (VDR-000…410) | every Update `.md` (UPD-000…410); registry in MASTER-APPENDIX §A |
| 2 | Search matrix with a drift register | `B/vdr/docs/SEARCH-MATRIX.md` | `SEARCH-MATRIX.md` §8, U01–U13 |
| 3 | Registry, tie graph, glossary | `B/vdr/docs/MASTER-APPENDIX.md` | `MASTER-APPENDIX.md` |
| 4 | Charter invariants with "Still outside", plus a tests-hold table | `B/vdr/docs/00-charter/MASTER.md` §4 | `MASTER.md` §4–5 |
| 5 | Action catalog and error copy | `B/vdr/docs/10-vdr-tab/design/BEHAVIOR.md` | `design/BEHAVIOR.md` §D, §H |
| 6 | Operation table with statuses, `Idempotency-Key`, `expectedCcv` | `B/vdr/docs/10-vdr-tab/TRACN-IMPLEMENTATION.md` | `openapi.yaml`, `IMPLEMENTATION.md`, openapi check in `validate_schemas.py` |
| 7 | Generated ERD with `--check` | `B/vdr/docs/10-vdr-tab/design/ERD.md` | `inputs/make_erd_md.py`, `build.sh` |
| 8 | Role capability matrix plus derived share and visibility | `B/vdr/docs/10-vdr-tab/contracts/roles.catalog.csv`; `B/preprint/docs/LOOP.md` | `roles.catalog.csv`, `visibility.catalog.csv`, `crate/src/views.rs`, the `permissions:` rule and the `forged` smoke |
| 9 | Supersession and parent chaining | `B/SCHEMA-ERD-FRONTIER-PLAN.md` §2.3; TRACN-IMPLEMENTATION "Deferred" | `crate/src/history.rs`, the `restated` scenario, PACK "History" |
| 10 | Axioms → theorems chain | `B/vdr/docs/10-vdr-tab/design/state-machine.md` | `design/state-machine.md` A1–A5 → T1–T7 |

Also adopted:

- guide cards (VDR-311);
- the symbol card (`B/five-rooms-execution-plan.md`);
- Keep / Drop (VDR-205);
- Before / Event / After / fence and the slot/FAQ overlay (`Deal-artifacts-tracn.md` §5, §7–8);
- two legal starts (VDR-100 §3), as the `onboard` command;
- frontier criteria (FRONTIER-PLAN §4), in PACK;
- the Drive index and master (VDR-001, 002);
- the refuse list and Build-bar copy (VDR-402).

### (d) App-quality gaps from Part 1: status

| Gap | Now | Proof |
|---|---|---|
| Monthly cadence | **closed** | `monthly` scenario; `kpi/tests/monthly.rs` |
| Charts in the PDF | **closed** | vector bars (`crate/src/pdf.rs`); TRENDS and HISTORY pages |
| Compile cross-check | **closed** at compile | 20/20; the `drift` smoke stops on `crosscheck:` (per-write check: U06) |
| Investor-side experience | **closed** as artifacts | `out/packet/views/*.json`, `update-view.schema.json`, UX-WIRE "Reader views" |
| Multi-investor and LP views | **closed** | 3 investors and 2 LPs in the views; LP roll-up |
| Permissions and visibility | **closed** in the room | visibility catalog; the `permissions:` rule; the `forged` smoke (real auth: U01, U02) |
| History and supersession | **closed** | `history.rs`; `restated` scenario; packet `version`, `supersedes`, `history[]` |
| Asks lifecycle | **closed** | `ask_lifecycle` (open, in_progress, carried with `carried_from`, fulfilled, withdrawn); `ask.schema.json` |
| Onboarding from the VDR room | **closed** | `onboard` command; `out/onboarding/*.json` |
| Generated ERD | **closed** | `make_erd_md.py --check` |
| Module and API surface | **closed** | library split; `tests/library.rs`; MODULES.md |

### Remaining gaps, and why each remains

| Id | Gap | Why it is not closed here |
|---|---|---|
| U01 | The source column of a room note is trusted as its author | Real authentication needs an identity provider. That is outside a box-only concept. |
| U02 | Reader views are files, not authorized HTTP responses | No server is in scope; openapi specifies 403 and 404 for when one exists. |
| U03 | The VDR deal artifact's signer is not verified | No signing keys exist in this repository. |
| U04 | Mode 3 is a replay fixture | The no-xAI rule: no live model calls. |
| U05 | In the monthly room, 7 of 10 replay sentences are rejected because they cite q3 ids | The replay fixture was recorded for the quarterly room, and re-recording needs a live model (U04). The rejection is the correct, safe behaviour. |
| U06 | The cross-check runs at compile, not on every write | No write API is running (U02). |
| U07 | Readers are not notified of a supersession | No delivery channel is in scope. |
| U08 | No SQL is generated from the grammar | The ERD is generated; SQL is a frontier-plan follow-on. |
| U09 | TLC has not been run on `ToolDoc.tla` | Neither TLC nor Java is installed on the box. |
| U10 | Frames come from the static preview; reader views have no frame; the preview does not print the canvas ratio | Frames would need a reader-view preview page; deferred. |
| U11 | USD only | No FX source among the fixtures. |
| U12 | The PDF uses base-14 fonts, with no accessibility pass (no tagged PDF) | Needs a font-embedding and tagging pass in `pdf.rs`. |
| — | Live feeds (bank, billing) are not built | Fixtures only, by design of the concept stage. |
| — | S0 envelopes carry wall-clock timings, so `out/envelopes` and `out/runs` bytes vary between runs | Shared Mode 2 code, outside this concept. The packet, certificates and letter are stable. |
| — | c76 (`m2.quote.in_bytes`) binds the **previous** build's `out/sources/source.json`, so the outputs reach a fixed point only on the second build after a change | The shared S0 suite defaults the quote circuit's source pack to `docs/out/sources/source.json` (`modes/mode2-runtime/src/s0/suite.rs`), and puts `source_pack_sha256` in the envelope input. Mode 1's `rule_holds` params (`modes/mode1-feeds/src/verify.rs`) have no field to pin a different pack. The fix is a `source_pack` param in shared Mode 1 code plus a pinned pack in the intake; that touches code other apps use, so it was left for a separate change. The uploaded outputs are at the fixed point. Certificates also carry `git_commit`, so a new commit changes every certificate, by design. |
| — | The pack certificate names no schema hashes | FRONTIER-PLAN §4 asks for them; this needs a field change in the shared certificate format. |
| — | The owner briefing is not a pack member | It is a doc, not an output of compile; deferred. |
| — | The ILPA 2026 template is not final | External. |
| — | D-6 is informational only | It is a heuristic, not a blocker, by design. |

## Part 3: north star, the aha story and constructive framing

Written on 4 October 2026 at about 13:50 PT, after the docs pass committed at 13:39 PT (`ddf6826`, `74c8d02`, `8200e21`) and four full builds against that HEAD. The ask was to describe the app's behavior in terms of what ultimate success looks like for the people who use it, so the docs also read as a PRD for a company raising money. The pass is additive: no doc ID, invariant, slot row, table row, blocker prefix or test reference was removed or renamed.

### What changed, per doc

| Doc | Change |
|---|---|
| `README.md` (UPD-000) | New §What success looks like: founder, investor, LP and fund end states, each tied to the behavior that produces it and to what is shown today. New §The aha: Ferrow closes Q3, a worked story built only from the fixtures. Navigate-to gains rows for success and for the road ahead. |
| `PRD.md` (UPD-102) | New §Product intention and §What success looks like (N1–N7, each with behavior, doc IDs and measures). New §Success measures (S1–S15), each marked Measured or Target. New §The road to success, which maps U01–U13 and the other open gaps to what closing each one makes possible. |
| `BRIEFING.md` (UPD-101) | New §What success looks like for you. "About ten minutes" is now labelled as a goal that has not yet been timed with a real founder. The refusals are framed as protecting the founder's word. |
| `MASTER.md` (UPD-100) | §1 gains "What success looks like". Every invariant 4.1–4.12 gains a *So that* clause; Held by and Still outside are unchanged. §7 says each missing piece is a step on the road, with pointers to PRD and SEARCH-MATRIX §8. |
| `APP-MATRIX.md` (UPD-103) | Utility gains a success paragraph. A *So that* column on the frame, reader, stop-path (with the next step), function and checksum-event tables, and a *so that* clause on each golden-path step. |
| `LOOP.md` (UPD-200) | A *So that* column on the room-tool table, and a gate-term table that gives each conjunct of the seal its outcome. |
| `design/BEHAVIOR.md` (UPD-403) | §H error copy: every message now names the next step that clears it. The prefixes are unchanged. |
| `SEARCH-MATRIX.md` (UPD-020) | §0 gains four queries (success, measures, the story, the road). §1 gains the tags north-star, success-measures, aha-story, so-that and road-to-success. §8 is framed as the road. §9 gains three quick answers. |
| `MASTER-APPENDIX.md` (UPD-010) | Registry tags, two tie-graph lines, and glossary entries for north star, success measure, usefulness and the time-to-seal proxy. |
| `DRIVE-INDEX.md`, `DRIVE-MASTER.md` (UPD-001, 002) | The reading order starts with the success section, the story and the PRD intention. |

### Facts checked against the fixtures while writing

- The refuted runway claim is **c26** (`update.c26.stated-runway`, the draft's 18.0 months). The brief named c75. **c75** is `update.c75.letter-numerals-bound`: it is certified on the canonical room and refuted only in the `drift` smoke. The docs use c26.
- The sealed VDR packet carries no runway figure. The runway contradicts the founder's draft (`e.c.st.runway`, −2.2 months) and the sealed Q2 update (`e.c.q2.runway`, 20.8 vs 20.6). The contradiction with the VDR is ARR (`e.c.vdr.arr`, $1,560,000 vs $1,488,000). The story says exactly this.
- Part 2 says "123 of 137 sentences backed". The 137 are ERD elements (55 nodes + 82 edges), not sentences. Part 2 is left as written; the PRD (S1) and the glossary say "elements".
- The time-to-seal measure (S8) is a proxy: owner-only decisions and hand-typed KPI figures per sealed period. No session has been timed.

### Checks run on this pass

| Check | Result |
|---|---|
| `env -u XAI_API_KEY build.sh --baseline …/APPENDIX` (×4 against the docs HEAD) | exit 0 each time |
| APPENDIX parity check (`opgrok-m4` inside `build.sh`) | **APPENDIX parity READY, 16 of 16**; Q4 now checks 114 local links (108 before) |
| Certificates | 83: 81 certified, 1 refuted (c26, intended), 1 inconclusive (c04, intended) |
| Cross-check; packet | 20 of 20; sealed, 17/17 required, 4 contradictions kept, 7 gaps |
| S0 suite (`opgrok-m2 suite`) | 10 of 10 PASS; usefulness 0.898 (123 of 137 elements), backed vs generated 0.953 |
| Smoke | 8 of 8 PASS, each scenario byte-stable across two runs |
| Schemas | 101 instances against 10 schemas, 0 errors; openapi 26 operations, 0 problems; ERD matches the grammar |
| `cargo test --workspace --locked` | 178 passed, 0 failed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo fmt --all -- --check` | clean; clean |
| `opgrok-mode-gate check`, plain and with `SUPERGROK_BASELINE_DIR`; `roadmap-md --check` | PASS, PASS (R14 checked); in sync |
| `tests/test_opgrok.py` (offline, no key) | 61 passed |
| `tests/test_harness_contract.py` | fails at line 450 (a manifest path on this box). This is the pre-existing environmental failure recorded in `docs/ARCHITECTURE_MODES.md`; it is unrelated to this concept, and the earlier passes did not count it either. |
| Baseline | `diff -r APPENDIX.orig APPENDIX` empty; M4-RO PASS |
| Fixed point (the 111 files of Part 2) | Build 1 after the doc commits differs from build 2 in all 83 certificates and the files that carry their hashes: build 1 ran before the tree was dirty, so its `git_commit` has no `-dirty` suffix. Build 2 differs from build 3 only in c76 and `CERTIFICATE.json` (U13). Build 3 equals build 4. The same cycle was repeated after this Part 3 commit, and its outputs were committed at the fixed point (PASS-LOG). |

### Readability re-score

| Doc | H before | H after | Why |
|---|---|---|---|
| `README.md` | 5 | 5 | It was already easy to read. A reader now meets the outcome (line 22) and a worked example (line 36) before the machinery. |
| `PRD.md` | 4 | **5** | The intention and the end states come first, and every claim in the measures table is marked Measured or Target. |
| `BRIEFING.md` | 5 | 5 | Success is now stated in the founder's terms, in five bullets. |
| `MASTER.md` | 4 | **5** | Each invariant now opens with why it matters to a reader, and then gives the rule. |
| `APP-MATRIX.md`, `LOOP.md` | 4 | 4 | The *So that* columns help, but they make two already wide tables wider. |
| `design/BEHAVIOR.md` | 4 | 4 | Every error now points to its next step. The rest of the doc is unchanged. |

**Readability, as a dimension: 4 → 4.** The north-star sections and the story do improve reader orientation. Before this pass, the first concrete outcome a reader met was the golden-path table, and the first worked example was APP-MATRIX §Process, as a story, near the end of the fourth doc in the reading order. Now both sit in the first 50 lines of the README. The PRD opens with the intention, and DRIVE-INDEX, SEARCH-MATRIX §0 and DRIVE-MASTER all send a newcomer there first. A reader can get the "aha" from two sections without opening the other 26 files. The score stays at 4 for the reason Part 2 gave: the set is still 28 markdown files, BINARY and the Visible-and-Dealum memo are still long, and this pass made two tables wider. Two things would earn a 5: a one-page "start here" that replaces the first three reading-order steps, and splitting the memo.

**Product clarity stays at 5**, and it is now stated the way an investor reads a PRD: intention, end states, measures, then the road.

### Remaining gaps

These are unchanged and are now listed in PRD §The road to success as steps toward the end states:

- no real auth or server (U01, U02, U06);
- a replay-only Mode 3 (U04, U05);
- no live feeds;
- the VDR signer is not verified (U03);
- no reader notification (U07);
- TLA+ is not model-checked (U09);
- the c76 fixed-point dependency (U13);
- SQL, FX, PDF accessibility and real-app frames (U08, U11, U12, U10).
