# bin-concept-update — binary docs

This document describes how the `bin-concept-update` binary (crate `opgrok-concept-update`, Mode 1) behaves under its constraints. It also covers its Mode 2 crate, `opgrok-concept-update-kpi`. The layout follows `APPENDIX/desk/docs/`, which is read-only. All data is SYNTHETIC.

## 1. What the binary is

It is Update (app 7), the room where a founder produces the periodic investor update. The binary:

1. pins the owner's exports (bank, billing, GL, HRIS, CRM) by sha256
2. re-derives every KPI with integer Mode 2 circuits
3. certifies each figure in the founder's draft against those exports
4. keeps every disagreement as a CONTRADICTS edge with both figures
5. compiles a sealed update packet (JSON, CSV, PDF) and an LP roll-up row, or a STOP record that names the blockers

The last sealed update and the sealed VDR deal artifact are recalled from memory by content hash. Restating either one is a CONTRADICTS edge, never an edit.

Commands: `build`, `derive`, `compile`, `smoke`, `certify`, `trace`, `verify-pack`. `concepts/bin-concept-update/build.sh` runs the whole loop:

```text
make_catalogs -> make_schemas -> make_inputs -> derive --write (Mode 2, 4 scenarios)
  -> opgrok-m3 predict --replay (hand-written fixture; no network, no xAI)
  -> build (Mode 1 certificates, packet, LP roll-up, usefulness, sealed pack, preview)
  -> smoke (4 scenarios) -> verify-pack -> validate_schemas -> S0 suite (10 generic circuits)
  -> frames (headless Chrome) -> Mode 4 verify (read-only baseline)
```

## 2. Constraints

- It is a Mode 1 binary. It issues claim certificates and seals the concept pack. It links only `opgrok-circuit-artifact`, `opgrok-mode1-feeds`, `opgrok-mode2-runtime` and its own Mode 2 crate (gate R3). It never links Mode 3.
- It never calls an AI API. The narrative is a Mode 3 prediction replayed from `inputs/m3-reply.replay.json`. It is shown as GENERATED, a prediction, never a fact, and the pack certificate has `generatedSavedWrites` 0.
- KPI math is integer: money in cents, runway and growth in tenths. A missing month is a typed `missing` and is never interpolated.
- Two figures are never averaged, a sealed figure is never edited, and no helper-made figure enters the graph. `schemas/bans.json` lists every ban. The refusal fixtures cover AVERAGE, RESTATE_SILENT, a forecast node with pcvc origin, a hedge token, an unbound numeral and a late export, and each one fails closed.
- The cut-off is the only clock. The packet carries no wall-clock time, so the same inputs give the same bytes.
- Owner-origin probes are never searched or generated.

## 3. ERD

There are 14 node kinds, 20 allowed verbs and 4 forbidden verbs. `design/ERD.md` has the diagram and the table of kinds with their collapse keys, share and pcvc. The instance graph is `out/graph.json`: 53 nodes and 80 edges. `schemas/graph.schema.json` declares the node kinds, the properties, the edge verbs, the record shape `[id, kind, fam, trust, share, key, name, p]`, the allowed origins (owner, memory, tracn) and the rejected origins (model, pcvc).

## 4. Typed intake

- `intake.schema.json` is the shared Mode 1 intake. It is a byte copy of `modes/schemas/intake.schema.json`.
- `update-intake.schema.json` is the room intake: room block, pinned exports, draft figures, answers, asks, acknowledgements and absences.

The instance is `inputs/update-intake.json`. `inputs/validate_schemas.py` validates 34 instances against 8 product schemas during the build. That step runs only when Python has `jsonschema` (`PYTHON_JSONSCHEMA`).

## 5. Typed questions

- `question.schema.json` and `probes.catalog.json` hold 40 probes behind 28 face questions, 17 of them required.
- `investor-question.schema.json` is the in-room investor Question, answered once and remembered.
- `ask.schema.json` is a typed ask (intro, hire or help).
- `kpi.catalog.json` (`kpi-catalog.schema.json`) gives each of its 11 KPI rows a formula, a circuit, a constraint, its checks, its absence codes, and its Visible, Dealum and ILPA analogs.

