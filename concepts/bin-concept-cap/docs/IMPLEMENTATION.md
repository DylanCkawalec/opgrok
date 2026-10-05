# IMPLEMENTATION — bin-concept-cap (`tracn.cap`)

## Reuse (DoD G6)

Cap re-implements nothing from the baseline. Today Cap is a concept crate on the box (graph grammar, MAPPING, question catalog, SYNTHETIC fixture, Mode 2 circuits); **no Cap runtime exists in tracn-private-apps yet**, so every item below is *planned reuse* with the issue that registers it. Anchors: tracn-private-apps @3863cca, read read-only (`tools/_source/room-kernel/PROVENANCE.md`).

| # | Baseline item | Anchor | Reused? | Justification (what is missing, why, issue to raise in tracn-private-apps) |
|---|---|---|---|---|
| R1 | room-kernel `createRoomApp` + pack/verify | `packages/room-kernel/src/app.ts:247` `createRoomApp`; `pack.ts:501` `sealCertificate`, `:609` `verifyPackZip`, `:621` `verifyMembers` | planned (not yet) | Cap's room is `createRoomApp` for slug `cap` with no route of its own: `docs/openapi.yaml` is exactly `interfaceTable('cap')` (29/29 matched below). The pack is sealed with `sealCertificate` and checked with `verifyPackZip`; Cap's circuits run as room tools (`toolRun`), never as new routes. On the box, `bin-concept-cap build` seals the concept pack with the spec v2 port of `sealCertificate` (`modes/artifact/src/pack_v2.rs`) and `verify_pack_port.py` checks it. Missing: no `cap` room package in tracn-private-apps. Issue to raise: "Add the `cap` room on room-kernel createRoomApp (slug cap, 8 questions from docs/schemas/questions.catalog.json, no helper)". Idempotency-Key and 428 are **not** part of this reuse: see G1. |
| R2 | room-shell `RoomWorkspace.vue` | `packages/room-shell/RoomWorkspace.vue` | planned (not yet) | Cap's screen is `RoomWorkspace.vue` unchanged: 4 visible prompts (q2, q6, q7, q8), the rest hidden. Missing: reader slices (an investor sees only their row + totals; fund analysts per-holding `ownershipFd`), which need share modes `workspace / profile-only / pointer` (RISKS.md §3). Issue to raise: "room-shell share modes for reader slices". |
| R3 | gateway `catalog.ts` registration | `gateway/src/catalog.ts:49` `apps: PrivacyApp[]` (vdr + `roomApp(correction|desk|dispute|preprint|prior)`) | planned (not yet) | `cap` is not in `apps`; it is registered with `roomApp('cap')` like the five room apps. The brief (CONCEPT.md, road to success) lists the other gateway lists that must name `cap`: the slug regex, `mcp-hub.ts`, `memory.ts` privateApps, `maps.ts`, `agency.ts` banTokensFor (not re-read here). Issue to raise: "Register cap in the gateway catalog and app lists". |
| R4 | gateway `memory.ts` `shelfBans` | `gateway/src/memory.ts:117-124` `shelfBans`; unlisted apps default to `['WRITE_PUBLIC']` (`assertShelf`, `:127`) | planned (proposal) | Unlisted, Cap would get only `['WRITE_PUBLIC']` and miss `CONVERT_SILENT`, `TYPE_FD` and `VALUE_OPINION`. The entry is `docs/pcvc/SHELF-BANS.proposal.json` (7 verbs, from `docs/schemas/bans.json`): `'tracn.cap': ['WRITE_PUBLIC', 'AVERAGE', 'RESTATE_SILENT', 'ESTIMATE', 'CONVERT_SILENT', 'TYPE_FD', 'VALUE_OPINION']`. Issue to raise: "Add the cap shelfBans entry". |
| R5 | room-kernel `market-maps.ts` `requires` | `packages/room-kernel/src/market-maps.ts:24` `requires: MapNeed[]`; app helpers exist only for vdr, correction, desk, dispute, preprint, prior | not used (v1) | Cap has no public helper lookup and no market map in v1: no MAPPING row feeds `research_search`, `enrichment_gap` or `goal_research`, and holders are never identified by name. A `requires` entry would declare a need Cap does not have. Revisit if a public reference (e.g. a YC form version, `origin: tracn` with URL) becomes a probe. No issue to raise. |
| G1 | Idempotency-Key replay (200 stored / 409 `token_replayed`) and 428 on a missing `expectedCcv` | `packages/room-kernel/src/app.ts` @3863cca: no `Idempotency-Key` handling and no 428 (`tools/_source/room-kernel/PROVENANCE.md`; `modes/schemas/VALIDATION-v1.1.md`); the kernel enforces only `expectedCcv` 409 (`app.ts:623`) | no: **proposed gap** (not reused; the kernel does not have it) | Cap's question catalog (schema v1.1) requires both on `POST /api/cap/rooms/:id/answer`; room-kernel does not implement them, so Cap does not claim them as reused. Issue to raise in tracn-private-apps: add Idempotency-Key replay and 428-on-missing-ccv to the `createRoomApp` routes that move the room. |

The shelfBans proposal is `docs/pcvc/SHELF-BANS.proposal.json` (built from `docs/schemas/bans.json`).

## Interface (`interfaceTable(slug)` vs `docs/openapi.yaml`)

