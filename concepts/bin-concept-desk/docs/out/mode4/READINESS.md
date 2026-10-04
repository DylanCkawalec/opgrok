# Mode 4 readiness — bin-concept-desk

**READY — every Mode 4 check passed. Ready to ask the user. Nothing was copied to APPENDIX; the user decides.**

Baseline (read-only): `/workspace/bot/APPENDIX-baseline/APPENDIX`, app `desk`, tree `sha256:d069bab8c7be4409ddf89794d93a8f17aa6871255ec5edb823fb31317d571d34` (unchanged after the run: `true`).

| Check | Group | What | Result | Detail |
|---|---|---|---|---|
| P1 | parity | baseline app resolved (declared vs nearest) | PASS | declared `desk`; nearest by path overlap: correction 0.47, desk 0.47, dispute 0.47 |
| P2 | parity | every baseline doc/folder present at the same path | PASS | 49 of 49 baseline paths present (43 files, 6 folders in APPENDIX/desk/docs) |
| P3 | parity | baseline pin in CONCEPT.json matches the baseline on disk | PASS | APPENDIX/desk/docs tree sha256:6228f144176ba2a5d633a0a4589350a5546f93332622087dc140f69c333c815e |
| I1 | integrity | sha256 manifest of every doc, output, input and crate file | PASS | 105 files, manifest sha256:c67c593fbc7ef7ff7d418c4a03f318acb9735b939e80508c012025a3c9b84177 |
| I2 | integrity | every claim certificate and prediction verifies; certificates name the concept binary | PASS | 17 certificates, 1 predictions |
| I3 | integrity | every envelope in out/ verifies (content hash + seal rules) | PASS | 16 envelopes |
| I4 | integrity | concept pack verifies, tamper/ fails closed, root copies equal out/ | PASS | 4 members, 17 claim certificates, sha256:4bec974025adf807ac58ca4f5d730af64d4795b67dc8b4ae4c71d0b2c327b4bc |
| I5 | integrity | schema docs validate: JSON/CSV parse, instances match schemas, grammar, probe routing | PASS | 28 probes routed; 60 JSON/CSV docs parsed, 64 instances validated |
| Q1 | quality | binary/schema docs beyond parity are present | PASS | 7 of 7 required binary docs; 49 files beyond the baseline app |
| Q2 | quality | usefulness score recorded, current, and reproducible (Mode 2 recompute) | PASS | tracn.desk: usefulness 0.818 (9 of 11 backed), backed vs generated 1.000 |
| Q3 | quality | no generated-only claim is presented as a fact | PASS | 1 predictions checked, letter and prose scanned |
| Q4 | quality | links resolve inside the proposed doc set | PASS | 44 local links checked, 0 external links listed but not fetched (no network in Mode 4) |
| Q5 | quality | traces recorded and every certificate indexed | PASS | 6 trace blocks, 17 certificates indexed |
| Q6 | quality | no scaffold stubs left (the concept's own content, not template text) | PASS | 92 proposed files scanned for SCAFFOLD-STUB |
| Q7 | quality | S0 Mode 2 circuits on the concept's own definition + ERD: no defect beyond the baseline app's (D-1..D-12) | PASS | 8/10 circuits PASS on the concept; 4 inherited, 0 new, 0 fixed vs APPENDIX/desk (read-only fixture run); D-items: D-1 inherited from baseline; D-2 inherited from baseline; D-3 inherited from baseline; D-5 inherited from baseline; D-6 inherited from baseline; D-7 inherited from baseline; D-8 inherited from baseline; D-12 clear (no ownerOnly list declared; C-PR3 covers origin=owner only) |
| M4-RO | read-only | baseline untouched by this run (tree hash before == after) | PASS | 324 entries, sha256:d069bab8c7be4409ddf89794d93a8f17aa6871255ec5edb823fb31317d571d34 |

## Promotion list: docs that would go to APPENDIX (8 files, new at the target only)

| APPENDIX path | kind | at target today | sha256 | bytes |
|---|---|---|---|---|
| `APPENDIX/desk/docs/schemas/BINARY.md` | extra | absent | `sha256:227201b8d00d9650a7deff37732dbf7f2de082ce8fc3dddfbb0dedf1c1239668` | 7659 |
| `APPENDIX/desk/docs/schemas/bans.json` | extra | absent | `sha256:601ec42ac969564a587b158a8df698d61269045f442d6d8101e8b90b85d2306f` | 829 |
| `APPENDIX/desk/docs/schemas/claim-certificate.schema.json` | extra | absent | `sha256:3fd844ce65d704f03f6ea92aff6a62b5b64bb2f142893176d535e54e431391ae` | 7123 |
| `APPENDIX/desk/docs/schemas/envelope.schema.json` | extra | absent | `sha256:65c1a119591a2b4149fa5ce0da128e4ed3c0e1d61763d1611b0448a7fa89465c` | 5535 |
| `APPENDIX/desk/docs/schemas/intake.schema.json` | extra | absent | `sha256:c2ba3edcdbe1afae40deece6cdc3a32d6443ed0cce387a14e7ce9934e05a9f1c` | 1830 |
| `APPENDIX/desk/docs/schemas/prediction.schema.json` | extra | absent | `sha256:a867ab17167e06e801549f7c6e21cb4507e5409e202ee43bd29c8bff1a3ec18a` | 3218 |
| `APPENDIX/desk/docs/schemas/probe-routing.json` | extra | absent | `sha256:998dd2a9ca7ef04ecb89f3c29dd91283a0d6b8d7628a5f620ca004add17a3374` | 22195 |
| `APPENDIX/desk/docs/schemas/question.schema.json` | extra | absent | `sha256:f3cadb594f0f4c3c81d133f1c226a97422bde109715cb497dfdbdcd2bb05fc3f` | 2236 |

## Not promoted (84 files; sealed rule: five-rooms-execution-plan.md:101, :141, :912)

- kept from baseline (concept variant not promoted): 18
- kept from baseline (sealed): 58
- no-op (identical): 8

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

Manifest of 105 files (docs, inputs, crate, CONCEPT.json): `sha256:c67c593fbc7ef7ff7d418c4a03f318acb9735b939e80508c012025a3c9b84177`. Full list in READINESS.json.

Mode 4 wrote only this report. It never writes to the baseline.
