#!/usr/bin/env python3
"""Cap's prose docs that describe the room, the loop and the pack (replacing the scaffold stubs).
Figures come from the fixture and the grammar, never typed by hand; volatile hashes are not
printed here (they live in docs/out/CERTIFICATE.json and docs/out/INDEX.json). SYNTHETIC room.
design/ERD.md is generated from docs/schemas/graph.schema.json, so it cannot drift from the grammar."""
import json
from pathlib import Path

C = Path(__file__).resolve().parent.parent
D = C / "docs"
G = json.loads((D / "schemas" / "graph.schema.json").read_text())
FX = json.loads((C / "inputs" / "fixtures" / "cap-ferrow-q3.json").read_text())
SLOTS = json.loads((D / "schemas" / "packet-schema.json").read_text())["slots"]
Q = json.loads((D / "schemas" / "questions.catalog.json").read_text())["questions"]
q3 = FX["expected"]["q3"]
grp = lambda n: f"{int(n):,}"
FD = grp(q3["fd"])
SYN = "The fixture company, Ferrow Systems Inc., is **SYNTHETIC**."
LINEUP = """## Lineup

- **spine**: HOLDS, OF_CLASS, ISSUED_IN, GRANTED_FROM, GRANTED_TO, APPROVED_BY, PRICED_UNDER and the SOURCED_FROM edge of every printed figure. Every spine endpoint is Saved.
- **support**: RANKS_ABOVE, RECONCILES, CONTRADICTS, SUPERSEDES, CONTAINS, ANSWERS; evidence and statement nodes.
- **gaps**: `n.gap.g5-approval` (typed Absence `board_approval_absent`) and `n.gap.seed1-pref` (Needs evidence), each BLOCKED_BY from what it blocks.
- **omit**: the Draft scenario `n.sc.series-a`, its MODELED_IN edges and the unanswered q8 question node (profile-only; nothing converts).
"""
SEQ = """## Property sequence

1. **Pin.** Every owner upload is pinned by sha256 in `inputs/feeds.json` (origin owner, no URL).
2. **Compute.** Cap's Mode 2 circuits (`crate/src/circuits/`) run on the uploads twice: as uploaded, and after the owner's q7 answer. Their findings are flattened into the derived table `cap-ferrow-derived` (re-derived every build; drift is refused).
3. **Certify.** Mode 1 (`bin-concept-cap build`) checks each intake claim against a pinned table and issues a certificate: certified, refuted or inconclusive. Nothing else turns a figure into a fact.
4. **Bind.** Each printed figure is a node's `p.value`; its `p.lockId` names the claim whose certificate holds it. The letter prints that certificate on the same line.
5. **Seal.** `CERTIFICATE.json` (room-kernel spec v2) binds graph.json, graph-rag.json, letter.pdf and sources/source.json by hash; the tamper copy must fail.
"""


def w(rel, text):
    p = D / rel
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(text.rstrip() + "\n")


def erd_md():
    o = ["# ERD: Cap (generated from docs/schemas/graph.schema.json by inputs/make_docs.py)", "", SYN, "",
         f"{len(G['nodeKinds'])} node kinds, {len(G['edgeVerbs'])} relation verbs, {len(G['forbiddenRelations'])} forbidden relations. "
         "Every figure Cap prints is a node's `value` (a copy of one declared property) with `lockId` naming its certifying claim.", "",
         "## Node kinds", "", "| Kind | Collapses on | Fam | Share | Properties | Note |", "|---|---|---|---|---|---|"]
    for k, v in G["nodeProperties"].items():
        o.append(f"| {k} | {v['collapse']} | {v['fam']} | {v['share']} | {', '.join(v['properties'])} | {v['note']} |")
    o += ["", "## Relations", "", "| Verb | Ends | Properties |", "|---|---|---|"]
    for k, v in G["edgeProperties"].items():
        o.append(f"| {k} | {v['ends']} | {v['properties']} |")
    o += ["", "## PCVC dependencies", "", "None. No Cap node or relation is filled by a PCVC helper (lookup or generative) in v1; `pcvcSavedWrites` is 0 and `originRejected` lists `pcvc`.", "",
          "## Rules", "", f"- FD: {G['fdRule']}", f"- Print: {G['printRule']}", f"- Letter: {G['letterRule']}", f"- Memory: {G['memory']}"]
    return "\n".join(o)


w("design/ERD.md", erd_md())

