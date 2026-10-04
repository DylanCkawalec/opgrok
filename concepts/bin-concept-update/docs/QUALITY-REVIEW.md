---
doc_id: UPD-030
title: "Quality review: Update against VDR and the five rooms"
status: canonical
authority: self-review of this concept only; the APPENDIX baseline is read-only and is not edited
layer: review
tags: [review, rubric, baseline, gaps, steal]
summary: "A scored critical review of every Update document against the strongest baseline documents, the ideas taken from VDR and the rooms, and the app-quality gaps. Part 1 is the review before any edit; Part 2 is the re-score after the fixes."
references:
  - UPD-000 README.md
  - UPD-020 SEARCH-MATRIX.md
  - UPD-205 REVIEW.md
---

# Quality review: Update (app 7)

Part 1 was written on 4 October 2026, between 08:11 and 08:24 PT, before any file changed. Part 2 is the re-score after the fixes. Every quote below is from a file read in full, with its line numbers. **B** means `/workspace/bot/APPENDIX-baseline/APPENDIX` (read-only).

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
| `design/ERD.md` | 3 | 4 | 3 | 4 | 2 | 4 | The Kinds table (L35-50: Collapses on \| Fam \| Share \| pcvc \| Count) equals desk's "Spine and collapse". **L3 falsely says "It is generated from `inputs/make_catalogs.py`"**: no script writes ERD.md. VDR-401 is generated and fails on drift (`--check`). L84 admits that compile does not cross-check `p.value`. |
| `design/BEHAVIOR.md` | 3 | 3 | 2 | 4 | 3 | 4 | Act \| Who \| Result has 13 rows (desk has 8). VDR-403 has five owner goals, a room-state table, a slot-state machine, action catalog B1-B21 (API writes, PCVC), a "PCVC may not" list, scenarios and an error copy table. BEHAVIOR has none of these. |
| `design/UX-WIRE.md` | 3 | 2 | 2 | 4 | 2 | 4 | Trust pills (L5-10) and "no use average control" (L16) are good. There are no comprehension rules, chip colours, progress line or Build-bar copy (disabled, enabled, running, done), and no "What we refuse to put on the screen" list (VDR-402 has all of these). The investor and LP views get one sentence (L26). |
| `design/state-machine.md` | 3 | 4 | 3 | 4 | 3 | 4 | The transitions (L10-25) cover conflict, absence and stopped, which is richer than desk. The invariants (L31-36) name no claim or test, except C-CU2. There is no superseded state, restatement path or next-period open. |
| `design/ToolDoc.tla.md` | 2 | 4 | 3 | 4 | 2 | 3 | It honestly says "TLC has not been run". It is stronger than desk's list of names. |
| `design/frames/README.md` | 3 | 3 | 3 | 4 | 4 | 4 | The frames are generated from the build, which is honest provenance. It lacks desk's per-frame narrative paragraphs and VDR-410's "Contract interpretation" column. |
| `design/Visible-and-Dealum-to-TRACN.md` | 5 | 3 | 3 | 4 | 3 | 4 | It mirrors Deal-artifacts-tracn, but the rename table (§3) has no **"Must not be treated as"** column. §4 systems is a list, not Owns \| Does not own. §5 stages lack Before / Event / After / fence. §6 windows lack Writes \| Does not write. The §13 solidity checklist is 8 of 11. |
| `schemas/BINARY.md` | 3 | 4 | 3 | 4 | 4 | 4 | It is clear about constraints and outputs. It has **no module or API-surface section**: nothing says which crate function another app can lift. |
| `schemas/PROBES-AND-PCVC.md` | 3 | 5 | 4 | 5 | 5 | 4 | Its 40-row Probe \| Origin \| Property \| Order \| Resolved at \| State \| pcvc table, with resolution evidence, is **stronger than any baseline probe doc**. |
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