`interfaceTable('cap')` has 29 routes in total, including `GET /health` and `POST /mcp` (27 under `/api/cap`). `docs/openapi.yaml` has 29 operations. Matched 29 of 29; 0 kernel routes missing from the OpenAPI; 0 OpenAPI operations not in the table. Paths compare with `/apps/cap` = `/api/cap` and every path parameter equal.

| # | Method | Kernel route | operationId | Moves the room | In docs/openapi.yaml | Status |
|---|---|---|---|---|---|---|
| K1 | GET | `/api/cap/rooms` | `roomList` | no | `GET /api/cap/rooms` (roomList) | matched |
| K2 | GET | `/health` | `health` | no | `GET /health` (health) | matched |
| K3 | GET | `/api/cap/health` | `roomHealth` | no | `GET /api/cap/health` (roomHealth) | matched |
| K4 | GET | `/api/cap/guide` | `guideList` | no | `GET /api/cap/guide` (guideList) | matched |
| K5 | GET | `/api/cap/guide/:slot` | `guideGet` | no | `GET /api/cap/guide/{slot}` (guideGet) | matched |
| K6 | GET | `/api/cap/probes/:probeId` | `probeGet` | no | `GET /api/cap/probes/{probeId}` (probeGet) | matched |
| K7 | POST | `/api/cap/agents/tokens` | `agentToken` | no | `POST /api/cap/agents/tokens` (agentToken) | matched |
| K8 | POST | `/api/cap/sessions/connect` | `sessionConnect` | no | `POST /api/cap/sessions/connect` (sessionConnect) | matched |
| K9 | POST | `/api/cap/sessions/approve` | `sessionApprove` | yes (expectedCcv) | `POST /api/cap/sessions/approve` (sessionApprove) | matched |
| K10 | POST | `/api/cap/rooms` | `roomCreate` | no | `POST /api/cap/rooms` (roomCreate) | matched |
| K11 | GET | `/api/cap/rooms/:id` | `roomGet` | no | `GET /api/cap/rooms/{id}` (roomGet) | matched |
| K12 | DELETE | `/api/cap/rooms/:id` | `roomDelete` | no | `DELETE /api/cap/rooms/{id}` (roomDelete) | matched |
| K13 | POST | `/api/cap/rooms/:id/intake-block` | `intakeBlock` | yes (expectedCcv) | `POST /api/cap/rooms/{id}/intake-block` (intakeBlock) | matched |
| K14 | POST | `/api/cap/rooms/:id/answer` | `answerSave` | yes (expectedCcv) | `POST /api/cap/rooms/{id}/answer` (answerSave) | matched |
| K15 | POST | `/api/cap/rooms/:id/probes/:probeId/search` | `probeSearch` | yes (expectedCcv) | `POST /api/cap/rooms/{id}/probes/{probeId}/search` (probeSearch) | matched |
| K16 | POST | `/api/cap/rooms/:id/helper` | `<helper>` | yes (expectedCcv) | `POST /api/cap/rooms/{id}/helper` (helper) | matched |
| K17 | POST | `/api/cap/rooms/:id/enrich` | `questionEnrich` | yes (expectedCcv) | `POST /api/cap/rooms/{id}/enrich` (questionEnrich) | matched |
| K18 | POST | `/api/cap/rooms/:id/tools/:name` | `toolRun` | yes (expectedCcv) | `POST /api/cap/rooms/{id}/tools/{name}` (toolRun) | matched |
| K19 | POST | `/api/cap/rooms/:id/acknowledge` | `acknowledge` | yes (expectedCcv) | `POST /api/cap/rooms/{id}/acknowledge` (acknowledge) | matched |
| K20 | POST | `/api/cap/rooms/:id/compile` | `compile` | yes (expectedCcv) | `POST /api/cap/rooms/{id}/compile` (compile) | matched |
| K21 | GET | `/api/cap/rooms/:id/artifacts/:kind` | `artifactGet` | no | `GET /api/cap/rooms/{id}/artifacts/{kind}` (artifactGet) | matched |
| K22 | POST | `/api/cap/rooms/:id/commit` | `commit` | yes (expectedCcv) | `POST /api/cap/rooms/{id}/commit` (commit) | matched |
| K23 | POST | `/api/cap/rooms/:id/output/build` | `outputBuild` | yes (expectedCcv) | `POST /api/cap/rooms/{id}/output/build` (outputBuild) | matched |
| K24 | POST | `/api/cap/rooms/:id/output/commit` | `outputCommit` | yes (expectedCcv) | `POST /api/cap/rooms/{id}/output/commit` (outputCommit) | matched |
| K25 | POST | `/api/cap/rooms/:id/output/verify` | `outputVerify` | no | `POST /api/cap/rooms/{id}/output/verify` (outputVerify) | matched |
| K26 | GET | `/api/cap/records` | `recordList` | no | `GET /api/cap/records` (recordList) | matched |
| K27 | POST | `/api/cap/import` | `packImport` | no | `POST /api/cap/import` (packImport) | matched |
| K28 | POST | `/api/cap/verify-fixture` | `verifyFixture` | no | `POST /api/cap/verify-fixture` (verifyFixture) | matched |
| K29 | POST | `/mcp` | `mcp` | no | `POST /mcp` (mcp) | matched |

## Mode 2 circuits

Rust, exact rationals (i128) and integer cents, in `crate/src/circuits/`. See `docs/PASS-LOG.md` for which circuits are done and tested on the SYNTHETIC Ferrow fixture (`inputs/fixtures/cap-ferrow-q3.json`).
