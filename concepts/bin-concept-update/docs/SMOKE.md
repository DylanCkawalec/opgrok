# SMOKE — bin-concept-update

What the binary run checks, and where the evidence is. Commands run from the repo root.

```sh
cargo build
concepts/bin-concept-update/build.sh --baseline <APPENDIX, read-only>
# which runs, in order:
python3 concepts/bin-concept-update/inputs/make_catalogs.py      # face, probes, routing, grammar, bans
python3 concepts/bin-concept-update/inputs/make_schemas.py       # product schemas + KPI catalog
python3 concepts/bin-concept-update/inputs/make_inputs.py        # SYNTHETIC dataset, four scenarios
target/debug/bin-concept-update derive --scenario <dir> --write  # Mode 2 KPI table, x4
target/debug/opgrok-m3 predict --request concepts/bin-concept-update/inputs/m3-request.json --store concepts/bin-concept-update/docs/out --replay concepts/bin-concept-update/inputs/m3-reply.replay.json
target/debug/bin-concept-update build --now 2026-10-03T20:00:00-07:00
target/debug/bin-concept-update smoke
target/debug/bin-concept-update verify-pack
python inputs/validate_schemas.py                                # needs jsonschema
(cd concepts/bin-concept-update && ../../target/debug/opgrok-m2 suite --docs docs --app update --graph inputs/erd.graph.json --letter inputs/letter.lines.json --sources inputs/sources --out-dir docs/out/mode2)
target/debug/opgrok-m4 verify concepts/bin-concept-update --baseline <APPENDIX, read-only>
```

The Mode 3 step parses a recorded, hand-written replay fixture. It is not an xAI output and no network call is made.

## Smoke paths

| Scenario | Inputs | Expected | Result |
|---|---|---|---|
| happy | `inputs/scenarios/happy` | sealed, 0 CONTRADICTS, 0 Needs evidence | sealed; deterministic on re-compile |
| contradiction | `inputs/` | sealed, 4 CONTRADICTS kept and acknowledged, customers Needs evidence | sealed; 4/4 acknowledged; 2 Needs-evidence entries; deterministic |
| unacked | `inputs/scenarios/unacked` | STOP: each unacknowledged contradiction blocks slot 19 | stopped, 4 blockers; deterministic |
| gap | `inputs/scenarios/gap` | STOP: September bank statement missing -> cash, runway Needs evidence, roll-forward refuted | stopped, 3 blockers; deterministic |

Evidence: `out/smoke/SMOKE-RESULTS.json`, and per scenario `out/smoke/<scenario>/packet/` (packet or `STOP.json`).

## Property checks

| Check | Expected | Evidence |
|---|---|---|
| one certificate per intake claim (C-M1) | 76 claims -> 76 certificates (74 certified, 1 refuted, 1 inconclusive) | `out/certificates/`, `out/INDEX.json` |
| no generated certificate certifies (C-M2) | none | certificate `provenance` |
| pinned dataset (C-F1) | sha256 matches `inputs/feeds.json` | certificate `source.sha256` |
| KPI circuits (C-UK1..C-UK5) | sealed envelopes; derived feed re-pinned; drift refused | `out/envelopes/update.kpi.*` |
| numerals scan (C-UN1) | 7 sentences kept, 3 rejected | `out/envelopes/update.narrative.numerals_scan-*`, packet `narrative` |
| ERD grammar (C-G1..C-G6) | pass | `out/runs/m2.graph.validate.erd.json` |
| S0 circuits on Update's own definition | 10 of 10 PASS | `out/mode2/SUITE.json` |
| refusal fixtures | AVERAGE, RESTATE_SILENT, forecast/pcvc origin, hedge token, unbound numeral, late export each refused | claims `update.c77`..`c82` certified |
| product schemas | every instance validates | `inputs/validate_schemas.py` |
| usefulness (C-U1) | recorded and reproducible | `out/usefulness/tracn.update.json` (0.895) |
| pack verifies, tamper fails (C-PK1) | pass / fail closed | `bin-concept-update verify-pack` |
| no generated-only fact (C-PK2) | `generatedSavedWrites` 0 | `out/CERTIFICATE.json` |
| traces | one per verdict, per key node and per prediction | `out/TRACE.txt` |

## Lineup
Spine: Saved SOURCED_FROM, DERIVED_FROM, ROLLS_FORWARD, RECONCILES, CONTRADICTS edges; gap `n.gap.customers`; Draft omitted.
