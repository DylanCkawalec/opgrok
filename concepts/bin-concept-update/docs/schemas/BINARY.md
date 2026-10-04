<!-- SCAFFOLD-STUB: generated from concepts/bin-concept-template/docs/schemas/BINARY.md.tmpl. Replace every _SCAFFOLD-STUB_ with bin-concept-update's real constraints. -->

# bin-concept-update — binary docs

How the `bin-concept-update` binary (crate `opgrok-concept-update`, Mode 1) must behave under its
constraints. Layout mirrored read-only from `APPENDIX/desk/docs/`.

## 1. What the binary is

_SCAFFOLD-STUB_

## 2. Constraints

- It is a Mode 1 binary: it issues claim certificates and seals the concept pack; it links
  only the shared artifact crate, Mode 2 pure compute and the Mode 1 library (gate R3).
- It never calls an AI API. Mode 3 predictions are read from `out/predictions/`, shown as
  generated, and never become facts (pack `generatedSavedWrites` = 0).
- Owner-origin probes are never searched or generated.

## 3. ERD

Node kinds: company, claim, measure, model, evidence, person, process.
Edge verbs: STATES, GATES, SOURCED_FROM, CORRELATES_TO_PUBLIC, CONTRADICTS, LABELS_AS.

_SCAFFOLD-STUB_

## 4. Typed intake

`intake.schema.json` (byte copy of `modes/schemas/intake.schema.json`).

## 5. Typed questions

`question.schema.json`; 0 probes in `probes.catalog.json`.

## 6. Probe routing

`probe-routing.json`: core memory, then Mode 1 certificate, then Mode 2 compute, then an
external source, then a user/MCP-entered owner note, then Mode 3 generation (last, never
saved).

_SCAFFOLD-STUB_

## 7. Outputs

_SCAFFOLD-STUB_

## 8. Target app shape

The target is an in-browser, API-only Vue app on hidden logic, with light server-side assistance
for private memory only (`docs/CANONICAL_APP_MODEL.md` §4). The browser holds no authority. It
calls the gateway methods (`room.*`, `memory.*`) that this binary backs. Say which methods
bin-concept-update backs and where the room's baseline differs (today it has a per-room Fastify server).

_SCAFFOLD-STUB_

## 9. pcvc dependencies

Tag every non-core or generative helper source (pcvc) here, in `design/ERD.md` and in
`probe-routing.json`. Give each one a `kind` (`lookup` | `generative`), `could_serve_instead`
(whether the core gateway or a deterministic package could serve it), and `linux_proves`
(`data`, `schema`, `io`, `smoke`, `matrix`, `independent_graph`), and set `saved_writes` = 0.
Mode 4 I5 fails an external or m3 route that has no pcvc block.

| pcvc | probes | kind | could serve instead | Linux proves |
|---|---|---|---|---|
| _SCAFFOLD-STUB_ | | | | |
