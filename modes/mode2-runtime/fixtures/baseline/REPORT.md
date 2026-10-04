| app | grammar.conform | graph.collapse | ban.scan | cutoff.gate | lineup.project | letter.subset | pack.verify | numerals.scan | quote.in_bytes | probe.route |
|---|---|---|---|---|---|---|---|---|---|---|
| correction | FAIL GR3,GR4,GR5 | PASS | PASS | PASS | FAIL LP5 | PASS | PASS | PASS | PASS | PASS |
| desk | FAIL GR3,GR4,GR5 | PASS | PASS | PASS | PASS | PASS | PASS | FAIL NU2 | PASS | PASS |
| dispute | FAIL GR3,GR4,GR5 | PASS | PASS | PASS | PASS | PASS | PASS | PASS | PASS | PASS |
| preprint | FAIL GR4,GR5 | PASS | FAIL BN5 | PASS | PASS | PASS | PASS | PASS | PASS | PASS |
| prior | FAIL GR4,GR5 | PASS | PASS | PASS | PASS | PASS | PASS | PASS | PASS | PASS |
| vdr | FAIL GR3 | PASS | PASS | PASS | PASS | PASS | FAIL PV2 | PASS | PASS | PASS |

### Findings by app

#### correction

- `m2.grammar.conform` (23):
  - C-GR1.D2 (info) n.gap: kind `gap` is declared only in graph.schema.json nodeProperties
  - C-GR3 e.sourced: SOURCED_FROM from `evidence`, ends allow from {"claim"}
  - C-GR4 n.public_entity.p.origin: not a declared `public_entity` property
  - C-GR4 n.public_entity.p.sourceId: not a declared `public_entity` property
  - C-GR4 n.public_entity.p.url: not a declared `public_entity` property
  - C-GR4 n.evidence.p.origin: not a declared `evidence` property
  - C-GR4 n.evidence.p.sourceId: not a declared `evidence` property
  - C-GR4 n.evidence.p.url: not a declared `evidence` property
  - C-GR5 n.public_entity: kind carried by `kind`, record declares `k`
  - C-GR5 n.public_entity: record key `collapse` is not in record.node
  - C-GR5 n.public_entity: record key `name` is not in record.node
  - C-GR5 n.claim: kind carried by `kind`, record declares `k`
  - … 11 more (see the envelope)
- `m2.graph.collapse` (1):
  - C-CO.KEY (info) n.claim: key `claim claimRole correction-claim~claim wordingNorm correction-claim` vs collapse ["claimRole"] = `claim claimRole correction-claim`
- `m2.lineup.project` (2):
  - C-LP5 e.contradicts: endpoint n.claim is omitted
  - C-LP.D6 (info) support e.sourced is an edge id
- `m2.letter.subset` (1):
  - C-LS0 (info) no line list: nothing to compare (the baseline ships letters only as PDF)
- `m2.pack.verify` (2):
  - C-PV.LEGACY (info) CERTIFICATE.json: C-PV2: graph.json: recorded sha256:ee07fc3701b29811679311354979f253aa697d77a7d942e72319e57f0c30a215, bytes hash sha256:16ac97f4f56cb8514c77bc813c2d036ff10a941443d20c6a0da300cc2615af62
  - C-PV.LEGACY (info) CERTIFICATE.json: C-PV2: sources/source.json: member missing
- `m2.quote.in_bytes` (1):
  - C-QB.PACK (info) 82f810938b1b90b94f91d7cf (owner-note.md): preview is not the file bytes (140 vs 136 bytes recorded)
