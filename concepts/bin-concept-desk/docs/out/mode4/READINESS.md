# APPENDIX parity readiness — bin-concept-desk

**APPENDIX parity READY — every parity, integrity and quality check passed against the read-only APPENDIX copy. This is not PCVC Mode 4 READY. Nothing was copied to APPENDIX; the user decides.**

Baseline (read-only): `/workspace/bot/APPENDIX-baseline/APPENDIX`, app `desk`, tree `sha256:d069bab8c7be4409ddf89794d93a8f17aa6871255ec5edb823fb31317d571d34` (unchanged after the run: `true`).

| Check | Group | What | Result | Detail |
|---|---|---|---|---|
| P1 | parity | baseline app resolved (declared vs nearest) | PASS | declared `desk`; nearest by path overlap: correction 0.49, desk 0.49, dispute 0.49 |
| P2 | parity | every baseline doc/folder present at the same path | PASS | 49 of 49 baseline paths present (43 files, 6 folders in APPENDIX/desk/docs) |
| P3 | parity | baseline pin in CONCEPT.json matches the baseline on disk | PASS | APPENDIX/desk/docs tree sha256:6228f144176ba2a5d633a0a4589350a5546f93332622087dc140f69c333c815e |
| I1 | integrity | sha256 manifest of every doc, output, input and crate file | PASS | 100 files, manifest sha256:224fc5caff424f9879e728f3982eecb65a788cf7f74a1232e3359433cac78833 |
| I2 | integrity | every claim certificate and prediction verifies; certificates name the concept binary | PASS | 12 certificates, 1 predictions |
| I3 | integrity | every envelope in out/ verifies (content hash + seal rules) | PASS | 14 envelopes |
| I4 | integrity | concept pack verifies, tamper/ fails closed, root copies equal out/ | PASS | spec v2, 4 members, 12 claim certificates, sha256:af0ee5bb01d88ce9edf40a226d795e2d4f85e9951949304cd5ce3adc2e789078 |
| I5 | integrity | schema docs validate: JSON/CSV parse, instances match schemas, grammar, probe routing | PASS | 28 probes routed; 54 JSON/CSV docs parsed, 57 instances validated |
| Q1 | quality | binary/schema docs beyond parity are present | PASS | 7 of 7 required binary docs; 44 files beyond the baseline app |
| Q2 | quality | usefulness score recorded, current, and reproducible (Mode 2 recompute) | PASS | tracn.desk: usefulness 0.818 (9 of 11 backed), backed vs generated 1.000 |
| Q3 | quality | no generated-only claim is presented as a fact | PASS | 1 predictions checked, letter and prose scanned |
| Q4 | quality | links resolve inside the proposed doc set | PASS | 45 local links checked, 0 external links listed but not fetched (no network in the parity check) |
| Q5 | quality | traces recorded and every certificate indexed | PASS | 6 trace blocks, 12 certificates indexed |
| Q6 | quality | no scaffold stubs left (the concept's own content, not template text) | PASS | 87 proposed files scanned for SCAFFOLD-STUB |
| Q7 | quality | S0 Mode 2 circuits on the concept's own definition + ERD: no defect beyond the baseline app's (D-1..D-12) | PASS | 8/10 circuits PASS on the concept; 3 inherited, 0 new, 1 fixed vs APPENDIX/desk (read-only fixture run); D-items: D-1 inherited from baseline; D-2 inherited from baseline; D-3 inherited from baseline; D-5 inherited from baseline; D-6 inherited from baseline; D-7 inherited from baseline; D-8 inherited from baseline; D-12 clear (no ownerOnly list declared; C-PR3 covers origin=owner only) |
| M4-RO | read-only | baseline untouched by this run (tree hash before == after) | PASS | 324 entries, sha256:d069bab8c7be4409ddf89794d93a8f17aa6871255ec5edb823fb31317d571d34 |

## Promotion list: docs that would go to APPENDIX (10 files, new at the target only)

| APPENDIX path | kind | at target today | sha256 | bytes |
|---|---|---|---|---|
| `APPENDIX/desk/docs/pcvc/MAPPING.json` | extra | absent | `sha256:c1358e6724c44673d4b272fab4890323f7b88657024b106cd052f97890dfbc0e` | 63776 |
| `APPENDIX/desk/docs/pcvc/PROVENANCE-REMAP.md` | extra | absent | `sha256:fcb88f44b176879bf840127998d4605c1dd15e5ba3ff8e20616b40c9debf81db` | 3361 |
| `APPENDIX/desk/docs/schemas/BINARY.md` | extra | absent | `sha256:227201b8d00d9650a7deff37732dbf7f2de082ce8fc3dddfbb0dedf1c1239668` | 7659 |
| `APPENDIX/desk/docs/schemas/bans.json` | extra | absent | `sha256:601ec42ac969564a587b158a8df698d61269045f442d6d8101e8b90b85d2306f` | 829 |
| `APPENDIX/desk/docs/schemas/claim-certificate.schema.json` | extra | absent | `sha256:3fd844ce65d704f03f6ea92aff6a62b5b64bb2f142893176d535e54e431391ae` | 7123 |
| `APPENDIX/desk/docs/schemas/envelope.schema.json` | extra | absent | `sha256:65c1a119591a2b4149fa5ce0da128e4ed3c0e1d61763d1611b0448a7fa89465c` | 5535 |
| `APPENDIX/desk/docs/schemas/intake.schema.json` | extra | absent | `sha256:c2ba3edcdbe1afae40deece6cdc3a32d6443ed0cce387a14e7ce9934e05a9f1c` | 1830 |
| `APPENDIX/desk/docs/schemas/prediction.schema.json` | extra | absent | `sha256:a867ab17167e06e801549f7c6e21cb4507e5409e202ee43bd29c8bff1a3ec18a` | 3218 |
| `APPENDIX/desk/docs/schemas/probe-routing.json` | extra | absent | `sha256:998dd2a9ca7ef04ecb89f3c29dd91283a0d6b8d7628a5f620ca004add17a3374` | 22195 |
| `APPENDIX/desk/docs/schemas/question.schema.json` | extra | absent | `sha256:f3cadb594f0f4c3c81d133f1c226a97422bde109715cb497dfdbdcd2bb05fc3f` | 2236 |

## Not promoted (77 files; sealed rule: five-rooms-execution-plan.md:101, :141, :912)

- kept from baseline (concept variant not promoted): 19
- kept from baseline (sealed): 51
- no-op (identical): 7

## S0 defect list (D-1..D-12) on this concept

| D | what | constraints | status |
|---|---|---|---|
| D-1 | node records use kind/name/collapse, not the schema's record shape | C-GR4, C-GR5 | inherited from baseline |
| D-2 | kind declared only in graph.schema nodeProperties | C-GR1.D2 | inherited from baseline |
| D-3 | placeholder values (number refs that resolve to nothing) | C-NU2 | inherited from baseline |
| D-4 | spine names an omitted endpoint | C-LP5 | clear |
| D-5 | edge runs against its catalog ends | C-GR3 | inherited from baseline |
| D-6 | lineup.support holds edge ids | C-LP.D6 | inherited from baseline |
| D-7 | probe property is not an ERD property | C-PR.D7 | inherited from baseline |
| D-8 | required slot without a probe | C-PR.D8 | inherited from baseline |
| D-9 | version label drift (document) |  | not machine-checked (document drift) |
| D-10 | packet id / relation drift (document) |  | not machine-checked (document drift) |
| D-11 | member-count drift between plans (document) |  | not machine-checked (document drift) |
| D-12 | owner-only declarations routed to search or generation | C-PR3 | clear (no ownerOnly list declared; C-PR3 covers origin=owner only) |

Manifest of 100 files (docs, inputs, crate, CONCEPT.json): `sha256:224fc5caff424f9879e728f3982eecb65a788cf7f74a1232e3359433cac78833`. Full list in READINESS.json.

The parity check wrote only this report. It never writes to the baseline.
