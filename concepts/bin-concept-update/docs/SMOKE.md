---
doc_id: UPD-201
title: "SMOKE — what the Update run checks"
status: canonical
authority: out/smoke/SMOKE-RESULTS.json is the result; this file explains it
layer: evidence
tags: [smoke, determinism, role-force, regression]
summary: "The exact command chain, the eight smoke paths with their expected and observed results, role-force tests, property checks, and the local regression checks with their test files."
references: [UPD-100, UPD-103, UPD-202, UPD-204]
---

# SMOKE — bin-concept-update

What the binary run checks, and where the evidence is. Commands run from the repo root.

```sh
cargo build
concepts/bin-concept-update/build.sh --baseline <APPENDIX, read-only>
# which runs, in order:
python3 concepts/bin-concept-update/inputs/make_catalogs.py      # face, probes, routing, grammar, bans, roles, visibility
python3 concepts/bin-concept-update/inputs/make_schemas.py       # 9 product schemas + KPI catalog
python3 concepts/bin-concept-update/inputs/make_inputs.py        # SYNTHETIC dataset, 6 scenarios
python3 concepts/bin-concept-update/inputs/make_erd_md.py --check  # design/ERD.md equals the grammar
target/debug/bin-concept-update derive --scenario <dir> --write  # Mode 2 KPI table, x6
target/debug/opgrok-m3 predict --request concepts/bin-concept-update/inputs/m3-request.json --store concepts/bin-concept-update/docs/out --replay concepts/bin-concept-update/inputs/m3-reply.replay.json
target/debug/bin-concept-update build --now 2026-10-03T20:00:00-07:00
target/debug/bin-concept-update smoke
target/debug/bin-concept-update verify-pack
python inputs/validate_schemas.py                                # needs jsonschema; also checks openapi.yaml
(cd concepts/bin-concept-update && ../../target/debug/opgrok-m2 suite --docs docs --app update --graph inputs/erd.graph.json --letter inputs/letter.lines.json --sources inputs/sources --out-dir docs/out/mode2)
target/debug/opgrok-m4 verify concepts/bin-concept-update --baseline <APPENDIX, read-only>
```

The Mode 3 step parses a recorded, hand-written replay fixture. It is not an xAI output and no network call is made.

## Smoke paths
| Scenario | Inputs | Expected | Observed |
|---|---|---|---|
| happy | `inputs/scenarios/happy` | sealed, 0 CONTRADICTS, 0 Needs evidence | sealed; deterministic |
| contradiction | `inputs/` | sealed, 4 CONTRADICTS kept and acknowledged, customers Needs evidence | sealed; 4/4 acknowledged; 2 Needs-evidence entries; deterministic |
| unacked | `inputs/scenarios/unacked` | STOP: each unacknowledged contradiction blocks slot 19 | stopped, 4 blockers; deterministic |
| gap | `inputs/scenarios/gap` | STOP: September bank statement missing | stopped, 3 blockers; deterministic |
| monthly | `inputs/scenarios/monthly` | sealed at 2026-09, cadence monthly, `n.kpi.m09.growth` Saved (MoM) | sealed, 78/78 certified; deterministic |
| restated | `inputs/scenarios/restated` | sealed v2, supersedes v1 (verified), 2 acknowledged restatements | sealed v2; cash −$45,000, runway −0.1 months; deterministic |
| drift | `scenarios/happy` copied to a scratch dir; `n.kpi.q3.cash` `p.value` + $1,000 | STOP with a `crosscheck:` blocker; no inconclusive certificate | stopped; crosscheck + c75 letter-numerals refuted |
| forged | `scenarios/restated` copied; `restate.cash` source → `investor_relations`; notes re-pinned | STOP with a `permissions:` blocker; no inconclusive certificate | stopped; 1 blocker |

The two scratch paths re-anchor the intake's `../../../docs` pointer (`relocate()`), so the copy certifies exactly as the original does and stops only for the planted reason.

