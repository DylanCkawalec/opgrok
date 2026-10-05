# Canonical app model: what a TRACN app is, and how a bin-concept proves one

The baseline is the read-only APPENDIX (`/workspace/bot/APPENDIX-baseline/APPENDIX`, pinned copy at
`.../APPENDIX.orig`). Nothing here writes into it. Every claim below cites the file and line it
comes from. When I say "proposed", the baseline doesn't contain it.

## 1. The canonical structure (from the evidence)

| Element | What the baseline says | Evidence |
|---|---|---|
| Six apps, one shape | five rooms (`correction desk dispute preprint prior`) plus `vdr`; ids `tracn.<app>` | `five-rooms-execution-plan.md:143-160` (Phase 0) |
| Symbol card | TRUST, COVERAGE, CLOCK, RATIO, PACK, CERT, SHELF, LINEUP, NODE, EDGE, FAM, SHARE, **PCVC**, XAI, WRITE, GATE are the same in every room | `five-rooms-execution-plan.md:9-36` |
| Harness | WEB `intake → rail → canvas → guide → activity → build`; API `face + probes + guide + intake-block + answer_save + pure + helper + compile + commit`; SCHEMA `packet + probes + guide + entities + relations + roles + graph + certificate`; MCP sequence; one SKILL per room | `five-rooms-execution-plan.md:40-49` |
| Serving path today | one per-app Fastify server at `<room>-app/server/` plus a Postgres schema per room | `five-rooms-execution-plan.md:51-53` |
| Corpus | every room has **the same set of paths** under `APPENDIX/<room>/docs/` (README, PRD, MASTER, LOOP, APP-MATRIX, 9 schema files, 6 design docs plus 6 frames plus wireframe, openapi, PACK, SMOKE, api requirement, BRIEFING, root pack copies, `out/` fixture plus `out/tamper`) | `five-rooms-execution-plan.md:78-99`; measured: correction, desk, dispute, preprint and prior share the same 49 paths (`concepts/bin-concept-template/LAYOUT.json`) |
| Probe routing | probes route by `origin` (`owner` / `public` / `either`), not by the older `mode` field | `five-rooms-execution-plan.md:119-122` |
| Shared checks | ban, pure, seal (`out/` verifies, `out/tamper` fails), gate, web, helper (resolved id or `no-finding`; trust stays Draft) | `five-rooms-execution-plan.md:237-255` |
| Shelf | one user, one profile; private memory namespaced by app; collapse key `(app, kind, key)` | `five-rooms-execution-plan.md:143-160`, `:892-894`, `:914` |
| Grammar plus provenance plus pack | record grammar, the owner/TRACN source split, the sealed pack, typed tables | `SCHEMA-ERD-FRONTIER-PLAN.md` §1-§4 (lines 11, 68-159, 171-239) |
| Browser holds no authority | the API decides; browser counts are display only | `vdr/docs/10-vdr-tab/TRACN-IMPLEMENTATION.md:108` (W-3) |
| Shared contracts | Zod schemas, canonical JSON, Web Crypto SHA-256; pinned handoff artifacts with a drift check | `vdr/docs/10-vdr-tab/TRACN-IMPLEMENTATION.md:43-44` |
| Vue talks only to the API | "Vue talks only to the Fastify API in `server/app.ts`" | `vdr/docs/10-vdr-tab/REVIEW.md:33` |
| Run shape | API on 8787, six-room preview on 5173; the xAI key lives server-side only | `vdr/docs/README.md:47-59` |
| vdr is not canonical | vdr has 65 paths and shares only `README.md` with the five-room layout | `opgrok-mode-gate concept layout` |

The name "tracn-private-apps" does not appear anywhere in APPENDIX (`grep -r` finds 0 hits), so this
document doesn't depend on it.

## 2. Derivation order for a bin-concept

Follow these steps in order. Each step reads only what the steps before it produced.

