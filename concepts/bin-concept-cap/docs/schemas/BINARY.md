# bin-concept-cap: binary docs

How the `bin-concept-cap` binary (crate `opgrok-concept-cap`, Mode 1) behaves under its constraints. Layout mirrored read-only from `APPENDIX/desk/docs/`. The fixture company, Ferrow Systems Inc., is **SYNTHETIC**.

## 1. What the binary is

A Mode 1 binary for the Cap room. Commands: `derive [--write]` (Mode 2 circuits -> `inputs/datasets/cap-ferrow-derived.v1.csv`; without `--write` it fails on drift), `build` (the whole loop into `docs/out/`), `certify` (one Mode 1 run; what a trace's `reproduce` line names), `circuits` (the circuit reports as JSON), `trace <id>`, `question-tokens` (the axiom 4 fixture) and `verify-pack`.

## 2. Constraints

- It is a Mode 1 binary: it issues claim certificates and seals the concept pack; it links only the shared artifact crate, Mode 2 pure compute and the Mode 1 library (gate R3).
- It never calls an AI API and has no Mode 3 step: `out/predictions/` stays empty and nothing in the pack is generated.
- Every probe is owner-origin and is never searched or generated.
- Deterministic: with the same inputs and `--now`, the build writes the same bytes. The binary stamps its git commit (`-dirty` while the tree has uncommitted changes).
- The build refuses a derived-table drift and a letter whose FACTS figure has no certified certificate.

## 3. ERD

16 node kinds: company, holder, security_class, holding, instrument, round, pool, grant, approval, valuation, scenario, evidence, statement, packet, question, gap.
17 edge verbs: HOLDS, OF_CLASS, ISSUED_IN, GRANTED_FROM, GRANTED_TO, APPROVED_BY, PRICED_UNDER, RANKS_ABOVE, CONVERTS_INTO, MODELED_IN, SOURCED_FROM, RECONCILES, CONTRADICTS, BLOCKED_BY, SUPERSEDES, CONTAINS, ANSWERS.
Forbidden: AVERAGE, WRITE_PUBLIC, RESTATE_SILENT, ESTIMATE, CONVERT_SILENT, TYPE_FD, VALUE_OPINION. Full table: `design/ERD.md` (generated from `graph.schema.json`).

## 4. Typed intake

`intake.schema.json` (byte copy of `modes/schemas/intake.schema.json`). `inputs/intake.json` holds `dataset_equals` claims over the pinned owner uploads and the derived table, and `rule_holds` claims for the S0 numerals, bans and cutoff circuits.

## 5. Typed questions

`question.schema.json`; 18 probes in `probes.catalog.json`. The question callback catalog (`questions.catalog.json`, 8 questions) has one answer schema per question under `answers/` and a token fixture (`inputs/fixtures/questions.tokens.json`).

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
