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
- **R-UPD-1 Idempotent writes.** Every POST/PUT that writes takes `Idempotency-Key`. Same key + same body → the first response; same key + different body → 422.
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
| `update.ask_update` | PUT `/apps/update/rooms/{id}/asks/{askId}` | Idempotency-Key, If-Match (expectedCcv) | 200, 403, 409, 422 |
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
