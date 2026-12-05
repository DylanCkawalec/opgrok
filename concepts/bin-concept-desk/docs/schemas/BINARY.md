# bin-concept-desk — binary docs

How the `bin-concept-desk` binary (crate `opgrok-concept-desk`, Mode 1) must behave under its constraints. Layout mirrored read-only from `APPENDIX/desk/docs/`.

## 1. What the binary is

A Mode 1 binary: it issues claim certificates (it is the named producer in each certificate's `binary` block) and seals the concept pack. It links only the shared artifact crate, the Mode 1 library and Mode 2 pure compute (gate R3). Commands: `build`, `certify`, `trace`, `verify-pack`.

## 2. Constraints

- No AI and no network: it reads sha256-pinned local files only. The xAI API is never called on Linux (gate R15); Mode 3 predictions, when present in `out/predictions/`, are replayed fixtures, shown as GENERATED and never facts.
- `fact` is true only for elements backed by a verified, current-graph, certified, non-generated certificate (C-U1). The pack refuses to seal otherwise (C-PK2).
- Owner-origin probes are never searched or generated.
- Forbidden verbs AVERAGE and WRITE_PUBLIC fail the ERD check.
- The cut-off is the clock; no source dated after it may lock.

## 3. ERD

Input `inputs/erd.graph.json` (byte copy of the baseline room graph). Node kinds: company, claim, measure, model, evidence, person, process (+ gap). Edge verbs: STATES, GATES, SOURCED_FROM, CORRELATES_TO_PUBLIC, CONTRADICTS, LABELS_AS. Diagram and PCVC-tagged tags: [../design/ERD.md](../design/ERD.md).

Every answer becomes ERD data: node (kind + collapse key), relation (verb, fam), property (name, valueType), trust, share. The route's `erd` block names them.

## 4. Typed intake

[intake.schema.json](intake.schema.json) (byte copy of `modes/schemas/intake.schema.json`). Claim kinds: dataset_equals, graph_structure, sim_prediction. Each claim names ERD entity / relation ids.

## 5. Typed questions

[question.schema.json](question.schema.json). All 28 probes in [probes.catalog.json](probes.catalog.json) validate against it (parity check I5).

## 6. Probe routing

Order: (a) core memory, (b) Mode 1 certificate, (b) Mode 2 rule, (c) external source (PCVC-tagged lookup), (d) owner note (user or MCP), (e) Mode 3 generation (PCVC-tagged generative; last; never saved; never on Linux). Desk uses no Mode 3 route (baseline APP-MATRIX "AI in the loop").

| probe | origin | order | certified by | Mode 2 rule | PCVC | ERD write |
|---|---|---|---|---|---|---|
| `p.01.issuer_name` | either | core-memory > owner-note | — | — | — | `n.company`.legalName (string) |
| `p.02.issuer_id` | either | core-memory > m1-certificate > m2-compute > owner-note | `desk.c4.graph-sound` | m2.graph.validate over the ERD (C-G1..C-G6) | — | `n.company`.issuerId (id) |
| `p.03.as_of` | either | core-memory > m2-compute > owner-note | — | clock rule: asOf <= cutoff (CutoffSet event) | — | `n.process`.asOf (datetime) |
| `p.04.question` | either | core-memory > m1-certificate > m2-compute > owner-note | `desk.c3.view-number` | scanNumerals: a numeral in the view needs a lock id | — | `n.claim`.claimRole (claimRole) |
| `p.05.revenue_definition` | either | core-memory > owner-note | — | — | — | `n.measure`.name (string) |
| `p.06.period` | either | core-memory > m2-compute > owner-note | — | period gate: a Saved metric needs a period | — | `n.measure`.period (period) |
| `p.07.metric_lock` | either | core-memory > m1-certificate > m2-compute > owner-note | `desk.c1.measure-locked` | dataset_equals on the pinned fixture row | — | `n.measure`.lockId (id) |
| `p.08.consensus_source` | either | core-memory > owner-note | — | — | — | `n.measure`.measureRole (uri) |
| `p.09.filing_uri` | public | core-memory > external-source > owner-note | — | — | lookup | `n.evidence`.filingUri (uri) |
| `p.10.filing_date` | public | core-memory > m1-certificate > external-source > owner-note | `desk.c2.filing-date` | — | lookup | `n.evidence`.filingDate (date) |
| `p.11.model_file` | owner | core-memory > owner-note | — | — | — | `n.model`.sha256 (sha256) |
| `p.12.model_version` | owner | core-memory > owner-note | — | — | — | `n.model`.version (string) |
| `p.13.base_case` | either | core-memory > m2-compute > owner-note | — | two scenarios stay two measures (no compare, no AVERAGE) | — | `n.company`.measureRole (measure) |
| `p.14.downside` | either | core-memory > m2-compute > owner-note | — | two scenarios stay two measures (no compare, no AVERAGE) | — | `n.measure`.measureRole (measure) |
| `p.15.upside` | either | core-memory > m2-compute > owner-note | — | two scenarios stay two measures (no compare, no AVERAGE) | — | `n.company`.measureRole (measure) |
| `p.16.price_target` | either | core-memory > m2-compute > owner-note | — | price gate: value null unless modelId is set; else Absence price_unlocked | — | `n.measure`.price_target (measure) |
| `p.17.blotter_line` | owner | core-memory > owner-note | — | — | — | `n.measure`.measureRole (measure) |
| `p.18.position_size` | either | core-memory > owner-note | — | — | — | `n.measure`.measureRole (measure) |
| `p.19.channel_check_person` | either | core-memory > owner-note | — | — | — | `n.claim, n.person`.displayName (string) |
| `p.20.channel_check_lock` | either | core-memory > m1-certificate > owner-note | `desk.c5.channel-lock` | — | — | `n.claim, n.person`.channelLock (id) |
| `p.21.catalyst_date` | either | core-memory > owner-note | — | — | — | `n.claim`.claimRole (claimRole) |
| `p.22.kill_criterion` | either | core-memory > owner-note | — | — | — | `n.claim`.claimRole (claimRole) |
| `p.23.falsifier` | either | core-memory > owner-note | — | — | — | `n.company`.claimRole (claimRole) |
| `p.24.what_was_not_seen` | owner | core-memory > owner-note | — | — | — | `n.gap`.absenceCode (list) |
| `p.25.source_register` | either | core-memory > owner-note | — | — | — | `n.evidence`.sourceRegister (list) |
| `p.26.audience` | either | core-memory > owner-note | — | — | — | `n.process`.audience (enum) |
| `p.27.cut_off` | either | core-memory > m2-compute > owner-note | — | clock rule: no source dated after the cut-off may lock | — | `n.process`.cutoff (datetime) |
| `p.28.open_item` | either | core-memory > owner-note | — | — | — | `n.gap`.openItem (list) |

The Mode 3 prototype (request `inputs/m3-request.json`, replay fixture `inputs/m3-reply.replay.json`, hand-written, not an xAI output) targets `n.gap` and `n.model`. It answers no probe: p.24 and p.11 are owner-origin. Its output is a GENERATED hint and counts as generated-only in usefulness.

## 7. Outputs

`out/certificates/`, `out/envelopes/`, `out/runs/`, `out/usefulness/`, `out/INDEX.json`, `out/TRACE.txt`, and the pack (`graph.json`, `graph-rag.json`, `letter.pdf`, `sources/source.json`, `CERTIFICATE.json`, `tamper/graph.json`) with root copies in `docs/`. Schemas: [claim-certificate.schema.json](claim-certificate.schema.json), [prediction.schema.json](prediction.schema.json), [envelope.schema.json](envelope.schema.json), [certificate.schema.json](certificate.schema.json).

## 8. What the binary proves, per PCVC-tagged point

| PCVC-tagged point | data | schema | inputs / outputs | smoke | matrix | independent graph |
|---|---|---|---|---|---|---|
| lookupFiling (p.09, p.10) | pinned fixture row (sha256 in `inputs/feeds.json`) | question + packet schema | `desk.c2.filing-date` -> certificate | `build`, `TRACE.txt` | route row checked by parity check I5 | `m2.graph.validate` over the input ERD |
| Mode 3 not-seen hint | replay fixture only | prediction schema | request -> prediction (GENERATED, uncertified) | replay parse | answers no probe | usefulness counts it generated-only |
