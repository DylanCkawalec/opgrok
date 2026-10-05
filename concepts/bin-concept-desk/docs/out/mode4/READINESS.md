# APPENDIX parity readiness — bin-concept-desk

**APPENDIX parity READY — every parity, integrity and quality check passed against the read-only APPENDIX copy. This is not PCVC Mode 4 READY. Nothing was copied to APPENDIX; the user decides.**

Baseline (read-only): `/workspace/bot/APPENDIX-baseline/APPENDIX`, app `desk`, tree `sha256:d069bab8c7be4409ddf89794d93a8f17aa6871255ec5edb823fb31317d571d34` (unchanged after the run: `true`).

| Check | Group | What | Result | Detail |
|---|---|---|---|---|
| P1 | parity | baseline app resolved (declared vs nearest) | PASS | declared `desk`; nearest by path overlap: correction 0.45, desk 0.45, dispute 0.45 |
| P2 | parity | every baseline doc/folder present at the same path | PASS | 49 of 49 baseline paths present (43 files, 6 folders in APPENDIX/desk/docs) |
| P3 | parity | baseline pin in CONCEPT.json matches the baseline on disk | PASS | APPENDIX/desk/docs tree sha256:6228f144176ba2a5d633a0a4589350a5546f93332622087dc140f69c333c815e |
| I1 | integrity | sha256 manifest of every doc, output, input and crate file | PASS | 111 files, manifest sha256:104bbbf9128b69f1406336dd09e7eb922e2c76b774b9d83e163b623a074d0090 |
| I2 | integrity | every claim certificate and prediction verifies; certificates name the concept binary | PASS | 12 certificates, 1 predictions |
| I3 | integrity | every envelope in out/ verifies (content hash + seal rules) | PASS | 14 envelopes |
| I4 | integrity | concept pack verifies, tamper/ fails closed, root copies equal out/ | PASS | spec v2, 4 members, 12 claim certificates, sha256:54fa71eb08fcb0fed0a331aac9356a54355fc05c5d809ae9b0cac53ee170a4d4 |
| I5 | integrity | schema docs validate: JSON/CSV parse, instances match schemas, grammar, probe routing | PASS | 28 probes routed; 58 JSON/CSV docs parsed, 57 instances validated |
| Q1 | quality | binary/schema docs beyond parity are present | PASS | 7 of 7 required binary docs; 51 files beyond the baseline app |
| Q2 | quality | usefulness score recorded, current, and reproducible (Mode 2 recompute) | PASS | tracn.desk: usefulness 0.818 (9 of 11 backed), backed vs generated 1.000 |
| Q3 | quality | no generated-only claim is presented as a fact | PASS | 1 predictions checked, letter and prose scanned |
| Q4 | quality | links resolve inside the proposed doc set | PASS | 45 local links checked, 0 external links listed but not fetched (no network in the parity check) |
| Q5 | quality | traces recorded and every certificate indexed | PASS | 6 trace blocks, 12 certificates indexed |
| Q6 | quality | no scaffold stubs left (the concept's own content, not template text) | PASS | 94 proposed files scanned for SCAFFOLD-STUB and TODO-fill, TODO-justify, TODO-judgment |
| Q7 | quality | S0 Mode 2 circuits on the concept's own definition + ERD: no defect beyond the baseline app's (D-1..D-12) | PASS | 8/10 circuits PASS on the concept; 3 inherited, 0 new, 1 fixed vs APPENDIX/desk (read-only fixture run); D-items: D-1 inherited from baseline; D-2 inherited from baseline; D-3 inherited from baseline; D-5 inherited from baseline; D-6 inherited from baseline; D-7 inherited from baseline; D-8 inherited from baseline; D-12 clear (no ownerOnly list declared; C-PR3 covers origin=owner only) |
| M4-RO | read-only | baseline untouched by this run (tree hash before == after) | PASS | 324 entries, sha256:d069bab8c7be4409ddf89794d93a8f17aa6871255ec5edb823fb31317d571d34 |

## Promotion list: docs that would go to APPENDIX (17 files, new at the target only)

| APPENDIX path | kind | at target today | sha256 | bytes |
|---|---|---|---|---|
| `APPENDIX/desk/docs/IMPLEMENTATION.md` | extra | absent | `sha256:715c34a7267e8c851c3b7a85ac345d6de447398ed70454a8e2343acb08eaaa28` | 13232 |
| `APPENDIX/desk/docs/JUDGES.md` | extra | absent | `sha256:bf46363bf33f0f27d459daed7fecbcae1f36740ac2fbfa74f4e6f470a0914415` | 8599 |
| `APPENDIX/desk/docs/PIPE-FIT.md` | extra | absent | `sha256:bfd90be6b400a867b26c2ab5beef280fb8af7c0dc737cf3d3c9b5cb224700432` | 27254 |
| `APPENDIX/desk/docs/pcvc/MAPPING.json` | extra | absent | `sha256:c1358e6724c44673d4b272fab4890323f7b88657024b106cd052f97890dfbc0e` | 63776 |
| `APPENDIX/desk/docs/pcvc/PROVENANCE-REMAP.md` | extra | absent | `sha256:fcb88f44b176879bf840127998d4605c1dd15e5ba3ff8e20616b40c9debf81db` | 3361 |
| `APPENDIX/desk/docs/schemas/BINARY.md` | extra | absent | `sha256:425190ba137ffd6bf938c854e2d30c4c12fe7f782f635bc5bead987b4133aa18` | 7706 |
| `APPENDIX/desk/docs/schemas/answers/date.schema.json` | extra | absent | `sha256:e8ed1962a62dbf2f7f3a1a1cb1da2bb8f4fefda0f94c3554d47f58cf5da09761` | 718 |
| `APPENDIX/desk/docs/schemas/answers/file.schema.json` | extra | absent | `sha256:3a85adbceea5c6dcd8a2027880084fe8cb7e357b265fb95fe1c88b9bc2bcf95f` | 945 |
| `APPENDIX/desk/docs/schemas/answers/text.schema.json` | extra | absent | `sha256:6ab7ba8e59023ad680b16ead28e911a2a666be37f7e67e6c598d0dff1771990f` | 691 |
| `APPENDIX/desk/docs/schemas/bans.json` | extra | absent | `sha256:601ec42ac969564a587b158a8df698d61269045f442d6d8101e8b90b85d2306f` | 829 |
| `APPENDIX/desk/docs/schemas/claim-certificate.schema.json` | extra | absent | `sha256:3fd844ce65d704f03f6ea92aff6a62b5b64bb2f142893176d535e54e431391ae` | 7123 |
| `APPENDIX/desk/docs/schemas/envelope.schema.json` | extra | absent | `sha256:65c1a119591a2b4149fa5ce0da128e4ed3c0e1d61763d1611b0448a7fa89465c` | 5535 |
| `APPENDIX/desk/docs/schemas/intake.schema.json` | extra | absent | `sha256:c2ba3edcdbe1afae40deece6cdc3a32d6443ed0cce387a14e7ce9934e05a9f1c` | 1830 |
| `APPENDIX/desk/docs/schemas/prediction.schema.json` | extra | absent | `sha256:a867ab17167e06e801549f7c6e21cb4507e5409e202ee43bd29c8bff1a3ec18a` | 3218 |
| `APPENDIX/desk/docs/schemas/probe-routing.json` | extra | absent | `sha256:a300a89426ec80b265752e456a92efa76a2370c1dca4148c2b3578995aa26806` | 22221 |
| `APPENDIX/desk/docs/schemas/question.schema.json` | extra | absent | `sha256:f3cadb594f0f4c3c81d133f1c226a97422bde109715cb497dfdbdcd2bb05fc3f` | 2236 |
| `APPENDIX/desk/docs/schemas/questions.catalog.json` | extra | absent | `sha256:e9d61abb1a5f96fc60518243139e487e5d7f2746c598e846387655ad0ca0726c` | 103225 |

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

Manifest of 111 files (docs, inputs, crate, CONCEPT.json): `sha256:104bbbf9128b69f1406336dd09e7eb922e2c76b774b9d83e163b623a074d0090`. Full list in READINESS.json.

The parity check wrote only this report. It never writes to the baseline.
