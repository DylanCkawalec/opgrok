# SMOKE — bin-concept-desk

What the binary run checks, and where the evidence is. Commands run from the repo root.

```sh
cargo build
target/debug/opgrok-m3 predict --request concepts/bin-concept-desk/inputs/m3-request.json --store concepts/bin-concept-desk/docs/out --replay concepts/bin-concept-desk/inputs/m3-reply.replay.json
target/debug/bin-concept-desk build --now 2026-10-03T20:00:00-07:00
target/debug/bin-concept-desk verify-pack
target/debug/opgrok-m4 verify concepts/bin-concept-desk --baseline <APPENDIX, read-only>
```

The Mode 3 step parses a recorded, hand-written replay fixture. It is not an xAI output and no network call is made.

## Property checks

| Check | Expected | Evidence |
|---|---|---|
| one certificate per intake claim (C-M1) | 5 claims -> 5 certificates | `out/certificates/`, `out/INDEX.json` |
| no generated certificate certifies (C-M2) | none | certificate `provenance` |
| pinned dataset (C-F1) | sha256 matches `inputs/feeds.json` | certificate `source.sha256` |
| ERD grammar (C-G1..C-G6) | pass | `out/runs/m2.graph.validate.erd.json` |
| usefulness (C-U1) | recorded and reproducible | `out/usefulness/tracn.desk.json` |
| pack verifies, tamper fails (C-PK1) | pass / fail closed | `bin-concept-desk verify-pack` |
| no generated-only fact (C-PK2) | `generatedSavedWrites` 0 | `out/CERTIFICATE.json` |
| traces | one per verdict and per prediction | `out/TRACE.txt` |

## Lineup
Spine `e.states`; support `e.sourced`; gap `n.gap`.