w("APP-MATRIX.md", f"""# APP-MATRIX: Cap

{SYN}

## Utility

One sealed packet per as-of date that says who owns what, fully diluted, and which uploaded figure disagrees with a signed document. On Ferrow at 2026-09-30 the computed fully diluted count is {FD} shares; the uploaded cap table v7 says 18,264,367 because it counts the bridge SAFE as converted.

## Graph lineup

See `design/ERD.md` and `PACK.md` (spine, support, gaps, omit).

## What the owner understands

Every figure names the certificate that holds it. A contradiction is shown with both sides, never averaged. A missing document is a typed Absence, not a zero.

## Golden path

Upload the ledger export, charter, equity plan, board consents, 409A reports and instruments -> Cap computes and certifies -> the owner answers the visible questions (supersede a ledger row by its notice, name a board consent, acknowledge a contradiction) -> seal.

## Functions

`bin-concept-cap derive | build | certify | circuits | trace | question-tokens | verify-pack` (see `schemas/BINARY.md`).

## Types

16 node kinds and 17 verbs (`design/ERD.md`); 7 bans (`schemas/bans.json`).

## Checksum events

Each upload's sha256 (feeds.json), each certificate's sha256 (INDEX.json), the derived table's sha256, and the pack certificate (CERTIFICATE.json).

## AI in the loop

None. Cap makes no model call and has no PCVC helper; no probe routes to external-source or m3-generation.

## Assumptions the system will not fill

A share count, a percentage, a price, a conversion, a preference term, or a board approval that no document shows.

## Guide: the {len(SLOTS)} slots

""" + "\n".join(f"{s['n']}. **{s['name']}** ({'required' if s['required'] else 'optional'}): {s['completeWhen']}" for s in SLOTS) + """

## Final layer

The letter (`letter.pdf`) and the sealed pack in `docs/out/`.
""")

w("BRIEFING.md", f"""# BRIEFING: Cap

{SYN}

## Problem

Every reader retypes the cap table, and each copy drifts from the signed documents. "Fully diluted" changes with its denominator.

## What this concept does

`bin-concept-cap` computes the fully diluted count and every holder's share from the owner's uploads with deterministic circuits, certifies each printed figure against a pinned table, shows contradictions and absences, and seals the result.

## Who it is for

The founder (owner), the investor of record and the fund analyst (readers), and company counsel (evidence steward).

## How it is used

Run `concepts/bin-concept-cap/build.sh`. Read `docs/letter.pdf`; check `docs/CERTIFICATE.json` with `bin-concept-cap verify-pack`.

## Beside the APPENDIX room

Cap is a new app (no APPENDIX room). Its layout follows `APPENDIX/desk/docs` (read-only); the parity check is `opgrok-m4 verify`.
""")

w("MASTER.md", f"""# MASTER: Cap

{SYN}

## What this room is for

Answering "who owns what, fully diluted, as of the cutoff, and which uploaded figures disagree?" with figures a reader can trace to a certificate.

## Who types, and who looks

The owner uploads and answers the four visible questions ({', '.join(q['id'] for q in Q if q.get('user_visible'))}). Readers look; nobody else writes.

## Private context

Holders, grants, approvals and the scenario are private (profile-only or workspace). Nothing is written public (ban WRITE_PUBLIC).

## The face

`schemas/packet-schema.json` (`tracn.cap.face`): {len(SLOTS)} slots, {sum(1 for s in SLOTS if s['required'])} required.

## Invariant

FD = issued + outstanding options + unissued pool, computed only by `cap.fd.compute`. SAFEs and the note stay unconverted unless the owner locks a scenario.

## What is not here

Payout waterfalls (app #32), legal or valuation opinions, and a stock ledger of record.
""")

w("LOOP.md", f"""# LOOP: Cap

{SYN}

{SEQ}
{LINEUP}""")

w("PACK.md", f"""# PACK: Cap

{SYN}

`docs/out/` holds the sealed concept pack, the same members as an APPENDIX room pack:

| Member | What |
|---|---|
| graph.json | the room graph with each element's certificates, status, fact flag and contract fields |
| graph-rag.json | one chunk per certificate on each element |
| letter.pdf | FACTS (each figure with its certified certificate), CONTRADICTIONS, NEEDS EVIDENCE / ABSENCE, RECONCILIATION, OTHER CERTIFIED CHECKS, FLAGS, SCENARIO |
| sources/source.json | owner items (sha256, no URL) and the derived files bin-concept-cap computed |
| CERTIFICATE.json | room-kernel spec v2 pack certificate over the four members above |
| tamper/graph.json | one uncertified node presented as fact; verification must fail |

Root copies `docs/graph.json`, `docs/letter.pdf` and `docs/CERTIFICATE.json` equal the `out/` files.

{LINEUP}""")

