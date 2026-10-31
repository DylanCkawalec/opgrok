# Adapter contract (tool-neutral)

Any MCP server or script can serve the staged-asset experts if it offers three capabilities. Names below are neutral on purpose; map them to whatever your tools are called.

| Capability | Input | Output | Side effects |
|---|---|---|---|
| plan | subject, anatomy, materials, style, pose, proportions, generation mode | a generation brief (prompt, negatives, views, rule check), always labelled `concept_blockout` | none, free |
| stage check | asset id, stage S1..S8, a mesh or bundle source | measured rows, each `MEASURED`, `FAIL` or `NOT_RUN`; pass only if every required row is MEASURED | appends one record to the asset's append-only gate log |
| status | asset id | the ladder per stage, which stage blocks the next, the verdict, log integrity | none, free |

## Behaviour an adapter must keep

- **Ordering.** A stage check for stage N fails with an "out of order" error when stage N-1 has not passed, or when the topology changed after it passed.
- **Row labels.** A row that could not be measured is `NOT_RUN` and fails the gate. There is no green by default.
- **Generator guard.** Intake of a generator-origin model that is labelled as a character or creature is refused unless a certificate exists for that exact file hash. The refusal carries the measured numbers (triangle share, shells, non-manifold edges, holes, duplicates, UV coverage, rig).
- **Certificate.** A certificate binds the hash of an exported file after all eight stages passed. A later stage run invalidates it.
- **No hidden spend.** Plan and status are free and make no network call. Anything that calls a paid provider is a separate tool and needs the owner's approval each time.
- **Source roots.** A source path must sit under allowed roots; secret-like paths are denied.

## Per-part use

The adapter's stage check is asset-level (it measures a bundle). Per-part state lives in the part graph (`part-graph.schema.json`). A stage is recorded PASS on the graph only from the gate rows that name that part, and the asset-level stage passes only when every part has passed it. `stage_router.py` computes order, readiness (including batches of joined parts) and the asset verdict from the graph; it makes no calls.

## Files

- `part-graph.schema.json` shape of the graph
- `stage_router.py` validate, order, next, status (stdlib, read-only)
- `example-part-graph.json` a small valid graph; `example-split-body-graph.json` a split body with joined parts
- `test_stage_router.py` tests: `python3 -m unittest discover -s experts/staged-assets/adapters -p 'test_*.py'`