- `m2.probe.route` (13):
  - C-PR.D7 (info) p.23.open_item: property `openItem`
  - C-PR.D8 (info) slot.01_public_target.pcvc_fetch_of_public_node (required) has no probe
  - C-PR.D8 (info) slot.01_public_target.public_statement_being_challenged (required) has no probe
  - C-PR.D8 (info) slot.01_public_target.subsection_field_name_on_public_node has no probe
  - C-PR.D8 (info) slot.01_public_target.version_of_public_node (required) has no probe
  - C-PR.D8 (info) slot.02_private_claim.conflict_inside_private_exhibits has no probe
  - C-PR.D8 (info) slot.02_private_claim.contradicts_edge (required) has no probe
  - C-PR.D8 (info) slot.02_private_claim.what_the_public_node_got_right has no probe
  - C-PR.D8 (info) slot.03_exhibit.exhibit_date_vs_public_date (required) has no probe
  - C-PR.D8 (info) slot.03_exhibit.second_exhibit has no probe
  - C-PR.D8 (info) slot.03_exhibit.subsection_exhibit_page has no probe
  - C-PR.D8 (info) slot.04_ban.if_public_node_missing (required) has no probe
  - … 1 more (see the envelope)

#### desk

- `m2.grammar.conform` (31):
  - C-GR1.D2 (info) n.gap: kind `gap` is declared only in graph.schema.json nodeProperties
  - C-GR3 e.states: STATES from `company`, ends allow from {"claim", "measure"}
  - C-GR3 e.sourced: SOURCED_FROM from `evidence`, ends allow from {"measure"}
  - C-GR4 n.evidence.p.origin: not a declared `evidence` property
  - C-GR4 n.evidence.p.page: not a declared `evidence` property
  - C-GR4 n.evidence.p.sourceId: not a declared `evidence` property
  - C-GR4 n.evidence.p.url: not a declared `evidence` property
  - C-GR5 n.company: kind carried by `kind`, record declares `k`
  - C-GR5 n.company: record key `collapse` is not in record.node
  - C-GR5 n.company: record key `name` is not in record.node
  - C-GR5 n.claim: kind carried by `kind`, record declares `k`
  - C-GR5 n.claim: record key `collapse` is not in record.node
  - … 19 more (see the envelope)
- `m2.graph.collapse` (1):
  - C-CO.KEY (info) n.evidence: key `filingUri:desk-evidence` vs collapse ["filingUri", "sha256"] = `filingUri:desk-evidence~afc8ad872494ea277c1945496b307b9669de78ee7d8a88ae2bf030844e5a4dbf`
- `m2.lineup.project` (1):
  - C-LP.D6 (info) support e.sourced is an edge id
- `m2.letter.subset` (1):
  - C-LS0 (info) no line list: nothing to compare (the baseline ships letters only as PDF)
- `m2.pack.verify` (3):
  - C-PV.ID (info) CERTIFICATE.json names `Correction`, not `desk`
  - C-PV.LEGACY (info) CERTIFICATE.json: C-PV2: graph.json: recorded sha256:ee07fc3701b29811679311354979f253aa697d77a7d942e72319e57f0c30a215, bytes hash sha256:937774d8783cece5fd8a23f1252d41bddb14270490f76f759c73c805f2ce6c20
  - C-PV.LEGACY (info) CERTIFICATE.json: C-PV2: sources/source.json: member missing
- `m2.numerals.scan` (1):
  - C-NU2 n.claim.p.numberRefs: claim numberRefs 1 is not a node
- `m2.quote.in_bytes` (1):
  - C-QB.PACK (info) 8cb5eea6cef4a45827aadb65 (owner-note.md): preview is not the file bytes (134 vs 130 bytes recorded)
- `m2.probe.route` (5):
  - C-PR.D7 (info) p.16.price_target: property `price_target`
  - C-PR.D7 (info) p.28.open_item: property `openItem`
  - C-PR.D8 (info) slot.04_view.contradiction_with_filing has no probe
  - C-PR.D8 (info) slot.04_view.recommendation (required) has no probe
  - C-PR.D8 (info) slot.05_absence.subsection_what_would_falsify has no probe

#### dispute

