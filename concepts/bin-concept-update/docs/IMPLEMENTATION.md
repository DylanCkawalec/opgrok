---
doc_id: UPD-205
title: "IMPLEMENTATION — Update into the TRACN API"
status: proposal
authority: the plan to land Update behind the API; openapi.yaml (UPD-300) is the wire contract, MODULES.md (UPD-206) the library it wraps
layer: runtime
tags: [implementation, api, idempotency, ccv, statuses, must-land]
summary: "Plan metadata, decisions Product must make first, what is already true with its evidence, numbered requirements, every operation with headers and statuses, the must-land list and deferred follow-ons."
references: [UPD-100, UPD-102, UPD-206, UPD-300]
---

# IMPLEMENTATION — Update into the TRACN API

| Field | Value |
|---|---|
| Plan-ID | UPD-IMPL-1 |
| Status | proposal (nothing deployed) |
| Delivery-Class | new app (app 7) on the shared package |
| Dependencies | VDR sealed deal artifact (onboarding), profile shelf (memory.read/write), Mode 1 certificate store |
| Spec-Targets | `openapi.yaml`, `schemas/*.schema.json`, `schemas/*.catalog.*` |
| Implementation-Targets | `crate/` (lib), `kpi/` (lib) wrapped by the gateway |
| Risk-Tier | medium: investor-facing figures; no money movement |
| Validation-Lanes | `cargo test`, `build.sh` smoke (8 paths), `validate_schemas.py` (+ openapi check), APPENDIX parity check |
| Done-Evidence | `out/smoke/SMOKE-RESULTS.json`, `out/mode4/READINESS.json`, `PASS-LOG.md` |

