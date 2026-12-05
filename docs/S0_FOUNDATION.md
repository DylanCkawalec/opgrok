# S0 — the shared Mode 2 foundation (generic, app-agnostic)

S0 is a **toolkit for designing new apps** (a 7th app and beyond) on the shared profile.
Every circuit is a pure function of an **app definition** plus local inputs. No circuit names a
room, and none reads the network or calls an AI:

| part of the definition | where it lives (canonical profile) | vdr profile |
|---|---|---|
| ERD kinds, collapse keys, properties | `docs/schemas/entities.csv`, `graph.schema.json` (`nodeProperties`, `record`) | `docs/10-vdr-tab/contracts/packet-schema.json` + `graph.schema.json` |
| grammar (verbs, ends) | `docs/schemas/relations.catalog.csv` | same file, explicit `from_kind`/`to_kind` |
| bans | `forbiddenRelations`/`forbiddenKinds`/`originRejected`, catalog rows `forbidden`, optional `docs/schemas/bans.json` | same |
| probes, slots, guide | `probes.catalog.json`, `slots.catalog.csv`, `guide.catalog.json` | packet probes |
| API list | `docs/api requirement.txt` ("Required" section; `None.` = no API) | — |
| cutoff | graph `cutoff` / `evidenceCutOff` | same |

`AppDef::load(docs, app)` (`modes/mode2-runtime/src/s0/appdef.rs`) reads all of it. `digest()` is the
definition's identity hash, and every Mode 1 certificate that runs an S0 rule names it as its source.

