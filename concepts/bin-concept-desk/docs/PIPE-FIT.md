---
doc_id: DESK-208
title: "PIPE-FIT — Desk note"
status: proposal
authority: standards/PIPE-FIT.template.md v1 (2026-10-04 PT); the rows in §3, §4 and §7 come from docs/pcvc/MAPPING.json (derived by `opgrok-mode-gate concept derive concepts/bin-concept-desk pipe-fit`, 2026-10-04 18:53 PT), which wins on any difference
layer: runtime
tags: [pipe-fit, PCVC-impact, private-memory, deltas]
summary: "The request path Desk would use (private-memory export only, plus the lookupFiling room helper), hop by hop, PROD vs FUTURE; contracts, the fields that must never leave private memory, write and failure maps, the PCVC impact table and the open deltas."
references: [DESK-205, DESK-300]
---

# PIPE-FIT — bin-concept-desk (`tracn.desk`)

Filled from `/workspace/bot/supervision/standards/PIPE-FIT.template.md` v1 on 2026-10-04 PT. Hop-block format and the fixed production hops (H1, H2) come from `/workspace/bot/supervision/handoff/tracn-web.md` (W2) and `handoff/tracn-api.md` (A2). Markers:
- **[PROD]**: exists in production code today; the file is cited.
- **[FUTURE]**: does not exist; inferred design.
- **blank**: not known.

Sources used for Desk: `docs/pcvc/MAPPING.json`, `docs/openapi.yaml` (12 operations), `docs/IMPLEMENTATION.md`, `docs/schemas/graph.schema.json`, `docs/schemas/probe-routing.json`, `docs/schemas/bans.json`, `docs/schemas/relations.catalog.csv`, the tracn-private-apps box copy `/workspace/refs/tracn-private-apps-3863cca/` (gateway `catalog.ts`, `memory.ts`; room-kernel `app.ts`, `interfaces.ts`, `market-maps.ts`; room-shell `RoomWorkspace.vue`) and the supervision standards. Every MAPPING row feeds `none`, so Desk uses only the private-memory export pipe and its one room helper; the research pipes (H5, H6) are listed and marked not used.

## 0. Summary
- Concept / appId: `bin-concept-desk` / `tracn.desk`
- Call types this concept would create: **export** (private-memory import of the sealed pack) [FUTURE]. The room helper `lookupFiling` (SEC EDGAR, probes p.09 filing pointer and p.10 filing date) stays inside the room as a Draft pointer with saved writes 0 [PROD UI anchor, `RoomWorkspace.vue:283-284`]. No sync read, no async research via gap, no research search and no PCVC callback: the MAPPING has 0 rows feeding `enrichment_gap`, `goal_research` or `research_search`.
- MAPPING file + checker result: `python3 /workspace/bot/supervision/standards/check_mapping.py concepts/bin-concept-desk/docs/pcvc/MAPPING.json` → **PASS**, coverage nodes 8/8, relations 6/6, properties 50/50 (100.0% each); definitions: 26 real (9 distinct ids), 0 `new`, 38 `private-only`; must_not_cross=true on 63 of 64 rows; feeds `none` on 64 of 64. No warnings.
- room-kernel verify result (VALIDATORS.md §1): the real verifier (`verifyPackDir`, Node ≥ 22.6) is **NOT RUN** (it runs on the Mac). Box stand-in `python3 /workspace/bot/supervision/standards/verify_pack_port.py docs/out docs/out/tamper`, run 2026-10-04 18:55 PT on the committed spec v2 seal (`9250ba5`; `CERTIFICATE.json` certificateSha256 `sha256:af0ee5bb…`): `docs/out` ok=true ("member hashes match"), `docs/out/tamper` ok=false ("member hash mismatch"). The rebuild that carries this doc re-runs it; `PASS-LOG.md` records that run.
- Hop count: Complete 2 (H1, H2) · Partial 3 (H3, H4, H7) · Unknown 0 · Not used 2 (H5, H6)

