---
doc_id: UPD-208
title: "PIPE-FIT — Update"
status: proposal
authority: standards/PIPE-FIT.template.md v1 (2026-10-04 PT); the rows in §3, §4 and §7 come from docs/pcvc/MAPPING.json, which wins on any difference
layer: runtime
tags: [pipe-fit, PCVC-impact, private-memory, deltas]
summary: "The request path Update would use (private-memory export only), hop by hop, PROD vs FUTURE; contracts, the fields that must never leave private memory, write and failure maps, the PCVC impact table and the open deltas."
references: [UPD-205, UPD-211, UPD-300]
---

# PIPE-FIT — bin-concept-update (`tracn.update`)

Filled from `/workspace/bot/supervision/standards/PIPE-FIT.template.md` v1 on 2026-10-04 PT. Hop-block format and the fixed production hops (H1, H2) come from `/workspace/bot/supervision/handoff/tracn-web.md` (W2) and `handoff/tracn-api.md` (A2). Markers:
- **[PROD]**: exists in production code today; the file is cited.
- **[FUTURE]**: does not exist; inferred design.
- **blank**: not known.

Sources used for Update: `docs/pcvc/MAPPING.json`, `docs/openapi.yaml` (26 operations), `docs/IMPLEMENTATION.md`, `docs/schemas/graph.schema.json`, `docs/schemas/PROBES-AND-PCVC.md`, `docs/api requirement.txt`, and the supervision standards (`ARCHITECTURE-FOR-SUPERGROK.md`, `PCVC-AHEAD.md`, `VALIDATORS.md`). Every MAPPING row is fail-closed and feeds `none`, so Update uses only the private-memory export pipe; the research pipes (H5, H6) are listed and marked not used.

## 0. Summary
- Concept / appId: `bin-concept-update` / `tracn.update`
- Call types this concept would create: **export** (private-memory import of the sealed pack) [FUTURE]. Room helper (PCVC-tagged) lookups for p.12 / p.27 / p.38 stay inside the room (Draft pointers, saved writes 0) [FUTURE, planned]. No sync read, no async research via gap, no research search and no PCVC callback: the MAPPING has 0 rows feeding `enrichment_gap`, `goal_research` or `research_search`.
- MAPPING file + checker result: `python3 /workspace/bot/supervision/standards/check_mapping.py concepts/bin-concept-update/docs/pcvc/MAPPING.json` → **PASS**, coverage nodes 14/14, relations 21/21, properties 117/117 (100.0% each); definitions: 41 real, 2 `new`, 109 `private-only`; must_not_cross=true on 151 of 152 rows; feeds `none` on 152 of 152. Warnings: the 2 `new` rows (`node:process.fxRate`, `node:lp_report.benchmark`), logged as proposed deltas in §7 and §8.
- room-kernel verify result (VALIDATORS.md §1): the real verifier (`verifyPackDir`, Node ≥ 22.6) is **NOT RUN** (it runs on the Mac). Box stand-in `python3 /workspace/bot/supervision/standards/verify_pack_port.py docs/out docs/out/tamper`, run 2026-10-04 17:11 PT on the committed spec v2 seal (outputs of `99a6f3c`, unchanged at `8e8cea9`): `docs/out` ok=true ("member hashes match"), `docs/out/tamper` ok=false ("member hash mismatch"). The rebuild that carries this doc re-runs it; `PASS-LOG.md` records that run.
- Hop count: Complete 2 (H1, H2) · Partial 3 (H3, H4, H7) · Unknown 0 · Not used 2 (H5, H6)

## 1. Call-type table