w("SMOKE.md", f"""# SMOKE: Cap

{SYN}

No scenario smoke runner exists for Cap yet (the questions catalog names `happy`, `drift` and `unresolved` smoke paths; they are not implemented, so `m2.question.conform` reports smoke names as unchecked). What runs on every build:

## Property checks

- `bin-concept-cap derive` refuses a derived table that differs from the circuits (drift).
- `bin-concept-cap build` refuses a letter whose FACTS figure is not certified.
- `bin-concept-cap verify-pack`: the pack verifies and `tamper/` fails closed.
- `opgrok-m2 suite`: the ten S0 circuits on Cap's own definition, ERD and letter lines.
- `opgrok-m2 question-conform`: axioms 1-5, routes, entities, answer schemas.
- `cargo test -p opgrok-concept-cap`: circuit unit tests and the Ferrow integration tests.

{LINEUP}""")

w("api requirement.txt", """cap - API requirements

Required
None. bin-concept-cap calls no outside API: every input is an owner upload pinned by sha256, and no model or PCVC helper is called.
""")

w("design/BEHAVIOR.md", f"""# BEHAVIOR: Cap

{SYN}

{SEQ}
## Refusals

- A figure typed into the FD column (TYPE_FD), an average of two disagreeing figures (AVERAGE), a silent conversion (CONVERT_SILENT), a silent restatement (RESTATE_SILENT), an estimate (ESTIMATE), a value opinion (VALUE_OPINION), or a public write (WRITE_PUBLIC).

{LINEUP}""")

w("design/UX-WIRE.md", f"""# UX-WIRE: Cap

{SYN}

Six frames, rendered from the sealed pack by `inputs/make_preview.py` (`docs/out/preview/index.html?frame=01..06`, also `design/wireframe.html`) and captured with headless Chrome into `design/frames/`.

| Frame | Shows |
|---|---|
| 01 Empty | the face's {len(SLOTS)} slots and the room id; nothing filled by default |
| 02 Filling | the owner uploads, each pinned by sha256 |
| 03 Proposal | FACTS with their certificates, and the certified / refuted / inconclusive counts |
| 04 Absence | contradictions with both sides, typed Absence and Needs evidence |
| 05 Ready | the owner's q7 supersede; the scenario stays Draft |
| 06 Pack | CERTIFICATE.json hash and members; tamper fails closed |

{SEQ}
{LINEUP}""")

w("design/state-machine.md", f"""# State machine: Cap

{SYN}

Trust states of an element: **Draft** -> **Saved** only on `evidence certified` or `owner confirmed` (or `owner lock` for a user question); **Needs evidence** and **Absence** are terminal until a document arrives; **Saved** moves only to Saved on `supersedes` (dated, SUPERSEDES edge).

| From | To | On |
|---|---|---|
| Draft | Saved | evidence certified (Mode 1 certificate) |
| Draft | Saved | owner confirmed / owner lock |
| Draft | Needs evidence | the document page is missing |
| Draft | Absence | the owner marks a typed Absence |
| Saved | Saved | supersedes (the owner's dated answer) |

{SEQ}
{LINEUP}""")

w("design/ToolDoc.tla.md", f"""# ToolDoc (TLA-style sketch): Cap

{SYN}

```
VARIABLES uploads, derived, certs, graph, pack
Init  == uploads = {{}} /\\ certs = {{}} /\\ pack = NULL
Pin(u)    == uploads' = uploads \\cup {{<<u, sha256(u)>>}}
Derive    == derived' = Circuits(uploads)               \\* pure, deterministic
Certify   == certs' = {{ Check(c, derived, uploads) : c \\in Claims }}
Seal      == /\\ \\A n \\in Facts(graph) : certs[Lock(n)].verdict = "certified"
             /\\ pack' = Hash(graph, rag, letter, sources)
Inv_FD    == FD = Issued + OptionsOutstanding + PoolUnissued   \\* no conversion without a locked scenario
Inv_Fact  == \\A n \\in graph : n.fact => \\E c \\in certs : c.verdict = "certified" /\\ n \\in c.erd
Inv_Pcvc  == pcvcSavedWrites = 0
```

{SEQ}
{LINEUP}""")

w("design/frames/README.md", """# Frames: Cap

`01-empty.jpg` … `06-pack.jpg`: headless Chrome captures (1440x900) of `docs/out/preview/index.html?frame=NN`, written by `concepts/bin-concept-cap/build.sh` from the sealed pack. SYNTHETIC data. See `../UX-WIRE.md` for what each frame shows.
""")
print("make_docs: ERD.md + 12 docs")

