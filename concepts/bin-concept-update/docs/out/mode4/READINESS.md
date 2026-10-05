# APPENDIX parity readiness — bin-concept-update

**APPENDIX parity READY — every parity, integrity and quality check passed against the read-only APPENDIX copy. This is not PCVC Mode 4 READY. Nothing was copied to APPENDIX; the user decides.**

Baseline (read-only): `/workspace/bot/APPENDIX-baseline/APPENDIX`, app `desk`, tree `sha256:d069bab8c7be4409ddf89794d93a8f17aa6871255ec5edb823fb31317d571d34` (unchanged after the run: `true`).

| Check | Group | What | Result | Detail |
|---|---|---|---|---|
| P1 | parity | baseline app resolved (declared vs nearest) | PASS | declared `desk`; nearest by path overlap: correction 0.05, desk 0.05, dispute 0.05 |
| P2 | parity | every baseline doc/folder present at the same path | PASS | 49 of 49 baseline paths present (43 files, 6 folders in APPENDIX/desk/docs) |
| P3 | parity | baseline pin in CONCEPT.json matches the baseline on disk | PASS | APPENDIX/desk/docs tree sha256:6228f144176ba2a5d633a0a4589350a5546f93332622087dc140f69c333c815e |
| I1 | integrity | sha256 manifest of every doc, output, input and crate file | PASS | 1039 files, manifest sha256:0ec5542e72d57b77c76b7b903dc7acdbf55c71ac0f14fbef8ce3f1dcefbc4ae5 |
| I2 | integrity | every claim certificate and prediction verifies; certificates name the concept binary | PASS | 83 certificates, 1 predictions |
| I3 | integrity | every envelope in out/ verifies (content hash + seal rules) | PASS | 176 envelopes |
| I4 | integrity | concept pack verifies, tamper/ fails closed, root copies equal out/ | PASS | spec v2, 4 members, 83 claim certificates, sha256:07c312dc0d28d3aeff48c9bfbe164e114335647495a3511fbfd058605ffe6ca8 |
| I5 | integrity | schema docs validate: JSON/CSV parse, instances match schemas, grammar, probe routing | PASS | 41 probes routed; 855 JSON/CSV docs parsed, 155 instances validated |
| Q1 | quality | binary/schema docs beyond parity are present | PASS | 7 of 7 required binary docs; 859 files beyond the baseline app |
| Q2 | quality | usefulness score recorded, current, and reproducible (Mode 2 recompute) | PASS | tracn.update: usefulness 0.898 (123 of 137 backed), backed vs generated 0.953 |
| Q3 | quality | no generated-only claim is presented as a fact | PASS | 1 predictions checked, letter and prose scanned |
| Q4 | quality | links resolve inside the proposed doc set | PASS | 115 local links checked, 0 external links listed but not fetched (no network in the parity check) |
| Q5 | quality | traces recorded and every certificate indexed | PASS | 7 trace blocks, 83 certificates indexed |
| Q6 | quality | no scaffold stubs left (the concept's own content, not template text) | PASS | 902 proposed files scanned for SCAFFOLD-STUB |
| Q7 | quality | S0 Mode 2 circuits on the concept's own definition + ERD: no defect beyond the baseline app's (D-1..D-12) | PASS | 10/10 circuits PASS on the concept; 0 inherited, 0 new, 0 fixed vs no baseline app (new app: must fail none); D-items: D-6 present; D-12 clear (no ownerOnly list declared; C-PR3 covers origin=owner only) |
| M4-RO | read-only | baseline untouched by this run (tree hash before == after) | PASS | 324 entries, sha256:d069bab8c7be4409ddf89794d93a8f17aa6871255ec5edb823fb31317d571d34 |

## Promotion list: docs that would go to APPENDIX (58 files, new at the target only)

| APPENDIX path | kind | at target today | sha256 | bytes |
|---|---|---|---|---|
| `APPENDIX/update/docs/APP-MATRIX.md` | parity | absent | `sha256:0be8d515b391a66c119ab563b43a13e997c633246f625802f1ab3130b6740db0` | 20039 |
| `APPENDIX/update/docs/BRIEFING.md` | parity | absent | `sha256:211bbe4eda81463a23ce197d20adeb0b84a481f5a1705074f2a187272590af5c` | 4203 |
| `APPENDIX/update/docs/DRIVE-INDEX.md` | extra | absent | `sha256:6eb9fdede3ffa1dd3c8af667ce8f0be606f2336e838e7dbb06f7243771c87233` | 2474 |
| `APPENDIX/update/docs/DRIVE-MASTER.md` | extra | absent | `sha256:777d0997b0338e9a013bd065bdfbd65aa70e12220f7bc4055d529b4974d86151` | 1004 |
| `APPENDIX/update/docs/IMPLEMENTATION.md` | extra | absent | `sha256:dcf53cd1339c973a8acf1cdfd9dbf110220235f3285e27b5d8230fc519a2dcb1` | 7629 |
| `APPENDIX/update/docs/LOOP.md` | parity | absent | `sha256:54bc5dd157c572221cd0e660c33007bfb5b6dc3d048dc35a543bd564599f325c` | 7380 |
| `APPENDIX/update/docs/MASTER-APPENDIX.md` | extra | absent | `sha256:bd2176b114c118fbe3a01607d684be279268b20b930c11d256dca90104dfc5e0` | 12340 |
| `APPENDIX/update/docs/MASTER.md` | parity | absent | `sha256:aee34e25cab3de518da4a4ead23213cb8cc84924e4b30f7238759ce5a00163d7` | 10147 |
| `APPENDIX/update/docs/MODULES.md` | extra | absent | `sha256:7c77893e8fedf49904e52b21d0a03da50ca8d7d40b43a5d37650d228df215d89` | 4855 |
| `APPENDIX/update/docs/PACK.md` | parity | absent | `sha256:37849a5e417c774b4261ccf4e08c45eb649e1fd54008bc47243888ff09af9269` | 4345 |
| `APPENDIX/update/docs/PASS-LOG.md` | parity | absent | `sha256:33fb304d11201d5d6243074d132b33ef14b6b6953f62fd5acb1cde7e1a94028d` | 4483 |
| `APPENDIX/update/docs/PIPE-FIT.md` | extra | absent | `sha256:adbeb819d8aeca38c11d214ba467af41894eb1939eff366bd013aef7b9df3003` | 45699 |
| `APPENDIX/update/docs/PRD.md` | parity | absent | `sha256:a8d668d5eb0e8946e9271b1f0d202f1e9e213210c1cc34a59a30cd4188e0cc3d` | 24560 |
| `APPENDIX/update/docs/QUALITY-REVIEW.md` | extra | absent | `sha256:69c5407c66f5429af2f8d2e40c1992d39f41213a96d23b957972c9c264a571bf` | 46354 |
| `APPENDIX/update/docs/README.md` | parity | absent | `sha256:3e22a99c2538b90d5ccc1922d658162e5cec02a330e1e586fe863459811bbfec` | 16106 |
| `APPENDIX/update/docs/SEARCH-MATRIX.md` | extra | absent | `sha256:1e0898569410524491882b230e5df4f0e12ff88370840e63e9f7ea2d527b1fef` | 14429 |
| `APPENDIX/update/docs/SMOKE.md` | parity | absent | `sha256:d5ecef391020a65e7108eb390fe04f62b1c0aafc92628b10c096fea423bad3ea` | 7054 |
| `APPENDIX/update/docs/SYMBOLS.md` | extra | absent | `sha256:6ea0809191633c8859d2a11d424448ef936eaa3b438bc54c7b1b43cc5fd7c45f` | 3237 |
| `APPENDIX/update/docs/api requirement.txt` | parity | absent | `sha256:bb758b5c7997350c53cbb896c923bff5c71f1eb8ac25f91d981f9430b35e2fb4` | 1420 |
| `APPENDIX/update/docs/design/BEHAVIOR.md` | parity | absent | `sha256:01ea3bebed60fdd7f550f027722e1df29f50ef9056e6e6c0dacafacddac08402` | 9696 |
| `APPENDIX/update/docs/design/ERD.md` | parity | absent | `sha256:7359e81dd9ca463dde43ce3fb7c1f7a60b7538e9b29c09ceb6939d4546c6fa15` | 8935 |
| `APPENDIX/update/docs/design/ToolDoc.tla.md` | parity | absent | `sha256:db6db822a3a9bb2fcb5b267256affcfe3b70d72b6842a0fc8eb5b94ed38cf360` | 4130 |
| `APPENDIX/update/docs/design/UX-WIRE.md` | parity | absent | `sha256:f2559e9dacf4b2c3868434a7c8957e034d04eab9bf797031ce438f311a71e78e` | 4946 |
| `APPENDIX/update/docs/design/Visible-and-Dealum-to-TRACN.md` | extra | absent | `sha256:90091cb10cc97475275187439f1882ce22db9f0f8e7d674eb4afb2a93a8f91d4` | 22764 |
| `APPENDIX/update/docs/design/frames/README.md` | parity | absent | `sha256:35e13a5c70c63f3814cbd9c5348c45513fe78bc00b192c9d494f0fe3d663965f` | 2686 |
| `APPENDIX/update/docs/design/state-machine.md` | parity | absent | `sha256:97f62ae87393ea2f64b196c4eb633032ef3fc45857ed2b3caf99ca9b6b4c5997` | 6209 |
| `APPENDIX/update/docs/openapi.yaml` | parity | absent | `sha256:bb83e314af80815685fbf72eb5530b050a208321e6f53520928230345ec0fc9c` | 23646 |
| `APPENDIX/update/docs/pcvc/MAPPING.json` | extra | absent | `sha256:31f87c7e501ae69817fd4fa5a7b5a04b00635b035f59a8da990f496adc85ec6c` | 139012 |
| `APPENDIX/update/docs/pcvc/PROVENANCE-REMAP.md` | extra | absent | `sha256:ec0ffc2a05fab8dc7e84486f1ff96d5d9b4170a6a0044aef53eb52693aaa971c` | 5990 |
| `APPENDIX/update/docs/schemas/BINARY.md` | extra | absent | `sha256:f26e6f5f844f866379a12c2cf0dc0369311645f734113ef4f4a3eb4827a7f274` | 10466 |
| `APPENDIX/update/docs/schemas/PROBES-AND-PCVC.md` | extra | absent | `sha256:d2f2adef67f06fb9f3e784503782d17b80c8d075fba6262a32905950d53ea860` | 9300 |
| `APPENDIX/update/docs/schemas/ask.schema.json` | extra | absent | `sha256:dc84ca97220b5d41f04fc874b9b3385d868881f59bb70930ff60786bfb5213db` | 3110 |
| `APPENDIX/update/docs/schemas/bans.json` | extra | absent | `sha256:b5986c13f24ff750295584efba9864c5ddad475acb5b2333672d0b2af27dad3c` | 607 |
| `APPENDIX/update/docs/schemas/certificate.schema.json` | parity | absent | `sha256:29445eeeeeacf86710976065ab59335e70ee9af921da9329ae7ad755efcd31e1` | 11045 |
| `APPENDIX/update/docs/schemas/claim-certificate.schema.json` | extra | absent | `sha256:3fd844ce65d704f03f6ea92aff6a62b5b64bb2f142893176d535e54e431391ae` | 7123 |
| `APPENDIX/update/docs/schemas/entities.csv` | parity | absent | `sha256:4227a3b3e8eb5b9176e226cb107d2e222efd756ecfb3687607e07cf7e83b57e9` | 2628 |
| `APPENDIX/update/docs/schemas/envelope.schema.json` | extra | absent | `sha256:65c1a119591a2b4149fa5ce0da128e4ed3c0e1d61763d1611b0448a7fa89465c` | 5535 |
| `APPENDIX/update/docs/schemas/graph.schema.json` | parity | absent | `sha256:14c46c8e7f326c023bc09776fda7a52c5a726a507b58ae20f5776744cff0efe0` | 10758 |
| `APPENDIX/update/docs/schemas/guide.catalog.json` | parity | absent | `sha256:e0fdada455cdde057af916e7a56a11077e854fe448d918920ecef13ba8126745` | 25169 |
| `APPENDIX/update/docs/schemas/intake.schema.json` | extra | absent | `sha256:c2ba3edcdbe1afae40deece6cdc3a32d6443ed0cce387a14e7ce9934e05a9f1c` | 1830 |
| `APPENDIX/update/docs/schemas/investor-question.schema.json` | extra | absent | `sha256:99a5a9d91c301c06b6d8094dfdae8d4fedbfeb4a2d9c9336f8d83d53d403da8b` | 2020 |
| `APPENDIX/update/docs/schemas/kpi-catalog.schema.json` | extra | absent | `sha256:a85b754dcd9b99a7088b1c042628a22533525b59b688fae9695d37e15dec56f0` | 4156 |
| `APPENDIX/update/docs/schemas/kpi.catalog.json` | extra | absent | `sha256:2da4cc64300b627ba15687f5d346f13f7ceb6ce4748dcb0df63b567d3420cd61` | 10400 |
| `APPENDIX/update/docs/schemas/lp-rollup.schema.json` | extra | absent | `sha256:4c4d7dbbe4d0b21c7d62f5b1c5c318b6c772aba6a78869fc2777fbb969442411` | 4033 |
| `APPENDIX/update/docs/schemas/narrative-draft.schema.json` | extra | absent | `sha256:8759e85471117c60c584f97f839d2676c16ec4e116a6654a4ac7223984db9aef` | 2248 |
| `APPENDIX/update/docs/schemas/packet-schema.json` | parity | absent | `sha256:62f9e863b349939bd5f490e7077e66f0c73db0ffe821f64fdb3790cfd3f36b93` | 14267 |
| `APPENDIX/update/docs/schemas/prediction.schema.json` | extra | absent | `sha256:a867ab17167e06e801549f7c6e21cb4507e5409e202ee43bd29c8bff1a3ec18a` | 3218 |
| `APPENDIX/update/docs/schemas/probe-routing.json` | extra | absent | `sha256:254aefd4ffdb86fe897c3a1b6bc61c8a42cfa6ea3541993300904fba0fee6f68` | 35247 |
| `APPENDIX/update/docs/schemas/probes.catalog.json` | parity | absent | `sha256:ad1c4d5ee986b82afaa679a99419b5181d71abb5f92250553fdcfdb3abe76ec2` | 18234 |
| `APPENDIX/update/docs/schemas/question.schema.json` | extra | absent | `sha256:f3cadb594f0f4c3c81d133f1c226a97422bde109715cb497dfdbdcd2bb05fc3f` | 2236 |
| `APPENDIX/update/docs/schemas/relations.catalog.csv` | parity | absent | `sha256:14da60215d5dd38f05cae8becf2af6c4d5c66128cb0165e49df7cc0947a37aa5` | 2644 |
| `APPENDIX/update/docs/schemas/roles.catalog.csv` | parity | absent | `sha256:af394ec958b10319f2935abb6a77e6d3345f8a65bd7eaf3b7c9298749d51d5e3` | 1593 |
| `APPENDIX/update/docs/schemas/slots.catalog.csv` | parity | absent | `sha256:26f593c0e589afc675b01bb31d8a72b9f91fcd559716b22a49e0284591e1cd0a` | 4104 |
| `APPENDIX/update/docs/schemas/update-intake.schema.json` | extra | absent | `sha256:b664e9886227f030720e536c50f1668a59a73aa2d901f73d48aad153d1d80e4d` | 6702 |
| `APPENDIX/update/docs/schemas/update-packet.schema.json` | extra | absent | `sha256:324e6b4e9d7a8b8683ce86ee68f202ca950fb61a004eedfb228298de5b4a2945` | 39500 |
| `APPENDIX/update/docs/schemas/update-stop.schema.json` | extra | absent | `sha256:bfa2c38f375b26353c15febba3350c9b97cc8781e54858a50f1c2136a0b49edd` | 1760 |
| `APPENDIX/update/docs/schemas/update-view.schema.json` | extra | absent | `sha256:f10119192786f3c4e0d65da6ebba0f9a05b4faeed761c45fc9ec2a295471ef10` | 3568 |
| `APPENDIX/update/docs/schemas/visibility.catalog.csv` | extra | absent | `sha256:1c9492090f679214cb1f588ac3db6ca3e76a1e4b291f4ba6ed55c1de1d779873` | 1543 |

## Not promoted (844 files; sealed rule: five-rooms-execution-plan.md:101, :141, :912)

- kept from baseline (sealed): 844

## S0 defect list (D-1..D-12) on this concept

| D | what | constraints | status |
|---|---|---|---|
| D-1 | node records use kind/name/collapse, not the schema's record shape | C-GR4, C-GR5 | clear |
| D-2 | kind declared only in graph.schema nodeProperties | C-GR1.D2 | clear |
| D-3 | placeholder values (number refs that resolve to nothing) | C-NU2 | clear |
| D-4 | spine names an omitted endpoint | C-LP5 | clear |
| D-5 | edge runs against its catalog ends | C-GR3 | clear |
| D-6 | lineup.support holds edge ids | C-LP.D6 | present |
| D-7 | probe property is not an ERD property | C-PR.D7 | clear |
| D-8 | required slot without a probe | C-PR.D8 | clear |
| D-9 | version label drift (document) |  | not machine-checked (document drift) |
| D-10 | packet id / relation drift (document) |  | not machine-checked (document drift) |
| D-11 | member-count drift between plans (document) |  | not machine-checked (document drift) |
| D-12 | owner-only declarations routed to search or generation | C-PR3 | clear (no ownerOnly list declared; C-PR3 covers origin=owner only) |

Manifest of 1039 files (docs, inputs, crate, CONCEPT.json): `sha256:0ec5542e72d57b77c76b7b903dc7acdbf55c71ac0f14fbef8ce3f1dcefbc4ae5`. Full list in READINESS.json.

The parity check wrote only this report. It never writes to the baseline.