Evidence: `out/smoke/SMOKE-RESULTS.json`, and per scenario `out/smoke/<scenario>/packet/` (packet + views, or `STOP.json`).

## Role-force tests
| Write | By | Expect | Held by |
|---|---|---|---|
| acknowledge a restatement | `investor_relations` | STOP, attributable `permissions:` blocker, nothing sealed | `smoke forged` |
| acknowledge / restate / supersede / lock | any role but `full_owner` | same rule | `compile` permissions rule over all four subjects |
| read another holder's holding | an investor | absent from the view (`own` level) | `views::tests::investor_sees_only_own_holding_and_questions` |
| read asks | an LP or observer | section hidden | `views::tests::hidden_sections_are_absent_and_listed` |
| serve a view with a value not in the packet | anyone | build error | `views::tests::tampered_view_fails_subset`, `is_subset` at build |

## Property checks
| Check | Expected | Evidence |
|---|---|---|
| one certificate per intake claim (C-M1) | 83 claims → 83 certificates (81 certified, 1 refuted, 1 inconclusive) | `out/certificates/`, `out/INDEX.json` |
| no generated certificate certifies (C-M2) | none | certificate `provenance` |
| pinned dataset (C-F1) | sha256 matches `inputs/feeds.json` | certificate `source.sha256` |
| KPI circuits (C-UK1..C-UK5), both cadences | sealed envelopes; derived feed re-pinned; drift refused | `out/envelopes/update.kpi.*` |
| cross-check | 20 canvas values, 0 mismatches | packet `readiness.crossCheck` |
| charts | period-end bars = certified cash and MRR | packet `series.*.endMatchesCertified` |
| numerals scan (C-UN1) | 7 kept, 3 rejected (canonical) | packet `narrative` |
| ERD grammar (C-G1..C-G6) + ERD doc | pass; `ERD.md matches the grammar` | `out/runs/m2.graph.validate.erd.json`, build log |
| S0 circuits on Update's own definition | 10 of 10 PASS | `out/mode2/SUITE.json` |
| refusal fixtures | AVERAGE, RESTATE_SILENT, forecast/`pcvc` origin, hedge token, unbound numeral, late export each refused | claims c77–c82 certified |
| product schemas + openapi | 101 instances against 10 schemas; 26 operations, 0 problems | `inputs/validate_schemas.py` |
| usefulness (C-U1) | recorded and reproducible | `out/usefulness/tracn.update.json` (0.898) |
| pack verifies, tamper fails (C-PK1) | pass / fail closed | `verify-pack` |
| no generated-only fact (C-PK2) | `generatedSavedWrites` 0 | `out/CERTIFICATE.json` |

## Local regression checks
| Local check | Verified boundary |
|---|---|
| `kpi/tests/props.rs` | integer KPI math properties (proptest) |
| `kpi/tests/determinism.rs` | same inputs → same derived bytes |
| `kpi/tests/monthly.rs` | monthly buckets, trailing burn window, MoM growth |
| `crate/src/crosscheck.rs` tests | equal across number formats; drift caught; uncertified lock caught |
| `crate/src/history.rs` tests | restatement found and needs ack; wrong hash or period blocks; ask lifecycle |
| `crate/src/views.rs` tests | own-only holdings; hidden sections; tampered view fails; bad level refused |
| `crate/src/onboard.rs` tests | next-period seed; unsealed refused; first-period rules |
| `crate/src/pdf.rs` tests | deterministic paging; vector bars readable; wrapping |
| `crate/tests/library.rs` | a foreign app using only the public API |
| `build.sh` smoke | the eight paths above, determinism per path |

## Lineup
Spine: Saved SOURCED_FROM, DERIVED_FROM, ROLLS_FORWARD, RECONCILES, CONTRADICTS edges; gap `n.gap.customers`; Draft omitted.