| Call type | Edge rule | Path | Receiving service | Starts it | Free text on wire? | Writes store? | Caps | Who can start | PROD/FUTURE |
|---|---|---|---|---|---|---|---|---|---|
| Private-memory export | web Worker manifest entry (to add) | `POST /api/user/private-memory/imports/previews` → `/confirmations` (proposed, template) | tracn-api `api` service | signed-in owner | no (pack zip / memory JSON only) | yes (`app.privacy_*`) | Worker body 1 MiB (`tracn-web/src/worker.ts` `ingressLimits`) | the owner (WorkOS session) | FUTURE |
| Gap → enrichment | not used | — | — | — | no | no | — | — | not used: 0 MAPPING rows feed `enrichment_gap` / `goal_research` |
| Research search | manifest `POST /api/entity-search` exists | not used | tracn-api | — | yes (`query`) | no | — | — | PROD route, not used: names never feed `research_search` (entities are never identified by name) |
| Room helper (PCVC-tagged) lookup | none (inside the room) | `update.helper` `POST /apps/update/rooms/{id}/helper` (`docs/openapi.yaml`); dev pattern `POST /api/<slug>/rooms/:id/helper` (ARCHITECTURE Q3 B) | the Update room server (future) | owner, one probe per call | no number field; returns a pointer | no (Draft pointer; saved writes 0) | one question per call | owner or an MCP client acting for the owner | FUTURE (planned helpers `lookupFxReference`, `lookupPublicPointer`, `lookupBenchmark`, `PROBES-AND-PCVC.md`) |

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
- Notes: **[FUTURE]** a new manifest entry `{ method, path, origin: true, body: true, idempotency: true }` is needed. Update's pack members are files in `docs/out/`; carried as a stored zip (`verifyPackZip`), the export needs either a non-JSON content-type exception or a base64-in-JSON body; listed in §8 (not chosen here).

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
- Input (contract fields): the Update pack zip (`graph.json`, `graph-rag.json`, `letter.pdf`, `sources/source.json` + `CERTIFICATE.json` spec v2, VALIDATORS.md §2) or `tracn.privacy-apps.memory` v1 (`gateway/schema/memory.schema.json`); `Idempotency-Key`; `Origin`
- Output: preview `{ importId, appId: 'tracn.update', certificateSha256, nodes, relations, properties, conflicts[], refused[] }`; confirmation `{ importId, status: 'stored' }`
- **Id issued on accept:** `importId` (API-owned; deterministic from actor + Idempotency-Key, like `replayId` in `product-research.service.ts`). Update's own ids (`issuerId`, `roomId`, `periodId`, `holderId`, `questionId`, `lockId`, …) are room-local and private-only in MAPPING; they never become API ids.
- Next hop: H4
- Reads: `app.users` (the actor), any existing `app.privacy_memory_node` rows for conflict keys
- Writes: preview row only
- Forbidden on this hop:
  - packs failing `verifyPackZip` (server-side port of room-kernel `pack.ts`), including `pcvcSavedWrites` ≠ 0
  - Draft / Absence nodes (gateway apply rules): Update's `statement`, `narrative` and helper pointers are Draft (`graph.schema.json` `helperRule`)
  - banned verbs `AVERAGE`, `WRITE_PUBLIC`, `RESTATE_SILENT`, `ESTIMATE` (`graph.schema.json` `forbiddenRelations`; `gateway/src/memory.ts` `shelfBans` has no Update entry yet, so an unlisted app defaults to `['WRITE_PUBLIC']`, ARCHITECTURE Q7 rule 14)
  - another user's id (`gateway/schema/memory.erd.md:126`)
- Failure status seen by caller: 400 bad pack · 409 changed replay or conflict · 413 too big · 422 verify failed (return the `reason` string from `verifyMembers`)
- Trace field: `importId`, `certificateSha256`
- Config that can change it without a deploy: feature flag (proposed `PRIVATE_MEMORY_IMPORT_ENABLED`)
- Notes: Update's `IMPLEMENTATION.md` R-UPD-1/R-UPD-2 (Idempotency-Key, If-Match expectedCcv) are the room-side equivalents.

### H4 — Persistence: private memory graph (PG18)  [FUTURE]
- Status: Partial (the `app.privacy_*` tables are only named in `memory.erd.md`; no DDL, ARCHITECTURE Biggest Unknowns 5)
- File / Method: SQL `app.import_private_memory(import_id, payload jsonb)` (proposed), SECURITY DEFINER, FORCE RLS on `app.privacy_memory_node` / `_relation` / `_property` / `app.privacy_app_source`
- Writes: rows per MAPPING `pg18_target` (all `status: future`): 14 node kinds → `app.privacy_memory_node` keyed `(user_id, app, kind, collapse)`; 21 verbs → `app.privacy_memory_relation` by phrase; properties: 93 → `app.privacy_memory_property`, 4 → `app.privacy_app_source` (evidence `filename`, `sha256`, `origin`, `asOf`→`observed_on`), 20 `not-stored` (hashes and internal ids)
- Forbidden on this hop: storing hashes or internal ids in facts (`memory.schema.json`: "Hashes and internal ids are left out"); a TRACN-origin source without a URL (shelf.sql CHECK; ARCHITECTURE Q7 rule 12)
- Failure status seen by caller: 409 / 422 (via the H3 translate)
- Trace field: `importId` on every row