- `m2.grammar.conform` (25):
  - C-GR3 e.contradicts: CONTRADICTS from `source`, ends allow from {"claim"}
  - C-GR3 e.sourced: SOURCED_FROM from `evidence`, ends allow from {"measure"}
  - C-GR4 n.source.p.origin: not a declared `source` property
  - C-GR4 n.source.p.page: not a declared `source` property
  - C-GR4 n.source.p.sourceId: not a declared `source` property
  - C-GR4 n.source.p.url: not a declared `source` property
  - C-GR4 n.evidence.p.origin: not a declared `evidence` property
  - C-GR4 n.evidence.p.page: not a declared `evidence` property
  - C-GR4 n.evidence.p.sourceId: not a declared `evidence` property
  - C-GR4 n.evidence.p.url: not a declared `evidence` property
  - C-GR5 n.claim: kind carried by `kind`, record declares `k`
  - C-GR5 n.claim: record key `collapse` is not in record.node
  - … 13 more (see the envelope)
- `m2.graph.collapse` (1):
  - C-CO.KEY (info) n.evidence: key `e4fcb47878cbf6ba0cb0284dc5818a8ab9f5ad1a4f676d0e51d07a8f0cb25a83` vs collapse ["sha256", "absenceCode"] = `e4fcb47878cbf6ba0cb0284dc5818a8ab9f5ad1a4f676d0e51d07a8f0cb25a83~not_seen`
- `m2.lineup.project` (1):
  - C-LP.D6 (info) support e.sourced is an edge id
- `m2.letter.subset` (1):
  - C-LS0 (info) no line list: nothing to compare (the baseline ships letters only as PDF)
- `m2.pack.verify` (2):
  - C-PV.LEGACY (info) CERTIFICATE.json: C-PV2: graph.json: recorded sha256:dff041a0c8d61ba70674cf9aa4cb2f401b12c4e00d56ab5449e51b6b0f5bf3fe, bytes hash sha256:6888ef549207827bcc6ce9f0336d882e5bb7b8e6eadcd775d5117d07ef5665b7
  - C-PV.LEGACY (info) CERTIFICATE.json: C-PV2: sources/source.json: member missing
- `m2.quote.in_bytes` (1):
  - C-QB.PACK (info) de12beffd474bc7c099b1982 (owner-note.md): preview is not the file bytes (137 vs 133 bytes recorded)
- `m2.probe.route` (17):
  - C-PR.D7 (info) p.24.outlier_treatment: property `outlierTreatment`
  - C-PR.D7 (info) p.25.revision_history: property `revisionHistory`
  - C-PR.D7 (info) p.33.recipients: property `recipientScope`
  - C-PR.D7 (info) p.34.open_item: property `openItem`
  - C-PR.D8 (info) slot.01_claim.scope_of_the_number (required) has no probe
  - C-PR.D8 (info) slot.01_claim.why_they_can_both_be_true has no probe
  - C-PR.D8 (info) slot.01_claim.why_they_cannot has no probe
  - C-PR.D8 (info) slot.02_source_a.source_a_value (required) has no probe
  - C-PR.D8 (info) slot.02_source_a.subsection_who_published_a has no probe
  - C-PR.D8 (info) slot.03_source_b.source_b_identity (required) has no probe
  - C-PR.D8 (info) slot.03_source_b.source_b_value (required) has no probe
  - C-PR.D8 (info) slot.03_source_b.subsection_b_methodology has no probe
  - … 5 more (see the envelope)

#### preprint