The six APPENDIX apps are already built. S0 reads them only as **read-only conformance fixtures**
that show the circuits work on real definitions (see [Fixture results](#fixture-results)). It
does not port them. `bin-concept-desk` is the one worked example.

## Designing a new app

```
opgrok-mode-gate concept new <APP> --baseline <APPENDIX> [--into <dir>]
```

When `<APP>` is not one of the baseline apps, the scaffold:

1. mirrors the canonical docs layout (structure only, from the read-only baseline);
2. writes the **generic starter definition** (`s0::starter`: kinds subject/claim/measure/evidence/
   process/gap; STATES, SOURCED_FROM, GATES; forbidden WRITE_PUBLIC; four slots and probes; guide;
   `bans.json`; `api requirement.txt`). These files replace header-only stubs and are all
   marked `SCAFFOLD-STUB`;
3. writes the starter inputs (`inputs/erd.graph.json`, `inputs/letter.lines.json`,
   `inputs/sources/`), and copies nothing from another app;
4. **runs all ten S0 circuits** against it and writes `docs/out/mode2/<circuit>.json` + `SUITE.json`
   (the starter gives 10/10 PASS).

Edit the definition and ERD, then rerun:

```
opgrok-m2 suite --docs docs --app <APP> --graph inputs/erd.graph.json \
  --letter inputs/letter.lines.json --sources inputs/sources [--out-dir docs/out/mode2]
```

The suite exits 0 when every circuit passes and 2 otherwise. Mode 1 can certify any rule as a
claim (`rule_holds`, `grammar_conforms`, `pack_verifies`; see below). Parity check Q7 reruns the suite
before readiness.

## The circuits

Each circuit seals a standard envelope: closed schemas, `rules` + `findings` in the output,
constraints `runtime_checked`, and PASS only if every enforced rule holds. Rules marked
*(info)* are reported but never fail a run.

### m2.grammar.conform
Checks the graph against the definition's grammar.
- C-GR1: every node kind is declared. *(info C-GR1.D2: declared only in nodeProperties, D-2.)*
- C-GR2: every edge verb is declared.
- C-GR3: edge direction obeys `ends` (D-5).
- C-GR4: property names are declared.
- C-GR5: record keys follow `graph.schema.json.record` (D-1).
- C-GR6: fam/trust/share values are in the declared vocabularies.

### m2.graph.collapse
Checks node identity.
- C-CO1: every node carries its collapse fields.
- C-CO2: no two nodes share a key.
- C-CO3: keys are namespaced by app.
- *(info C-CO.KEY: a recorded `key` equals the joined values.)*

### m2.ban.scan
Checks for banned content.
- C-BN1: no banned verb.
- C-BN2: no banned kind.
- C-BN3: no banned property.
- C-BN4: no banned origin.
- C-BN5: origins are in `originAllowed`.
- C-BN6: no banned token in letter lines.

### m2.cutoff.gate
Checks the evidence cutoff.
- C-CU1: an ISO-8601 cutoff exists.
- C-CU2: nothing locked is dated after it.
- C-CU3: no locked node cites a source observed after it.

### m2.lineup.project
Checks the lineup. C-LP1–LP7: ids resolve; no Draft; spine ids are edges; omit is disjoint;
spine endpoints resolve and are not omitted (D-4); printed nodes are shared/pointer; hash
pointers name evidence. *(info C-LP.D6: support holds edge ids.)* `printed()` is the projection
that the letter checks use.

### m2.letter.subset
Checks letter lines against the lineup.
- C-LS1: underlined names are nodes.
- C-LS2: stated relations are edges.
- C-LS3: every referenced id is printed.
- *(info C-LS0: no line list supplied.)*

### m2.pack.verify
Checks a sealed pack.
- C-PV1: the self hash reproduces under a known canonical form (Python `json.dumps`, compact or default).
- C-PV2: every member is present and hash-equal.
- C-PV3: record hashes match.
- C-PV4: the tamper copy fails closed.
- C-PV5: the zip directory agrees with the members.
- C-PV6: no generated Saved writes.
- *(info: C-PV.NONE no pack yet; C-PV.ID certificate names another app; C-PV.LEGACY v1 drift.)*

### m2.numerals.scan
Checks numerals.
- C-NU1: numerals in node text bind to a locked value.
- C-NU2: number refs resolve (D-3).
- C-NU3: numerals in letter lines bind to a locked value the line names.

### m2.quote.in_bytes
Checks quotes.
- C-QB1: cited bytes are local and match their pin.
- C-QB2: the quote occurs verbatim.
- C-QB3: `quoteHash = sha256(quote)`.
- *(info C-QB.PACK: source-pack previews reproduce.)*

### m2.probe.route
Applies the plan 01 §1.8 ladder (R0 memory, R1 derived, R2 public source, R3 owner lock, R4 Draft).
- C-PR1: each probe is routed once.
- C-PR2: its slot exists.
- C-PR3: owner and owner-only probes never reach R2/R4 (D-12).
- C-PR4: R4 only for draft slots with a helper and no R2.
- C-PR5: every route can reach Saved.
- *(info C-PR.D7 and C-PR.D8.)*

All constraint ids, with their tests, are in `proofs/CONSTRAINTS.json`.

## Mode 1 claim kinds backed by S0

| kind | certifies when | provenance |
|---|---|---|
| `rule_holds` | the named S0 circuit gives `expect` (PASS, or FAIL with exactly the listed failing constraints) on local files | core |
| `grammar_conforms` | the intake ERD passes `m2.grammar.conform` (all C-GR, or the `require` list) | core |
| `pack_verifies` | `m2.pack.verify` passes on the named certificate (tamper copy must fail) | core |
| `feed_record_equals` | type only: always **inconclusive** until `m1.feed.http` (S1) exists; no fetch is made | source |

An unreadable definition, graph or pack makes the claim inconclusive, never certified.

## APPENDIX parity check additions

- **Layout profile**: canonical or vdr, detected from the baseline app's path set. It picks the catalog folder.
- **Q7**: the S0 suite runs on the concept's own definition + ERD and is compared with the
  baseline app's read-only fixture run. Inherited defects are reported, and any *new* failing
  constraint fails readiness (a new app must fail none). The D-1..D-12 statuses are listed;
  D-9/D-10/D-11 are document drift that no circuit reads.
- **Sealed files** are never promoted: `graph.json`, `letter.pdf`, `CERTIFICATE.json`,
  `out/**`, `design/frames/*.jpg`, `design/wireframe.html` (vdr: `10-vdr-tab/design/frames/*.jpg`,
  `10-vdr-tab/design/wireframe.html`, and by assumption `10-vdr-tab/evidence/packs/**`). The
  sources are five-rooms-execution-plan.md:101, :141 and :912.
- **Promotion list** = files absent at the target only. Identical files are a no-op, and
  differing non-sealed files are "kept from baseline (concept variant not promoted)".

## Fixture results

The six APPENDIX apps are read-only conformance fixtures. The tree hash is the same before and after every run.

| app | circuits failing (all others PASS) |
|---|---|
| correction | grammar GR3, GR4, GR5; lineup LP5 (spine `e.contradicts` endpoint `n.claim` omitted) |
| desk | grammar GR3, GR4, GR5; numerals NU2 (placeholder `numberRefs`) |
| dispute | grammar GR3, GR4, GR5 |
| preprint | grammar GR4, GR5; ban BN5 (origins `observed`/`tracn` not in `originAllowed`) |
| prior | grammar GR4, GR5 |
| vdr | grammar GR3 (FOUNDED company→person runs backwards); pack PV2 (`sources/pack` missing, D16) |

The informational findings agree with the plan's independent counts: D-7 matches exactly,
and the D-8 probe-less slots are 12/3/13/14/8. They also confirm D-1, D-2, D-5 and D-6. Two
more: the v1 root certificates drift in all five rooms, and desk's root
`docs/CERTIFICATE.json` names room "Correction". Pinned in
`modes/mode2-runtime/fixtures/baseline/EXPECTED.json` (`tests/s0_fixtures.rs`); full findings
in `fixtures/baseline/REPORT.md`. Regenerate with
`cargo run -p opgrok-mode2-runtime --example s0_fixture_report`.

## Assumptions

- **A-BANS**: bans the baseline states only in prose are restated as `bans.json` (fixture
  overlays under `fixtures/baseline/*.bans.json`; a concept's own `docs/schemas/bans.json`).
- **A-COLLAPSE**: `+` in a collapse rule means all fields; otherwise any one field.
- **A-DATES**: a date-valued property is a string that starts with `YYYY-MM-DD`. The `cutoff` property itself is not gated.
- **A-NUMERAL**: a numeral is a maximal run `[+-]?[$]?digits[,digits]*[.digits]?[%]?` that is not glued to a letter, `_`, or `-`/`.` + letter (`p.01`, `v2`, `desk-01` are identifiers), and is not an ISO date. It is bound when its node or line lists a locked node whose `p.value` equals it.
- **A-QHASH**: `quoteHash` is the sha256 of the raw UTF-8 bytes. `statementHash` normalization is unspecified, so it is not checked.
- PART_OF direction follows the catalog (element→claim). Edge `trust` is exempt from `record.edge`.
- **D-12**: the preprint owner-only list (authorOrder, corresponding, conflict, affiliation) is a policy overlay.
- Lineup is optional in the vdr profile. The vdr graph is `evidence/deal-matrix.json`.
- Root (v1) certificate members resolve relative to `docs/`.
- **A-VDRPACK**: `10-vdr-tab/evidence/packs/**` is sealed like `out/**`.

## Not done

- `m1.feed.http` and real `feed_record_equals` verification (S1).
- R2 live adapters.
- Parsing letter PDF text (the fixtures ship no letter line lists, so C-LS and C-NU3 run only on supplied lines).