### H5 — (optional) Gap → research  [FUTURE use of PROD pipe]
- Status: Not used. No MAPPING row feeds `enrichment_gap` or `goal_research` (check_mapping feeds: 0 / 0). The `gap` node maps to `universal.028` for typing only: Update gaps are owner evidence not yet attached, and owner-origin probes are never searched (`probe-routing.json`).
- If a route is opened later (MAPPING concept `expectations`): `organization.023` / `.038` on the API-resolved company entityId through `tracn-api.md` A3 → A4 → `pcvc.md` P2 → … → A5; private-company revenue, cash and burn stay Limitation `inaccessible`. Private context only as `opaqueBinding` (`product-research.service.ts` ~293–306).
- Id issued on accept: `runId` (deterministic, `replayId`) [PROD], not reached by Update
- Writes: `app.product_research_runs/plans/start_requests/jobs` [PROD], none from Update
- Failure status seen by caller: 202 then run status `failed|timed-out|rate-limited|no-finding|…` [PROD]

### H6 — PCVC callback return  [PROD shape, FUTURE for this concept]
- Status: Not used. Update dispatches no requirement (MAPPING `possible_memory_return_shape`), so no `proposal-batch`, `coverage-batch` or `final-delivery` is expected for it.
- Receiver (for reference): `POST /internal/pcvc/v2/research-runs/:runId/{proposal-batches|coverage|status}` → `app.persist_product_research_*` [PROD]
- Caller-visible: proposals are not Workspace data until reviewed + "Use in Workspace". They never write a Saved node into private memory (`pcvcSavedWrites` = 0, `graph.schema.json`).

### H7 — Room helper (PCVC-tagged) lookups p.12 / p.27 / p.38  [FUTURE]
- Status: Partial (the operation is in `docs/openapi.yaml`; the three helpers are planned, `PROBES-AND-PCVC.md`)
- Repo / File / Method: Update room server (future) / `update.helper` `POST /apps/update/rooms/{id}/helper` → 200; dev pattern `RoomRules.helper` (`room-kernel/src/types.ts`), `absorb` writes only Draft `pointer` nodes (`app.ts:515-530`)
- Caller: the owner or an MCP client acting for the owner, one probe per call
- Input: probe id (`p.12.fx_reference`, `p.27.milestone_public`, `p.38.peer_benchmark`)
- Output: `{coverage, trust:'Draft', …, pcvcSavedWrites}` (ARCHITECTURE Q3 B); a public pointer, never a number field
- Id issued on accept: none
- Writes: a Draft pointer in the room only; nothing in tracn-api or PCVC; saved writes 0
- Forbidden on this hop: writing a number, a Saved value or an edge (`graph.schema.json` `helperRule`); any owner-origin probe (never searched)
- Failure status seen by caller: blank (no helper implemented)
- Notes: each lookup has a deterministic replacement (a sha256-pinned Mode 1 dataset feed, `PROBES-AND-PCVC.md` (section "How each … becomes deterministic")). p.12 and p.38 have no Entity Intelligence definition, hence the two `new` rows (§7, §8).

