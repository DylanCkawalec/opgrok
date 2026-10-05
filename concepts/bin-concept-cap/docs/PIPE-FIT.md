# PIPE-FIT — bin-concept-cap (`tracn.cap`)

Template, v1 (2026-10-04 PT). Copy it to `<concept>/docs/PIPE-FIT.md` and fill it in. Hop-block format: `/workspace/bot/supervision/handoff/*.md`.
Mark every hop and every field with one of:
- **[PROD]**: exists in production code today; cite the file.
- **[FUTURE]**: does not exist; inferred design.
- **blank**: not known. Leave the field blank rather than guess.

A hop counts as **Complete** only if a reader can answer five things from the text alone: which edge rule hit, which method accepted the request, which id was issued, what was written and where, and what the caller saw. Otherwise mark it **Partial**.

Fixed production hops (W2 Worker, A2 origin hook) are pre-filled from the handoffs; re-check them when tracn-web/tracn-api change.

## 0. Summary
- Concept / appId: bin-concept-cap / `tracn.cap`
- Call types this concept would create: **export** (private-memory import of the sealed Cap pack) [FUTURE]. No sync read, no async research via gap, no research search and no PCVC callback: the MAPPING has 0 rows feeding `enrichment_gap`, `goal_research` or `research_search`. Cap has no room helper (PCVC-tagged) lookups in v1.
- MAPPING file + checker result: `python3 /workspace/bot/supervision/standards/check_mapping.py concepts/bin-concept-cap/docs/pcvc/MAPPING.json` → **PASS** `tracn.cap  PASS  (concepts/bin-concept-cap/docs/pcvc/MAPPING.json)` · `nodes      16/16  100.0%` · `relations  17/17  100.0%` · `properties 122/122  100.0%` · `definitions: {'real-definition': 62, 'new': 25, 'private-only': 68}  distinct real ids: 16` · `must_not_cross=true: 154  feeds: {'enrichment_gap': 0, 'goal_research': 0, 'research_search': 0, 'none': 155}`. Warnings: the 25 `new` rows (Δ1–Δ5, §8).
- room-kernel verify result (VALIDATORS.md §1): **NOT RUN**. Cap has no `build` command yet, so there is no pack to verify (G3 open; PASS-LOG.md).
- Hop count: Complete 2 (H1, H2) · Partial 2 (H3, H4) · Unknown 0 · Not used 2 (H5, H6)

## 1. Call-type table

| Call type | Edge rule | Path | Receiving service | Starts it | Free text on wire? | Writes store? | Caps | Who can start | PROD/FUTURE |
|---|---|---|---|---|---|---|---|---|---|
| Private-memory export | web Worker manifest entry (to add) | e.g. `POST /api/user/private-memory/imports/previews` → `/confirmations` | tracn-api `api` service | signed-in owner | no (pack zip / memory JSON only) | yes (`app.privacy_*`) | Worker body 1 MiB (`tracn-web/src/worker.ts` `ingressLimits`) | the owner (WorkOS session) | FUTURE |
| Gap → enrichment | not used | — | — | — | no | no | — | — | not used: 0 MAPPING rows feed `enrichment_gap` / `goal_research` |
| Research search | manifest `POST /api/entity-search` exists | not used | tracn-api | — | yes (`query`) | no | — | — | PROD route, not used: holders and companies are never identified by name (RISKS.md §3) |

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
- Notes: **[FUTURE]** a new manifest entry `{ method, path, origin: true, body: true, idempotency: true }` is needed. A multipart or zip body needs a non-JSON content-type exception, or a base64-in-JSON body. Pick one and list it in §6.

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
- Input (contract fields): pack zip (the 4 members + `CERTIFICATE.json` spec v2) or `tracn.privacy-apps.memory` v1 (`gateway/schema/memory.schema.json`); `Idempotency-Key`; `Origin`
- Output: preview `{ importId, appId, certificateSha256, nodes, relations, properties, conflicts[], refused[] }`; confirmation `{ importId, status: 'stored' }`
- **Id issued on accept:** `importId` (API-owned; deterministic from actor + Idempotency-Key, like `replayId` in `product-research.service.ts`)
- Next hop: H4
- Reads: `app.users` (the actor), any existing `app.privacy_memory_node` rows for conflict keys
- Writes: preview row only
- Forbidden on this hop:
  - packs failing `verifyPackZip` (server-side port of room-kernel `pack.ts`)
  - Draft / Absence nodes (gateway apply rules)
  - banned verbs (`gateway/src/memory.ts` `shelfBans`)
  - another user's id (`gateway/schema/memory.erd.md:126`)
  - for Cap: `CONVERT_SILENT`, `TYPE_FD`, `VALUE_OPINION` (not in room-kernel today; `docs/pcvc/SHELF-BANS.proposal.json` proposes them for `shelfBans`); unlisted apps default to `['WRITE_PUBLIC']` (`gateway/src/memory.ts:127` @3863cca)