## Decisions Product must make first
1. **Default cadence at onboarding**: monthly (Visible's recommendation at seed) or quarterly. The binary supports both; the seed asks.
2. **Who counts as an investor of record**: the VDR cap-table holders only, or also later SAFEs. Today: VDR holders.
3. **Whether LPs get a view of their own** or only the fund's GP forwards the roll-up. Today: a view per fund that holds.
4. **Whether a superseded version is still readable** by investors. Today: yes, through `history`; nothing is deleted.
5. **The burn definition lock**: operating net burn (financing excluded) is the default owner lock; a different definition is a new KPI row, not an edit.

## Already true (here, with evidence)
| Requirement | Where | Evidence |
|---|---|---|
| KPIs computed from pinned exports at either cadence | `kpi::derive` | `kpi/tests/*.rs`, `smoke monthly` |
| Every figure names its certificate | `compile`, `project::packet_pdf` | FACTS lines in `out/packet/update-packet.pdf` |
| Canvas values equal certificates | `crosscheck` | `smoke drift`, `readiness.crossCheck` |
| Owner-only writes | `compile` permissions rule | `smoke forged` |
| Reader isolation | `views` | `is_subset` per view; `tests/library.rs` |
| Supersession, not edits | `history::supersede` | `smoke restated` |
| Onboarding from the VDR | `onboard::seed` | `out/onboarding/`, `tests/library.rs` |
| Same inputs → same bytes | smoke determinism | `deterministic true` × 6 |

## Requirements
- **R-UPD-1 Idempotent writes.** Every POST/PUT that writes takes `Idempotency-Key` (`^[A-Za-z0-9._~-]{8,128}$`). Same key + same body → 200 with the stored result and no second write; same key + different body → 409 `token_replayed`; a missing key → 428. This is the question-callback contract (`schemas/questions.catalog.json`, schema v1.1). It is **proposed, not reused**: room-kernel has no Idempotency-Key handling and no 428 (Reuse G1).
- **R-UPD-2 Optimistic versioning.** Every write takes `If-Match: <expectedCcv>`. Missing → 428; stale → 409 with `currentCcv`. Every write increments the ccv and returns the room to Filling (a sealed room is never written: use supersede).
- **R-UPD-3 Role from the session.** The role and the holder id come from the session. A write the role may not make (roles.catalog.csv) is 403 with no write; the binary's equivalent is the `permissions:` blocker.
- **R-UPD-4 Not found = not visible.** A reader asking for another holder's view or question gets 404, indistinguishable from absent.
- **R-UPD-5 Blockers on the wire.** 409 `stopped` and 422 `refused` bodies carry the binary's blocker strings verbatim (BEHAVIOR §H), so the screen copy is keyed to the same prefixes.
- **R-UPD-6 Compile is idempotent** on `(ccv, packetSchemaHash, visibilityCatalogSha256)`; the same triple returns the same packet bytes.

## Operations
Generated from `openapi.yaml` (26 operations).

| operationId | Route | Headers | Statuses |
|---|---|---|---|
| `update.face` | GET `/apps/update/face` | - | 200 |
| `update.probes` | GET `/apps/update/probes` | - | 200 |
| `update.onboard` | POST `/apps/update/onboard` | Idempotency-Key | 201, 403, 404, 422 |
| `update.open` | POST `/apps/update/rooms` | Idempotency-Key | 201, 403, 409, 422 |
| `update.room` | GET `/apps/update/rooms/{id}` | - | 200, 403, 404 |
| `update.intake_block` | POST `/apps/update/rooms/{id}/intake` | Idempotency-Key, If-Match (expectedCcv) | 200, 403, 409, 422, 428 |
| `update.export_lock` | POST `/apps/update/rooms/{id}/exports/{feedId}/lock` | Idempotency-Key, If-Match (expectedCcv) | 200, 403, 409, 422, 428 |
| `update.derive` | POST `/apps/update/rooms/{id}/derive` | - | 200, 409 |
| `update.route` | POST `/apps/update/rooms/{id}/route/{probeId}` | - | 200, 409 |
| `update.answer_save` | POST `/apps/update/rooms/{id}/answer` | Idempotency-Key, If-Match (expectedCcv) | 200, 403, 409, 422, 428 |
| `update.conflicts` | GET `/apps/update/rooms/{id}/conflicts` | - | 200 |
| `update.acknowledge` | POST `/apps/update/rooms/{id}/conflicts/{edgeId}/acknowledge` | Idempotency-Key, If-Match (expectedCcv) | 200, 403, 404, 409, 428 |
| `update.questions` | GET `/apps/update/rooms/{id}/questions` | - | 200 |
| `update.question` | POST `/apps/update/rooms/{id}/questions` | Idempotency-Key | 201, 403, 422 |
| `update.ask_update` | PUT `/apps/update/rooms/{id}/asks/{askId}` | Idempotency-Key, If-Match (expectedCcv) | 200, 403, 409, 422, 428 |
| `update.helper` | POST `/apps/update/rooms/{id}/helper` | - | 200 |
| `update.compile` | POST `/apps/update/rooms/{id}/compile` | Idempotency-Key, If-Match (expectedCcv) | 200, 409, 428 |
| `update.supersede` | POST `/apps/update/rooms/{id}/supersede` | Idempotency-Key, If-Match (expectedCcv) | 201, 403, 409, 428 |
| `update.history` | GET `/apps/update/rooms/{id}/history` | - | 200 |
| `update.view` | GET `/apps/update/rooms/{id}/views/{role}` | - | 200, 403, 404 |
| `update.lp_rollup` | GET `/apps/update/rooms/{id}/lp-rollup` | - | 200, 403, 409 |
| `update.commit` | POST `/apps/update/rooms/{id}/commit` | Idempotency-Key, If-Match (expectedCcv) | 200, 409, 428 |
| `update.verify` | POST `/apps/update/rooms/{id}/verify` | - | 200, 409 |
| `update.trace` | GET `/apps/update/trace/{id}` | - | 200, 404 |
| `memory.read` | GET `/memory/{profile}` | - | 200, 403 |
| `memory.write` | POST `/memory/{profile}` | Idempotency-Key | 200, 403, 409 |

## Reuse (DoD G6)
Sources read on 2026-10-04 PT. The tracn-private-apps checkout is on Dylan's Mac (`~/Desktop/developer/tracn-private-apps`, HEAD `3863cca`, 2026-10-01 05:37 PT); it was read only, and nothing was written there. Byte copies of the cited files are on the box under `/workspace/refs/tracn-private-apps-3863cca/`. Box sources: `/workspace/bot/supervision/standards/_source/room-kernel-src/{pack,types,grammar,hash}.ts` and `_source/gateway-schema/{memory.schema.json,shelf.sql}`. The read-only APPENDIX baseline (`/workspace/bot/APPENDIX-baseline/APPENDIX`) contains docs only, no runtime code.

Update today is a Rust proof (`crate/`, `kpi/`) with an OpenAPI proposal (`openapi.yaml`). Its pack is sealed by `modes/artifact/src/pack_v2.rs`, a **proof port** of room-kernel `sealCertificate` / `verifyMembers` (`packages/room-kernel/src/pack.ts:501`, `:621`). Production uses room-kernel's TypeScript, not the port. Nothing in the table below is reused yet. Each row says what is missing, why, and the issue to raise in tracn-private-apps. The issues are **drafts and have not been filed**: filing one is an external action that needs Dylan's go-ahead.

| # | Shared piece (source, line) | Update today | Reuse or justification | Issue to raise in tracn-private-apps (draft) |
|---|---|---|---|---|
| RU-1 | `packages/room-kernel` `createRoomApp(options: AppOptions)` (`src/app.ts:247`; `AppOptions` `:87`: `rules: RoomRules`, `roomDir`, `actor`, `store`). Route collector: `onRoute` hook (`app.ts:281-287`) | Not used. There is no Fastify server, no `update-app/`, and no `server/domain.ts`. The room loop (intake → answer → compile → commit) runs in the Rust CLI (`crate/src/main.rs`) | **Justified, to be reused.** Missing: an `update-app` package that passes `RoomRules` (`_source/room-kernel-src/types.ts:115`: `slug: 'update'`, `appId: 'tracn.update'`, `faceId`) to `createRoomApp`. Why not yet: the concept was built on the box as a deterministic proof, and the box has no tracn-private-apps checkout or Node room runtime. Update's catalogs are already in the kernel shape: `schemas/packet-schema.json` (28 slots, 17 required), `probes.catalog.json` and `guide.catalog.json`, so `RoomRules` can load them unchanged. Update-specific steps (KPI derive, export lock, supersede, LP roll-up, views) become room tools under `toolRun` (`interfaces.ts:50-53`) or `rules.compile` | "Add `update-app` (tracn.update) on `createRoomApp`: RoomRules from `concepts/bin-concept-update/docs/schemas/*`, KPI derive + crosscheck as room tools, compile gate = `crate/src/compile.rs` rules" |
| RU-2 | `packages/room-kernel` pack / verify: `sealCertificate` (`pack.ts:501`), `verifyPackDir` (`:593`), `verifyPackZip` (`:609`), `verifyMembers` (`:621`), `provenanceCounts` (`:136`), `assertSourceProvenance` (`:348`) | **Shape reused, code ported.** `docs/out/CERTIFICATE.json` is spec v2, produced by the port (`pack_v2::seal`). The box stand-in `verify_pack_port.py` reports `docs/out` ok and `tamper` failing (PASS-LOG) | **Justified.** Missing: a run of the real `verifyPackDir` on this pack (VALIDATORS.md §1: Mac, Node ≥ 22.6). Why: there is no Node room runtime on the box. When RU-1 lands, the kernel seals the pack itself and the Rust port is retired for Update | "Run `verifyPackDir` on `bin-concept-update/docs/out` and `docs/out/tamper` in CI (expect ok / `member hash mismatch`)" |
| RU-3 | `packages/room-shell` `RoomWorkspace.vue` props (`RoomWorkspace.vue:41-56`: `appId`, `name`, `helper`, `pure`, `ban`, `buildLabel`, `packet{coreQuestion, questionCount, requiredQuestionCount, packetSchemaId, slots}`, `probes`, `guide`, optional `packetSchema`, `graphSchema`, `erd`, `openapi`) | Not used. The preview is generated HTML (`crate/src/preview.rs` → `docs/out/preview/index.html`) | **Justified, to be reused.** Every required prop has a source file: `packet` ← `packet-schema.json`, `probes` ← `probes.catalog.json`, `guide` ← `guide.catalog.json`, `ban` ← `bans.json`, `erd` / `graphSchema` / `openapi` ← `design/ERD.md`, `graph.schema.json`, `openapi.yaml`. Missing: the Update views (founder, investor, LP, observer: `views.rs`) and the LP roll-up have no `RoomWorkspace` slot. Why: room-shell renders one owner workspace per room, and reader views are not a room-shell concept | "room-shell: reader views (role-scoped subset of a sealed room) for tracn.update, or confirm they belong in tracn-web" |
| RU-4 | `gateway/src/catalog.ts` registration: manifest import (`catalog.ts:2-6`), `roomApp(manifest)` (`:30-44`), `apps` list (`:49-67`). Also `privateApps` (`gateway/src/memory.ts:36`) | Not registered: `apps` lists the six baseline apps only; `privateApps` has no `tracn.update` | **Justified.** Missing: `import { manifest as update } from '../../update-app/src/index.ts'`, `roomApp(update)` in `apps`, and `'tracn.update'` in `privateApps`. Why: the import needs the RU-1 package first. Proposed manifest: `{ id: 'tracn.update', name: 'Update', folder: 'update-app', doc: 'APPENDIX/update/docs', questions: 28, required: 17 }` | "Register tracn.update in gateway catalog.ts + memory.ts privateApps (after update-app lands)" |
| RU-5 | `gateway/src/memory.ts` `shelfBans` (`:117-124`); `assertShelf` (`:126-128`) defaults an unlisted app to `['WRITE_PUBLIC']` (`:127`) | No entry. Under the default, the shelf would refuse only `WRITE_PUBLIC` and would let `AVERAGE`, `RESTATE_SILENT` and `ESTIMATE` edges through (ARCHITECTURE Q7 rule 14) | **Proposal (baseline not edited):** add `'tracn.update': ['WRITE_PUBLIC', 'AVERAGE', 'RESTATE_SILENT', 'ESTIMATE'],` to `shelfBans`. This is the verb list in `schemas/bans.json` `verbs` and `graph.schema.json` `forbiddenRelations`, which `m2.ban.scan` already enforces in the binary | "memory.ts shelfBans: add tracn.update = WRITE_PUBLIC, AVERAGE, RESTATE_SILENT, ESTIMATE (+ memory.test.ts case)" |
| RU-6 | `packages/room-kernel/src/market-maps.ts` `requires` (`MapNeed` `:3`; per-app helpers `:27-32`; `MARKET_MAPS` `:34-60`; invariants `:62-74`: exactly 25 maps, every `requires` kind must be in `focusKinds`, no repeated anchor/focus signature) | No helper and no `requires` entry name `tracn.update` | **Justified, proposal.** Missing: `const update = (kind, label) => ({ kind, label, appId: 'tracn.update', appName: 'Update' })` and at least one `requires` that uses it. Candidate: `funding-momentum` (`:49`, "Figures locked to a source, in time order") gains `update('kpi', 'A certified KPI')`, which means adding `kpi` to its `focusKinds` (the `:71` invariant). Why not now: the 25-map count is fixed (`:62`), so this is an edit to an existing map, which belongs to the map owner | "market-maps: let funding-momentum (or investor-syndicate) require tracn.update kpi/investor; keep 25 maps and the :71 invariant" |
| G1 | Idempotency-Key replay (200 stored / 409 `token_replayed`) and 428 on a missing `expectedCcv` | Required by Update's question catalog (`schemas/questions.catalog.json`, 28 questions, every route) and declared in `openapi.yaml` (`IdempotencyKey`, `PreconditionRequired`); the Rust proof has no server, so nothing enforces them yet | **No: proposed gap, not reused.** room-kernel at `3863cca` has neither: `packages/room-kernel/src/app.ts` has no `Idempotency-Key` handling and no 428; it enforces only `expectedCcv` → 409 (`app.ts:305`, `:412`, `:623`; box copy `/workspace/refs/tracn-private-apps-3863cca/`; `modes/schemas/VALIDATION-v1.1.md`). When RU-1 lands, Update needs both added to the kernel, not to an Update fork | "room-kernel: add Idempotency-Key replay (200 stored, 409 token_replayed) and 428-on-missing-expectedCcv to every createRoomApp route that moves the room" |

### Interface vs `interfaceTable('update')` (`packages/room-kernel/src/interfaces.ts:30-66`)
`interfaceTable(slug)` returns **29 routes in total, including `/health` (`:34`) and `/mcp` (`:64`)**: 27 are under `/api/<slug>`. This is the DoD G6 wording; the file has 29 `operationId`s. `interfaceDrift` (`:83-90`) compares them with the routes Fastify registered. Update's `openapi.yaml` has 26 operations under `/apps/update/…` (and `/memory/{profile}`). The gap is **not** 3 missing operations: the prefix, the operation ids and most paths differ. No operation was added to the spec, because adding kernel routes to a Rust-proof spec would describe routes that nothing serves. When RU-1 lands, `createRoomApp` registers all 29 rows and `interfaceDrift` is empty by construction, so the drift closes there, not in this file. The drift is listed below as the G6 "lists the drift" option.

| interfaces.ts line | Kernel route (`slug = update`) | operationId | Update `openapi.yaml` | Drift and reason |
|---|---|---|---|---|
| :33 | GET `/api/update/rooms` | roomList | none | missing: the CLI handles one room per run; the kernel lists rooms |
| :34 | GET `/health` | health | none | missing: no server |
| :35 | GET `/api/update/health` | roomHealth | none | missing: no server |
| :36 | GET `/api/update/guide` | guideList | none (`guide.catalog.json` exists) | missing: the guide is served inside `update.face` |
| :37 | GET `/api/update/guide/:slot` | guideGet | none | missing: same reason |
| :38 | GET `/api/update/probes/:probeId` | probeGet | `update.probes` GET `/apps/update/probes` (whole list) | partial: list only, no single-probe route |
| :39 | POST `/api/update/agents/tokens` | agentToken | none | missing: agent sessions are kernel-owned |
| :40 | POST `/api/update/sessions/connect` | sessionConnect | none | missing: same reason |
| :41 | POST `/api/update/sessions/approve` | sessionApprove | none | missing: same reason |
| :42 | POST `/api/update/rooms` | roomCreate | `update.open` POST `/apps/update/rooms` | renamed + prefix |
| :43 | GET `/api/update/rooms/:id` | roomGet | `update.room` | renamed + prefix |
| :44 | DELETE `/api/update/rooms/:id` | roomDelete | none | missing: Update never deletes (supersession, Decision 4); needs a product call |
| :45 | POST `/api/update/rooms/:id/intake-block` | intakeBlock | `update.intake_block` POST `…/intake` | path differs (`intake` vs `intake-block`) |
| :46 | POST `/api/update/rooms/:id/answer` | answerSave | `update.answer_save` | renamed + prefix |
| :47 | POST `/api/update/rooms/:id/probes/:probeId/search` | probeSearch | `update.route` POST `…/route/{probeId}` | semantics differ: route assigns owner/tracn; search marks a public check searched |
| :48 | POST `/api/update/rooms/:id/helper` | helper | `update.helper` | renamed + prefix (operationId = helper name) |
| :49 | POST `/api/update/rooms/:id/enrich` | questionEnrich | none (`update.question` creates an investor question, a different thing) | missing |
| :50-53 | POST `/api/update/rooms/:id/tools/:name` | toolRun | `update.export_lock`, `update.derive`, `update.supersede`, `update.ask_update` (own routes) | Update-specific ops are separate routes; they should become tools |
| :54 | POST `/api/update/rooms/:id/acknowledge` | acknowledge | `update.acknowledge` POST `…/conflicts/{edgeId}/acknowledge` | path differs (per conflict edge) |
| :55 | POST `/api/update/rooms/:id/compile` | compile | `update.compile` | renamed + prefix |
| :56 | GET `/api/update/rooms/:id/artifacts/:kind` | artifactGet | none | missing: artifacts are files in `docs/out/` |
| :57 | POST `/api/update/rooms/:id/commit` | commit | `update.commit` | renamed + prefix |
| :58 | POST `/api/update/rooms/:id/output/build` | outputBuild | none | missing alias of compile |
| :59 | POST `/api/update/rooms/:id/output/commit` | outputCommit | none | missing alias of commit |
| :60 | POST `/api/update/rooms/:id/output/verify` | outputVerify | `update.verify` POST `…/verify` | path differs |
| :61 | GET `/api/update/records` | recordList | none | missing |
| :62 | POST `/api/update/import` | packImport | none | missing (verify-only import) |
| :63 | POST `/api/update/verify-fixture` | verifyFixture | none | missing (box equivalent: `bin-concept-update verify-pack`) |
| :64 | POST `/mcp` | mcp | none | missing: no MCP server; the CLI is the agent surface |

Update-only operations with no kernel row: `update.face`, `update.onboard`, `update.derive`, `update.export_lock`, `update.conflicts`, `update.questions`, `update.question`, `update.ask_update`, `update.supersede`, `update.history`, `update.view`, `update.lp_rollup`, `update.trace`, and `memory.read` / `memory.write`. The last two are gateway profile memory, not room routes. Totals over the 29 kernel rows: 9 are served under another name or path (`:42`, `:43`, `:45`, `:46`, `:48`, `:54`, `:55`, `:57`, `:60`), 2 partially (`:38`, `:47`), 1 as separate routes (`:50-53`), and 17 are missing.

## Must land (before calling it integrable)
| ID | Item | Proof today |
|---|---|---|
| ML-1 | Gateway wraps `compile` and returns `STOP.json` as 409 | CLI `compile` |
| ML-2 | Views served per session role; `is_subset` on every response | `views::is_subset` |
| ML-3 | Cross-check on every write that touches a locked node, not only at compile | `crosscheck` (compile time) |
| ML-4 | Permissions from auth, not from a note's source column | permissions rule (trusted input) |
| ML-5 | Supersede notifies readers of the earlier version | — (not built) |
| ML-6 | ERD and SQL generated from the same grammar | ERD generated; SQL not |

## Deferred follow-ons
- **Supersession of questions and asks**: an answer a later period replaces is marked `rejected`, not deleted (VDR TRACN-IMPLEMENTATION's deferred item, adopted).
- **Partial periods** (a first month that starts mid-month).
- **Multi-currency** KPIs (today: USD; p.12 FX is Draft coverage only).

## Handoff assumptions
The binaries trust the `source` column of the room notes as the author; production must replace that with the session. The VDR artifact is trusted by hash; production must also check the signer.
