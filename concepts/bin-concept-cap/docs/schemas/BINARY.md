<!-- SCAFFOLD-STUB: generated from concepts/bin-concept-template/docs/schemas/BINARY.md.tmpl. Replace every _SCAFFOLD-STUB_ with bin-concept-cap's real constraints. -->

# bin-concept-cap — binary docs

How the `bin-concept-cap` binary (crate `opgrok-concept-cap`, Mode 1) must behave under its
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

Node kinds: subject, claim, measure, evidence, process, gap.
Edge verbs: STATES, SOURCED_FROM, GATES.

_SCAFFOLD-STUB_

## 4. Typed intake

`intake.schema.json` (byte copy of `modes/schemas/intake.schema.json`).

## 5. Typed questions

`question.schema.json`; 4 probes in `probes.catalog.json`.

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
bin-concept-cap backs and where the room's baseline differs (today it has a per-room Fastify server).

_SCAFFOLD-STUB_

## 9. PCVC dependencies

Tag every non-core or generative helper source (PCVC) here, in `design/ERD.md` and in
`probe-routing.json`. Give each one a `kind` (`lookup` | `generative`), `could_serve_instead`
(whether the core gateway or a deterministic package could serve it), and `linux_proves`
(`data`, `schema`, `io`, `smoke`, `matrix`, `independent_graph`), and set `saved_writes` = 0.
The APPENDIX parity check I5 fails an external or m3 route that has no PCVC-tagged block.

| PCVC | probes | kind | could serve instead | Linux proves |
|---|---|---|---|---|
| _SCAFFOLD-STUB_ | | | | |