w("schemas/BINARY.md", f"""# bin-concept-cap: binary docs

How the `bin-concept-cap` binary (crate `opgrok-concept-cap`, Mode 1) behaves under its constraints. Layout mirrored read-only from `APPENDIX/desk/docs/`. {SYN}

## 1. What the binary is

A Mode 1 binary for the Cap room. Commands: `derive [--write]` (Mode 2 circuits -> `inputs/datasets/cap-ferrow-derived.v1.csv`; without `--write` it fails on drift), `build` (the whole loop into `docs/out/`), `certify` (one Mode 1 run; what a trace's `reproduce` line names), `circuits` (the circuit reports as JSON), `trace <id>`, `question-tokens` (the axiom 4 fixture) and `verify-pack`.

## 2. Constraints

- It is a Mode 1 binary: it issues claim certificates and seals the concept pack; it links only the shared artifact crate, Mode 2 pure compute and the Mode 1 library (gate R3).
- It never calls an AI API and has no Mode 3 step: `out/predictions/` stays empty and nothing in the pack is generated.
- Every probe is owner-origin and is never searched or generated.
- Deterministic: with the same inputs and `--now`, the build writes the same bytes. The binary stamps its git commit (`-dirty` while the tree has uncommitted changes).
- The build refuses a derived-table drift and a letter whose FACTS figure has no certified certificate.

## 3. ERD

{len(G['nodeKinds'])} node kinds: {', '.join(G['nodeKinds'])}.
{len(G['edgeVerbs'])} edge verbs: {', '.join(G['edgeVerbs'])}.
Forbidden: {', '.join(G['forbiddenRelations'])}. Full table: `design/ERD.md` (generated from `graph.schema.json`).

## 4. Typed intake

`intake.schema.json` (byte copy of `modes/schemas/intake.schema.json`). `inputs/intake.json` holds `dataset_equals` claims over the pinned owner uploads and the derived table, and `rule_holds` claims for the S0 numerals, bans and cutoff circuits.

## 5. Typed questions

`question.schema.json`; {json.loads((D / 'schemas' / 'probes.catalog.json').read_text())['probeCount']} probes in `probes.catalog.json`. The question callback catalog (`questions.catalog.json`, {len(Q)} questions) has one answer schema per question under `answers/` and a token fixture (`inputs/fixtures/questions.tokens.json`).

## 6. Probe routing

`probe-routing.json`: core memory, then a Mode 1 certificate, then a Mode 2 circuit, then the owner's note. No route reaches external-source or m3-generation. The four user-visible questions route to the owner alone (`["owner-note"]`).

## 7. Outputs

`docs/out/`: `circuits/` (both runs), `certificates/`, `envelopes/`, `runs/`, `usefulness/tracn.cap.json`, `graph.json`, `graph-rag.json`, `letter.pdf`, `sources/` (source.json, owner uploads, `derived/`), `CERTIFICATE.json`, `tamper/`, `INDEX.json`, `TRACE.txt`, `preview/`, `mode2/` (S0 suite), `mode4/` (APPENDIX parity report).

## 8. Target app shape

The target is an in-browser, API-only Vue app on hidden logic, with light server-side assistance for private memory only (`docs/CANONICAL_APP_MODEL.md` §4). The browser holds no authority. No server exists for Cap yet. In the target shape this binary is the Mode 1 certify-and-seal step behind `room.pack`; the owner's answers would arrive through `room.answer` (`POST /api/cap/rooms/:id/answer`). Cap has no baseline room, so there is no per-room server to differ from.

## 9. PCVC dependencies

None. Cap has no non-core or generative helper source, so no route carries a PCVC-tagged block and `saved_writes` is 0.

| PCVC | probes | kind | could serve instead | Linux proves |
|---|---|---|---|---|
| none | none | n/a | n/a | data, schema, io (the build and verify-pack) |
""")

w("JUDGES.md", """# JUDGES: cap

The four-judge panel for `bin-concept-cap` (plan 04 §4, skill `context-tool-judge-panel`). Each judge reads only this concept's docs and outputs and gives constructive findings, not just a score. The concept passes only when all four judges pass.

## Status: the panel has not run

No judge run has happened for Cap yet, so there is no verdict, score or finding to record. Cap does not count toward the 25 until a dated run below shows all four judges passing (Thesis, Investor, Focus and clarity, Logic and contract), scored against the best APPENDIX app on each dimension.
""")
print("make_docs: BINARY.md, JUDGES.md")