- Failure status seen by caller: 400 bad pack · 409 changed replay or conflict · 413 too big · 422 verify failed (return the `reason` string from `verifyMembers`)
- Trace field: `importId`, `certificateSha256`
- Config that can change it without a deploy: feature flag (proposed `PRIVATE_MEMORY_IMPORT_ENABLED`)
- Notes: Cap's room-side equivalents (Idempotency-Key, `expectedCcv`) are contract requirements; room-kernel does not enforce Idempotency-Key or 428 today (`modes/schemas/VALIDATION-v1.1.md`).

### H4 — Persistence: private memory graph (PG18)  [FUTURE]
- Status: Partial (proposal; the `pg18_target` of every MAPPING row is `future`)
- File / Method: SQL `app.import_private_memory(import_id, payload jsonb)` (proposed), SECURITY DEFINER, FORCE RLS on `app.privacy_memory_node` / `_relation` / `_property` / `app.privacy_app_source`
- Writes: rows per MAPPING `pg18_target` (nodes keyed `(user_id, app, kind, collapse)`; relations by phrase; properties; sources with the origin/url CHECK from `gateway/schema/shelf.sql`)
- Forbidden on this hop: storing hashes or internal ids in facts (`memory.schema.json`: "Hashes and internal ids are left out"); a TRACN-origin source without a URL
- Failure status seen by caller: 409 / 422 (via the H3 translate)
- Trace field: `importId` on every row

### H5 — (optional) Gap → research  [FUTURE use of PROD pipe]
- Status: Not used. No MAPPING row feeds `enrichment_gap` or `goal_research` (check_mapping feeds: 0 / 0). The `gap` node maps to `universal.028` for typing only: Cap gaps are owner evidence not yet attached.
- Only for MAPPING entries with `feeds` ∋ `enrichment_gap` / `goal_research`. It reuses the production pipe: `tracn-api.md` A3 → A4 → `pcvc.md` P2 → … → A5.
- Input (contract fields): none from Cap. For reference:
  - `research-run-dispatch-v2` requirement `{ resultDefinitionRef {kind,id,version,bodyHash}, subjectIds: [<API entityId>], gapState, timeWindow }`
  - private context only as `opaqueBinding` (`product-research.service.ts` ~293–306)
- Id issued on accept: `runId` (deterministic, `replayId`)
- Writes: `app.product_research_runs/plans/start_requests/jobs` [PROD]
- Failure status seen by caller: 202 then run status `failed|timed-out|rate-limited|no-finding|…` [PROD]

### H6 — PCVC callback return  [PROD shape, FUTURE for this concept]
- Status: Not used. Cap dispatches no requirement (MAPPING `possible_memory_return_shape`), so no batch is expected. For reference, the shapes are:
  - `proposal-batch` with candidate family `<entity|fact|classification|measurement|connection|activity|funding-participation>`, fields `<pcvcPayloadFields from product-research-configuration.v2.json>`
  - `coverage-batch` outcome `proposal-produced | supported-no-finding | limitation(missing|inaccessible|stale)`
  - `final-delivery`
- Receiver: `POST /internal/pcvc/v2/research-runs/:runId/{proposal-batches|coverage|status}` → `app.persist_product_research_*` [PROD]
- Caller-visible: proposals are not Workspace data until reviewed + "Use in Workspace". They never write a Saved node into private memory (`pcvcSavedWrites` = 0).