## 3. Contracts
- Accepted payload: Update pack zip (4 members + `CERTIFICATE.json` spec v2) or `tracn.privacy-apps.memory` v1 [FUTURE, H3]
- Receipt / ack: preview `{ importId, appId, certificateSha256, nodes, relations, properties, conflicts[], refused[] }`; confirmation `{ importId, status: 'stored' }` [FUTURE, H3]
- Return payload: none (Update dispatches no requirement; no PCVC proposal is expected)
- Field names: the 117 property names in `docs/pcvc/MAPPING.json` (`properties[].owner` + `.name`), enumerated from `graph.schema.json` + `entities.csv` by `check_mapping.concept_types`
- Fields that must not cross a boundary: 151 of 152 MAPPING entries have `must_not_cross_boundary.value = true`, grouped by owner (`(node)` / `(relation)` = the entry for the kind or verb itself). The one entry that may cross is `node company` (only the API-owned entityId, as `subjectIds`; never its name or the room slug), and it still feeds `none`.

  - `node:process`: `(node)`, `roomId`, `cadence`, `cutoff`, `audience`, `period`, `fxRate`
  - `node:period`: `(node)`, `periodId`, `start`, `end`, `kind`
  - `node:kpi`: `(node)`, `kpiRole`, `period`, `source`, `unit`, `value`, `lockId`, `display`, `definition`, `absenceCode`, `certificateId`
  - `node:statement`: `(node)`, `kpiRole`, `period`, `unit`, `statedValue`, `author`
  - `node:evidence`: `(node)`, `filename`, `sha256`, `origin`, `asOf`, `lockId`
  - `node:packet`: `(node)`, `packetKind`, `roomId`, `asOf`, `contentHash`, `version`
  - `node:question`: `(node)`, `questionId`, `text`, `askedBy`, `status`, `answer`, `firstAnswered`, `quote`, `sourceSha256`
  - `node:ask`: `(node)`, `askType`, `text`, `status`, `target`, `openedIn`, `carriedFrom`, `closedIn`, `outcome`
  - `node:milestone`: `(node)`, `milestoneId`, `text`, `date`, `pointerUri`
  - `node:narrative`: `(node)`, `period`, `prose`, `sentences`, `cites`, `scan`
  - `node:lp_report`: `(node)`, `holderId`, `period`, `fields`, `reportedValue`, `benchmark`, `absenceCodes`
  - `node:investor`: `(node)`, `holderId`, `fundName`, `investedCapital`, `ownershipFd`, `instrument`, `holderKind`
  - `node:gap`: `(node)`, `slot`, `period`, `reason`, `absenceCode`
  - `relation:REPORTS`: `(relation)`, `periodId`
  - `relation:GATES`: `(relation)`, `cutoff`, `cadence`, `audience`
  - `relation:HOLDS`: `(relation)`, `investedCapital`, `ownershipFd`, `instrument`
  - `relation:COVERS`: `(relation)`, `contentHash`
  - `relation:CONTAINS`: `(relation)`, `slotId`
  - `relation:MEASURED_IN`: `(relation)`, `period`, `unit`
  - `relation:SOURCED_FROM`: `(relation)`, `sha256`, `row`
  - `relation:DERIVED_FROM`: `(relation)`, `circuit`, `envelopeHash`
  - `relation:ROLLS_FORWARD`: `(relation)`, `residual`
  - `relation:STATES`: `(relation)`, `statedValue`
  - `relation:RECONCILES`: `(relation)`, `reported`, `ledger`, `delta`, `averaged`
  - `relation:CONTRADICTS`: `(relation)`, `reported`, `ledger`, `delta`, `averaged`, `acknowledged`
  - `relation:ANSWERS`: `(relation)`, `answer`, `firstAnswered`
  - `relation:RAISED_IN`: `(relation)`, `askedBy`
  - `relation:ASKS`: `(relation)`, `askType`
  - `relation:OCCURRED_IN`: `(relation)`, `date`
  - `relation:CITES`: `(relation)`, `sentence`
  - `relation:ROLLS_UP`: `(relation)`, `field`
  - `relation:REPORTS_TO`: `(relation)`, `period`
  - `relation:BLOCKED_BY`: `(relation)`, `reason`
  - `relation:SUPERSEDES`: `(relation)`, `contentHash`, `reason`, `version`
  - `node:company`: `issuerId`, `legalName`, `workingName`

## 4. Fields that must never leave private memory
Generated from `docs/pcvc/MAPPING.json`: every entry with `must_not_cross_boundary.value = true` (151 rows), with its definition and its reason verbatim.

