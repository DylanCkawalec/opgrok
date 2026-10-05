# APPENDIX parity readiness — bin-concept-update

**APPENDIX parity READY — every parity, integrity and quality check passed against the read-only APPENDIX copy. This is not PCVC Mode 4 READY. Nothing was copied to APPENDIX; the user decides.**

Baseline (read-only): `/workspace/bot/APPENDIX-baseline/APPENDIX`, app `desk`, tree `sha256:d069bab8c7be4409ddf89794d93a8f17aa6871255ec5edb823fb31317d571d34` (unchanged after the run: `true`).

| Check | Group | What | Result | Detail |
|---|---|---|---|---|
| P1 | parity | baseline app resolved (declared vs nearest) | PASS | declared `desk`; nearest by path overlap: correction 0.05, desk 0.05, dispute 0.05 |
| P2 | parity | every baseline doc/folder present at the same path | PASS | 49 of 49 baseline paths present (43 files, 6 folders in APPENDIX/desk/docs) |
| P3 | parity | baseline pin in CONCEPT.json matches the baseline on disk | PASS | APPENDIX/desk/docs tree sha256:6228f144176ba2a5d633a0a4589350a5546f93332622087dc140f69c333c815e |
| I1 | integrity | sha256 manifest of every doc, output, input and crate file | PASS | 1057 files, manifest sha256:0833735217a8259cf5e76be8a94c4cfa1486c653406365252aae0640d4c7fcd6 |
| I2 | integrity | every claim certificate and prediction verifies; certificates name the concept binary | PASS | 83 certificates, 1 predictions |
| I3 | integrity | every envelope in out/ verifies (content hash + seal rules) | PASS | 176 envelopes |
| I4 | integrity | concept pack verifies, tamper/ fails closed, root copies equal out/ | PASS | spec v2, 4 members, 83 claim certificates, sha256:3184f2ae3d56e0eef8032e10927811db215b93dcf69921b7f611516d140c56a8 |
| I5 | integrity | schema docs validate: JSON/CSV parse, instances match schemas, grammar, probe routing | PASS | 41 probes routed; 869 JSON/CSV docs parsed, 155 instances validated |
| Q1 | quality | binary/schema docs beyond parity are present | PASS | 7 of 7 required binary docs; 874 files beyond the baseline app |
| Q2 | quality | usefulness score recorded, current, and reproducible (Mode 2 recompute) | PASS | tracn.update: usefulness 0.898 (123 of 137 backed), backed vs generated 0.953 |
| Q3 | quality | no generated-only claim is presented as a fact | PASS | 1 predictions checked, letter and prose scanned |
| Q4 | quality | links resolve inside the proposed doc set | PASS | 122 local links checked, 1 external links listed but not fetched (no network in the parity check) |
| Q5 | quality | traces recorded and every certificate indexed | PASS | 7 trace blocks, 83 certificates indexed |
| Q6 | quality | no scaffold stubs left (the concept's own content, not template text) | PASS | 917 proposed files scanned for SCAFFOLD-STUB and TODO-fill, TODO-justify, TODO-judgment |
| Q7 | quality | S0 Mode 2 circuits on the concept's own definition + ERD: no defect beyond the baseline app's (D-1..D-12) | PASS | 10/10 circuits PASS on the concept; 0 inherited, 0 new, 0 fixed vs no baseline app (new app: must fail none); D-items: D-6 present; D-12 clear (no ownerOnly list declared; C-PR3 covers origin=owner only) |
| M4-RO | read-only | baseline untouched by this run (tree hash before == after) | PASS | 324 entries, sha256:d069bab8c7be4409ddf89794d93a8f17aa6871255ec5edb823fb31317d571d34 |

## Promotion list: docs that would go to APPENDIX (73 files, new at the target only)

| APPENDIX path | kind | at target today | sha256 | bytes |
|---|---|---|---|---|
| `APPENDIX/update/docs/APP-MATRIX.md` | parity | absent | `sha256:9cb95e02f2398876e3789d89e1f813ec58092b2366dbc95bfea9e777278ac1a5` | 20055 |
| `APPENDIX/update/docs/BRIEFING.md` | parity | absent | `sha256:4805079736b8563ff20bf0e62bcddf786f4ab0458a643df02798cc3196842539` | 4222 |
| `APPENDIX/update/docs/DRIVE-INDEX.md` | extra | absent | `sha256:6eb9fdede3ffa1dd3c8af667ce8f0be606f2336e838e7dbb06f7243771c87233` | 2474 |
| `APPENDIX/update/docs/DRIVE-MASTER.md` | extra | absent | `sha256:777d0997b0338e9a013bd065bdfbd65aa70e12220f7bc4055d529b4974d86151` | 1004 |
| `APPENDIX/update/docs/IMPLEMENTATION.md` | extra | absent | `sha256:dfaff18e99a81dd17fbff5785d26f62a1cfe42cf1e6425f483749ab14e8ca968` | 20630 |
| `APPENDIX/update/docs/JUDGES.md` | extra | absent | `sha256:fdbe0e85749e4f352f21d2a02a4adbaf8a0a016c0889cb3c4a724c2600db435f` | 15692 |
| `APPENDIX/update/docs/LOOP.md` | parity | absent | `sha256:9800e8bbc279a793166d87691c0b485968421114757cf392633edf0391016412` | 7396 |
| `APPENDIX/update/docs/MASTER-APPENDIX.md` | extra | absent | `sha256:19608f3454559b71cd1ebffccd45ead2338155d269257a04ab8452fbeb564b44` | 12882 |
| `APPENDIX/update/docs/MASTER.md` | parity | absent | `sha256:ba84e0270ad5b75a6744426844e0235f7e5f2d2cd0ec6b01a41d4ab662d46347` | 10209 |
| `APPENDIX/update/docs/MODULES.md` | extra | absent | `sha256:7c77893e8fedf49904e52b21d0a03da50ca8d7d40b43a5d37650d228df215d89` | 4855 |
| `APPENDIX/update/docs/PACK.md` | parity | absent | `sha256:1836324db10c86d4ec912e7e954fce6c18d8cb763a755373c4f15ff6866dc250` | 4366 |
| `APPENDIX/update/docs/PASS-LOG.md` | parity | absent | `sha256:89d8915533d38b263976047177228c2871c03f7bee1d3bbfda4d5b1736104c04` | 11253 |
| `APPENDIX/update/docs/PIPE-FIT.md` | extra | absent | `sha256:642cd2c242cf0bf5a1e9fac95acd624ed8641d83839b09205282199aec9be9df` | 46566 |
| `APPENDIX/update/docs/PRD.md` | parity | absent | `sha256:fedbfb69a26dd2f156250a1ed75708e4b018f146c7f4cd18c93a56311581f72b` | 28502 |
| `APPENDIX/update/docs/QUALITY-REVIEW.md` | extra | absent | `sha256:7ed880f633caa35bec1fa3af935ca47b1a218870d10a8fc73fd57d49536468e0` | 46386 |
| `APPENDIX/update/docs/README.md` | parity | absent | `sha256:10b62744a771298c57f1d2c0d953308713eb5622f4dd632cbb960d1b6faef773` | 17253 |
| `APPENDIX/update/docs/SEARCH-MATRIX.md` | extra | absent | `sha256:da313109166bd1d6921c57966f622da764273a24babd4063e23e7a2c66401672` | 14429 |
| `APPENDIX/update/docs/SMOKE.md` | parity | absent | `sha256:cf192085af897d80b9c57cc37e7aecbd94f2ea761be41c88cc6bfd58e2ba6b89` | 7056 |
| `APPENDIX/update/docs/SYMBOLS.md` | extra | absent | `sha256:6ea0809191633c8859d2a11d424448ef936eaa3b438bc54c7b1b43cc5fd7c45f` | 3237 |
| `APPENDIX/update/docs/api requirement.txt` | parity | absent | `sha256:bb758b5c7997350c53cbb896c923bff5c71f1eb8ac25f91d981f9430b35e2fb4` | 1420 |
| `APPENDIX/update/docs/design/BEHAVIOR.md` | parity | absent | `sha256:ec4e6bbfa3a333b63f53c42640eb20b52ce91eb4b050bb6655c15a432660a6d2` | 9706 |
| `APPENDIX/update/docs/design/ERD.md` | parity | absent | `sha256:7c89e9c437c672e3b1d8b33e0b1b650569dbb4104bbe855c3cebc4c3f4644cac` | 8951 |
| `APPENDIX/update/docs/design/ToolDoc.tla.md` | parity | absent | `sha256:8ea0ef91c2f3ac858239b25fec7a64354ef9cfe157f9fb30a74cb1e96d0ffe9a` | 4146 |
| `APPENDIX/update/docs/design/UX-WIRE.md` | parity | absent | `sha256:f2559e9dacf4b2c3868434a7c8957e034d04eab9bf797031ce438f311a71e78e` | 4946 |
| `APPENDIX/update/docs/design/Visible-and-Dealum-to-TRACN.md` | extra | absent | `sha256:bb7d70f56599098840013814ba732091167cc21a92589f958e6ad19e2b1971bd` | 22873 |
| `APPENDIX/update/docs/design/frames/README.md` | parity | absent | `sha256:35e13a5c70c63f3814cbd9c5348c45513fe78bc00b192c9d494f0fe3d663965f` | 2686 |
| `APPENDIX/update/docs/design/state-machine.md` | parity | absent | `sha256:97af08dfc0ff41dfaa38ca3fd511214ab6af52b1c0ae6a95f45b612ccb489568` | 6224 |
| `APPENDIX/update/docs/openapi.yaml` | parity | absent | `sha256:6e74c3bb7495d130a4aba503ac952893491b37e8aac8dbf2a17c0d14aee337e2` | 23965 |
| `APPENDIX/update/docs/pcvc/MAPPING.json` | extra | absent | `sha256:31f87c7e501ae69817fd4fa5a7b5a04b00635b035f59a8da990f496adc85ec6c` | 139012 |
| `APPENDIX/update/docs/pcvc/PROVENANCE-REMAP.md` | extra | absent | `sha256:18c29b1e5429ee3040b1c4c457a3f97bc079857343c72e41a590aa69665dfb5c` | 5996 |
| `APPENDIX/update/docs/schemas/BINARY.md` | extra | absent | `sha256:7ec1f586e18cec548e37654cc77ee94fbbc965453020080f4f5f0a9620292f31` | 10561 |
| `APPENDIX/update/docs/schemas/PROBES-AND-PCVC.md` | extra | absent | `sha256:1edb14408d1bb78d064f13b37b1bc594aaf1dd7a8b70a54f106ab5284ce4ad29` | 9575 |
| `APPENDIX/update/docs/schemas/answers/check.schema.json` | extra | absent | `sha256:e8776b6105245435f6e824e7a298caa207c537219b6803ee88291fb76606de9c` | 979 |
| `APPENDIX/update/docs/schemas/answers/count.schema.json` | extra | absent | `sha256:15d1f6ab5abd940f0522eaadbea22429220be9bb4e1a647a6baace49d8cbfd1f` | 696 |
| `APPENDIX/update/docs/schemas/answers/date.schema.json` | extra | absent | `sha256:7c0848d2924b980dc679a87a16d1dc2ab384d2ed1bfa0c869252c4364a3afcdd` | 722 |
| `APPENDIX/update/docs/schemas/answers/enum.schema.json` | extra | absent | `sha256:59ef5f1dc39209fa33ba102dfd3ba3f52d079562306faf01113415cfb90edf7c` | 708 |
| `APPENDIX/update/docs/schemas/answers/list.schema.json` | extra | absent | `sha256:2ddfd3e0d1be12b468379938ca6f6cb9d3702ba4bf80f9db19cb6c4936719cca` | 731 |
| `APPENDIX/update/docs/schemas/answers/money.schema.json` | extra | absent | `sha256:24694bf45b6270007110b916a68382eff49ba19b4d4c1d47b9bd3a9cf8a53bf1` | 826 |
| `APPENDIX/update/docs/schemas/answers/months.schema.json` | extra | absent | `sha256:e7dc1210e1441fb1be0d5b7131cf9311750fcf3408e3854f03ff8c2c61b3e090` | 801 |
| `APPENDIX/update/docs/schemas/answers/percent.schema.json` | extra | absent | `sha256:211885dedcf3cfa9592d024f4d1f09b1e95be5e744754840168759afe40d5bb6` | 804 |
| `APPENDIX/update/docs/schemas/answers/period.schema.json` | extra | absent | `sha256:09b1038336aaac87708ffd4b59e64d6c40d96de107a9927a2a066a201e773127` | 731 |
| `APPENDIX/update/docs/schemas/answers/prose.schema.json` | extra | absent | `sha256:09fbc85bd27013b53452171b2107ee5711506504dc985b1e53179443c4f4e2aa` | 1089 |
| `APPENDIX/update/docs/schemas/answers/record.schema.json` | extra | absent | `sha256:5f551ddf8f9b0496162f7c9d97d0041067a344f1f1ed87142e9b66bf85a2b318` | 673 |
| `APPENDIX/update/docs/schemas/answers/text.schema.json` | extra | absent | `sha256:e84e44021661fd51f062014bbfa1ab6783786cb0cb2c9068efa13337b22ad7f8` | 695 |
| `APPENDIX/update/docs/schemas/ask.schema.json` | extra | absent | `sha256:dc84ca97220b5d41f04fc874b9b3385d868881f59bb70930ff60786bfb5213db` | 3110 |
| `APPENDIX/update/docs/schemas/bans.json` | extra | absent | `sha256:b5986c13f24ff750295584efba9864c5ddad475acb5b2333672d0b2af27dad3c` | 607 |
| `APPENDIX/update/docs/schemas/certificate.schema.json` | parity | absent | `sha256:29445eeeeeacf86710976065ab59335e70ee9af921da9329ae7ad755efcd31e1` | 11045 |
| `APPENDIX/update/docs/schemas/claim-certificate.schema.json` | extra | absent | `sha256:3fd844ce65d704f03f6ea92aff6a62b5b64bb2f142893176d535e54e431391ae` | 7123 |
| `APPENDIX/update/docs/schemas/entities.csv` | parity | absent | `sha256:4227a3b3e8eb5b9176e226cb107d2e222efd756ecfb3687607e07cf7e83b57e9` | 2628 |
| `APPENDIX/update/docs/schemas/envelope.schema.json` | extra | absent | `sha256:65c1a119591a2b4149fa5ce0da128e4ed3c0e1d61763d1611b0448a7fa89465c` | 5535 |
| `APPENDIX/update/docs/schemas/graph.schema.json` | parity | absent | `sha256:4609f10c65068ebfa499df8ebb378bf04990dd3c8647f0fc9b70366907078cf9` | 10777 |
| `APPENDIX/update/docs/schemas/guide-catalog.schema.json` | extra | absent | `sha256:84e3dc98381c669f17a307c35308ce838fe0befac4bbb6455d189a0bb19be55e` | 2908 |
| `APPENDIX/update/docs/schemas/guide.catalog.json` | parity | absent | `sha256:e0fdada455cdde057af916e7a56a11077e854fe448d918920ecef13ba8126745` | 25169 |
| `APPENDIX/update/docs/schemas/intake.schema.json` | extra | absent | `sha256:c2ba3edcdbe1afae40deece6cdc3a32d6443ed0cce387a14e7ce9934e05a9f1c` | 1830 |
| `APPENDIX/update/docs/schemas/investor-question.schema.json` | extra | absent | `sha256:99a5a9d91c301c06b6d8094dfdae8d4fedbfeb4a2d9c9336f8d83d53d403da8b` | 2020 |
| `APPENDIX/update/docs/schemas/kpi-catalog.schema.json` | extra | absent | `sha256:a85b754dcd9b99a7088b1c042628a22533525b59b688fae9695d37e15dec56f0` | 4156 |
| `APPENDIX/update/docs/schemas/kpi.catalog.json` | extra | absent | `sha256:2da4cc64300b627ba15687f5d346f13f7ceb6ce4748dcb0df63b567d3420cd61` | 10400 |
| `APPENDIX/update/docs/schemas/lp-rollup.schema.json` | extra | absent | `sha256:4c4d7dbbe4d0b21c7d62f5b1c5c318b6c772aba6a78869fc2777fbb969442411` | 4033 |
| `APPENDIX/update/docs/schemas/narrative-draft.schema.json` | extra | absent | `sha256:8759e85471117c60c584f97f839d2676c16ec4e116a6654a4ac7223984db9aef` | 2248 |
| `APPENDIX/update/docs/schemas/packet-schema.json` | parity | absent | `sha256:62f9e863b349939bd5f490e7077e66f0c73db0ffe821f64fdb3790cfd3f36b93` | 14267 |
| `APPENDIX/update/docs/schemas/prediction.schema.json` | extra | absent | `sha256:a867ab17167e06e801549f7c6e21cb4507e5409e202ee43bd29c8bff1a3ec18a` | 3218 |
| `APPENDIX/update/docs/schemas/probe-routing.json` | extra | absent | `sha256:5b6a67ae15c115dcdd830ba6569f9d3d5e033098673cce02dc9c79464d9578e8` | 35277 |
| `APPENDIX/update/docs/schemas/probes.catalog.json` | parity | absent | `sha256:ad1c4d5ee986b82afaa679a99419b5181d71abb5f92250553fdcfdb3abe76ec2` | 18234 |
| `APPENDIX/update/docs/schemas/question.schema.json` | extra | absent | `sha256:f3cadb594f0f4c3c81d133f1c226a97422bde109715cb497dfdbdcd2bb05fc3f` | 2236 |
| `APPENDIX/update/docs/schemas/questions.catalog.json` | extra | absent | `sha256:2a5e8127a333b7043db157b4605dfe595b62f56108f34369672da955e713ad6d` | 118163 |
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

Manifest of 1057 files (docs, inputs, crate, CONCEPT.json): `sha256:0833735217a8259cf5e76be8a94c4cfa1486c653406365252aae0640d4c7fcd6`. Full list in READINESS.json.

The parity check wrote only this report. It never writes to the baseline.
