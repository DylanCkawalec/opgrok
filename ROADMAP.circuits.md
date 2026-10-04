# supergrok-tracn — local binary roadmap

<!-- GENERATED from ROADMAP.circuits.json by `opgrok-mode-gate roadmap-md`. Do not edit by hand; `--check` fails on drift. -->

Each row is one binary circuit: a single context tool for agents, held in a measurable view (typed envelope). Facts come only from Mode 1 certificates (system, pinned source, or deterministic simulation). Mode 3 output is labeled `generated` and is never a fact; on Linux Mode 3 is structure only (dry-run bodies and recorded replay fixtures, never a live xAI call). Each app concept lives in `concepts/bin-concept-<app>/`; Mode 4 checks it against the sealed, read-only APPENDIX baseline and ends in a report. Machine-readable source: `ROADMAP.circuits.json`; routing: `modes/ROUTING.json`; constraints: `proofs/CONSTRAINTS.json`.

## Circuits

| id | mode | status | binary | inputs | outputs | provenance | proof | next |
|---|---|---|---|---|---|---|---|---|
| `m1.intake.certify` | mode1 | implemented | opgrok-m1 certify | intake digest (supergrok-tracn.intake.v1)<br>feeds.json (sha256-pinned datasets)<br>ERD graph.json | certificates/<cert-id>.json<br>envelopes/m1.intake.certify-*.json<br>INDEX.json | core<br>source<br>simulated | C-M1: runtime_checked<br>C-M2: runtime_checked<br>C-F1: runtime_checked | HTTP feeds (m1.feed.http); claim kinds for collapse keys |
| `m1.trace` | mode1 | implemented | opgrok-m1 trace | certificate id | prediction id | ERD id<br>store | human-readable trace (binary, commit, source hash, steps, Mode 2 calls, reproduce command) |  | C-C1: runtime_checked | --json output for the gateway relay |
| `m1.feed.http` | mode1 | planned | — | https URL + expected sha256/ETag | pinned snapshot feeding m1.intake.certify | source | C-F1: runtime_checked | snapshot-then-pin; no AI |
| `m2.graph.validate` | mode2 | implemented | opgrok-m2 graph-check | TRACN room graph.json | envelope: counts, dangling/duplicate/forbidden/lineup arrays, topo order, mermaid | core | C-G1: lean_verified<br>C-G2: runtime_checked<br>C-G3: runtime_checked<br>C-G4: runtime_checked<br>C-G5: runtime_checked<br>C-G6: runtime_checked | run over each concept's inputs/erd.graph.json and, read-only, over APPENDIX/<room>/docs/out/graph.json |
| `m2.sim.oscillator` | mode2 | implemented | opgrok-m2 simulate | k, c, x0, v0, dt, steps, error_bound | envelope: regime, samples, max error vs closed form, energy monotonicity | simulated | C-S1: runtime_checked<br>C-S2: runtime_checked | template for other simulate-then-bound circuits |
| `m2.erd.usefulness` | mode2 | implemented | opgrok-m2 usefulness | ERD graph.json<br>store (certificates + predictions) | envelope: per-element status, usefulness ratios, tagged mermaid ERD | core | C-U1: runtime_checked | per-room trend over time |
| `m2.graph.collapse` | mode2 | planned | — | graph.json<br>graph.schema.json (collapse rules) | envelope: nodes whose key != declared collapse | core | — | SCHEMA-ERD-FRONTIER-PLAN defect 7 as a deterministic check |
| `m3.xai.predict` | mode3 | skeleton | opgrok-m3 predict | m3 request (ERD ids, question, predicted_schema, concept)<br>ERD graph.json | concepts/<concept>/docs/out/predictions/<pred-id>.json (generated, uncertified)<br>envelope(mode3, staged) | generated | C-TB1: lean_verified<br>C-TB2: runtime_checked<br>C-BO1: lean_verified<br>C-P1: runtime_checked<br>C-X1: runtime_checked | Linux: none (structure only; replay of recorded fixtures). A live run happens only in a macOS build with the owner key, then is compared against a Mode 1 certificate. |
| `m3.question-matrix` | mode3 | planned | — | ERD + probe catalog | matrix of generated predictions per (entity, probe) | generated | — | design inside concepts/bin-concept-desk/docs/schemas/probe-routing.json first (pcvc tags), no code yet |
| `concept.desk.build` | mode1 | implemented | bin-concept-desk build | concepts/bin-concept-desk/inputs/{intake.json, feeds.json, datasets/*.csv, erd.graph.json}<br>docs/out/predictions/ (Mode 3 replay, if any) | docs/out/{certificates, envelopes, runs, usefulness, INDEX.json, TRACE.txt}<br>docs/out pack: graph.json, graph-rag.json, letter.pdf, sources/source.json, CERTIFICATE.json, tamper/graph.json<br>docs/{graph.json, letter.pdf, CERTIFICATE.json} root copies | core<br>source<br>simulated | C-M1: runtime_checked<br>C-PK1: runtime_checked<br>C-PK2: runtime_checked | probe answers -> ERD writes for owner-note routes (route d) as typed records |
| `m4.concept.verify` | mode4 | implemented | opgrok-m4 verify | concepts/<concept>/ (docs, inputs, crate, CONCEPT.json)<br>APPENDIX baseline (read-only) | docs/out/mode4/{READINESS.json, READINESS.md, envelope.json}: per-check pass/fail, doc list with sha256 and APPENDIX target paths, final step 'ready to ask the user' | core | C-M4-P: runtime_checked<br>C-M4-I: runtime_checked<br>C-M4-Q: runtime_checked<br>C-M4-RO: runtime_checked | user decides; Mode 4 never copies into APPENDIX |
| `tool.concept.scaffold` | control-plane | implemented | opgrok-mode-gate concept new\|pin\|layout | APPENDIX baseline layout (read-only)<br>concepts/bin-concept-template/ | concepts/bin-concept-<app>/ with marked stubs + SCAFFOLD-TODO.md | core | — | scaffold the next four rooms (correction, dispute, preprint, prior) |
| `cp.opgrok-sg` | control-plane | legacy | opgrok-sg | goal / intent text<br>core/skills registry | harness package under core/binaries/<slug> |  | — | split: route/craft are Mode 2-like (local); `run` shells to Python that calls xAI (Mode 3) |
| `cp.opgrok-sg-mcp` | control-plane | legacy | opgrok-sg-mcp | registry | skill JSON / tools manifest |  | — | candidate Mode 2 (pure local read) |
| `cp.opgrok-sg-harness` | control-plane | legacy | opgrok-sg-harness | goal | generated harness crate (live xAI call only in src/mac_live.rs, macOS only; dry on Linux) |  | — | generated harnesses are Mode 3 in shape; stage them as bin-concepts before promotion |

## Usefulness per app graph

Share of ERD nodes + edges backed by a verified Mode 1 certificate (`certified` or `simulated`) versus covered only by a generated Mode 3 prediction. Computed by `m2.erd.usefulness`.

| app graph | elements | certified | simulated | refuted | inconclusive | generated-only | uncovered | usefulness | backed vs generated |
|---|---|---|---|---|---|---|---|---|---|
| `supergrok.sandbox.oscillator` | 5 | 0 | 3 | 0 | 0 | 0 | 2 | **60.0%** | 100.0% |
| `tracn.desk` | 11 | 6 | 0 | 1 | 1 | 2 | 1 | **54.5%** | 75.0% |

## Legend

- **implemented** — builds, has tests, ran on this box
- **lean_stated** — a Lean statement exists in proofs/ but has NOT been machine-checked (Lean is not installed here)
- **legacy** — v1.0.0 factory binary; not a Mode 1/2/3/4 circuit yet (generated harnesses run dry on Linux; live only in a macOS build)
- **none** — no formal statement
- **planned** — named and routed, no code yet
- **runtime_checked** — checked on each run's data only
- **skeleton** — builds and is unit-tested; the external path (live xAI, macOS only / HTTP) has not been exercised