| Owner (node/relation) | Field | Definition | Reason (from MAPPING) |
|---|---|---|---|
| node:process | (node) | private-only | Room configuration (cadence, cut-off, audience, period, fxRate) of a private update room. |
| node:period | (node) | private-only | Room-local reporting clock (month or quarter); only an API-compiled timeWindow could ever appear in a dispatch. |
| node:kpi | (node) | organization.030.revenue-recurring-revenue-and-growth | Founder ledger and sealed figures are private portfolio data; kpi probes are owner-origin and never searched (PROBES-AND-PCVC.md); pcvcSavedWrites is 0. |
| node:statement | (node) | private-only | Founder draft figure; Draft until a certificate agrees (graph.schema.json), never Saved, never a research input. |
| node:evidence | (node) | universal.024.sources-and-evidence | Evidence-fam node: source records of a private room. fail-closed default: private memory never crosses unless a human opens this row. |
| node:packet | (node) | private-only | Prior sealed packets (VDR deal artifact, last update) are read-only private room memory. |
| node:question | (node) | private-only | Investor free-text question and the owner's answer; PCVC does not interpret question text. |
| node:ask | (node) | private-only | Founder asks (intro, hire, help) to named investors are private requests. |
| node:milestone | (node) | universal.023.recent-material-activities | Owner-typed dated event; its date and text stay owner-typed and the public pointer is only a citation (PROBES-AND-PCVC.md). |
| node:narrative | (node) | private-only | Helper-drafted prose: GENERATED, Draft, never a number of its own; never a fact. |
| node:lp_report | (node) | private-only | Investor-side roll-up row projected from certified private kpis. |
| node:investor | (node) | fund-investment-vehicle.001.legal-name-vehicle-type-domicile-registration-vintage-and-status | Holder of record carried as a pointer from the sealed VDR packet; the investor of record is profile-only (graph.schema.json memory rule). |
| node:gap | (node) | universal.028.limitations-and-applicable-gaps | Update gaps are owner evidence not yet attached (e.g. the CRM export); owner-origin probes are never searched (probe-routing.json), so no gap feeds research. |
| relation:REPORTS | (relation) | private-only | Room structure: the company reports a period. Private room structure. |
| relation:GATES | (relation) | private-only | Cut-off gating of the private room. Private room structure. |
| relation:HOLDS | (relation) | organization.009.shareholders-and-ownership-percentages | Cap-table position carried from the sealed VDR packet; never re-typed, never crosses. |
| relation:COVERS | (relation) | private-only | A sealed private packet covers one period. Private room structure. |
| relation:CONTAINS | (relation) | private-only | A sealed figure as it was sealed. Private room structure. |
| relation:MEASURED_IN | (relation) | private-only | A private kpi to its period. Private room structure. |
| relation:SOURCED_FROM | (relation) | universal.024.sources-and-evidence | Edge to an evidence-fam node (kpi to evidence). fail-closed default: private memory never crosses unless a human opens this row. |
| relation:DERIVED_FROM | (relation) | private-only | Mode 2 circuit lineage between private kpis. Private room structure. |
| relation:ROLLS_FORWARD | (relation) | private-only | Mode 2 cash roll-forward between private kpis. Private room structure. |
| relation:STATES | (relation) | private-only | Founder draft states a value (Draft). Private room structure. |
| relation:RECONCILES | (relation) | private-only | Reported vs ledger agreement (delta 0); no definition for an agreement check. Private room structure. |
| relation:CONTRADICTS | (relation) | universal.027.contradictions-and-ambiguity | Private reported-vs-ledger contradiction; both figures print with the delta, resolved only by owner acknowledgement (p.25). |
| relation:ANSWERS | (relation) | private-only | Investor Q&A memory. Private room structure. |
| relation:RAISED_IN | (relation) | private-only | Question raised in the room. Private room structure. |
| relation:ASKS | (relation) | private-only | Founder ask to an investor. Private room structure. |
| relation:OCCURRED_IN | (relation) | private-only | Milestone dated inside the period. Private room structure. |
| relation:CITES | (relation) | private-only | Generated narrative cites Saved kpis. Private room structure. |
| relation:ROLLS_UP | (relation) | private-only | Certified kpi to an LP roll-up row. Private room structure. |
| relation:REPORTS_TO | (relation) | private-only | LP roll-up row to its investor. Private room structure. |
| relation:BLOCKED_BY | (relation) | universal.028.limitations-and-applicable-gaps | kpi blocked by an owner-evidence gap; nothing is dispatched for it. |
| relation:SUPERSEDES | (relation) | private-only | Restatement chain of sealed private packets; concept.010 (supersession) applies only to the concept class. Private room structure. |
| node:company | issuerId | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:company | legalName | organization.001.legal-name-and-legal-form | Entities are never identified by name; the company crosses only as the API entityId, so the room's copy of the name stays private. |
| node:company | workingName | universal.002.trading-names-former-names-aliases-and-abbreviations | Never an identity key; stays in the room. |
| node:process | roomId | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:process | cadence | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:process | cutoff | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:process | audience | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:process | period | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:process | fxRate | new | Owner-locked conversion rate of the room (p.12: fxRate stays owner-locked). |
| node:period | periodId | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:period | start | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:period | end | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:period | kind | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:kpi | kpiRole | organization.030.revenue-recurring-revenue-and-growth | Role code of a private kpi. |
| node:kpi | period | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:kpi | source | universal.024.sources-and-evidence | Provenance of a private figure (ledger, sealed_<period>, sealed_vdr). |
| node:kpi | unit | organization.029.reporting-currency-and-fiscal-year | Unit as locked with the private value. |
| node:kpi | value | organization.030.revenue-recurring-revenue-and-growth | Private kpi value; only from a certificate or a Mode 2 envelope; owner-origin probes p.07-p.20. |
| node:kpi | lockId | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:kpi | display | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:kpi | definition | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:kpi | absenceCode | universal.028.limitations-and-applicable-gaps | Production contract field (room-kernel SlotState.absenceCode (typed Absence)). fail-closed default: private memory never crosses unless a human opens this row. |
| node:kpi | certificateId | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:statement | kpiRole | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:statement | period | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:statement | unit | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:statement | statedValue | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:statement | author | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:evidence | filename | universal.024.sources-and-evidence | room-kernel SourceState.filename of a private room source. fail-closed default: private memory never crosses unless a human opens this row. |
| node:evidence | sha256 | universal.024.sources-and-evidence | room-kernel SourceState.sha256 of a private room source. fail-closed default: private memory never crosses unless a human opens this row. |
| node:evidence | origin | universal.024.sources-and-evidence | room-kernel SourceState.origin of a private room source. fail-closed default: private memory never crosses unless a human opens this row. |
| node:evidence | asOf | universal.025.observation-and-effective-dates | As-of date of an owner export. |
| node:evidence | lockId | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:packet | packetKind | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:packet | roomId | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:packet | asOf | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:packet | contentHash | private-only | Hash of node packet: a pin, never a fact; hashes are left out of memory facts. |
| node:packet | version | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:question | questionId | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:question | text | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:question | askedBy | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:question | status | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:question | answer | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:question | firstAnswered | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:question | quote | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:question | sourceSha256 | private-only | Hash of node question: a pin, never a fact; hashes are left out of memory facts. |
| node:ask | askType | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:ask | text | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:ask | status | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:ask | target | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:ask | openedIn | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:ask | carriedFrom | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:ask | closedIn | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:ask | outcome | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:milestone | milestoneId | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:milestone | text | universal.023.recent-material-activities | Owner-typed milestone text. |
| node:milestone | date | universal.023.recent-material-activities | Owner-typed milestone date (p.26 owner). |
| node:milestone | pointerUri | universal.024.sources-and-evidence | Public citation pointer, Draft (p.27 public lookup); it is only a citation of an owner-locked milestone. |
| node:narrative | period | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:narrative | prose | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:narrative | sentences | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:narrative | cites | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:narrative | scan | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:lp_report | holderId | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:lp_report | period | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:lp_report | fields | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:lp_report | reportedValue | fund-investment-vehicle.021.valuation-date-methodology-attribution-and-loss-ratios | GP fair-value mark (p.37 owner, profile-only). |
| node:lp_report | benchmark | new | Context-only benchmark beside a private roll-up row; never a KPI (PROBES-AND-PCVC.md). |
| node:lp_report | absenceCodes | universal.028.limitations-and-applicable-gaps | Typed absences on a private roll-up row. |
| node:investor | holderId | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:investor | fundName | fund-investment-vehicle.001.legal-name-vehicle-type-domicile-registration-vintage-and-status | Holder of record is profile-only; never an identity key. |
| node:investor | investedCapital | fund-investment-vehicle.012.committed-called-and-invested-capital | Private cap-table amount (p.35, profile-only). |
| node:investor | ownershipFd | organization.009.shareholders-and-ownership-percentages | Private fully-diluted ownership (p.36, profile-only). |
| node:investor | instrument | organization.009.shareholders-and-ownership-percentages | Private instrument held (e.g. series_seed_preferred). |
| node:investor | holderKind | universal.007.entity-type-and-current-roles | Holder classification as recorded in the private cap table. |
| node:gap | slot | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:gap | period | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:gap | reason | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| node:gap | absenceCode | universal.028.limitations-and-applicable-gaps | Production contract field (room-kernel SlotState.absenceCode (typed Absence)). fail-closed default: private memory never crosses unless a human opens this row. |
| relation:REPORTS | periodId | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:GATES | cutoff | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:GATES | cadence | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:GATES | audience | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:HOLDS | investedCapital | fund-investment-vehicle.012.committed-called-and-invested-capital | Private cap-table amount. |
| relation:HOLDS | ownershipFd | organization.009.shareholders-and-ownership-percentages | Private ownership. |
| relation:HOLDS | instrument | organization.009.shareholders-and-ownership-percentages | Private instrument terms. |
| relation:COVERS | contentHash | private-only | Hash of relation COVERS: a pin, never a fact; hashes are left out of memory facts. |
| relation:CONTAINS | slotId | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:MEASURED_IN | period | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:MEASURED_IN | unit | organization.029.reporting-currency-and-fiscal-year | Unit of a private value. |
| relation:SOURCED_FROM | sha256 | private-only | Hash of relation SOURCED_FROM: a pin, never a fact; hashes are left out of memory facts. |
| relation:SOURCED_FROM | row | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:DERIVED_FROM | circuit | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:DERIVED_FROM | envelopeHash | private-only | Hash of relation DERIVED_FROM: a pin, never a fact; hashes are left out of memory facts. |
| relation:ROLLS_FORWARD | residual | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:STATES | statedValue | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:RECONCILES | reported | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:RECONCILES | ledger | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:RECONCILES | delta | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:RECONCILES | averaged | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:CONTRADICTS | reported | universal.027.contradictions-and-ambiguity | Typed field of a private contradiction. |
| relation:CONTRADICTS | ledger | universal.027.contradictions-and-ambiguity | Typed field of a private contradiction. |
| relation:CONTRADICTS | delta | universal.027.contradictions-and-ambiguity | Typed field of a private contradiction. |
| relation:CONTRADICTS | averaged | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:CONTRADICTS | acknowledged | universal.027.contradictions-and-ambiguity | Typed field of a private contradiction. |
| relation:ANSWERS | answer | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:ANSWERS | firstAnswered | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:RAISED_IN | askedBy | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:ASKS | askType | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:OCCURRED_IN | date | universal.023.recent-material-activities | Owner-typed milestone date. |
| relation:CITES | sentence | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:ROLLS_UP | field | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:REPORTS_TO | period | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:BLOCKED_BY | reason | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:SUPERSEDES | contentHash | private-only | Hash of relation SUPERSEDES: a pin, never a fact; hashes are left out of memory facts. |
| relation:SUPERSEDES | reason | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| relation:SUPERSEDES | version | private-only | Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |

## 5. Write map
| Hop | Writes (write "nothing" explicitly) | PROD/FUTURE |
|---|---|---|
| H1 | nothing | PROD |
| H2 | nothing | PROD |
| H3 | preview row only (proposed) | FUTURE |
| H4 | `app.privacy_memory_node` (14 kinds), `app.privacy_memory_relation` (21 verbs), `app.privacy_memory_property`, `app.privacy_app_source` per MAPPING `pg18_target`; hashes and internal ids not stored | FUTURE |
| H5 | nothing (not used by Update) | PROD pipe |
| H6 | nothing (not used by Update) | PROD |
| H7 | a Draft pointer inside the room only; saved writes 0 | FUTURE |

## 6. Failure map
| Case | Where | Caller-visible status |
|---|---|---|
| Rejected before accept | H1/H2 | 404 not in manifest, 413 body > 1 MiB, 415 non-JSON (H1); 403 `request_denied`, 401 `authentication_required` (H2) |
| Pack fails verify | H3 | 422 with the `verifyMembers` reason (e.g. `pcvcSavedWrites`, `member hash mismatch`); 400 bad pack; 409 changed replay or conflict |
| Fail inside backend | H4 | 409 / 422 via the H3 translate |
| Empty / partial research | H5/H6 | not applicable: Update starts no research |
| Timeout | H1 (10 s) / H5 intake (3 s) | 504 from the Worker after 10 s (H1); H5 not used |