## 1. Call-type table

| Call type | Edge rule | Path | Receiving service | Starts it | Free text on wire? | Writes store? | Caps | Who can start | PROD/FUTURE |
|---|---|---|---|---|---|---|---|---|---|
| Private-memory export | web Worker manifest entry (to add) | `POST /api/user/private-memory/imports/previews` → `/confirmations` (proposed, template) | tracn-api `api` service | signed-in owner | no (pack zip / memory JSON only) | yes (`app.privacy_*`) | Worker body 1 MiB (`tracn-web/src/worker.ts` `ingressLimits`) | the owner (WorkOS session) | FUTURE |
| Gap → enrichment | not used | — | — | — | no | no | — | — | not used: 0 MAPPING rows feed `enrichment_gap` / `goal_research` |
| Research search | manifest `POST /api/entity-search` exists | not used | tracn-api | — | yes (`query`) | no | — | — | PROD route, not used: names never feed `research_search` (entities are never identified by name) |
| Room helper (PCVC-tagged) lookup | none (inside the room) | kernel `POST /api/desk/rooms/:id/helper` (`interfaceTable`, K16); concept `room.helper` `POST /apps/{app}/rooms/{id}/helper` (`docs/openapi.yaml`) | the desk room server (`desk-app` on `createRoomApp`, registered at `gateway/src/catalog.ts:63`) | owner, one probe per call | no number field; returns a filing pointer | no (Draft pointer; saved writes 0) | one question per call | owner or an MCP client acting for the owner | PROD UI anchor (`RoomWorkspace.vue:283-284`, "lookupFiling reads EDGAR. The return stays Draft."); server code not in the box copy |

## 2. Pipe (one block per hop; entry, exit and persistence methods only)

### H1 — Browser → Cloudflare Worker ingress  [PROD]
- Status: Complete (from `handoff/tracn-web.md` W2)
- Repo / File / Method: tracn-web / `src/worker.ts` / `handleRequest`
- Caller: signed-in browser on `staging.tracn.com` (`wrangler.jsonc`)
- Input: the export request
- Output: proxied request, plus `X-TRACN-Origin-Auth`
- Next hop: H2
- Reads / Writes: env / **nothing**
- Forbidden on this hop: any operation not in `src/worker/public-operation-manifest.ts` → 404. Body > 1 MiB → 413. Non-JSON → 415.
- Failure status seen by caller: 404/413/414/415/431/502/503/504
- Trace field: none (Worker logs nothing)
- Config that can change it without a deploy: Worker vars `API_ORIGIN`, `PUBLIC_ORIGIN`, `ORIGIN_AUTH_SECRET`
- Notes: **[FUTURE]** a new manifest entry `{ method, path, origin: true, body: true, idempotency: true }` is needed. Desk's pack members are files in `docs/out/` (`letter.pdf` is binary); carried as a stored zip (`verifyPackZip`), the export needs either a non-JSON content-type exception or a base64-in-JSON body; listed in §8 (not chosen here).

### H2 — tracn-api origin hook + session  [PROD]
- Status: Complete (`handoff/tracn-api.md` A2)
- File / Method: `tracn-api/src/app.ts` `onRequest` hook; route preHandler `authenticateActor`
- Failure status seen by caller: 403 `request_denied`; 401 `authentication_required`
- Writes: nothing
- Trace field: none (request logging is disabled)