## 6. Probe routing

`probe-routing.json` sets the order: core memory, then a Mode 1 certificate, then Mode 2 compute, then an external source (pcvc lookup), then an owner note entered by the user or an MCP client, then Mode 3 generation. Mode 3 is last and never saved. `PROBES-AND-PCVC.md` has the full table and the resolution counts for this build:

| Resolved at | Probes |
|---|---|
| owner note | 17 |
| core memory | 7 |
| Mode 2 | 7 |
| Mode 1 | 3 |
| external Draft | 3 |
| generated Draft | 2 |
| Needs evidence | 1 |

## 7. Outputs

| Path | What |
|---|---|
| `out/packet/update-packet.{json,csv,pdf}` | The sealed packet (`update-packet.schema.json`), or `STOP.json` (`update-stop.schema.json`) |
| `out/packet/lp-rollup.{json,csv}` | The investor-side projection (`lp-rollup.schema.json`) |
| `out/graph.json`, `out/graph-rag.json`, `out/letter.pdf` | The pack graph and the letter (FACTS and CONTRADICTS lines) |
| `out/certificates/` | Claim certificates: 74 certified, 1 refuted, 1 inconclusive |
| `out/envelopes/` | Mode 2 envelopes |
| `out/CERTIFICATE.json` | The pack certificate. `verify-pack` checks it, and `out/tamper/` fails closed |
| `out/smoke/` | The four smoke scenarios, each compiled twice and compared byte for byte |
| `out/mode2/` | The S0 suite: ten generic circuits run on Update's own definition, all PASS |
| `out/mode4/` | The Mode 4 readiness report |
| `out/usefulness/` | ERD usefulness: 119 of 133 elements backed |
| `out/preview/index.html` | The preview that the frames are rendered from |

## 8. Target app shape

The target is an in-browser, API-only Vue app on hidden logic, with light server-side help for private memory only (`docs/CANONICAL_APP_MODEL.md` §4). The browser holds no authority and computes no KPI. It calls the methods in `openapi.yaml`:

- `update.open`, `update.intake_block`, `update.derive`, `update.route`, `update.answer_save`
- `update.conflicts`, `update.acknowledge`, `update.question`, `update.ask`, `update.helper`
- `update.compile`, `update.lp_rollup`, `update.commit`, `update.verify`, `update.trace`
- `memory.read` and `memory.write`

The binary backs derive, certify (intake), compile, verify and trace today as CLI commands. The baseline rooms each run a per-room Fastify server. Update has no baseline room and no server in this folder.

## 9. pcvc dependencies

Each of these is a lookup or generative helper with `saved_writes` 0. Trust stays Draft, and none has a number field.

| pcvc | Probes | Kind | Could serve instead | Linux proves |
|---|---|---|---|---|
| lookupFxReference (a public central-bank reference rate; planned) | `p.12.fx_reference` | lookup | deterministic: a sha256-pinned reference-rate file as a Mode 1 dataset feed; the owner still locks which rate converts the balance | data, schema, io, smoke, matrix, independent_graph |
| lookupPublicPointer (press release or registry page; planned) | `p.27.milestone_public` | lookup | deterministic: a sha256-pinned snapshot of the public page as a Mode 1 dataset; the owner still locks the milestone | data, schema, io, smoke, matrix, independent_graph |
| Mode 3 prose draft (replay fixture on Linux; xAI only on macOS) | `p.31.highlights` | generative | deterministic: a template sentence per Saved KPI ("<label> was <display> [node]") rendered by Mode 2; prose stays optional | data, schema, io, smoke, matrix, independent_graph |
| Mode 3 prose draft (replay fixture on Linux; xAI only on macOS) | `p.32.lowlights` | generative | deterministic: one sentence per CONTRADICTS edge and per Needs-evidence gap, from their typed fields | data, schema, io, smoke, matrix, independent_graph |
| lookupBenchmark (published SaaS benchmark tables; planned) | `p.38.peer_benchmark` | lookup | deterministic: a sha256-pinned benchmark table as a Mode 1 dataset with its publication date; context only, never a KPI | data, schema, io, smoke, matrix, independent_graph |
