# Mode 4 readiness — bin-concept-desk

**READY — every Mode 4 check passed. Ready to ask the user. Nothing was copied to APPENDIX; the user decides.**

Baseline (read-only): `/workspace/opgrok-work/APPENDIX`, app `desk`, tree `sha256:d069bab8c7be4409ddf89794d93a8f17aa6871255ec5edb823fb31317d571d34` (unchanged after the run: `true`).

| Check | Group | What | Result | Detail |
|---|---|---|---|---|
| P1 | parity | baseline app resolved (declared vs nearest) | PASS | declared `desk`; nearest by path overlap: correction 0.60, desk 0.60, dispute 0.60 |
| P2 | parity | every baseline doc/folder present at the same path | PASS | 49 of 49 baseline paths present (43 files, 6 folders in APPENDIX/desk/docs) |
| P3 | parity | baseline pin in CONCEPT.json matches the baseline on disk | PASS | APPENDIX/desk/docs tree sha256:6228f144176ba2a5d633a0a4589350a5546f93332622087dc140f69c333c815e |
| I1 | integrity | sha256 manifest of every doc, output, input and crate file | PASS | 80 files, manifest sha256:16bbdba40df21c4aaca8215a3e5114e97c4e33dd3d499cbcda2de823d70f2251 |
| I2 | integrity | every claim certificate and prediction verifies; certificates name the concept binary | PASS | 5 certificates, 1 predictions |
| I3 | integrity | every envelope in out/ verifies (content hash + seal rules) | PASS | 7 envelopes |
| I4 | integrity | concept pack verifies, tamper/ fails closed, root copies equal out/ | PASS | 4 members, 5 claim certificates, sha256:c5106014006ffcd87bcdb68003a5d9c251eb282fe851184236ce927ef1117f8e |
| I5 | integrity | schema docs validate: JSON/CSV parse, instances match schemas, grammar, probe routing | PASS | 28 probes routed; 38 JSON/CSV docs parsed, 43 instances validated |
| Q1 | quality | binary/schema docs beyond parity are present | PASS | 7 of 7 required binary docs; 27 files beyond the baseline app |
| Q2 | quality | usefulness score recorded, current, and reproducible (Mode 2 recompute) | PASS | tracn.desk: usefulness 0.545 (6 of 11 backed), backed vs generated 0.750 |
| Q3 | quality | no generated-only claim is presented as a fact | PASS | 1 predictions checked, letter and prose scanned |
| Q4 | quality | links resolve inside the proposed doc set | PASS | 44 local links checked, 0 external links listed but not fetched (no network in Mode 4) |
| Q5 | quality | traces recorded and every certificate indexed | PASS | 6 trace blocks, 5 certificates indexed |
| Q6 | quality | no scaffold stubs left (the concept's own content, not template text) | PASS | 70 proposed files scanned for SCAFFOLD-STUB |
| M4-RO | read-only | baseline untouched by this run (tree hash before == after) | PASS | 324 entries, sha256:d069bab8c7be4409ddf89794d93a8f17aa6871255ec5edb823fb31317d571d34 |

## Docs that would go to APPENDIX (70 files)

| APPENDIX path | kind | at target today | sha256 | bytes |
|---|---|---|---|---|
| `APPENDIX/desk/docs/APP-MATRIX.md` | parity | differs (would replace) | `sha256:2321bafae5924a752c07b25ce8ba5f05e0118c85e8dd2a4ab28feab297f971a7` | 4309 |
| `APPENDIX/desk/docs/BRIEFING.md` | parity | differs (would replace) | `sha256:7a395c1cf868edcf40c9ba79926b211091fad35c0b5677862acb49d107dcb3ef` | 1027 |
| `APPENDIX/desk/docs/CERTIFICATE.json` | parity | differs (would replace) | `sha256:9c991cc50df91061fba29e6bf1bd549b40745b0d63cef62bdabef79e81648a21` | 2198 |
| `APPENDIX/desk/docs/LOOP.md` | parity | differs (would replace) | `sha256:2eca68427925f33e6f880da20cf81f5b15c44a25a0c3dabf7cc325e80c6b9a07` | 1406 |
| `APPENDIX/desk/docs/MASTER.md` | parity | differs (would replace) | `sha256:5a3c38ec1f85e8b013ce471ced147bc173a8ae52b3d635f8600d881cbf6323af` | 1642 |
| `APPENDIX/desk/docs/PACK.md` | parity | differs (would replace) | `sha256:eee1bd6af07d8a073985175e2b336bcde1ed89a4c6f4d6c4272bb20a7f6ea23c` | 1046 |
| `APPENDIX/desk/docs/PASS-LOG.md` | parity | differs (would replace) | `sha256:0ee36d0ad7a61b68e089109c5571e4efec48847a9ba2e6329e35222cc5ae4e60` | 446 |
| `APPENDIX/desk/docs/PRD.md` | parity | differs (would replace) | `sha256:c9404e6ea90761c77828f7dd792ca74f5fc4aad9338b620189567f55ab886590` | 3200 |
| `APPENDIX/desk/docs/README.md` | parity | differs (would replace) | `sha256:c003b9c595e10aa6582d9d72e439b937cb99c757adf1dfbe0caf29b376d96a34` | 3729 |
| `APPENDIX/desk/docs/SMOKE.md` | parity | differs (would replace) | `sha256:fbbd8b536bcca6fdec30c35cdb7359c76dcd2b414d21a893f5ddffa87dd40ead` | 1478 |
| `APPENDIX/desk/docs/api requirement.txt` | parity | differs (would replace) | `sha256:c4ca7e2732e2243cc222d684478648e726207b6e0eb87bb1cb4107706e29bdf7` | 594 |
| `APPENDIX/desk/docs/design/BEHAVIOR.md` | parity | differs (would replace) | `sha256:5d5ac877316416d2949cf9ad07f123badc96e32ddcc9460d5b6ea41cfe644877` | 734 |
| `APPENDIX/desk/docs/design/ERD.md` | parity | differs (would replace) | `sha256:cc27cbf1cbcf101fce2e869bbd02706e42df57886adf06dd8e33e1882c82b422` | 1824 |
| `APPENDIX/desk/docs/design/ToolDoc.tla.md` | parity | differs (would replace) | `sha256:09a306d5aa6577f5bcd2fb28c4278466d681f287ab7e0b13f59a2be14cccb8d4` | 1139 |
| `APPENDIX/desk/docs/design/UX-WIRE.md` | parity | differs (would replace) | `sha256:58d52548f17a388ed84ee4282a354300282573ce61c803bc3627fa2d5ebb8d1e` | 1160 |
| `APPENDIX/desk/docs/design/frames/01-empty.jpg` | parity | differs (would replace) | `sha256:61ea7f7f38779c07228f4226d6abfd2bf85eafb44211887758c75590f7144d61` | 53138 |
| `APPENDIX/desk/docs/design/frames/02-filling.jpg` | parity | differs (would replace) | `sha256:a4906f25c3895d535c5b29fbdffc5ab6b18b5e9051413c5bfc7d1bdddaaa436f` | 69777 |
| `APPENDIX/desk/docs/design/frames/03-proposal.jpg` | parity | differs (would replace) | `sha256:42137b8b446e149aa91d0eb40289ac84e8312d0c2d11824886b994193e650415` | 78199 |
| `APPENDIX/desk/docs/design/frames/04-absence.jpg` | parity | differs (would replace) | `sha256:2afc988e5e77406b67939e51c899c62936affc3feac338070234d93c777a03d2` | 76717 |
| `APPENDIX/desk/docs/design/frames/05-ready.jpg` | parity | differs (would replace) | `sha256:b732dd374ee6bf8ca70c75ef7d2e2dd54586164a2a348e4fdfc847ad9e70fb13` | 115600 |
| `APPENDIX/desk/docs/design/frames/06-pack.jpg` | parity | differs (would replace) | `sha256:ad96d5543e570ba2008df8f23992ad052dd348ca1e0f51e2d4ac220dc384801f` | 125633 |
| `APPENDIX/desk/docs/design/frames/README.md` | parity | differs (would replace) | `sha256:3f0fae68ec1925186b2d23547f13ccc9386646bd8660bcc1952ae6197e34363d` | 1083 |
| `APPENDIX/desk/docs/design/state-machine.md` | parity | differs (would replace) | `sha256:1179f8179b875a42bc25002a37d2d48ec1a1e21cc1a77bc8ea05b27ba482ebe3` | 1077 |
| `APPENDIX/desk/docs/design/wireframe.html` | parity | differs (would replace) | `sha256:e5bd6a0e358e6ae8b2151587ffeca8284970fddf7fc352845e25f4ba5ccd409f` | 1290 |
| `APPENDIX/desk/docs/graph.json` | parity | differs (would replace) | `sha256:7b50c87e64add6e292342f497064be705b2b8b7433c7f1c9d822c176bc1fd850` | 8701 |
| `APPENDIX/desk/docs/letter.pdf` | parity | differs (would replace) | `sha256:cb0df7159a21890f3d3e374dd8894eaf67295258a0c5597d9e65ccce46fbbddd` | 2951 |
| `APPENDIX/desk/docs/openapi.yaml` | parity | differs (would replace) | `sha256:52328f70a1376a4f4b55ebb1d5ff090a138cf22e73f4836a06dac84f84fc1a03` | 3474 |
| `APPENDIX/desk/docs/out/CERTIFICATE.json` | parity | differs (would replace) | `sha256:9c991cc50df91061fba29e6bf1bd549b40745b0d63cef62bdabef79e81648a21` | 2198 |
| `APPENDIX/desk/docs/out/INDEX.json` | extra | absent | `sha256:c6442f70d9c03f6cb11652aef285039570765f17286da816a92ffcd9c74ad5f9` | 4934 |
| `APPENDIX/desk/docs/out/TRACE.txt` | extra | absent | `sha256:920a2717b45b735b5db86246b17f5e8d27eaf6dee399bc73cc73b776ccbd5a87` | 9123 |
| `APPENDIX/desk/docs/out/certificates/cert-1cff837f70e52b3a.json` | extra | absent | `sha256:0d59dac5931feb4172afd1d38848764f507fc3fe2cda96efa1d0241d4d5250f3` | 2366 |
| `APPENDIX/desk/docs/out/certificates/cert-7c02fd5e066c4ad1.json` | extra | absent | `sha256:443a01d69c74cdcccb0e22112950f6a62f9cefb4763e4feafbc1c852ef4369ad` | 2821 |
| `APPENDIX/desk/docs/out/certificates/cert-a25bc56bb2b8623e.json` | extra | absent | `sha256:b1d3d796a117fdea71143490aefca94b9c27088512c3788ce386275104c27785` | 3461 |
| `APPENDIX/desk/docs/out/certificates/cert-ad0bd3c81991edcd.json` | extra | absent | `sha256:bc9f6fa26b3585705aac4b900c9af1a0c948b8fa4bf6c3a6ee7c15e42ae0c542` | 2942 |
| `APPENDIX/desk/docs/out/certificates/cert-e5e42fce9718e5f0.json` | extra | absent | `sha256:d0980ac3578e2f2d9d0c5571e64ce8430c3ed51ef2d6935c0da79ddda744f7c5` | 2889 |
| `APPENDIX/desk/docs/out/envelopes/concept.desk.build-89d4e952f14c.json` | extra | absent | `sha256:ff2909fb4f437be4d5bac70f6985d95cfc8818fd1a279317ac8221c65a4c2542` | 3234 |
| `APPENDIX/desk/docs/out/envelopes/m1.intake.certify-590ab6ab0f62.json` | extra | absent | `sha256:fdb182e4b233d18d13c5adaeea9e3f6804becc4b4f97e948967bce4c900cbac2` | 7283 |
| `APPENDIX/desk/docs/out/envelopes/m2.graph.validate-b5819e0e0516.json` | extra | absent | `sha256:533c436ec8647528e85d46fcf1eb0dadf4c04cf840d6052d13b4c8583863a059` | 6894 |
| `APPENDIX/desk/docs/out/envelopes/m3.xai.predict-937ddb5f270c.json` | extra | absent | `sha256:9ba1bec649568f60707ba061b757d87dda2f442b1139f8735e64482cadbd634f` | 3980 |
| `APPENDIX/desk/docs/out/envelopes/m3.xai.predict-aecf17e08c5d.json` | extra | absent | `sha256:7baa6fe1c33e97ca499a465e3af6fe678e93dbf10e9f7f3677ab4b68c55a7673` | 4746 |
| `APPENDIX/desk/docs/out/graph-rag.json` | parity | differs (would replace) | `sha256:68ca90f4022663ab5b65ee0ebf2860b24096d9e65adab9aafeb303c2719cfb8b` | 4374 |
| `APPENDIX/desk/docs/out/graph.json` | parity | differs (would replace) | `sha256:7b50c87e64add6e292342f497064be705b2b8b7433c7f1c9d822c176bc1fd850` | 8701 |
| `APPENDIX/desk/docs/out/letter.pdf` | parity | differs (would replace) | `sha256:cb0df7159a21890f3d3e374dd8894eaf67295258a0c5597d9e65ccce46fbbddd` | 2951 |
| `APPENDIX/desk/docs/out/predictions/pred-b4d19b4d28a9beb1.json` | extra | absent | `sha256:f1d43090cebf351a49bd914f6490bc3d5fd858f0d09340c862868a1b95810634` | 1916 |
| `APPENDIX/desk/docs/out/preview/app.js` | extra | absent | `sha256:c2d629f671002380fe9f1545fa46ff1129eb7a55d63f8772429f55fce8bea474` | 3836 |
| `APPENDIX/desk/docs/out/preview/index.html` | extra | absent | `sha256:b114d0e46f2a536357d4e00c74e58f23db790aa3aae0faba311331e1c41c7d1c` | 568 |
| `APPENDIX/desk/docs/out/preview/style.css` | extra | absent | `sha256:5d7116963636a169043b4161a979a41ccb4eb8b10de517db428f79dffd43f9ec` | 1077 |
| `APPENDIX/desk/docs/out/runs/m2.graph.validate.erd.json` | extra | absent | `sha256:eea41dc6d398d56db10dc5086cf62b58fc873259172b3a55e16edcb4f17e3b17` | 6894 |
| `APPENDIX/desk/docs/out/runs/m3-dry-run-body.request.json` | extra | absent | `sha256:cab4b0a2e8abeaa270c60685a14594368db86bd05599040a2be182899871ede3` | 2975 |
| `APPENDIX/desk/docs/out/sources/desk-fixture-facts.v1.csv` | extra | absent | `sha256:7814d537caff7d8989e0448184acf1f466b96583035589bfec343c7c994e1274` | 629 |
| `APPENDIX/desk/docs/out/sources/owner-note.md` | parity | differs (would replace) | `sha256:9dbb65e62e23a5ebbfb52b446881b408c634beab93d39c54c81186749334b59e` | 548 |
| `APPENDIX/desk/docs/out/sources/source.json` | parity | differs (would replace) | `sha256:4fe050c7f43c8c39739ce3aef0009906b35d8e481fdacf11241dfa83d8f10ded` | 1331 |
| `APPENDIX/desk/docs/out/tamper/graph.json` | parity | differs (would replace) | `sha256:3fd7fea130431a720da8c4c5fb0a562c4959ea42cfd4ece31ea27ab6f7315edd` | 8700 |
| `APPENDIX/desk/docs/out/usefulness/tracn.desk.json` | extra | absent | `sha256:c121782bb8b0725264d07a38d28af10fe4de9cdc67f6845d1748105454232252` | 12625 |
| `APPENDIX/desk/docs/schemas/BINARY.md` | extra | absent | `sha256:227201b8d00d9650a7deff37732dbf7f2de082ce8fc3dddfbb0dedf1c1239668` | 7659 |
| `APPENDIX/desk/docs/schemas/certificate.schema.json` | parity | differs (would replace) | `sha256:14f24db030ffbc86cccd2f3cd89b18c26d4b6f6ba488a17d9020d23375580c61` | 4234 |
| `APPENDIX/desk/docs/schemas/claim-certificate.schema.json` | extra | absent | `sha256:e72cbae1730b5d776742c4b149c72a7dbd9d89fe39150f4036cb55df7588c62f` | 7002 |
| `APPENDIX/desk/docs/schemas/entities.csv` | parity | identical | `sha256:6a8f7c2fba8fc085222bd9b7f20740bc3dd8aed408005270bc00bb77a28d0d78` | 1202 |
| `APPENDIX/desk/docs/schemas/envelope.schema.json` | extra | absent | `sha256:65c1a119591a2b4149fa5ce0da128e4ed3c0e1d61763d1611b0448a7fa89465c` | 5535 |
| `APPENDIX/desk/docs/schemas/graph.schema.json` | parity | identical | `sha256:c6e3c2975158947b4d5845d171517b0e0637430b8d1db792e4191a1129517c8c` | 9207 |
| `APPENDIX/desk/docs/schemas/guide.catalog.json` | parity | identical | `sha256:9316bbfafe386eae1a07bd5bb455b4fc08d23f71eba49d709877b2e7aeaf38e9` | 9225 |
| `APPENDIX/desk/docs/schemas/intake.schema.json` | extra | absent | `sha256:ab00b3fde7ffeb47b0a2a17a720569a34170398b4a380ad5f0c030fee9afea3a` | 1701 |
| `APPENDIX/desk/docs/schemas/packet-schema.json` | parity | identical | `sha256:073954e8d6bafacfd86f921737ec02e888ad13b9302d5a84d7fc01a75cecbfa6` | 9427 |
| `APPENDIX/desk/docs/schemas/prediction.schema.json` | extra | absent | `sha256:a867ab17167e06e801549f7c6e21cb4507e5409e202ee43bd29c8bff1a3ec18a` | 3218 |
| `APPENDIX/desk/docs/schemas/probe-routing.json` | extra | absent | `sha256:998dd2a9ca7ef04ecb89f3c29dd91283a0d6b8d7628a5f620ca004add17a3374` | 22195 |
| `APPENDIX/desk/docs/schemas/probes.catalog.json` | parity | identical | `sha256:d708685b67b11c1719178d70c98643cf53ece07678c027c1afab70d50e074d52` | 11666 |
| `APPENDIX/desk/docs/schemas/question.schema.json` | extra | absent | `sha256:f3cadb594f0f4c3c81d133f1c226a97422bde109715cb497dfdbdcd2bb05fc3f` | 2236 |
| `APPENDIX/desk/docs/schemas/relations.catalog.csv` | parity | identical | `sha256:3c92f0a2a7b921c509df636a3fe181dce35bedf3f2dce82c71310b2becc6dfd7` | 1355 |
| `APPENDIX/desk/docs/schemas/roles.catalog.csv` | parity | identical | `sha256:9eaa1751c8ef953b3b4c9ab055a9deebfd18224491a0d17ce1e977ba6b2a5cb1` | 582 |
| `APPENDIX/desk/docs/schemas/slots.catalog.csv` | parity | identical | `sha256:c856d5edd96c4b4a4668bbe19290d2aa3dcbac8e04051acc62dbfe870ff3d098` | 3771 |

Manifest of 80 files (docs, inputs, crate, CONCEPT.json): `sha256:16bbdba40df21c4aaca8215a3e5114e97c4e33dd3d499cbcda2de823d70f2251`. Full list in READINESS.json.

Mode 4 wrote only this report. It never writes to the baseline.