## 7. PCVC impact (required; see `PCVC-AHEAD.md`)
The first row is the concept-level `pcvc_impact` of `docs/pcvc/MAPPING.json`, verbatim. Per-node and per-relation blocks are in the MAPPING (35 entries); all are `none` except `node company` (`memory_schema`: none, organization entity already in the catalogue). The last two rows are the proposed tracn-api catalogue deltas behind the MAPPING's two `new` rows. tracn-api owns contract shapes and has the final say (PCVC-AHEAD Decision, 2026-10-04 15:08 PT), so these are proposals; PCVC would carry them in a `slice/pcvc-ahead-<feature>` branch first.

| Change | memory schema | 'possible memory' return shape | expectations | PCVC dev branch / PR | status |
|---|---|---|---|---|---|
| Update concept (`tracn.update`, MAPPING concept level) | none: Update adds no PCVC memory kind; every row is private memory (future app.privacy_memory_*), nothing reaches pcvc.* tables or PCVCEligibleMemory. | none: Update dispatches no requirement. Its planned public lookups (p.12 FX reference, p.27 milestone pointer, p.38 benchmark) are room-helper Draft pointers with saved_writes 0, not PCVC proposals. | No kpi value, statement, question or answer text, narrative, ask, holder or cap-table value in any dispatch or in Neo4j; pcvcSavedWrites 0 (graph.schema.json). If a gap route is opened later (organization.023/.038 on the API-resolved company entityId), private-company revenue/cash/burn stay Limitation 'inaccessible'. | not-started (proposed deltas need tracn-api catalogue changes first: an FX reference-rate definition and a published peer-benchmark definition) | not-started |
| Proposed tracn-api catalogue delta: `process.fxRate` (MAPPING `new`) — no definition for a public FX reference rate (place.006 is a currency classification, organization.029 a reporting currency) | none today. If tracn-api adds the definition: one catalogue entry in `entity-intelligence-configuration.v1.json`; no PCVC memory kind | none today (p.12 is a room-helper Draft pointer, `not_applicable` while the ledger is all USD) | `fxRate` stays owner-locked (p.12); the helper return is Draft coverage with saved writes 0; never a KPI value in a dispatch | not-started (owner: tracn-api catalogue, `contracts/pcvc/**`) | not-started |
| Proposed tracn-api catalogue delta: `lp_report.benchmark` (MAPPING `new`) — no definition for a published peer or market benchmark table | none today. If tracn-api adds the definition: one catalogue entry in `entity-intelligence-configuration.v1.json`; no PCVC memory kind | none today (p.38 is a room-helper Draft pointer) | context only beside a private roll-up row, never a KPI and never in the FACTS section (`PROBES-AND-PCVC.md`, `api requirement.txt`); saved writes 0 | not-started (owner: tracn-api catalogue, `contracts/pcvc/**`) | not-started |

