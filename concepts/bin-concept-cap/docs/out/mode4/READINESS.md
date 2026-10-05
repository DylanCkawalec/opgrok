# APPENDIX parity readiness — bin-concept-cap

**APPENDIX parity READY — every parity, integrity and quality check passed against the read-only APPENDIX copy. This is not PCVC Mode 4 READY. Nothing was copied to APPENDIX; the user decides.**

Baseline (read-only): `/workspace/bot/APPENDIX-baseline/APPENDIX`, app `desk`, tree `sha256:d069bab8c7be4409ddf89794d93a8f17aa6871255ec5edb823fb31317d571d34` (unchanged after the run: `true`).

| Check | Group | What | Result | Detail |
|---|---|---|---|---|
| P1 | parity | baseline app resolved (declared vs nearest) | PASS | declared `desk`; nearest by path overlap: correction 0.26, desk 0.26, dispute 0.26 |
| P2 | parity | every baseline doc/folder present at the same path | PASS | 49 of 49 baseline paths present (43 files, 6 folders in APPENDIX/desk/docs) |
| P3 | parity | baseline pin in CONCEPT.json matches the baseline on disk | PASS | APPENDIX/desk/docs tree sha256:6228f144176ba2a5d633a0a4589350a5546f93332622087dc140f69c333c815e |
| I1 | integrity | sha256 manifest of every doc, output, input and crate file | PASS | 225 files, manifest sha256:eb152e99de653c8844dc632f861cf77c90b177b01bf2424fca52679ed9233950 |
| I2 | integrity | every claim certificate and prediction verifies; certificates name the concept binary | PASS | 70 certificates, 0 predictions |
| I3 | integrity | every envelope in out/ verifies (content hash + seal rules) | PASS | 17 envelopes |
| I4 | integrity | concept pack verifies, tamper/ fails closed, root copies equal out/ | PASS | spec v2, 4 members, 70 claim certificates, sha256:e49c0f7b145afb288d52cbe454d73b41ff9c5cfd00b1125df26dcf111917c206 |
| I5 | integrity | schema docs validate: JSON/CSV parse, instances match schemas, grammar, probe routing | PASS | 18 probes routed; 136 JSON/CSV docs parsed, 97 instances validated |
| Q1 | quality | binary/schema docs beyond parity are present | PASS | 7 of 7 required binary docs; 129 files beyond the baseline app |
| Q2 | quality | usefulness score recorded, current, and reproducible (Mode 2 recompute) | PASS | tracn.cap: usefulness 0.362 (68 of 188 backed), backed vs generated 1.000 |
| Q3 | quality | no generated-only claim is presented as a fact | PASS | 0 predictions checked, letter and prose scanned |
| Q4 | quality | links resolve inside the proposed doc set | PASS | 0 local links checked, 0 external links listed but not fetched (no network in the parity check) |
| Q5 | quality | traces recorded and every certificate indexed | PASS | 6 trace blocks, 70 certificates indexed |
| Q6 | quality | no scaffold stubs left (the concept's own content, not template text) | PASS | 172 proposed files scanned for SCAFFOLD-STUB and TODO-fill, TODO-justify, TODO-judgment |
| Q7 | quality | S0 Mode 2 circuits on the concept's own definition + ERD: no defect beyond the baseline app's (D-1..D-12) | PASS | 10/10 circuits PASS on the concept; 0 inherited, 0 new, 0 fixed vs no baseline app (new app: must fail none); D-items: D-6 present; D-7 present; D-12 clear (no ownerOnly list declared; C-PR3 covers origin=owner only) |
| M4-RO | read-only | baseline untouched by this run (tree hash before == after) | PASS | 324 entries, sha256:d069bab8c7be4409ddf89794d93a8f17aa6871255ec5edb823fb31317d571d34 |

## Promotion list: docs that would go to APPENDIX (51 files, new at the target only)

| APPENDIX path | kind | at target today | sha256 | bytes |
|---|---|---|---|---|
| `APPENDIX/cap/docs/APP-MATRIX.md` | parity | absent | `sha256:b28f357fd309121f37a6be6151c260494ed910015c1ba05b976a15dedaeda85a` | 2957 |
| `APPENDIX/cap/docs/BRIEFING.md` | parity | absent | `sha256:862c73188fd8e756e8b9202d32638bffa356229aa0a8b8098bae5de1ede8e842` | 935 |
| `APPENDIX/cap/docs/IMPLEMENTATION.md` | extra | absent | `sha256:f5d1e65200bb3f6edbb4792dd26b4493da4b20f0948227cd8e23071c80cb74ac` | 8764 |
| `APPENDIX/cap/docs/INCUMBENT.md` | extra | absent | `sha256:5ecbda1b1e91a43105fd97eabbf6a141237b1551a7010e25a444721ec54a610a` | 12073 |
| `APPENDIX/cap/docs/JUDGES.md` | extra | absent | `sha256:ef480525de84de0bc2bf2c91866a641a49b3750ecc1f2eef9d43f8a5defab513` | 13740 |
| `APPENDIX/cap/docs/LINEUP-CONTEXT.md` | extra | absent | `sha256:6b32db0c4f93d451bbc6e74481290f2ebcbdc5488b3ec5104f3a37a47dacb69b` | 2614 |
| `APPENDIX/cap/docs/LOOP.md` | parity | absent | `sha256:55f1c8cb780d1845c4f60296bac71def915e59c3c8843f6224b81b427758fc46` | 1562 |
| `APPENDIX/cap/docs/MASTER.md` | parity | absent | `sha256:52262270f0967be5d4e2d5c90797af780f0ea1cef81292a3a8796bdf6f444546` | 985 |
| `APPENDIX/cap/docs/PACK.md` | parity | absent | `sha256:3552edb27679e0eebbe908652f31fbeee6c2fb80e40b76d878451d9bfef986c0` | 1583 |
| `APPENDIX/cap/docs/PASS-LOG.md` | parity | absent | `sha256:5b3be13cd58fa88adea637ee98a34e1087a7f57015d546ee3de462f1fcbb7e87` | 6089 |
| `APPENDIX/cap/docs/PIPE-FIT.md` | extra | absent | `sha256:1b37cc713f0dc8db050fef3e4d4206e3ea879a98ed39e1e67b3aeb0f9d7675ab` | 48445 |
| `APPENDIX/cap/docs/PRD.md` | parity | absent | `sha256:a0a4586cb02370eaf67b722e84c151244717df9baa24e78e0cc6d53755a36bbd` | 15203 |
| `APPENDIX/cap/docs/README.md` | parity | absent | `sha256:c6f9bb0f9305fe70a682315d8fa1804470eb7b6e9d27c47544ce3cf420988b65` | 6457 |
| `APPENDIX/cap/docs/RISKS.md` | extra | absent | `sha256:bb3b40168d4037248677d5d167527682ba0b8889a0329f50986fad9d6cd66b73` | 7986 |
| `APPENDIX/cap/docs/SMOKE.md` | parity | absent | `sha256:3b2336c15b407b8f3d3403258aa580b3b883da40b303b36226e5ca5a7170464a` | 1462 |
| `APPENDIX/cap/docs/api requirement.txt` | parity | absent | `sha256:f9416f4457072ecf68e05cbeeeebede09f42515ff796bfd5d6a05a660126738c` | 165 |
| `APPENDIX/cap/docs/design/BEHAVIOR.md` | parity | absent | `sha256:00b1a1fcf22653f810868ce3828033552d671b75b5ab3f237000fae740f199dd` | 1844 |
| `APPENDIX/cap/docs/design/ERD.md` | parity | absent | `sha256:ab2de5a608c22cbd03fbd7fd21c28e6af5a815754a9a7e23664091d39f637513` | 6861 |
| `APPENDIX/cap/docs/design/ToolDoc.tla.md` | parity | absent | `sha256:8dda553430d12fda4cf1a142a8f3af612fbf7fecc8a3adb22e9bdb74a90f9bdf` | 2264 |
| `APPENDIX/cap/docs/design/UX-WIRE.md` | parity | absent | `sha256:3cf2e0b05585c8c01b1f47665f2fc940384174cbcd0b2bb7d67d1afb62798773` | 2307 |
| `APPENDIX/cap/docs/design/frames/README.md` | parity | absent | `sha256:6de5d4b6f53a69b3cad22446052714d3211b4c802295ba1efb87f2b7fc7e06fa` | 260 |
| `APPENDIX/cap/docs/design/state-machine.md` | parity | absent | `sha256:3bcc81fba127814ce72224f465384e502d47935120dd3d1a86aafb86a429da2c` | 2171 |
| `APPENDIX/cap/docs/openapi.yaml` | parity | absent | `sha256:27e9182636faf55ebe16f678dae2464fc2e6cb04cedfdc93a6d20bf485508030` | 15265 |
| `APPENDIX/cap/docs/pcvc/MAPPING.json` | extra | absent | `sha256:c21409f1eda3c67272656dfcdfecbde536f85bef245bc5f81ea23d1714629091` | 151848 |
| `APPENDIX/cap/docs/pcvc/SHELF-BANS.proposal.json` | extra | absent | `sha256:ae9b0f7a1e4e98f99100c4ac8f74b8e367af3ab45ebca0907e0e25bf8f6316b7` | 1186 |
| `APPENDIX/cap/docs/schemas/BINARY.md` | extra | absent | `sha256:5d483064ad29fb844318b279978493d2f1efed6afc3a2a1e72221c9583cc0008` | 3826 |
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
| `APPENDIX/cap/docs/schemas/packet-schema.json` | parity | absent | `sha256:6e5e867b0008004d621f2cc6f61576da0acc4b95353a5b932d8b86d26e35e95c` | 5348 |
| `APPENDIX/cap/docs/schemas/prediction.schema.json` | extra | absent | `sha256:a867ab17167e06e801549f7c6e21cb4507e5409e202ee43bd29c8bff1a3ec18a` | 3218 |
| `APPENDIX/cap/docs/schemas/probe-routing.json` | extra | absent | `sha256:048d1be08d311436e8fda8d7bd38e9ef2577b9799fe2f96b6042e8cf2c658a34` | 14397 |
| `APPENDIX/cap/docs/schemas/probes.catalog.json` | parity | absent | `sha256:c135b9f89c155246a423a625bcd707ba7a5a3ead90ab887c0eaf16e89108d8fa` | 7905 |
| `APPENDIX/cap/docs/schemas/question.schema.json` | extra | absent | `sha256:f3cadb594f0f4c3c81d133f1c226a97422bde109715cb497dfdbdcd2bb05fc3f` | 2236 |
| `APPENDIX/cap/docs/schemas/questions.catalog.json` | extra | absent | `sha256:58a6308c5ca8016d8865731f57f20c7cf09c9d36132a8ff380e7b4c2e4b06e50` | 33617 |
| `APPENDIX/cap/docs/schemas/relations.catalog.csv` | parity | absent | `sha256:3053330a70435c23f4c4c39b6fd8123d71f2db124d0cb516399f08c0294e6407` | 3046 |
| `APPENDIX/cap/docs/schemas/roles.catalog.csv` | parity | absent | `sha256:45cacf66147ce876f681f6a5cbc53a299bb47819cfbe2360ec36069a9e6c2735` | 430 |
| `APPENDIX/cap/docs/schemas/slots.catalog.csv` | parity | absent | `sha256:f77e8cf71ba5f286e6deb3445523814392be790648c9634fa8832f33765df3ad` | 1992 |

## Not promoted (121 files; sealed rule: five-rooms-execution-plan.md:101, :141, :912)

- kept from baseline (sealed): 121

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

Manifest of 225 files (docs, inputs, crate, CONCEPT.json): `sha256:eb152e99de653c8844dc632f861cf77c90b177b01bf2424fca52679ed9233950`. Full list in READINESS.json.

The parity check wrote only this report. It never writes to the baseline.
