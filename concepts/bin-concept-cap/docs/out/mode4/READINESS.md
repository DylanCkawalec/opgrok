# APPENDIX parity readiness — bin-concept-cap

**APPENDIX parity NOT READY — fix the failed checks and run the parity check again. Nothing was copied to APPENDIX.**

Baseline (read-only): `/workspace/bot/APPENDIX-baseline/APPENDIX`, app `desk`, tree `sha256:d069bab8c7be4409ddf89794d93a8f17aa6871255ec5edb823fb31317d571d34` (unchanged after the run: `true`).

| Check | Group | What | Result | Detail |
|---|---|---|---|---|
| P1 | parity | baseline app resolved (declared vs nearest) | PASS | declared `desk`; nearest by path overlap: correction 0.42, desk 0.42, dispute 0.42 |
| P2 | parity | every baseline doc/folder present at the same path | **FAIL** | 34 of 49 baseline paths present (43 files, 6 folders in APPENDIX/desk/docs) |
| P3 | parity | baseline pin in CONCEPT.json matches the baseline on disk | PASS | APPENDIX/desk/docs tree sha256:6228f144176ba2a5d633a0a4589350a5546f93332622087dc140f69c333c815e |
| I1 | integrity | sha256 manifest of every doc, output, input and crate file | PASS | 89 files, manifest sha256:3dc613b71bd4339ac3bcd18cd5ba775e5a61a4bb0adb5a971e176ae7f9e648ae |
| I2 | integrity | every claim certificate and prediction verifies; certificates name the concept binary | **FAIL** | 0 certificates, 0 predictions |
| I3 | integrity | every envelope in out/ verifies (content hash + seal rules) | PASS | 10 envelopes |
| I4 | integrity | concept pack verifies, tamper/ fails closed, root copies equal out/ | **FAIL** |  |
| I5 | integrity | schema docs validate: JSON/CSV parse, instances match schemas, grammar, probe routing | **FAIL** | 4 probes routed; 32 JSON/CSV docs parsed, 6 instances validated |
| Q1 | quality | binary/schema docs beyond parity are present | PASS | 7 of 7 required binary docs; 29 files beyond the baseline app |
| Q2 | quality | usefulness score recorded, current, and reproducible (Mode 2 recompute) | **FAIL** |  |
| Q3 | quality | no generated-only claim is presented as a fact | **FAIL** | 0 predictions checked, letter and prose scanned |
| Q4 | quality | links resolve inside the proposed doc set | PASS | 0 local links checked, 0 external links listed but not fetched (no network in the parity check) |
| Q5 | quality | traces recorded and every certificate indexed | **FAIL** | 0 trace blocks, 0 certificates indexed |
| Q6 | quality | no scaffold stubs left (the concept's own content, not template text) | **FAIL** | 57 proposed files scanned for SCAFFOLD-STUB and TODO-fill, TODO-justify, TODO-judgment |
| Q7 | quality | S0 Mode 2 circuits on the concept's own definition + ERD: no defect beyond the baseline app's (D-1..D-12) | **FAIL** | 9/10 circuits PASS on the concept; 0 inherited, 4 new, 0 fixed vs no baseline app (new app: must fail none); D-items: D-1 present; D-5 present; D-7 present; D-12 clear (no ownerOnly list declared; C-PR3 covers origin=owner only) |
| M4-RO | read-only | baseline untouched by this run (tree hash before == after) | PASS | 324 entries, sha256:d069bab8c7be4409ddf89794d93a8f17aa6871255ec5edb823fb31317d571d34 |

### P2 failures

- missing CERTIFICATE.json
- missing design/frames/01-empty.jpg
- missing design/frames/02-filling.jpg
- missing design/frames/03-proposal.jpg
- missing design/frames/04-absence.jpg
- missing design/frames/05-ready.jpg
- missing design/frames/06-pack.jpg
- missing graph.json
- missing letter.pdf
- missing out/CERTIFICATE.json
- missing out/graph-rag.json
- missing out/graph.json
- missing out/letter.pdf
- missing out/sources/source.json
- missing out/tamper/graph.json

### I2 failures

- no claim certificates in docs/out/certificates

### I4 failures

- CERTIFICATE.json: No such file or directory (os error 2)

### I5 failures

- inputs/intake.json vs intake.schema.json: $.claims: fewer than 1 items
- read concepts/bin-concept-cap/docs/out/CERTIFICATE.json: No such file or directory (os error 2)
- schemas/graph.schema.json or out/graph.json unreadable
- p.02.subject_id: routes to a non-core helper but has no pcvc tag {kind: [lookup\|generative]}
- p.02.subject_id: pcvc.could_serve_instead missing (core \| deterministic \| none, with reason)
- p.02.subject_id: pcvc.linux_proves.data missing
- p.02.subject_id: pcvc.linux_proves.schema missing
- p.02.subject_id: pcvc.linux_proves.io missing
- p.02.subject_id: pcvc.linux_proves.smoke missing
- p.02.subject_id: pcvc.linux_proves.matrix missing
- p.02.subject_id: pcvc.linux_proves.independent_graph missing
- p.02.subject_id: pcvc.saved_writes must be 0 (coverage never paints Saved)
- p.03.thesis: routes to a non-core helper but has no pcvc tag {kind: [lookup\|generative]}
- p.03.thesis: m3-generation route must be tagged pcvc kind generative
- p.03.thesis: pcvc.could_serve_instead missing (core \| deterministic \| none, with reason)
- p.03.thesis: pcvc.linux_proves.data missing
- p.03.thesis: pcvc.linux_proves.schema missing
- p.03.thesis: pcvc.linux_proves.io missing
- p.03.thesis: pcvc.linux_proves.smoke missing
- p.03.thesis: pcvc.linux_proves.matrix missing
- p.03.thesis: pcvc.linux_proves.independent_graph missing
- p.03.thesis: pcvc.saved_writes must be 0 (coverage never paints Saved)

### Q2 failures

- no usefulness envelope for tracn.cap: read concepts/bin-concept-cap/docs/out/usefulness/tracn.cap.json: No such file or directory (os error 2)

### Q3 failures

- out/letter.pdf unreadable

### Q5 failures

- out/TRACE.txt missing

### Q6 failures

- SCAFFOLD-TODO.md still present at the concept root
- docs/APP-MATRIX.md is still a scaffold stub
- docs/BRIEFING.md is still a scaffold stub
- docs/JUDGES.md is still a scaffold stub
- docs/JUDGES.md still has a TODO-fill marker
- docs/LOOP.md is still a scaffold stub
- docs/MASTER.md is still a scaffold stub
- docs/PACK.md is still a scaffold stub
- docs/PASS-LOG.md is still a scaffold stub
- docs/SMOKE.md is still a scaffold stub
- docs/api requirement.txt is still a scaffold stub
- docs/design/BEHAVIOR.md is still a scaffold stub
- docs/design/ERD.md is still a scaffold stub
- docs/design/ToolDoc.tla.md is still a scaffold stub
- docs/design/UX-WIRE.md is still a scaffold stub
- docs/design/frames/README.md is still a scaffold stub
- docs/design/state-machine.md is still a scaffold stub
- docs/design/wireframe.html is still a scaffold stub
- docs/out/sources/owner-note.md is still a scaffold stub
- docs/schemas/BINARY.md is still a scaffold stub
- docs/schemas/guide.catalog.json is still a scaffold stub
- docs/schemas/packet-schema.json is still a scaffold stub
- docs/schemas/probe-routing.json is still a scaffold stub
- docs/schemas/probes.catalog.json is still a scaffold stub
- docs/schemas/slots.catalog.csv is still a scaffold stub

### Q7 failures

- C-GR1 fails on a new app's own definition
- C-GR2 fails on a new app's own definition
- C-GR3 fails on a new app's own definition
- C-GR4 fails on a new app's own definition

## Promotion list: docs that would go to APPENDIX (42 files, new at the target only)

| APPENDIX path | kind | at target today | sha256 | bytes |
|---|---|---|---|---|
| `APPENDIX/cap/docs/APP-MATRIX.md` | parity | absent | `sha256:02fa9f16417db7829ed0212eff8aadc29b387442df3944a5aabb62556e00128c` | 734 |
| `APPENDIX/cap/docs/BRIEFING.md` | parity | absent | `sha256:7c379f200c07e8b7fcf02f7c93af706f646069670d581fc335ed83b0f83d7c08` | 368 |
| `APPENDIX/cap/docs/IMPLEMENTATION.md` | extra | absent | `sha256:f2bf46fa78243fee73e66b9a379037c267a1436bed5e98e5c1140f3283f68bfd` | 7930 |
| `APPENDIX/cap/docs/INCUMBENT.md` | extra | absent | `sha256:5ecbda1b1e91a43105fd97eabbf6a141237b1551a7010e25a444721ec54a610a` | 12073 |
| `APPENDIX/cap/docs/JUDGES.md` | extra | absent | `sha256:858e0814361745374754007178c3e7cdbd89c4af11b516cacd522e26b0654775` | 3191 |
| `APPENDIX/cap/docs/LOOP.md` | parity | absent | `sha256:18249045470577b317056f4dff1aa9e8aa3e30e259c323b0976cef85d12c48f9` | 267 |
| `APPENDIX/cap/docs/MASTER.md` | parity | absent | `sha256:cdb5ffd30ecffad323dd4d95bec425c0428db19f7154fec29c44b146e7866839` | 429 |
| `APPENDIX/cap/docs/PACK.md` | parity | absent | `sha256:751fe601891a8219c74032281172c1419cac6f507a9aa31fc2bc7fb49b917630` | 228 |
| `APPENDIX/cap/docs/PASS-LOG.md` | parity | absent | `sha256:72e1cdce975375632992709470d3f77d8b664c304cfc60aff54e1e66948542c3` | 208 |
| `APPENDIX/cap/docs/PIPE-FIT.md` | extra | absent | `sha256:e37ffe7d6a2ba112237dce222242562f0545ce6eec53924926992196415f37a2` | 50595 |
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
| `APPENDIX/cap/docs/openapi.yaml` | parity | absent | `sha256:8f9dad45d37163f4f80ccc84048cc1fb6bbd458dc181e66d32f34fefcec9c9bf` | 15177 |
| `APPENDIX/cap/docs/pcvc/MAPPING.json` | extra | absent | `sha256:b780fc85d0c4b41e574f872b04ec73955d5a561dc1305087da669b2ba693075a` | 150824 |
| `APPENDIX/cap/docs/pcvc/SHELF-BANS.proposal.json` | extra | absent | `sha256:ae9b0f7a1e4e98f99100c4ac8f74b8e367af3ab45ebca0907e0e25bf8f6316b7` | 1186 |
| `APPENDIX/cap/docs/schemas/BINARY.md` | extra | absent | `sha256:8f7c6b0ba05f09f90cf9892b2041e310b93fa7dd49226e133d8c1a6c5ec0092a` | 2399 |
| `APPENDIX/cap/docs/schemas/bans.json` | extra | absent | `sha256:e7cb4d3da55fbffe7961a43b5bc3b02abf8f43f1aea436076da57af189c3aa51` | 741 |
| `APPENDIX/cap/docs/schemas/certificate.schema.json` | parity | absent | `sha256:29445eeeeeacf86710976065ab59335e70ee9af921da9329ae7ad755efcd31e1` | 11045 |
| `APPENDIX/cap/docs/schemas/claim-certificate.schema.json` | extra | absent | `sha256:3fd844ce65d704f03f6ea92aff6a62b5b64bb2f142893176d535e54e431391ae` | 7123 |
| `APPENDIX/cap/docs/schemas/entities.csv` | parity | absent | `sha256:90f9a4d72faddc7bbfbef05d82e54e8cbb7eaacf8d738a654b47ab524beb9786` | 3532 |
| `APPENDIX/cap/docs/schemas/envelope.schema.json` | extra | absent | `sha256:65c1a119591a2b4149fa5ce0da128e4ed3c0e1d61763d1611b0448a7fa89465c` | 5535 |
| `APPENDIX/cap/docs/schemas/graph.schema.json` | parity | absent | `sha256:8529177176b2466448f208937810a5aeb7a181bf9e0cc5571450b08200420312` | 11647 |
| `APPENDIX/cap/docs/schemas/guide.catalog.json` | parity | absent | `sha256:63769b9ecd519dfe402cd4ac6e4e2a79c63f0ac565cf157fcba00ba85b459377` | 1345 |
| `APPENDIX/cap/docs/schemas/intake.schema.json` | extra | absent | `sha256:c2ba3edcdbe1afae40deece6cdc3a32d6443ed0cce387a14e7ce9934e05a9f1c` | 1830 |
| `APPENDIX/cap/docs/schemas/packet-schema.json` | parity | absent | `sha256:8763f69ca6b678dc16c7ec324451c8aeb22a6f8e1aed055680563d2911f97261` | 190 |
| `APPENDIX/cap/docs/schemas/prediction.schema.json` | extra | absent | `sha256:a867ab17167e06e801549f7c6e21cb4507e5409e202ee43bd29c8bff1a3ec18a` | 3218 |
| `APPENDIX/cap/docs/schemas/probe-routing.json` | extra | absent | `sha256:6b9e844250413727c2dec57668a15aebaa2d9387e0cbd632684e62d8e9d6aac4` | 1319 |
| `APPENDIX/cap/docs/schemas/probes.catalog.json` | parity | absent | `sha256:2a7f2b950b8b433c677c5d05a9da146cadd1972830327188add6d562ad771964` | 1904 |
| `APPENDIX/cap/docs/schemas/question.schema.json` | extra | absent | `sha256:f3cadb594f0f4c3c81d133f1c226a97422bde109715cb497dfdbdcd2bb05fc3f` | 2236 |
| `APPENDIX/cap/docs/schemas/questions.catalog.json` | extra | absent | `sha256:58a6308c5ca8016d8865731f57f20c7cf09c9d36132a8ff380e7b4c2e4b06e50` | 33617 |
| `APPENDIX/cap/docs/schemas/relations.catalog.csv` | parity | absent | `sha256:3053330a70435c23f4c4c39b6fd8123d71f2db124d0cb516399f08c0294e6407` | 3046 |
| `APPENDIX/cap/docs/schemas/roles.catalog.csv` | parity | absent | `sha256:48a084df445ff123b66386eeb98daefafc8a49a727921e236930a0198125f719` | 32 |
| `APPENDIX/cap/docs/schemas/slots.catalog.csv` | parity | absent | `sha256:bd0457c6213bf91c4288237ec759d7b4751301eae5dbf80722065a61e9f50837` | 694 |

## Not promoted (15 files; sealed rule: five-rooms-execution-plan.md:101, :141, :912)

- kept from baseline (sealed): 15

## S0 defect list (D-1..D-12) on this concept

| D | what | constraints | status |
|---|---|---|---|
| D-1 | node records use kind/name/collapse, not the schema's record shape | C-GR4, C-GR5 | present |
| D-2 | kind declared only in graph.schema nodeProperties | C-GR1.D2 | clear |
| D-3 | placeholder values (number refs that resolve to nothing) | C-NU2 | clear |
| D-4 | spine names an omitted endpoint | C-LP5 | clear |
| D-5 | edge runs against its catalog ends | C-GR3 | present |
| D-6 | lineup.support holds edge ids | C-LP.D6 | clear |
| D-7 | probe property is not an ERD property | C-PR.D7 | present |
| D-8 | required slot without a probe | C-PR.D8 | clear |
| D-9 | version label drift (document) |  | not machine-checked (document drift) |
| D-10 | packet id / relation drift (document) |  | not machine-checked (document drift) |
| D-11 | member-count drift between plans (document) |  | not machine-checked (document drift) |
| D-12 | owner-only declarations routed to search or generation | C-PR3 | clear (no ownerOnly list declared; C-PR3 covers origin=owner only) |

Manifest of 89 files (docs, inputs, crate, CONCEPT.json): `sha256:3dc613b71bd4339ac3bcd18cd5ba775e5a61a4bb0adb5a971e176ae7f9e648ae`. Full list in READINESS.json.

The parity check wrote only this report. It never writes to the baseline.