## 8. Open deltas (production vs design; not a fix plan)
1. **Proposed tracn-api catalogue delta `process.fxRate`.** No Entity Intelligence definition covers a public FX reference rate; the MAPPING marks it `new` (check_mapping warning). dev_branch: not-started.
2. **Proposed tracn-api catalogue delta `lp_report.benchmark`.** No definition covers a published peer or market benchmark table; marked `new`. dev_branch: not-started.
3. **No private-memory import exists in production.** H3 and H4 are proposals: no tracn-api route, contract, OpenAPI entry or DDL for `app.privacy_*` (ARCHITECTURE Biggest Unknowns 5; only `memory.erd.md` names the tables).
4. **No Worker manifest entry for the export, and the pack is a zip.** H1 needs a new `public-operation-manifest.ts` entry plus either a non-JSON content-type exception or a base64-in-JSON body; not chosen.
5. **No gateway registration for Update (proposal, baseline not edited).** `gateway/src/memory.ts` `shelfBans` (`:117-124`, tracn-private-apps `3863cca`) has no `tracn.update` entry, so `assertShelf` falls back to `['WRITE_PUBLIC']` (`:127`) and would let `AVERAGE`, `RESTATE_SILENT` and `ESTIMATE` through (ARCHITECTURE Q7 rule 14). Proposed entry: `'tracn.update': ['WRITE_PUBLIC', 'AVERAGE', 'RESTATE_SILENT', 'ESTIMATE'],`, the `schemas/bans.json` `verbs`. Also missing: `privateApps` (`memory.ts:36`), the `gateway/src/catalog.ts` `apps` entry and a `market-maps.ts` `requires`. See `IMPLEMENTATION.md` Reuse RU-4..RU-6, which carries the draft tracn-private-apps issues (not filed).
6. **Interface drift vs `interfaceTable('update')`.** `packages/room-kernel/src/interfaces.ts:30-66` returns 29 routes in total, including `/health` and `/mcp` (27 under `/api/update`). `docs/openapi.yaml` has 26 operations under `/apps/update`. Of the 29 kernel rows, 9 are served under another name or path, 2 partially, 1 (`toolRun`) as separate routes, and 17 are missing. Each row and its reason is in `IMPLEMENTATION.md` (Reuse → Interface). The drift closes by construction once Update runs on `createRoomApp` (`interfaceDrift`, `interfaces.ts:83-90`).
7. **Private memory has no path into PCVC and must not get one.** The eligible-memory query requires `privateInfluenced=false` (PCVC-AHEAD §4c); nothing in this MAPPING feeds research.
8. **Certificate spec v2: reseal committed, real verifier not run.** The spec v2 reseal is committed: `8797398` (`modes/artifact/src/pack_v2.rs`, the room-kernel `sealCertificate` / `verifyMembers` port), `164450f` (Update sealed to spec v2), `80b28d4` (refuted/inconclusive carry; `pcvc/PROVENANCE-REMAP.md`), `99a6f3c` (resealed outputs, CERTIFICATE sha256:8dd8421e). The box stand-in passes (line 25). The open delta is only that the real room-kernel verifier has not run on this pack (Mac, VALIDATORS.md §1).

## Parking (bugs, rewrite ideas)
- §3/§4 are generated from MAPPING.json; regenerate them when the MAPPING changes (`tools/test_mapping_skeleton.py` checks that every must-not-cross row is listed here).