- `m2.grammar.conform` (34):
  - C-GR4 n.evidence.p.origin: not a declared `evidence` property
  - C-GR4 n.evidence.p.page: not a declared `evidence` property
  - C-GR4 n.evidence.p.sourceId: not a declared `evidence` property
  - C-GR4 n.evidence.p.url: not a declared `evidence` property
  - C-GR5 n.paper: kind carried by `kind`, record declares `k`
  - C-GR5 n.paper: record key `collapse` is not in record.node
  - C-GR5 n.paper: record key `name` is not in record.node
  - C-GR5 n.person: kind carried by `kind`, record declares `k`
  - C-GR5 n.person: record key `collapse` is not in record.node
  - C-GR5 n.person: record key `name` is not in record.node
  - C-GR5 n.claim: kind carried by `kind`, record declares `k`
  - C-GR5 n.claim: record key `collapse` is not in record.node
  - … 22 more (see the envelope)
- `m2.graph.collapse` (2):
  - C-CO.KEY (info) n.paper: key `doi:preprint-paper` vs collapse ["thisManuscript", "doi", "retrievedUri", "title"] = `true~doi:preprint-paper~retrievedUri:preprint-paper~preprint-paper paper`
  - C-CO.KEY (info) n.citation: key `doi:preprint-citation` vs collapse ["doi", "retrievedUri"] = `doi:preprint-citation~retrievedUri:preprint-citation`
- `m2.ban.scan` (2):
  - C-BN5 n.citation: origin `observed` not in originAllowed {"owner_file", "retrieved"}
  - C-BN5 n.evidence: origin `tracn` not in originAllowed {"owner_file", "retrieved"}
- `m2.lineup.project` (1):
  - C-LP.D6 (info) support e.sourced is an edge id
- `m2.letter.subset` (1):
  - C-LS0 (info) no line list: nothing to compare (the baseline ships letters only as PDF)
- `m2.pack.verify` (2):
  - C-PV.LEGACY (info) CERTIFICATE.json: C-PV2: graph.json: recorded sha256:ca0ce1607ee2efcaa703bb2d942bca9a4b34e2fa3f018eaf4d6807f4b018c678, bytes hash sha256:ea01009216ee7d8e6087ce77a038e7ee970209620aba5b324a867becc4e7a94d
  - C-PV.LEGACY (info) CERTIFICATE.json: C-PV2: sources/source.json: member missing
- `m2.quote.in_bytes` (1):
  - C-QB.PACK (info) eaf3daf63535e6a2888b2c92 (owner-note.md): preview is not the file bytes (138 vs 134 bytes recorded)
- `m2.probe.route` (16):
  - C-PR.D7 (info) p.44.open_reviewer_question: property `openItem`
  - C-PR.D7 (info) p.46.recipients: property `recipientScope`
  - C-PR.D8 (info) slot.01_claim.subsection_claim_not_supported_by_file has no probe
  - C-PR.D8 (info) slot.02_method.method_used (required) has no probe
  - C-PR.D8 (info) slot.02_method.subsection_setup has no probe
  - C-PR.D8 (info) slot.03_result.subsection_error_bar_source has no probe
  - C-PR.D8 (info) slot.03_result.subsection_figure_caption_lock has no probe
  - C-PR.D8 (info) slot.04_citation.related_work_item (required) has no probe
  - C-PR.D8 (info) slot.04_citation.related_work_not_found has no probe
  - C-PR.D8 (info) slot.05_limitation.limitation_the_author_will_state (required) has no probe
  - C-PR.D8 (info) slot.05_limitation.reproduction_gap (required) has no probe
  - C-PR.D8 (info) slot.06_availability.code_availability has no probe
  - … 4 more (see the envelope)

#### prior

- `m2.grammar.conform` (33):
  - C-GR1.D2 (info) n.gap: kind `gap` is declared only in graph.schema.json nodeProperties
  - C-GR1.D2 (info) n.process: kind `process` is declared only in graph.schema.json nodeProperties
  - C-GR4 n.evidence.p.origin: not a declared `evidence` property
  - C-GR4 n.evidence.p.page: not a declared `evidence` property
  - C-GR4 n.evidence.p.sourceId: not a declared `evidence` property
  - C-GR4 n.evidence.p.url: not a declared `evidence` property
  - C-GR5 n.claim: kind carried by `kind`, record declares `k`
  - C-GR5 n.claim: record key `collapse` is not in record.node
  - C-GR5 n.claim: record key `name` is not in record.node
  - C-GR5 n.element: kind carried by `kind`, record declares `k`
  - C-GR5 n.element: record key `collapse` is not in record.node
  - C-GR5 n.element: record key `name` is not in record.node
  - … 21 more (see the envelope)
