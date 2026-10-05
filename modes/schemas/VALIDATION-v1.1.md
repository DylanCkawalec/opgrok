# Question callback schema v1.1: validation record

Date: 2026-10-04 PT. Schema: `modes/schemas/question-callback.schema.json`
(`$id supergrok-tracn.question-callback.v1.1`, sha256 `2cf1ba84b48fab14645a2ae66b60d1177d8eea03965163407fb398b200f7de21`).
v1 for comparison: the same file at the parent commit (sha256 `e29ea00d0d32f80ade8a5dea3f0e9d0b0b4bafbaa10e927bbcdb9282c5dfffb5`).
Validator: jsonschema 4.26.0, Draft 2020-12, via `modes/schemas/tools/validate_question_callback.py`.
Decision: D2 in `/workspace/bot/plans/research/cap/DECISIONS.md` (approved with conditions: additive only, everything that passed v1 still passes, Update re-validated).

## What changed (additive only)
- `spec` accepts `supergrok-tracn.question-callback.v1` **or** `...v1.1`.
- `route.path` accepts the v1 form `^/apps/<app>/…` (unchanged, now `$defs.apps_route`) **or** the real room-kernel form `$defs.kernel_route`: `POST /api/<slug>/rooms/(:id|{id})/(answer|enrich|helper|acknowledge|tools/:name|probes/:probeId/search)`.
- `route.operationId` accepts the v1 form `<app>.<op>` or an `interfaceTable` id, and `question.allOf` pairs them: an `/apps/` path keeps the v1 form; `…/answer` must be `answerSave`, `…/enrich` `questionEnrich`, `…/acknowledge` `acknowledge`, `…/tools/:name` `toolRun`, `…/probes/:probeId/search` `probeSearch`, `…/helper` the room's helper name (interfaces.ts:48).
- Not changed: every other rule, including `idempotency_key.required = true` and `expected_ccv` 409/428.

## Where the routes are defined (citation)
`tracn-private-apps` commit `3863cca97e0f63d8090e488737d9639eb17693fd`:
- `packages/room-kernel/src/app.ts:423`: `app.post(\`/api/${rules.slug}/rooms/:id/answer\`, …)`.
- `packages/room-kernel/src/app.ts:616`: `app.post(\`/api/${rules.slug}/rooms/:id/enrich\`, …)`.
- `packages/room-kernel/src/interfaces.ts:46-54`: the `interfaceTable` rows for `answer` (`answerSave`), `probes/:probeId/search` (`probeSearch`), `helper`, `enrich` (`questionEnrich`), `tools/:name` (`toolRun`), `acknowledge`.

These files are **not** in `/workspace/bot/APPENDIX-baseline` (it holds only `APPENDIX/<app>/docs`; a search for `room-kernel/src/app.ts`, `interfaces.ts` and `rooms/:id/answer` there finds nothing). They were read read-only from the Mac checkout, and `interfaces.ts` is pinned at `tools/_source/room-kernel/interfaces.ts` (sha256 `29769214…05f4cb`, see `tools/_source/room-kernel/PROVENANCE.md`).

## Results
| Check | v1 | v1.1 | Expected |
|---|---|---|---|
| `examples/question-callback.valid.json` | 0 errors | 0 errors | 0 |
| `examples/question-callback.invalid.json` (11 cases) | 11/11 rejected | 11/11 rejected, same error count per case (1,1,1,1,1,1,2,1,1,3,3) | all rejected, unchanged |
| Cap research catalog `plans/research/cap/cap.question-callback.json` (8 q, `/apps/cap/…`) | 0 errors | 0 errors | 0 |
| Same catalog with every route rewritten to `POST /api/cap/rooms/:id/answer` + `answerSave` | 16 errors (path + operationId × 8) | 0 errors | v1 rejects, v1.1 accepts |
| 8 kernel-route positives (answer `:id` / `{id}` + spec v1.1, enrich, acknowledge, tools/:name, tools/setIssuer, probe search, helper) | n/a | 8/8 valid | valid |
| 8 negatives (answer with `questionEnrich`, answer with `<app>.answer_save`, `/compile`, `/commit`, `/rooms` list, `/apps` path with `answerSave`, spec `v2`, `/api/<app>/answer`) | 8/8 rejected | 8/8 rejected | rejected |

Command: `/tmp/qcvenv/bin/python modes/schemas/tools/validate_question_callback.py --report --v1 <v1 schema> /workspace/bot/plans/research/cap/cap.question-callback.json` → `RESULT: PASS`.

## Update's question catalog (read-only re-validation)
`bin-concept-update` ships **no catalog in the question-callback format** (no file in the repo or under `/workspace/bot` has `"spec": "supergrok-tracn.question-callback…"` apart from the schema examples and the Cap brief). Its question files are the room guide and probe catalogs:

| File (sha256) | vs question-callback v1 | vs v1.1 | vs its own schema |
|---|---|---|---|
| `docs/schemas/guide.catalog.json` (`e0fdada4…6745`, `kind tracn.update.guide`) | 7 errors (missing `spec`, `app`, `catalog_version`, `root`, `deliverable_fields`, `questions`; extra `kind`/`cards`) | 7 errors, identical | n/a |
| `docs/schemas/probes.catalog.json` (`ad1c4d5e…ec2`, 41 probes) | 7 errors, same shape mismatch | 7 errors, identical | `docs/schemas/question.schema.json` (`supergrok-tracn.question.v1`): 41/41 probes, 0 errors |

So v1.1 changes nothing for Update (no regression and no new pass): Update's questions were never written under the callback contract. Writing an Update `questions.catalog.json` under v1.1 is open work for Update's owner (plan 04 day 1), not done here.

## Open delta (production vs contract; not fixed by a schema)
room-kernel enforces `expectedCcv` (enrich: not a number or not equal → 409, app.ts:623) but has **no `Idempotency-Key` handling and no 428** in app.ts. The contract keeps both as requirements. A catalog that names a kernel route is therefore a contract the kernel only partly honors today: same-key replay (200 stored / 409 `token_replayed`) and missing ccv → 428 need a room-kernel change (owner: tracn-private-apps).