### H3 — Export accept (preview → confirmation)  [FUTURE]
- Status: Partial (proposal only; no route, contract or code exists in tracn-api)
- Owner: tracn-api (it owns OpenAPI, DDL and `contracts/pcvc/**`; ARCHITECTURE Q7 rule 1)
- Repo / File / Method: tracn-api / `src/modules/private-memory/private-memory.controller.ts` (proposed) / `previewPrivateMemoryImport`, `confirmPrivateMemoryImport` (proposed), modeled on `src/modules/private-context/private-context.controller.ts` previews/confirmations [PROD pattern]
- Caller: H2
- Input (contract fields): the Desk pack zip (`graph.json`, `graph-rag.json`, `letter.pdf`, `sources/source.json` + `CERTIFICATE.json` spec v2, VALIDATORS.md §2) or `tracn.privacy-apps.memory` v1 (`gateway/schema/memory.schema.json`); `Idempotency-Key`; `Origin`
- Output: preview `{ importId, appId: 'tracn.desk', certificateSha256, nodes, relations, properties, conflicts[], refused[] }`; confirmation `{ importId, status: 'stored' }`
- **Id issued on accept:** `importId` (API-owned; deterministic from actor + Idempotency-Key, like `replayId` in `product-research.service.ts`). Desk's own ids (`issuerId`, `lockId`, `modelId`, `sourceId`, `numberRefs`, `sourceRegister`) are room-local and private-only in MAPPING; they never become API ids.
- Next hop: H4
- Reads: `app.users` (the actor), any existing `app.privacy_memory_node` rows for conflict keys
- Writes: preview row only
- Forbidden on this hop:
  - packs failing `verifyPackZip` (server-side port of room-kernel `pack.ts`), including `pcvcSavedWrites` ≠ 0
  - Draft / Absence nodes (gateway apply rules): Desk's helper returns (`evidence` filing pointers before the owner locks them) are Draft
  - banned verbs `AVERAGE`, `WRITE_PUBLIC` (`graph.schema.json` `forbiddenRelations`; `gateway/src/memory.ts:120` `'tracn.desk': ['WRITE_PUBLIC', 'AVERAGE']` already refuses both at the shelf)
  - another user's id (`gateway/schema/memory.erd.md:126`)
- Failure status seen by caller: 400 bad pack · 409 changed replay or conflict · 413 too big · 422 verify failed (return the `reason` string from `verifyMembers`)
- Trace field: `importId`, `certificateSha256`
- Config that can change it without a deploy: feature flag (proposed `PRIVATE_MEMORY_IMPORT_ENABLED`)
- Notes: Desk's `IMPLEMENTATION.md` Reuse row G1 (Idempotency-Key replay, 428 on a missing `expectedCcv`) is the room-side equivalent and a proposed gap; room-kernel enforces only `expectedCcv` 409.

### H4 — Persistence: private memory graph (PG18)  [FUTURE]
- Status: Partial (the `app.privacy_*` tables are only named in `memory.erd.md`; no DDL, ARCHITECTURE Biggest Unknowns 5)
- File / Method: SQL `app.import_private_memory(import_id, payload jsonb)` (proposed), SECURITY DEFINER, FORCE RLS on `app.privacy_memory_node` / `_relation` / `_property` / `app.privacy_app_source`
- Writes: rows per MAPPING `pg18_target` (all `status: future`): 8 node kinds → `app.privacy_memory_node`; 6 verbs → `app.privacy_memory_relation`; 50 properties → `app.privacy_memory_property` / `app.privacy_app_source` per row, with hashes and internal ids `not-stored`
- Forbidden on this hop: storing hashes or internal ids in facts (`memory.schema.json`: "Hashes and internal ids are left out"); a TRACN-origin source without a URL (shelf.sql CHECK; ARCHITECTURE Q7 rule 12)
- Failure status seen by caller: 409 / 422 (via the H3 translate)
- Trace field: `importId` on every row

### H5 — (optional) Gap → research  [FUTURE use of PROD pipe]
- Status: Not used. No MAPPING row feeds `enrichment_gap` or `goal_research` (check_mapping feeds: 0 / 0). Owner-origin probes (p.11, p.12, p.17, p.24) are never searched or generated (`probe-routing.json` `desk_rules`).
- Id issued on accept: `runId` (deterministic, `replayId`) [PROD], not reached by Desk
- Writes: `app.product_research_runs/plans/start_requests/jobs` [PROD], none from Desk
- Failure status seen by caller: 202 then run status `failed|timed-out|rate-limited|no-finding|…` [PROD]