## 3. Contracts
- Accepted payload: Cap pack zip (members + `CERTIFICATE.json` spec v2) or `tracn.privacy-apps.memory` v1 [FUTURE, H3]; no Cap pack exists yet
- Receipt / ack: preview `{ importId, appId, certificateSha256, nodes, relations, properties, conflicts[], refused[] }`; confirmation `{ importId, status: 'stored' }` [FUTURE, H3]
- Return payload: none (Cap dispatches no requirement; no PCVC proposal is expected)
- Field names: the 122 property names in `docs/pcvc/MAPPING.json` (`properties[].owner` + `.name`), enumerated from `graph.schema.json` + `entities.csv` by `check_mapping.concept_types`
- Fields that must not cross a boundary (every MAPPING entry with `must_not_cross_boundary.value = true`, grouped by kind):
  - `node:approval`: (the record itself), approvalId, approvalHash, approvedOn, covers, trust
  - `node:company`: issuerId, entityId, legalName, workingName, incorporation, currency, authorizedByClass, asOf, trust
  - `node:evidence`: (the record itself), filename, sha256, origin, url, page, observedOn, trust
  - `node:gap`: (the record itself), gapId, absenceCode, items, trust
  - `node:grant`: (the record itself), grantId, shares, strike, grantDate, vestStart, cliffMonths, forfeited, exercised, trust
  - `node:holder`: (the record itself), holderId, holderKind, investedCapital, trust
  - `node:holding`: (the record itself), holdingId, shares, ownershipFd, fdBasis, asOf, class, trust
  - `node:instrument`: (the record itself), instrumentId, kind, purchaseAmount, valuationCap, capBasis, discount, interestRate, dayCount, maturity, mfn, trust
  - `node:packet`: (the record itself), packetId, certificateId, asOf, trust
  - `node:pool`: (the record itself), poolId, reserved, outstanding, exercised, available, trust
  - `node:question`: (the record itself), qid, ccv, answer, trust
  - `node:round`: (the record itself), roundId, closeDate, pricePerShare, newMoney, trust
  - `node:scenario`: (the record itself), scenarioId, kind, assumptions, lockedBy, lockedAt, trust
  - `node:security_class`: (the record itself), classId, votesPerShare, protectiveVote, liqPrefMultiple, participation, seniority, originalIssuePrice, conversionPrice, trust
  - `node:statement`: (the record itself), statementId, reported, ledger, delta, acknowledged, averaged, trust
  - `node:valuation`: (the record itself), valuationId, valuationDate, fmvPerCommon, appraiser, trust
  - `relation:ANSWERS`: (the record itself), ccv
  - `relation:APPROVED_BY`: (the record itself), approvalHash
  - `relation:BLOCKED_BY`: (the record itself), absenceCode
  - `relation:CONTAINS`: (the record itself)
  - `relation:CONTRADICTS`: (the record itself), reported, ledger, delta, averaged, acknowledged
  - `relation:CONVERTS_INTO`: (the record itself), scenarioId
  - `relation:GRANTED_FROM`: (the record itself)
  - `relation:GRANTED_TO`: (the record itself)
  - `relation:HOLDS`: (the record itself), asOf
  - `relation:ISSUED_IN`: (the record itself), closeDate
  - `relation:MODELED_IN`: (the record itself)
  - `relation:OF_CLASS`: (the record itself)
  - `relation:PRICED_UNDER`: (the record itself), valuationDate
  - `relation:RANKS_ABOVE`: (the record itself), seniority
  - `relation:RECONCILES`: (the record itself), reported, ledger, delta
  - `relation:SOURCED_FROM`: (the record itself), sha256, page
  - `relation:SUPERSEDES`: (the record itself), asOf, certificateId
  - (154 entries; generated from `docs/pcvc/MAPPING.json`. Regenerate with `opgrok-mode-gate concept derive <concept> pipe-fit` after any MAPPING edit.)
  - The one entry that may cross is `node company` (only the API-owned entityId, as `subjectIds`; never its name or the room slug), and it still feeds `none`.

