# APPENDIX parity readiness — bin-concept-cap

**APPENDIX parity NOT READY — fix the failed checks and run the parity check again. Nothing was copied to APPENDIX.**

Baseline (read-only): `/workspace/bot/APPENDIX-baseline/APPENDIX`, app `desk`, tree `sha256:d069bab8c7be4409ddf89794d93a8f17aa6871255ec5edb823fb31317d571d34` (unchanged after the run: `true`).

| Check | Group | What | Result | Detail |
|---|---|---|---|---|
| P1 | parity | baseline app resolved (declared vs nearest) | PASS | declared `desk`; nearest by path overlap: correction 0.23, desk 0.23, dispute 0.23 |
| P2 | parity | every baseline doc/folder present at the same path | **FAIL** | 43 of 49 baseline paths present (43 files, 6 folders in APPENDIX/desk/docs) |
| P3 | parity | baseline pin in CONCEPT.json matches the baseline on disk | PASS | APPENDIX/desk/docs tree sha256:6228f144176ba2a5d633a0a4589350a5546f93332622087dc140f69c333c815e |
| I1 | integrity | sha256 manifest of every doc, output, input and crate file | PASS | 214 files, manifest sha256:e18c0ce160d7671e928b8ee8380ce21f63b9cf4d2f7505a96e1c3d5445f2bc01 |
| I2 | integrity | every claim certificate and prediction verifies; certificates name the concept binary | PASS | 70 certificates, 0 predictions |
| I3 | integrity | every envelope in out/ verifies (content hash + seal rules) | PASS | 17 envelopes |
| I4 | integrity | concept pack verifies, tamper/ fails closed, root copies equal out/ | PASS | spec v2, 4 members, 70 claim certificates, sha256:0d3d7846c914285fb37acfab86937966b60c3f34d6ee3334c554f9a1397397a6 |
| I5 | integrity | schema docs validate: JSON/CSV parse, instances match schemas, grammar, probe routing | PASS | 18 probes routed; 136 JSON/CSV docs parsed, 97 instances validated |
| Q1 | quality | binary/schema docs beyond parity are present | PASS | 7 of 7 required binary docs; 127 files beyond the baseline app |
| Q2 | quality | usefulness score recorded, current, and reproducible (Mode 2 recompute) | PASS | tracn.cap: usefulness 0.362 (68 of 188 backed), backed vs generated 1.000 |
| Q3 | quality | no generated-only claim is presented as a fact | PASS | 0 predictions checked, letter and prose scanned |
| Q4 | quality | links resolve inside the proposed doc set | PASS | 0 local links checked, 0 external links listed but not fetched (no network in the parity check) |
| Q5 | quality | traces recorded and every certificate indexed | PASS | 6 trace blocks, 70 certificates indexed |
| Q6 | quality | no scaffold stubs left (the concept's own content, not template text) | **FAIL** | 164 proposed files scanned for SCAFFOLD-STUB and TODO-fill, TODO-justify, TODO-judgment |
| Q7 | quality | S0 Mode 2 circuits on the concept's own definition + ERD: no defect beyond the baseline app's (D-1..D-12) | PASS | 10/10 circuits PASS on the concept; 0 inherited, 0 new, 0 fixed vs no baseline app (new app: must fail none); D-items: D-6 present; D-7 present; D-12 clear (no ownerOnly list declared; C-PR3 covers origin=owner only) |
| M4-RO | read-only | baseline untouched by this run (tree hash before == after) | PASS | 324 entries, sha256:d069bab8c7be4409ddf89794d93a8f17aa6871255ec5edb823fb31317d571d34 |

### P2 failures

- missing design/frames/01-empty.jpg
- missing design/frames/02-filling.jpg
- missing design/frames/03-proposal.jpg
- missing design/frames/04-absence.jpg
- missing design/frames/05-ready.jpg
- missing design/frames/06-pack.jpg

### Q6 failures

- SCAFFOLD-TODO.md still present at the concept root
- docs/APP-MATRIX.md is still a scaffold stub
- docs/BRIEFING.md is still a scaffold stub
- docs/JUDGES.md is still a scaffold stub
- docs/JUDGES.md still has a TODO-fill marker
- docs/LOOP.md is still a scaffold stub
- docs/MASTER.md is still a scaffold stub
- docs/PACK.md is still a scaffold stub
- docs/SMOKE.md is still a scaffold stub
- docs/api requirement.txt is still a scaffold stub
- docs/design/BEHAVIOR.md is still a scaffold stub
- docs/design/ERD.md is still a scaffold stub
- docs/design/ToolDoc.tla.md is still a scaffold stub
- docs/design/UX-WIRE.md is still a scaffold stub
- docs/design/frames/README.md is still a scaffold stub
- docs/design/state-machine.md is still a scaffold stub
- docs/design/wireframe.html is still a scaffold stub
- docs/schemas/BINARY.md is still a scaffold stub

## Promotion list: docs that would go to APPENDIX (50 files, new at the target only)

| APPENDIX path | kind | at target today | sha256 | bytes |
|---|---|---|---|---|
| `APPENDIX/cap/docs/APP-MATRIX.md` | parity | absent | `sha256:02fa9f16417db7829ed0212eff8aadc29b387442df3944a5aabb62556e00128c` | 734 |
| `APPENDIX/cap/docs/BRIEFING.md` | parity | absent | `sha256:7c379f200c07e8b7fcf02f7c93af706f646069670d581fc335ed83b0f83d7c08` | 368 |
| `APPENDIX/cap/docs/IMPLEMENTATION.md` | extra | absent | `sha256:f5d1e65200bb3f6edbb4792dd26b4493da4b20f0948227cd8e23071c80cb74ac` | 8764 |
| `APPENDIX/cap/docs/INCUMBENT.md` | extra | absent | `sha256:5ecbda1b1e91a43105fd97eabbf6a141237b1551a7010e25a444721ec54a610a` | 12073 |
| `APPENDIX/cap/docs/JUDGES.md` | extra | absent | `sha256:858e0814361745374754007178c3e7cdbd89c4af11b516cacd522e26b0654775` | 3191 |
| `APPENDIX/cap/docs/LOOP.md` | parity | absent | `sha256:18249045470577b317056f4dff1aa9e8aa3e30e259c323b0976cef85d12c48f9` | 267 |
| `APPENDIX/cap/docs/MASTER.md` | parity | absent | `sha256:cdb5ffd30ecffad323dd4d95bec425c0428db19f7154fec29c44b146e7866839` | 429 |
| `APPENDIX/cap/docs/PACK.md` | parity | absent | `sha256:751fe601891a8219c74032281172c1419cac6f507a9aa31fc2bc7fb49b917630` | 228 |
| `APPENDIX/cap/docs/PASS-LOG.md` | parity | absent | `sha256:54113af37e26363f8a0391f9a1f94b86e9ba10248740a5249ee29a83b057286b` | 2724 |
| `APPENDIX/cap/docs/PIPE-FIT.md` | extra | absent | `sha256:405fe5154567cc3bf364d15c7e3401c333704a606085b66adea9744cd9e0df89` | 50595 |
| `APPENDIX/cap/docs/PRD.md` | parity | absent | `sha256:bafceac0ff5f82d81e0e68a015fe8db030b245d435287b8646edf8dfa03b7961` | 5471 |
| `APPENDIX/cap/docs/README.md` | parity | absent | `sha256:601f4aeafc1fadc23a1753d389661879b0e3e5d9f9e5e83df1a2d349239eb085` | 3445 |
| `APPENDIX/cap/docs/RISKS.md` | extra | absent | `sha256:bb3b40168d4037248677d5d167527682ba0b8889a0329f50986fad9d6cd66b73` | 7986 |
| `APPENDIX/cap/docs/SMOKE.md` | parity | absent | `sha256:00595bfe963413e5ed51890143bb03155c51e42b35a1c0efc0e70c2e8f09a7fc` | 267 |
| `APPENDIX/cap/docs/api requirement.txt` | parity | absent | `sha256:a0c4c1d9dd21d96e5414a8c3819769daf3fd29e6bfd721b96fda239266feab7d` | 109 |
| `APPENDIX/cap/docs/design/BEHAVIOR.md` | parity | absent | `sha256:b4a16329389c80bb02c2759e2b04180d7481b066628ee0b6a0250cfb4d6a696d` | 282 |
| `APPENDIX/cap/docs/design/ERD.md` | parity | absent | `sha256:53c204d2c63e3dbb90e4934259423b35f52eefe635d07bc6bfc55a167ef89e25` | 245 |
| `APPENDIX/cap/docs/design/ToolDoc.tla.md` | parity | absent | `sha256:f4f19e8403806bbbb922229cda78614c8322cdcb97c58c14b68e6bf56caadcbd` | 289 |
| `APPENDIX/cap/docs/design/UX-WIRE.md` | parity | absent | `sha256:6adbc29eb558548d2d56eb438c07c199f9467b3a6dc51abd9596735b6100330c` | 280 |
| `APPENDIX/cap/docs/design/frames/README.md` | parity | absent | `sha256:f9c607e2f64d5da2bdf02b68fe1757e93fc7d84d35c86d96fe1119092039956c` | 248 |
| `APPENDIX/cap/docs/design/state-machine.md` | parity | absent | `sha256:1bb44703372dc020e7d161e21961be1f51bf8d8a4c7e0cb4e83db56afa8eea5b` | 292 |
| `APPENDIX/cap/docs/openapi.yaml` | parity | absent | `sha256:27e9182636faf55ebe16f678dae2464fc2e6cb04cedfdc93a6d20bf485508030` | 15265 |
| `APPENDIX/cap/docs/pcvc/MAPPING.json` | extra | absent | `sha256:b780fc85d0c4b41e574f872b04ec73955d5a561dc1305087da669b2ba693075a` | 150824 |
| `APPENDIX/cap/docs/pcvc/SHELF-BANS.proposal.json` | extra | absent | `sha256:ae9b0f7a1e4e98f99100c4ac8f74b8e367af3ab45ebca0907e0e25bf8f6316b7` | 1186 |
| `APPENDIX/cap/docs/schemas/BINARY.md` | extra | absent | `sha256:60f55926e84d98855a37e1dd87d643ee2acb9f8a44dd3dbecb1a5842f63d9217` | 2406 |
| `APPENDIX/cap/docs/schemas/answers/cap.q.board_approval.schema.json` | extra | absent | `sha256:699f4db71552bd706318d58a90db6d2881369edcc74cf33c7f66747866d7f612` | 1476 |
| `APPENDIX/cap/docs/schemas/answers/cap.q.contradiction_ack.schema.json` | extra | absent | `sha256:30cebdef09cfb3258eb958283921d82eac0dfb1d03edd32ad21b9f9c4abe2826` | 1252 |
| `APPENDIX/cap/docs/schemas/answers/cap.q.conversion_scenario.schema.json` | extra | absent | `sha256:2b4de282e98a38c6e4ba742099b793fe4713233ef6eee4febb0245b09682c029` | 1434 |
| `APPENDIX/cap/docs/schemas/answers/cap.q.instrument_terms.schema.json` | extra | absent | `sha256:ee1bce9327635ae03c7d093cb1eab02c573005877279fd20e32839b30ec1eaab` | 2027 |
| `APPENDIX/cap/docs/schemas/answers/cap.q.issuer.schema.json` | extra | absent | `sha256:f790002e8a099956de63c743ea2e60ed2c83b3a09203ce865ff3a51dc6a42fe2` | 1404 |
| `APPENDIX/cap/docs/schemas/answers/cap.q.ledger_lock.schema.json` | extra | absent | `sha256:bcf819b0b7c4caa612fcbb3459d9426b8bc5a8100853b2ce9a1757c786b06a62` | 1410 |
| `APPENDIX/cap/docs/schemas/answers/cap.q.pool.schema.json` | extra | absent | `sha256:3aff18d3f1528aab94879a30253ffd67d045b1cbef6571371496bdc67fb9e872` | 1386 |
| `APPENDIX/cap/docs/schemas/answers/cap.q.valuation_409a.schema.json` | extra | absent | `sha256:5b5cb597225d2f71e127558c1f5dfe6fb54c8953b585d3a496d35f196a83fe1d` | 1294 |
| `APPENDIX/cap/docs/schemas/bans.json` | extra | absent | `sha256:e7cb4d3da55fbffe7961a43b5bc3b02abf8f43f1aea436076da57af189c3aa51` | 741 |
| `APPENDIX/cap/docs/schemas/certificate.schema.json` | parity | absent | `sha256:29445eeeeeacf86710976065ab59335e70ee9af921da9329ae7ad755efcd31e1` | 11045 |
| `APPENDIX/cap/docs/schemas/claim-certificate.schema.json` | extra | absent | `sha256:3fd844ce65d704f03f6ea92aff6a62b5b64bb2f142893176d535e54e431391ae` | 7123 |
| `APPENDIX/cap/docs/schemas/entities.csv` | parity | absent | `sha256:90f9a4d72faddc7bbfbef05d82e54e8cbb7eaacf8d738a654b47ab524beb9786` | 3532 |
| `APPENDIX/cap/docs/schemas/envelope.schema.json` | extra | absent | `sha256:65c1a119591a2b4149fa5ce0da128e4ed3c0e1d61763d1611b0448a7fa89465c` | 5535 |
| `APPENDIX/cap/docs/schemas/graph.schema.json` | parity | absent | `sha256:8bb4a1752c8a7409f2285130f27e563e33b27b65696fad220b68c5cad818a93c` | 12134 |
| `APPENDIX/cap/docs/schemas/guide.catalog.json` | parity | absent | `sha256:d56f6e29b26d8005a267436b45ea8546cff9f91514884e56e2b2aec550f9f1e5` | 4789 |
| `APPENDIX/cap/docs/schemas/intake.schema.json` | extra | absent | `sha256:c2ba3edcdbe1afae40deece6cdc3a32d6443ed0cce387a14e7ce9934e05a9f1c` | 1830 |
| `APPENDIX/cap/docs/schemas/packet-schema.json` | parity | absent | `sha256:d3d2aae5cdd9bd74722aabd6f9a1163e48e2d1ddf7773b7321f62cc1493f2238` | 5289 |
| `APPENDIX/cap/docs/schemas/prediction.schema.json` | extra | absent | `sha256:a867ab17167e06e801549f7c6e21cb4507e5409e202ee43bd29c8bff1a3ec18a` | 3218 |
| `APPENDIX/cap/docs/schemas/probe-routing.json` | extra | absent | `sha256:048d1be08d311436e8fda8d7bd38e9ef2577b9799fe2f96b6042e8cf2c658a34` | 14397 |
| `APPENDIX/cap/docs/schemas/probes.catalog.json` | parity | absent | `sha256:c135b9f89c155246a423a625bcd707ba7a5a3ead90ab887c0eaf16e89108d8fa` | 7905 |
| `APPENDIX/cap/docs/schemas/question.schema.json` | extra | absent | `sha256:f3cadb594f0f4c3c81d133f1c226a97422bde109715cb497dfdbdcd2bb05fc3f` | 2236 |
| `APPENDIX/cap/docs/schemas/questions.catalog.json` | extra | absent | `sha256:58a6308c5ca8016d8865731f57f20c7cf09c9d36132a8ff380e7b4c2e4b06e50` | 33617 |
| `APPENDIX/cap/docs/schemas/relations.catalog.csv` | parity | absent | `sha256:3053330a70435c23f4c4c39b6fd8123d71f2db124d0cb516399f08c0294e6407` | 3046 |
| `APPENDIX/cap/docs/schemas/roles.catalog.csv` | parity | absent | `sha256:45cacf66147ce876f681f6a5cbc53a299bb47819cfbe2360ec36069a9e6c2735` | 430 |
| `APPENDIX/cap/docs/schemas/slots.catalog.csv` | parity | absent | `sha256:f77e8cf71ba5f286e6deb3445523814392be790648c9634fa8832f33765df3ad` | 1992 |

## Not promoted (114 files; sealed rule: five-rooms-execution-plan.md:101, :141, :912)

- kept from baseline (sealed): 114

## S0 defect list (D-1..D-12) on this concept

| D | what | constraints | status |
|---|---|---|---|
| D-1 | node records use kind/name/collapse, not the schema's record shape | C-GR4, C-GR5 | clear |
| D-2 | kind declared only in graph.schema nodeProperties | C-GR1.D2 | clear |
| D-3 | placeholder values (number refs that resolve to nothing) | C-NU2 | clear |
| D-4 | spine names an omitted endpoint | C-LP5 | clear |
| D-5 | edge runs against its catalog ends | C-GR3 | clear |
| D-6 | lineup.support holds edge ids | C-LP.D6 | present |
| D-7 | probe property is not an ERD property | C-PR.D7 | present |
| D-8 | required slot without a probe | C-PR.D8 | clear |
| D-9 | version label drift (document) |  | not machine-checked (document drift) |
| D-10 | packet id / relation drift (document) |  | not machine-checked (document drift) |
| D-11 | member-count drift between plans (document) |  | not machine-checked (document drift) |
| D-12 | owner-only declarations routed to search or generation | C-PR3 | clear (no ownerOnly list declared; C-PR3 covers origin=owner only) |

Manifest of 214 files (docs, inputs, crate, CONCEPT.json): `sha256:e18c0ce160d7671e928b8ee8380ce21f63b9cf4d2f7505a96e1c3d5445f2bc01`. Full list in READINESS.json.

The parity check wrote only this report. It never writes to the baseline.