- `m2.graph.collapse` (2):
  - C-CO.KEY (info) n.element: key `1~element text prior-element` vs collapse ["index"] = `1`
  - C-CO.KEY (info) n.evidence: key `d94fce68aa13a0f5fb916f3795721246b0d1b7a8777c321511d810bacac1a634` vs collapse ["passageHash", "query"] = `d94fce68aa13a0f5fb916f3795721246b0d1b7a8777c321511d810bacac1a634~evidence prior-evidence`
- `m2.lineup.project` (1):
  - C-LP.D6 (info) support e.sourced is an edge id
- `m2.letter.subset` (1):
  - C-LS0 (info) no line list: nothing to compare (the baseline ships letters only as PDF)
- `m2.pack.verify` (2):
  - C-PV.LEGACY (info) CERTIFICATE.json: C-PV2: graph.json: recorded sha256:03beb2f64fb99c7542920699b239152c25de7727ebcc5a696e929c617dc8e681, bytes hash sha256:0574129f80cb9e67a88ee8786f5a054eb002b93382b5a79f396d18edf2847c0c
  - C-PV.LEGACY (info) CERTIFICATE.json: C-PV2: sources/source.json: member missing
- `m2.quote.in_bytes` (1):
  - C-QB.PACK (info) da6d9be1cb5c0ded0d9d5692 (owner-note.md): preview is not the file bytes (135 vs 131 bytes recorded)
- `m2.probe.route` (12):
  - C-PR.D7 (info) p.28.reads_on: property `READS_ON`
  - C-PR.D7 (info) p.29.does_not_read: property `DOES_NOT_READ`
  - C-PR.D7 (info) p.33.examiner_analogy_the_owner_rejects: property `rejectedAnalogy`
  - C-PR.D7 (info) p.38.open_art: property `openItem`
  - C-PR.D8 (info) slot.03_search.subsection_classification_searched has no probe
  - C-PR.D8 (info) slot.04_art.art_candidate has no probe
  - C-PR.D8 (info) slot.04_art.art_does_not_read has no probe
  - C-PR.D8 (info) slot.04_art.art_not_found (required) has no probe
  - C-PR.D8 (info) slot.04_art.art_reads_on_element has no probe
  - C-PR.D8 (info) slot.04_art.date_of_art_vs_claim (required) has no probe
  - C-PR.D8 (info) slot.04_art.paper_id has no probe
  - C-PR.D8 (info) slot.04_art.subsection_passage_page has no probe

#### vdr

- `m2.grammar.conform` (2):
  - C-GR3 n-bc2cd52d-FOUNDED->n-f0c5ae56: FOUNDED from `company`, ends allow from {"person"} (runs backwards)
  - C-GR3 n-bc2cd52d-FOUNDED->n-f0c5ae56: FOUNDED to `person`, ends allow to {"company"}
- `m2.lineup.project` (1):
  - C-LP1 (info) graph has no lineup object
- `m2.letter.subset` (1):
  - C-LS0 (info) no line list: nothing to compare (the baseline ships letters only as PDF)
- `m2.pack.verify` (1):
  - C-PV2 10-vdr-tab/evidence/packs/vdr-pack-20260928T214301Z/CERTIFICATE.json: sources/pack: member missing (not on disk, not in pack.zip)

Baseline tree sha256 before = after = `sha256:d069bab8c7be4409ddf89794d93a8f17aa6871255ec5edb823fb31317d571d34` (read-only).