### H6 — PCVC callback return  [PROD shape, FUTURE for this concept]
- Status: Not used. Desk dispatches no requirement (MAPPING `possible_memory_return_shape`), so no `proposal-batch`, `coverage-batch` or `final-delivery` is expected for it. PCVC may return a filing extract as Draft; it may not propose a price target (`probe-routing.json` `desk_rules`, from the baseline PRD).
- Receiver (for reference): `POST /internal/pcvc/v2/research-runs/:runId/{proposal-batches|coverage|status}` → `app.persist_product_research_*` [PROD]
- Caller-visible: proposals are not Workspace data until reviewed + "Use in Workspace". They never write a Saved node into private memory (`pcvcSavedWrites` = 0, `graph.schema.json`).

### H7 — Room helper `lookupFiling` (p.09 / p.10)  [PROD UI, server not verified]
- Status: Partial (the UI button exists in `RoomWorkspace.vue:283-284` and sends a CIK, default `0000320193`, `:560`; the desk-app server code is not in the box copy, so its handler is not cited)
- Repo / File / Method: tracn-private-apps / desk-app on `createRoomApp` / kernel route `POST /api/desk/rooms/:id/helper` (`interfaces.ts`, K16); `absorb` writes only Draft `pointer` nodes (`app.ts:515-530`)
- Caller: the owner or an MCP client acting for the owner, one probe per call
- Input: CIK; probe id p.09 (filing pointer) or p.10 (filing date)
- Output: coverage + pointer fields (`filingUri`, `filingDate`, `coverage`, `fetchedAt`); trust stays Draft; saved writes 0 (`docs/openapi.yaml` `room.helper`)
- Id issued on accept: none
- Writes: a Draft pointer in the room only; nothing in tracn-api or PCVC; saved writes 0
- Forbidden on this hop: writing a number, a Saved value or a price target; any owner-origin probe (never searched)
- Failure status seen by caller: 409 `expectedCcv` (kernel `write`, `app.ts:305`); other statuses blank (handler not in the box copy)
- Notes: `filingDate` is certified by Mode 1 claim `desk.c2` over the pinned fixture `inputs/datasets` (MAPPING); the helper's `fetchedAt` is pinned (ARCHITECTURE Q7 rule 21).

## 3. Contracts
- Accepted payload: Desk pack zip (4 members + `CERTIFICATE.json` spec v2) or `tracn.privacy-apps.memory` v1 [FUTURE, H3]
- Receipt / ack: preview `{ importId, appId, certificateSha256, nodes, relations, properties, conflicts[], refused[] }`; confirmation `{ importId, status: 'stored' }` [FUTURE, H3]
- Return payload: none (Desk dispatches no requirement; no PCVC proposal is expected)
- Field names: the 50 property names in `docs/pcvc/MAPPING.json` (`properties[].owner` + `.name`)
- Fields that must not cross a boundary (every MAPPING entry with `must_not_cross_boundary.value = true`, grouped by kind):
  - `node:claim`: (the record itself), claimRole, wordingNorm, numberRefs
  - `node:company`: issuerId, legalName, workingName
  - `node:evidence`: (the record itself), filingUri, filingDate, coverage, fetchedAt, sha256, origin, url, page, sourceId
  - `node:gap`: (the record itself), absenceCode, items
  - `node:measure`: (the record itself), measureRole, name, period, unit, value, absenceCode, lockId, modelId
  - `node:model`: (the record itself), sha256, version, locksPrice
  - `node:person`: (the record itself), displayName, channelLock
  - `node:process`: (the record itself), asOf, cutoff, audience, sourceRegister
  - `relation:CONTRADICTS`: (the record itself), kept
  - `relation:CORRELATES_TO_PUBLIC`: (the record itself), filingUri, filingDate, coverage, fetchedAt
  - `relation:GATES`: (the record itself), period, audience, cutoff
  - `relation:LABELS_AS`: (the record itself), name, unit
  - `relation:SOURCED_FROM`: (the record itself), sha256, filingUri
  - `relation:STATES`: (the record itself), numberRefs, measureRole, unit, period
  - (63 entries; generated from `docs/pcvc/MAPPING.json`. Regenerate with `opgrok-mode-gate concept derive <concept> pipe-fit` after any MAPPING edit.)
  - The one entry that may cross is `node company` (only the API-owned entityId, as `subjectIds`; never its name or the room slug), and it still feeds `none`.