## 4. Fields that must never leave private memory
| Owner (node/relation) | Field | Reason (from MAPPING) |
|---|---|---|
| `node:company` | `issuerId` | Room-local slug or id of node company ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:company` | `entityId` | API-owned entity id: it would cross only as subjectIds in a dispatch, and Cap v1 dispatches none; an id is not a fact; private memory only; never crosses, feeds none. |
| `node:company` | `legalName` | Legal name of the issuer; never the identity key. Fail-closed. |
| `node:company` | `workingName` | Working name of the issuer. Fail-closed. |
| `node:company` | `incorporation` | Incorporation date and jurisdiction from the charter extract. Fail-closed. |
| `node:company` | `currency` | Currency of every money amount in the packet. Fail-closed. |
| `node:company` | `authorizedByClass` | Authorized shares per class from the charter extract; no definition today. Fail-closed. |
| `node:company` | `asOf` | The cap table's as-of date (an input; never read from a clock). Fail-closed. |
| `node:company` | `trust` | Production contract field (room trust / production trust_state). fail-closed default: private memory never crosses unless a human opens this row. |
| `node:holder` | `holderId` | Room-local slug or id of node holder ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:holder` | `holderKind` | fund, angel, syndicate, founder or employee. Fail-closed. |
| `node:holder` | `investedCapital` | Capital a holder invested, from closing documents. Fail-closed. |
| `node:holder` | `trust` | Production contract field (room trust / production trust_state). fail-closed default: private memory never crosses unless a human opens this row. |
| `node:security_class` | `classId` | Room-local slug or id of node security_class ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:security_class` | `votesPerShare` | Votes per share from the charter extract. Fail-closed. |
| `node:security_class` | `protectiveVote` | Protective provisions from the charter extract. Fail-closed. |
| `node:security_class` | `liqPrefMultiple` | Preference term (liqPrefMultiple) from the charter extract; Needs evidence when the page is missing. Fail-closed. |
| `node:security_class` | `participation` | Preference term (participation) from the charter extract; Needs evidence when the page is missing. Fail-closed. |
| `node:security_class` | `seniority` | Preference term (seniority) from the charter extract; Needs evidence when the page is missing. Fail-closed. |
| `node:security_class` | `originalIssuePrice` | Preference term (originalIssuePrice) from the charter extract; Needs evidence when the page is missing. Fail-closed. |
| `node:security_class` | `conversionPrice` | Preference term (conversionPrice) from the charter extract; Needs evidence when the page is missing. Fail-closed. |
| `node:security_class` | `trust` | Production contract field (room trust / production trust_state). fail-closed default: private memory never crosses unless a human opens this row. |
| `node:holding` | `holdingId` | Room-local slug or id of node holding ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:holding` | `shares` | Integer share count from the owner-locked ledger export (first-party-attestation, verification-required: stays proposed until certified). Fail-closed. |
| `node:holding` | `ownershipFd` | Computed by cap.fd.compute only (ban TYPE_FD); privateInfluenced true, never PCVCEligibleMemory. Fail-closed. |
| `node:holding` | `fdBasis` | What the FD denominator counts; no definition today. Fail-closed. |
| `node:holding` | `asOf` | As-of date of the row. Fail-closed. |
| `node:holding` | `class` | Share class of the holding. Fail-closed. |
| `node:holding` | `trust` | Production contract field (room trust / production trust_state). fail-closed default: private memory never crosses unless a human opens this row. |
| `node:instrument` | `instrumentId` | Room-local slug or id of node instrument ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:instrument` | `kind` | SAFE (post- or pre-money) or convertible note: part of the instrument's terms. Fail-closed. |
| `node:instrument` | `purchaseAmount` | Convertible term (purchaseAmount), certified only against an owner-locked extract. Fail-closed. |
| `node:instrument` | `valuationCap` | Convertible term (valuationCap), certified only against an owner-locked extract. Fail-closed. |
| `node:instrument` | `capBasis` | Convertible term (capBasis), certified only against an owner-locked extract. Fail-closed. |
| `node:instrument` | `discount` | Convertible term (discount), certified only against an owner-locked extract. Fail-closed. |
| `node:instrument` | `interestRate` | Convertible term (interestRate), certified only against an owner-locked extract. Fail-closed. |
| `node:instrument` | `dayCount` | Convertible term (dayCount), certified only against an owner-locked extract. Fail-closed. |
| `node:instrument` | `maturity` | Convertible term (maturity), certified only against an owner-locked extract. Fail-closed. |
| `node:instrument` | `mfn` | Convertible term (mfn), certified only against an owner-locked extract. Fail-closed. |
| `node:instrument` | `trust` | Production contract field (room trust / production trust_state). fail-closed default: private memory never crosses unless a human opens this row. |
| `node:round` | `roundId` | Room-local slug or id of node round ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:round` | `closeDate` | Close date of a private financing. Fail-closed. |
| `node:round` | `pricePerShare` | Price per share of a private round. Fail-closed. |
| `node:round` | `newMoney` | New money of a private round. Fail-closed. |
| `node:round` | `trust` | Production contract field (room trust / production trust_state). fail-closed default: private memory never crosses unless a human opens this row. |
| `node:pool` | `poolId` | Room-local slug or id of node pool ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:pool` | `reserved` | Pool reserved (computed identity, cap.pool.balance). Fail-closed. |
| `node:pool` | `outstanding` | Pool outstanding (computed identity, cap.pool.balance). Fail-closed. |
| `node:pool` | `exercised` | Pool exercised (computed identity, cap.pool.balance). Fail-closed. |
| `node:pool` | `available` | Pool available (computed identity, cap.pool.balance). Fail-closed. |
| `node:pool` | `trust` | Production contract field (room trust / production trust_state). fail-closed default: private memory never crosses unless a human opens this row. |
| `node:grant` | `grantId` | Room-local slug or id of node grant ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:grant` | `shares` | Grant shares: employee compensation; private memory only; never crosses, feeds none. |
| `node:grant` | `strike` | Grant strike: employee compensation; private memory only; never crosses, feeds none. |
| `node:grant` | `grantDate` | Grant grantDate: employee compensation; private memory only; never crosses, feeds none. |
| `node:grant` | `vestStart` | Grant vestStart: employee compensation; private memory only; never crosses, feeds none. |
| `node:grant` | `cliffMonths` | Grant cliffMonths: employee compensation; private memory only; never crosses, feeds none. |
| `node:grant` | `forfeited` | Grant forfeited: employee compensation; private memory only; never crosses, feeds none. |
| `node:grant` | `exercised` | Grant exercised: employee compensation; private memory only; never crosses, feeds none. |
| `node:grant` | `trust` | Production contract field (room trust / production trust_state). fail-closed default: private memory never crosses unless a human opens this row. |
| `node:approval` | `approvalId` | Room-local slug or id of node approval ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:approval` | `approvalHash` | Hash of node approval: a pin, never a fact; hashes are left out of memory facts. |
| `node:approval` | `approvedOn` | Approval approvedOn: a corporate record; private memory only; never crosses, feeds none. |
| `node:approval` | `covers` | Approval covers: a corporate record; private memory only; never crosses, feeds none. |
| `node:approval` | `trust` | Production contract field (room trust / production trust_state). fail-closed default: private memory never crosses unless a human opens this row. |
| `node:valuation` | `valuationId` | Room-local slug or id of node valuation ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:valuation` | `valuationDate` | Valuation date of a 409A report. Fail-closed. |
| `node:valuation` | `fmvPerCommon` | 409A FMV per common share; not the company valuation. Fail-closed. |
| `node:valuation` | `appraiser` | Name of the 409A appraiser firm (the brief's 'provider'; renamed so the contract-field rule for extraction.provider does not apply); private memory only; never crosses, feeds none. |
| `node:valuation` | `trust` | Production contract field (room trust / production trust_state). fail-closed default: private memory never crosses unless a human opens this row. |
| `node:scenario` | `scenarioId` | Room-local slug or id of node scenario ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:scenario` | `kind` | Property of node scenario, which rule profile-only made private-only; private memory only; never crosses, feeds none. |
| `node:scenario` | `assumptions` | Property of node scenario, which rule profile-only made private-only; private memory only; never crosses, feeds none. |
| `node:scenario` | `lockedBy` | Property of node scenario, which rule profile-only made private-only; private memory only; never crosses, feeds none. |
| `node:scenario` | `lockedAt` | Property of node scenario, which rule profile-only made private-only; private memory only; never crosses, feeds none. |
| `node:scenario` | `trust` | Production contract field (room trust / production trust_state). fail-closed default: private memory never crosses unless a human opens this row. |
| `node:evidence` | `filename` | room-kernel SourceState.filename of a private room source. fail-closed default: private memory never crosses unless a human opens this row. |
| `node:evidence` | `sha256` | room-kernel SourceState.sha256 of a private room source. fail-closed default: private memory never crosses unless a human opens this row. |
| `node:evidence` | `origin` | room-kernel SourceState.origin of a private room source. fail-closed default: private memory never crosses unless a human opens this row. |
| `node:evidence` | `url` | room-kernel SourceState.url of a private room source. fail-closed default: private memory never crosses unless a human opens this row. |
| `node:evidence` | `page` | room-kernel SourceState.page of a private room source. fail-closed default: private memory never crosses unless a human opens this row. |
| `node:evidence` | `observedOn` | room-kernel SourceState.observedOn of a private room source. fail-closed default: private memory never crosses unless a human opens this row. |
| `node:evidence` | `trust` | Production contract field (room trust / production trust_state). fail-closed default: private memory never crosses unless a human opens this row. |
| `node:statement` | `statementId` | Room-local slug or id of node statement ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:statement` | `reported` | Carried from tracn.update node:statement (every property private-only): Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| `node:statement` | `ledger` | Carried from tracn.update node:statement (every property private-only): Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| `node:statement` | `delta` | Carried from tracn.update node:statement (every property private-only): Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| `node:statement` | `acknowledged` | Carried from tracn.update node:statement (every property private-only): Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| `node:statement` | `averaged` | Ban guard for the forbidden verb AVERAGE: always false, never a fact; private memory only; never crosses, feeds none. |
| `node:statement` | `trust` | Production contract field (room trust / production trust_state). fail-closed default: private memory never crosses unless a human opens this row. |
| `node:packet` | `packetId` | Room-local slug or id of node packet ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:packet` | `certificateId` | Room-local slug or id of node packet ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:packet` | `asOf` | Carried from tracn.update node:packet.asOf: Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| `node:packet` | `trust` | Production contract field (room trust / production trust_state). fail-closed default: private memory never crosses unless a human opens this row. |
| `node:question` | `qid` | Carried from tracn.update node:question (every property private-only): Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| `node:question` | `ccv` | Carried from tracn.update node:question (every property private-only): Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| `node:question` | `answer` | Free text (answer) of node question: no free text on the Product Research wire (ARCHITECTURE Q7 rule 6; PCVC-AHEAD §5); private memory only; never crosses, feeds none. |
| `node:question` | `trust` | Production contract field (room trust / production trust_state). fail-closed default: private memory never crosses unless a human opens this row. |
| `node:gap` | `gapId` | Room-local slug or id of node gap ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `node:gap` | `absenceCode` | Production contract field (room-kernel SlotState.absenceCode (typed Absence)). fail-closed default: private memory never crosses unless a human opens this row. |
| `node:gap` | `items` | Room-local ids of the items a gap blocks; private memory only; never crosses, feeds none. |
| `node:gap` | `trust` | Production contract field (room trust / production trust_state). fail-closed default: private memory never crosses unless a human opens this row. |
| `relation:HOLDS` | `asOf` | As-of date of the holder-row link. Fail-closed. |
| `relation:ISSUED_IN` | `closeDate` | Close date of the financing. Fail-closed. |
| `relation:APPROVED_BY` | `approvalHash` | Hash of relation APPROVED_BY: a pin, never a fact; hashes are left out of memory facts. |
| `relation:PRICED_UNDER` | `valuationDate` | Valuation date on a private grant-to-409A link; private memory only; never crosses, feeds none. |
| `relation:RANKS_ABOVE` | `seniority` | Seniority rank in the preference stack. Fail-closed. |
| `relation:CONVERTS_INTO` | `scenarioId` | Room-local slug or id of relation CONVERTS_INTO ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `relation:SOURCED_FROM` | `sha256` | Hash of relation SOURCED_FROM: a pin, never a fact; hashes are left out of memory facts. |
| `relation:SOURCED_FROM` | `page` | Page of the source document a value was extracted from. Fail-closed. |
| `relation:RECONCILES` | `reported` | Property of relation RECONCILES, which rule private-ends made private-only; private memory only; never crosses, feeds none. |
| `relation:RECONCILES` | `ledger` | Property of relation RECONCILES, which rule private-ends made private-only; private memory only; never crosses, feeds none. |
| `relation:RECONCILES` | `delta` | Property of relation RECONCILES, which rule private-ends made private-only; private memory only; never crosses, feeds none. |
| `relation:CONTRADICTS` | `reported` | Part of the contradiction record (both figures, the delta, the acknowledgement). Fail-closed. |
| `relation:CONTRADICTS` | `ledger` | Part of the contradiction record (both figures, the delta, the acknowledgement). Fail-closed. |
| `relation:CONTRADICTS` | `delta` | Part of the contradiction record (both figures, the delta, the acknowledgement). Fail-closed. |
| `relation:CONTRADICTS` | `averaged` | Ban guard for the forbidden verb AVERAGE: always false, never a fact; private memory only; never crosses, feeds none. |
| `relation:CONTRADICTS` | `acknowledged` | Part of the contradiction record (both figures, the delta, the acknowledgement). Fail-closed. |
| `relation:BLOCKED_BY` | `absenceCode` | Production contract field (room-kernel SlotState.absenceCode (typed Absence)). fail-closed default: private memory never crosses unless a human opens this row. |
| `relation:SUPERSEDES` | `asOf` | Carried from tracn.update relation:SUPERSEDES (every property private-only): Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |
| `relation:SUPERSEDES` | `certificateId` | Room-local slug or id of relation SUPERSEDES ('Id' suffix), not an API-owned id: the API owns entityId/runId/definitionId and internal ids are left out of facts; private memory only; never crosses, feeds none. |
| `relation:ANSWERS` | `ccv` | Carried from tracn.update relation:ANSWERS (every property private-only): Room-private value of a private update room; private context crosses only as an HMAC opaqueBinding, never as a value. |

## 5. Write map
| Hop | Writes (write "nothing" explicitly) | PROD/FUTURE |
|---|---|---|
| H1 | nothing | PROD |
| H2 | nothing | PROD |
| H3 | preview row only | FUTURE |
| H4 | `app.privacy_memory_node` / `_relation` / `_property` / `app.privacy_app_source` per MAPPING `pg18_target` | FUTURE |
| H5 | nothing (not used) | PROD pipe |
| H6 | nothing (not used) | PROD |

## 6. Failure map
| Case | Where | Caller-visible status |
|---|---|---|
| Rejected before accept | H1/H2 | 404 not in manifest, 413 body > 1 MiB, 415 non-JSON (H1); 403 `request_denied`, 401 `authentication_required` (H2) |
| Pack fails verify | H3 | 422 with the `verifyMembers` reason; 400 bad pack; 409 changed replay or conflict |
| Fail inside backend | H4 | 409 / 422 via the H3 translate |
| Empty / partial research | H5/H6 | not applicable: Cap starts no research |
| Timeout | H1 (10 s) / H5 intake (3 s) | 504 from the Worker after 10 s (H1); H5 not used |

## 7. PCVC impact (required; see `PCVC-AHEAD.md`)
| Change | memory schema | 'possible memory' return shape | expectations | PCVC dev branch / PR | status |
|---|---|---|---|---|---|
| concept `tracn.cap` (MAPPING `pcvc_impact`) | none: Cap adds no PCVC memory kind; every row is private memory (future app.privacy_memory_node / app.privacy_memory_relation). Owner-attested holdings may later land in app.canonical_entity_claims with origin_kind first-party-attestation, never in pcvc.* or PCVCEligibleMemory (privateInfluenced true). | none: Cap dispatches no research requirement. | No holder, share count, %, term, FMV or approval in any dispatch or in Neo4j; pcvcSavedWrites 0 (graph.schema.json). The five 'new' rows are Entity Intelligence catalogue proposals (Δ1-Δ5) for the tracn-api owner, not memory changes. | not-started (owner: tracn-api contracts/pcvc/** decides Δ1-Δ5; decision D6) | not-started (owner: tracn-api contracts/pcvc/** decides Δ1-Δ5; decision D6) |
| `node:company` | none (organization entity already in the catalogue) | none (Cap dispatches no requirement) | identity only via the API entityId; a PCVC candidateId is not an Entity id; never matched by name or domain | not-started | not-started |
| `node:pool` | none (Cap adds no PCVC memory kind; the delta is an Entity Intelligence catalogue proposal, not a memory change) | none (feeds none in v1; Cap dispatches no requirement) | proposed Δ1 organization.0xx.equity-incentive-pool; the tracn-api owner decides (contracts/pcvc/**). Until then nothing crosses. | not-started (owner: tracn-api contracts/pcvc/**) | not-started (owner: tracn-api contracts/pcvc/**) |
| `node:valuation` | none (Cap adds no PCVC memory kind; the delta is an Entity Intelligence catalogue proposal, not a memory change) | none (feeds none in v1; Cap dispatches no requirement) | proposed Δ4 organization.0xx.common-stock-fmv-409a; the tracn-api owner decides (contracts/pcvc/**). Until then nothing crosses. | not-started (owner: tracn-api contracts/pcvc/**) | not-started (owner: tracn-api contracts/pcvc/**) |
| `relation:RANKS_ABOVE` | none (Cap adds no PCVC memory kind; the delta is an Entity Intelligence catalogue proposal, not a memory change) | none (feeds none in v1; Cap dispatches no requirement) | proposed Δ3 organization.0xx.liquidation-preference-stack; the tracn-api owner decides (contracts/pcvc/**). Until then nothing crosses. | not-started (owner: tracn-api contracts/pcvc/**) | not-started (owner: tracn-api contracts/pcvc/**) |

29 per-node / per-relation entries declare `memory_schema: none` and `possible_memory_return_shape: none` (MAPPING), so they add no row.

## 8. Open deltas (production vs design; not a fix plan)
Five proposed Entity Intelligence definitions (GRAPH-SKETCH.md §4; decision D6). Each is a **tracn-api proposal**: owner tracn-api (`contracts/pcvc/**`), dev_branch **not-started**, status **not-started**. TRACN SUPERVISOR carries them into the API dev note; the tracn-api owner decides. Until then every row below stays `feeds: ["none"]` and `must_not_cross_boundary: true`.

| Δ | Proposed definition | Why no existing definition fits | MAPPING rows naming `new` | Owner | Status |
|---|---|---|---|---|---|
| Δ1 | `organization.0xx.equity-incentive-pool` | organization.009 is ownership, not the unissued reserve | node pool; pool.reserved, .outstanding, .exercised, .available | tracn-api | not-started |
| Δ2 | `organization.0xx.convertible-instrument-terms` | organization.037 records the financing event, not the SAFE / note terms | instrument.kind, .purchaseAmount, .valuationCap, .capBasis, .discount, .interestRate, .dayCount, .maturity, .mfn | tracn-api | not-started |
| Δ3 | `organization.0xx.liquidation-preference-stack` | organization.012 is voting and control, not economic preference | relation RANKS_ABOVE (+ .seniority); security_class.liqPrefMultiple, .participation, .seniority, .originalIssuePrice, .conversionPrice; company.authorizedByClass | tracn-api | not-started |
| Δ4 | `organization.0xx.common-stock-fmv-409a` | organization.036 is company valuation, a different measure (conflating them is a known error) | node valuation; valuation.fmvPerCommon | tracn-api | not-started |
| Δ5 | `organization.0xx.fully-diluted-basis` | organization.009 has percentages but no denominator definition | holding.fdBasis | tracn-api | not-started |

Per-row list (generated from MAPPING by `opgrok-mode-gate concept derive concepts/bin-concept-cap pipe-fit`):

1. **Proposed tracn-api delta** for `node:pool`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ1 organization.0xx.equity-incentive-pool (pool reserved/outstanding/exercised/available; organization.009 is ownership, not the unissued reserve)
2. **Proposed tracn-api delta** for `node:valuation`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ4 organization.0xx.common-stock-fmv-409a (fmvPerCommon; organization.036 is company valuation, a different measure with a different safe-harbor lifetime)
3. **Proposed tracn-api delta** for `relation:RANKS_ABOVE`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ3 organization.0xx.liquidation-preference-stack (multiple, participation, seniority/RANKS_ABOVE, original issue price, conversion price, authorizedByClass; organization.012 is voting and control, not economic preference)
4. **Proposed tracn-api delta** for `node:company.authorizedByClass`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ3 organization.0xx.liquidation-preference-stack (multiple, participation, seniority/RANKS_ABOVE, original issue price, conversion price, authorizedByClass; organization.012 is voting and control, not economic preference)
5. **Proposed tracn-api delta** for `node:security_class.liqPrefMultiple`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ3 organization.0xx.liquidation-preference-stack (multiple, participation, seniority/RANKS_ABOVE, original issue price, conversion price, authorizedByClass; organization.012 is voting and control, not economic preference)
6. **Proposed tracn-api delta** for `node:security_class.participation`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ3 organization.0xx.liquidation-preference-stack (multiple, participation, seniority/RANKS_ABOVE, original issue price, conversion price, authorizedByClass; organization.012 is voting and control, not economic preference)
7. **Proposed tracn-api delta** for `node:security_class.seniority`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ3 organization.0xx.liquidation-preference-stack (multiple, participation, seniority/RANKS_ABOVE, original issue price, conversion price, authorizedByClass; organization.012 is voting and control, not economic preference)
8. **Proposed tracn-api delta** for `node:security_class.originalIssuePrice`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ3 organization.0xx.liquidation-preference-stack (multiple, participation, seniority/RANKS_ABOVE, original issue price, conversion price, authorizedByClass; organization.012 is voting and control, not economic preference)
9. **Proposed tracn-api delta** for `node:security_class.conversionPrice`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ3 organization.0xx.liquidation-preference-stack (multiple, participation, seniority/RANKS_ABOVE, original issue price, conversion price, authorizedByClass; organization.012 is voting and control, not economic preference)
10. **Proposed tracn-api delta** for `node:holding.fdBasis`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ5 organization.0xx.fully-diluted-basis (holding.fdBasis, the FD denominator definition; organization.009 has percentages but no denominator)
11. **Proposed tracn-api delta** for `node:instrument.kind`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ2 organization.0xx.convertible-instrument-terms (SAFE and note cap, discount, interest, day count, maturity, MFN, pre/post basis; organization.037 records the event, not the terms). Overrides the generator carry from Update's period.kind (a different meaning).
12. **Proposed tracn-api delta** for `node:instrument.purchaseAmount`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ2 organization.0xx.convertible-instrument-terms (SAFE and note cap, discount, interest, day count, maturity, MFN, pre/post basis; organization.037 records the event, not the terms)
13. **Proposed tracn-api delta** for `node:instrument.valuationCap`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ2 organization.0xx.convertible-instrument-terms (SAFE and note cap, discount, interest, day count, maturity, MFN, pre/post basis; organization.037 records the event, not the terms)
14. **Proposed tracn-api delta** for `node:instrument.capBasis`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ2 organization.0xx.convertible-instrument-terms (SAFE and note cap, discount, interest, day count, maturity, MFN, pre/post basis; organization.037 records the event, not the terms)
15. **Proposed tracn-api delta** for `node:instrument.discount`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ2 organization.0xx.convertible-instrument-terms (SAFE and note cap, discount, interest, day count, maturity, MFN, pre/post basis; organization.037 records the event, not the terms)
16. **Proposed tracn-api delta** for `node:instrument.interestRate`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ2 organization.0xx.convertible-instrument-terms (SAFE and note cap, discount, interest, day count, maturity, MFN, pre/post basis; organization.037 records the event, not the terms)
17. **Proposed tracn-api delta** for `node:instrument.dayCount`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ2 organization.0xx.convertible-instrument-terms (SAFE and note cap, discount, interest, day count, maturity, MFN, pre/post basis; organization.037 records the event, not the terms)
18. **Proposed tracn-api delta** for `node:instrument.maturity`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ2 organization.0xx.convertible-instrument-terms (SAFE and note cap, discount, interest, day count, maturity, MFN, pre/post basis; organization.037 records the event, not the terms)
19. **Proposed tracn-api delta** for `node:instrument.mfn`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ2 organization.0xx.convertible-instrument-terms (SAFE and note cap, discount, interest, day count, maturity, MFN, pre/post basis; organization.037 records the event, not the terms)
20. **Proposed tracn-api delta** for `node:pool.reserved`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ1 organization.0xx.equity-incentive-pool (pool reserved/outstanding/exercised/available; organization.009 is ownership, not the unissued reserve)
21. **Proposed tracn-api delta** for `node:pool.outstanding`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ1 organization.0xx.equity-incentive-pool (pool reserved/outstanding/exercised/available; organization.009 is ownership, not the unissued reserve)
22. **Proposed tracn-api delta** for `node:pool.exercised`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ1 organization.0xx.equity-incentive-pool (pool reserved/outstanding/exercised/available; organization.009 is ownership, not the unissued reserve)
23. **Proposed tracn-api delta** for `node:pool.available`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ1 organization.0xx.equity-incentive-pool (pool reserved/outstanding/exercised/available; organization.009 is ownership, not the unissued reserve)
24. **Proposed tracn-api delta** for `node:valuation.fmvPerCommon`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ4 organization.0xx.common-stock-fmv-409a (fmvPerCommon; organization.036 is company valuation, a different measure with a different safe-harbor lifetime)
25. **Proposed tracn-api delta** for `relation:RANKS_ABOVE.seniority`: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: ["none"]` and `must_not_cross_boundary: true` until the owner decides. Notes: hand: proposed delta Δ3 organization.0xx.liquidation-preference-stack (multiple, participation, seniority/RANKS_ABOVE, original issue price, conversion price, authorizedByClass; organization.012 is voting and control, not economic preference)

## Parking (bugs, rewrite ideas)
- §3/§4/§7/§8 are generated from MAPPING.json by `inputs/make_pipe_fit.py`; regenerate after any MAPPING change.
- room-kernel has no Idempotency-Key handling and no 428 (app.ts @3863cca); the export hop H3 must add both or the contract must say why not.