- **(a) Baseline.** Pick the app: the declared app, else the nearest by path overlap. Pin its tree hash in `CONCEPT.json` (`opgrok-mode-gate concept pin`). Access is read-only.
- **(b) Schemas.** Byte-copy the baseline catalogs (`entities.csv`, `relations.catalog.csv`, `roles.catalog.csv`, `slots.catalog.csv`, `probes.catalog.json`, `guide.catalog.json`, `packet-schema.json`, `graph.schema.json`). Add the binary schemas (claim certificate, prediction, envelope, intake, pack certificate, question). Gate rules R12/R13 keep the copies in sync.
- **(c) ERD.** Use the app's `graph.json` as the concept's `inputs/erd.graph.json`. Every node and edge id comes from the baseline catalogs.
- **(d) Answers as ERD data.** Route every probe in `schemas/probe-routing.json` to an ordered set of answer kinds: `core-memory`, `m1-certificate`, `m2-compute`, `external-source`, `owner-note`, `m3-generation`. An answer is always a record on an ERD id. It is either a Mode 1 certificate (fact), a Mode 2 envelope (computation), a pointer (external, PCVC, Draft) or a Mode 3 prediction (generated, never a fact). An answer is never free text detached from the graph.
- **(e) Pack and readiness.** The concept binary seals the pack (graph, letter, sources) plus claim certificates. Mode 2 recomputes usefulness. The APPENDIX parity check checks parity, integrity and quality against the baseline and writes only its own report. Nothing is ever written to APPENDIX or the owner's Mac from this box; the furthest a concept goes is its master Google Drive folder.

## 3. Modular gateway methods (proposed)

The rooms each carry the same API verbs (§1, harness row). Generalised once, they become one
gateway surface that every app calls with its own catalogs. They are written out in
`concepts/bin-concept-desk/docs/openapi.yaml`:

| Method | From room verb | Backed by on Linux |
|---|---|---|
| `room.face` | face | catalogs (deterministic) |
| `room.probes` / `room.route` | probes, guide | `probe-routing.json` plus `question.schema.json` |
| `room.intake_block` | intake-block | ban check (pure) |
| `room.answer_save` | answer_save | certificate / envelope / pointer record on an ERD id |
| `room.helper` | helper (PCVC) | pointer plus COVERAGE, trust left Draft |
| `room.compile` / `room.commit` / `room.verify` | compile, commit, output_verify | concept binary `build` / `verify-pack` |
| `room.trace` | (new) | `bin-concept-<app> trace` |
| `memory.read` / `memory.write` | SHELF | private memory, namespaced by app, never a public write |

## 4. Target app shape (user direction)

The target is an **in-browser, API-only Vue app** on hidden logic, with **light server-side
assistance for private memory only**:

- The browser renders the six screens and holds no authority, as in W-3. The browser calls only gateway methods.
- The decision logic sits behind the gateway in deterministic, certified binaries: Mode 1 certificates and Mode 2 compute.
- The only state the server holds is the user's private memory (SHELF). Everything else is recomputable from pinned inputs.

**Gap against the evidence.** Today each room plans its own Fastify write server and Postgres
schema (`five-rooms-execution-plan.md:51-53`, `:914`). The target replaces the per-room servers
with one gateway plus per-app catalogs. That is a proposal. It is not in the baseline, and the
APPENDIX parity report doesn't claim it is.

## 5. PCVC (non-core / generative helpers)

`PCVC = a helper return of COVERAGE + pointer fields, trust left Draft` (`five-rooms-execution-plan.md:27`).
Here, "PCVC" covers any non-core or generative helper source. Each concept tags every PCVC dependency in
its ERD (`design/ERD.md`) and in `schemas/probe-routing.json` with a `pcvc` block:

- `kind`: `lookup` (an external pointer) or `generative` (Mode 3).
- `could_serve_instead`: whether the core gateway or a deterministic package could answer instead.
- `linux_proves`: what the Linux binaries prove about it. The keys are `data`, `schema`, `io`, `smoke`, `matrix`, `independent_graph`.
- `saved_writes`: always 0.

Parity check I5 fails any external or m3 route that has no `pcvc` block, and any `pcvc` block on another route.
Desk has two PCVC lookups (p.09 and p.10, `lookupFiling`) and **no** Mode 3 route, because the baseline
says "No model call sits between the view and the note" (`desk/docs/APP-MATRIX.md:129`).

## 6. Where it lives

`concepts/<bin-concept-app>/`: `CONCEPT.json`, `docs/` (mirrors `APPENDIX/<app>/docs`), `inputs/`,
`crate/`. See `concepts/README.md` and `docs/ARCHITECTURE_MODES.md`.