## 4. Fields that must never leave private memory
| Owner (node/relation) | Field | Reason (from MAPPING) |
|---|---|---|
| `node:company` | `issuerId` | Room-local slug or id of node company ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:company` | `legalName` | Entities are never identified by name; the issuer crosses only as the API entityId. |
| `node:company` | `workingName` | Never an identity key; stays in the room. |
| `node:claim` | `claimRole` | Role code of a private claim. |
| `node:claim` | `wordingNorm` | Normalized wording of the private view; no free text on the Product Research wire. |
| `node:claim` | `numberRefs` | Room-local slug or id of node claim ('Refs' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:measure` | `measureRole` | Role code of a private measure; the type alignment lives in the node value_map. |
| `node:measure` | `name` | Owner's revenue-definition name (p.05). |
| `node:measure` | `period` | Carried from tracn.update node:process.period (all 8 'period' rows private-only): Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| `node:measure` | `unit` | Unit as locked by the owner with the private value. |
| `node:measure` | `value` | Owner-locked value; price_target.value is null unless modelId is set (priceRule). |
| `node:measure` | `absenceCode` | Production contract field (room-kernel SlotState.absenceCode (typed Absence)). fail-closed default: private memory never crosses unless a human opens this row. |
| `node:measure` | `lockId` | Room-local slug or id of node measure ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:measure` | `modelId` | Room-local slug or id of node measure ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:model` | `sha256` | room-kernel SourceState.sha256 of a private room source. fail-closed default: private memory never crosses unless a human opens this row. |
| `node:model` | `version` | Carried from tracn.update node:packet.version (all 2 'version' rows private-only): Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| `node:model` | `locksPrice` | Flag of the owner's profile-only model file. |
| `node:evidence` | `filingUri` | Public EDGAR filing URL, a Draft pointer until the owner locks it (p.09 public lookup, saved writes 0). |
| `node:evidence` | `filingDate` | Public filing date, Draft until locked (p.10, certified by desk.c2). |
| `node:evidence` | `coverage` | Coverage outcome of a Draft helper return; coverage never paints Saved. |
| `node:evidence` | `fetchedAt` | When the helper fetched the filing; the desk helper pins it (ARCHITECTURE Q7 rule 21). |
| `node:evidence` | `sha256` | Hash of node evidence: a pin, never a fact; hashes are left out of memory facts. |
| `node:evidence` | `origin` | Production contract field (room-kernel SourceState.origin owner\|tracn). fail-closed default: private memory never crosses unless a human opens this row. |
| `node:evidence` | `url` | room-kernel SourceState.url (types.ts:75): the fetch URL of a tracn-origin source, null for owner. Private room memory; never crosses, feeds none. |
| `node:evidence` | `page` | room-kernel SourceState.page (types.ts:77): a location inside a source, not an entity fact; private memory only. |
| `node:evidence` | `sourceId` | Room-local derived source id (pack.ts: derived so a verifier rebuilds the same id from room, filename and hash), not an API-owned id; never crosses, feeds none. |
| `node:person` | `displayName` | Property of node person, which rule profile-only made private-only; private memory only; never crosses, feeds none. |
| `node:person` | `channelLock` | Property of node person, which rule profile-only made private-only; private memory only; never crosses, feeds none. |
| `node:process` | `asOf` | As-of of the private note (clock rule asOf <= cutoff). |
| `node:process` | `cutoff` | Carried from tracn.update node:process.cutoff: Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| `node:process` | `audience` | Carried from tracn.update node:process.audience: Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| `node:process` | `sourceRegister` | Room-local slug or id of node process (the grammar note calls it a list of ids), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:gap` | `absenceCode` | Production contract field (room-kernel SlotState.absenceCode (typed Absence)). fail-closed default: private memory never crosses unless a human opens this row. |
| `node:gap` | `items` | Owner's not-seen items (p.24 owner-origin); never on the wire. |
| `relation:STATES` | `numberRefs` | Room-local slug or id of relation STATES ('Refs' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `relation:STATES` | `measureRole` | Carried from tracn.update relation:STATES (every property private-only): Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| `relation:STATES` | `unit` | Carried from tracn.update relation:STATES (every property private-only): Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| `relation:STATES` | `period` | Carried from tracn.update relation:STATES (every property private-only): Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| `relation:GATES` | `period` | Carried from tracn.update relation:GATES (every property private-only): Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| `relation:GATES` | `audience` | Carried from tracn.update relation:GATES.audience: Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| `relation:GATES` | `cutoff` | Carried from tracn.update relation:GATES.cutoff: Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| `relation:SOURCED_FROM` | `sha256` | Hash of relation SOURCED_FROM: a pin, never a fact; hashes are left out of memory facts. |
| `relation:SOURCED_FROM` | `filingUri` | Filing pointer of a private figure's source. |
| `relation:CORRELATES_TO_PUBLIC` | `filingUri` | Public filing pointer, Draft until locked. |
| `relation:CORRELATES_TO_PUBLIC` | `filingDate` | Public filing date, Draft until locked. |
| `relation:CORRELATES_TO_PUBLIC` | `coverage` | Coverage outcome of a Draft helper return; coverage never paints Saved. |
| `relation:CORRELATES_TO_PUBLIC` | `fetchedAt` | When the room fetched the extract (pinned helper time). |
| `relation:CONTRADICTS` | `kept` | Typed field of a private contradiction (kept true; both ends remain). |
| `relation:LABELS_AS` | `name` | Owner's revenue-definition label. |
| `relation:LABELS_AS` | `unit` | Unit of the owner's revenue definition. |

## 5. Write map
| Hop | Writes (write "nothing" explicitly) | PROD/FUTURE |
|---|---|---|
| H1 | nothing | PROD |
| H2 | nothing | PROD |
| H3 | preview row only (proposed) | FUTURE |
| H4 | `app.privacy_memory_node` (8 kinds), `app.privacy_memory_relation` (6 verbs), `app.privacy_memory_property`, `app.privacy_app_source` per MAPPING `pg18_target`; hashes and internal ids not stored | FUTURE |
| H5 | nothing (not used by Desk) | PROD pipe |
| H6 | nothing (not used by Desk) | PROD |
| H7 | a Draft pointer inside the room only; saved writes 0 | PROD UI / server not verified |

## 6. Failure map
| Case | Where | Caller-visible status |
|---|---|---|
| Rejected before accept | H1/H2 | 404 not in manifest, 413 body > 1 MiB, 415 non-JSON (H1); 403 `request_denied`, 401 `authentication_required` (H2) |
| Pack fails verify | H3 | 422 with the `verifyMembers` reason (e.g. `pcvcSavedWrites`, `member hash mismatch`); 400 bad pack; 409 changed replay or conflict |
| Fail inside backend | H4 | 409 / 422 via the H3 translate |
| Stale room write | H7 | 409 `expectedCcv` (`app.ts:305`) |
| Empty / partial research | H5/H6 | not applicable: Desk starts no research |
| Timeout | H1 (10 s) | 504 from the Worker after 10 s (H1); H5 not used |

## 7. PCVC impact (required; see `PCVC-AHEAD.md`)
The first row is the concept-level `pcvc_impact` of `docs/pcvc/MAPPING.json`, verbatim; the others are the per-node and per-relation blocks that differ from `none`. Desk's MAPPING has 0 `new` rows, so no tracn-api catalogue delta is proposed.

| Change | memory schema | 'possible memory' return shape | expectations | PCVC dev branch / PR | status |
|---|---|---|---|---|---|
| concept `tracn.desk` (MAPPING `pcvc_impact`) | none: Desk adds no PCVC memory kind; every row is private memory (future app.privacy_memory_*), nothing reaches pcvc.* tables or PCVCEligibleMemory. | none: Desk dispatches no requirement. Its one public lookup (lookupFiling on SEC EDGAR, p.09/p.10) is a room-helper Draft pointer with saved writes 0, not a PCVC proposal; the Mode 3 not-seen hint answers no probe. | No view wording, recommendation, price target, scenario, position, blotter line, channel-check person or not-seen item in any dispatch or in Neo4j; pcvcSavedWrites 0 (graph.schema.json). A price target without a model file stays Absence price_unlocked. | not-started (no catalogue delta proposed) | not-started (no catalogue delta proposed) |
| `node:company` | none (organization entity already in the catalogue) | none (Desk dispatches no requirement) | identity only via the API entityId; a PCVC candidateId is not an Entity id; never matched by name or domain | not-started | not-started |

13 per-node / per-relation entries declare `memory_schema: none` and `possible_memory_return_shape: none` (MAPPING), so they add no row.

## 8. Open deltas (production vs design; not a fix plan)
1. **Catalogue deltas: none found.** check_mapping reports 0 `new` rows: all 26 typed rows map to 9 real Entity Intelligence definitions and the other 38 are private-only. Desk needs no tracn-api catalogue change.
2. **No private-memory import exists in production.** H3 and H4 are proposals: no tracn-api route, contract, OpenAPI entry or DDL for `app.privacy_*` (ARCHITECTURE Biggest Unknowns 5; only `memory.erd.md` names the tables).
3. **No Worker manifest entry for the export, and the pack is a zip.** H1 needs a new `public-operation-manifest.ts` entry plus either a non-JSON content-type exception or a base64-in-JSON body; not chosen.
4. **Idempotency-Key and 428 are a proposed gap.** Desk's question contract asks for both; room-kernel @3863cca has neither and enforces only `expectedCcv` 409 (`IMPLEMENTATION.md` Reuse G1).
5. **Interface drift vs `interfaceTable('desk')`.** `interfaces.ts` returns 29 routes in total, including `/health` and `/mcp` (27 under `/api/desk`). `docs/openapi.yaml` has 12 operations under `/apps/{app}`. 5 kernel rows are served under another path, 4 partially, 20 are missing; each row and its reason is in `IMPLEMENTATION.md` (Interface). Production desk-app runs on `createRoomApp`, where `interfaceDrift` (`interfaces.ts:83-90`) is empty by construction.
6. **The desk-app server is not in the box copy.** Its `createRoomApp` options and the `lookupFiling` handler (H7) are not cited; confirming them needs a newer tracn-private-apps ref via Drive (the Mac is not read).
7. **Real verifier not run.** The spec v2 seal is committed (`9250ba5`) and the box stand-in passes (§0); the real room-kernel `verifyPackDir` has not run on this pack (Mac, VALIDATORS.md §1).
8. **Private memory has no path into PCVC and must not get one.** The eligible-memory query requires `privateInfluenced=false` (PCVC-AHEAD §4c); nothing in this MAPPING feeds research.

## Parking (bugs, rewrite ideas)
- §3/§4/§7 are generated from MAPPING.json; regenerate them with `opgrok-mode-gate concept derive concepts/bin-concept-desk pipe-fit` when the MAPPING changes.
