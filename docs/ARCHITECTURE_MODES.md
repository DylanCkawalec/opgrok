# supergrok-tracn: architecture and the Mode 1 / 2 / 3 / 4 separation rules

Status: foundation landed on branch `opgrok-modes` (from `95f3e82`). Everything marked
**implemented** below was built and tested on the box; anything marked **planned** or
**skeleton** was not exercised end to end. Workspace context: [`../SUPERGROK_TRACN.md`](../SUPERGROK_TRACN.md).

> Note: `/docs/` is in the repo's root `.gitignore` ("personal, not the public CLI"). This
> file was added with `git add -f` so it shows up in the review diff. Decide whether it
> should stay private before merging.

---

## 1. Current state (analysis of 95f3e82, "OPGROK v1.0.0 CLI factory")

| Area | What exists | Notes |
|---|---|---|
| Rust workspace | 4 crates under `core/rust/`: `opgrok-sg-runtime` (lib: registry load, intent routing, `detect_mode` craft/meta/run/inspect), `opgrok-sg-harness` (lib+bin: `craft()` writes `core/binaries/<slug>/` graph, README, Leslie WC, generated crate), `opgrok-sg-cli` (bin **`opgrok-sg`**), `opgrok-sg-mcp` (bin, prototype MCP-style JSON surface) | Deps: serde, serde_json, anyhow, thiserror, clap. **Zero Rust tests** in 95f3e82. |
| Python runtime of record | `core/tools/*.py` (craft / run / build / validate / apex), `core/toolkit/*.py` (models, memory, artifacts vault, repair, parallel DAG, judge, ledger, hash-chained journal, live UI, rust_opt, product harvest) | `run_harness.py` is the real xAI path: `urllib` → `https://api.x.ai/v1/chat/completions`, SSE streaming, `http_429` classified as a retry reason, retries bounded by `OPGROK_MAX_RETRIES`. No token bucket. |
| Generated harnesses | `core/binaries/<slug>/crate` (gitignored, per clone) | Template calls xAI by shelling out to `curl` with the bearer token **in argv** (visible in the process list). Not changed here; flagged. |
| Skills | 178 `SKILL.md` under `core/skills/<category>/<role>/`, `_framework/REGISTRY.json` | `core/skills` contains symlink loops — never walk it recursively. |
| Formal | `docs/spec/HarnessRunV1*.tla` (TLA+ of the run loop) | No Lean anywhere. |
| Tests | `tests/test_opgrok.py`, `tests/test_harness_contract.py` (gitignored `/tests/`) | See §7 for results; both fail on this box for environmental reasons that pre-date this branch. |
| "Mode" today | `detect_mode()` = craft / meta / run / inspect | Unrelated to Mode 1/2/3. Kept as-is; the new concept is called **circuit mode** in code (`opgrok_circuit_artifact::Mode`). |

Key finding: the v1.0.0 factory **blurs latencies**. `opgrok-sg craft` is deterministic
local work, `opgrok-sg run` execs a harness that calls xAI, and `build`/`optimize`/`validate`
shell out to Python. That is exactly the hybrid the new policy forbids, so those binaries
are registered as `control-plane` / `legacy` on the board, not as circuits, and are left
working unchanged.

---

## 2. Principle

*The binary is the fact.* Each binary is one context tool for agents, held in a
measurable view container (the **envelope**). Questions and probes are answered by the
system, a known source, or a predictable dataset. AI generation is minimal: it only
predicts responses for specific ERD (entity-relation graph) ids, its output is labeled
`generated`, and it is never a fact. A fact exists only as a sealed Mode 1 **certificate**.

## 3. The three modes

| | Mode 1 — Known Feed & Agent Loops | Mode 2 — Pure Local System Runtimes | Mode 3 — Dynamic xAI Context & Research Gateway |
|---|---|---|---|
| Job | intake digest → verification against a pinned feed/dataset (calling Mode 2 where needed) → **certificate** | deterministic graph transforms, simulations, schema validation, metrics | **predicted responses** for named ERD ids; hypothesis / question-matrix exploration |
| Latency class | `external-feed-io` | `local-compute` | `external-xai` |
| Crate / binary | `modes/mode1-feeds` → `opgrok-m1` | `modes/mode2-runtime` → `opgrok-m2` | `modes/mode3-xai` → `opgrok-m3` |
| Emits | `Certificate` + envelope(mode1) | envelope(mode2) | `Prediction` (generated, uncertified) + envelope(mode3, staged) |
| May link | shared, Mode 2 | shared | shared |
| Network | verified feeds only (local datasets today) | **none** | xAI only, **macOS builds only** (`http` feature; `compile_error!` elsewhere) |
| AI | **none** | **none** | xAI only |
| Staging | — | — | staged inside a bin-concept: `concepts/<bin-concept>/` (R8); on Linux, structure only |

```mermaid
flowchart LR
  subgraph M1["Mode 1 · external-feed-io"]
    IN[/intake digest<br/>supergrok-tracn.intake.v1/] --> CERT["opgrok-m1 certify"]
    FEED[(pinned dataset / feed<br/>feeds.json sha256)] --> CERT
    CERT --> C[["CERTIFICATE<br/>certified · refuted · inconclusive<br/>core · source · simulated"]]
    TR["opgrok-m1 trace"]
  end
  subgraph M2["Mode 2 · local-compute (no net, no AI)"]
    GV["m2.graph.validate"]
    SIM["m2.sim.oscillator"]
    USE["m2.erd.usefulness"]
  end
  subgraph M3["Mode 3 · external-xai"]
    REQ[/m3 request<br/>ERD ids + question/] --> PRED["opgrok-m3 predict<br/>token bucket · backoff · typed contract"]
    PRED --> P[["PREDICTION<br/>generated · uncertified"]]
  end
  ERD[(app ERD graph.json<br/>APPENDIX/&lt;room&gt;)] --> CERT
  ERD --> REQ
  CERT -- in-process call --> GV
  CERT -- in-process call --> SIM
  C --> USE
  P --> USE
  ERD --> USE
  USE --> BOARD["ROADMAP.circuits.json/.md<br/>usefulness per app graph"]
  C --> TR
  P --> TR
  C & P & USE --> CON["concepts/bin-concept-&lt;app&gt;<br/>docs/ mirrors APPENDIX/&lt;app&gt;/docs"]
  CON --> M4["opgrok-m4 verify<br/>parity · integrity · quality · read-only"]
  M4 -. "user decides; nothing is copied" .-> APX[(APPENDIX baseline<br/>read-only)]
  P -. "never backs an element" .-x C
```

### 3.1 APPENDIX parity check: local verification gate (Linux)

| | APPENDIX parity check (Local Verification) |
|---|---|
| Job | check a bin-concept against the read-only APPENDIX baseline and write a readiness report |
| Crate / binary | `modes/mode4-verify` → `opgrok-m4 verify <concept> --baseline <APPENDIX>` |
| May link | shared, Mode 2 (to recompute usefulness) |
| Network / AI | **none** (R10) |
| Writes | only `<concept>/docs/out/mode4/` (READINESS.json, READINESS.md, envelope.json); a write that resolves inside the baseline is refused |

Checks: **P1** baseline app resolved (declared vs nearest by path overlap), **P2** every baseline
file and folder present at the same path, **P3** CONCEPT.json pin equals the baseline tree hash;
**I1** sha256 manifest, **I2** certificates and predictions verify, **I3** envelopes verify, **I4**
pack verifies, tamper fails closed, root copies equal `out/`, **I5** JSON/CSV parse, instances
validate, probe routing is complete, ordered, lawful and PCVC-tagged; **Q1** binary docs present,
**Q2** usefulness recorded and reproducible, **Q3** no generated-only claim presented as fact,
**Q4** local links resolve, **Q5** traces plus certificate index, **Q6** no scaffold stubs,
**Q7** the S0 suite on the concept's own definition and ERD shows no failing constraint beyond the
baseline app's (D-1..D-12 reported);
**M4-RO** baseline tree hash before == after. Exit code 0 means READY, 2 means NOT READY. READY is a
docs-parity report (Definition of Done gate G1), not a release step; it is not PCVC Mode 4 READY. The parity check never copies
anything into APPENDIX, and nothing on this box ever writes there (rule of Oct 4, 2026). The report's promotion list
(`docs_for_appendix`) is informational and holds only files absent at the target. Sealed bytes (five-rooms plan
:101/:141/:912), identical files and concept variants of existing docs are listed under
`not_promoted` as "kept from baseline". The layout profile (canonical or vdr) picks the
catalog folder and the sealed patterns.

> **Naming.** The fourth mode's bare name is retired (supervision `NAMING.md`): PCVC uses it for its
> production execution layer, and "PCVC Mode 4 READY" is reserved for real PCVC readiness. In this
> repo the fourth mode is the APPENDIX parity check above. The Mac xAI path is Mode 3's macOS-only live
> module. `modes/ROUTING.json` carries a `naming_note` on the mode4 entry.

### 3.2 xAI is never called on Linux

On Linux, Mode 3 is structure only: contracts, prompts, dry-run request bodies, and replay fixtures
labelled as fixtures. The endpoint and the key exist only in macOS-only modules:

- `modes/mode3-xai/src/mac_live.rs` (`#![cfg(target_os = "macos")]`). `ureq` is a macOS-only target dependency, and `--features http` on Linux is a `compile_error!`. `Config::from_env` reads no key off macOS.
- The v1 harness template: `core/rust/sg-harness/templates/harness_mac_live.rs.txt` becomes the generated `src/mac_live.rs`.
- Python: `core/toolkit/xai_mac_only.py`. `read_key()` returns `""` off darwin and `chat_url()` raises. `core/toolkit/templates/rust_opt_mac_live.rs.txt` is likewise macOS-only.
- Gate **R15** scans every shipped file (`git ls-files --cached --others --exclude-standard`) for the endpoint host or a key read outside a module marked `xai-mac-only` with the platform guard. It also requires Mode 3 HTTP deps to be macOS-only target deps. `opgrok-mode-gate xai-audit` also lists gitignored box-local files (63 today: `apps/`, `tests/`, `ops/scripts/run*.sh`, old `core/binaries/*`, `_analysis/`). They are not shipped and were left untouched.

## 4. Separation rules (enforced)

`opgrok-mode-gate check` runs `cargo metadata --all-features` and scans sources. It runs
inside `cargo test` (`modes/gate/tests/workspace_gate.rs`), so a violating change fails CI.

| Rule | What | Enforced by |
|---|---|---|
| R1 | Every workspace member declares `[package.metadata.supergrok] mode` ∈ mode1 · mode2 · mode3 · mode4 · shared · control-plane · tooling | metadata |
| R2 | **Mode 2 and shared**: no transitive dependency on any network / HTTP / TLS / async-runtime / AI crate (`reqwest`, `ureq`, `hyper`, `h2`, `curl`, `tokio`, `mio`, `socket2`, `rustls`, `native-tls`, `openssl`, `tungstenite`, `async-openai`, …), all features on. Mode 2 links only shared (+ other Mode 2); shared links no workspace crate | resolved dep graph |
| R3 | **Mode 1**: no AI client crates; links only shared + Mode 2 + Mode 1 libraries (a concept binary links `opgrok-mode1-feeds`); never Mode 3, never control-plane | resolved dep graph |
| R4 | **Mode 3**: links only shared — no Mode 1 (cannot certify itself), no Mode 2 (no in-process hybrid; hand-off is by artifact) | resolved dep graph |
| R5 | Source scan: Mode 2 / shared `src/` contain none of `std::net`, `TcpStream`, `UdpSocket`, `std::process::Command`, `Command::new`, `api.x.ai`, `XAI_API_KEY`; Mode 1 `src/` contains neither `api.x.ai` nor `XAI_API_KEY` | token scan |
| R6 | `modes/ROUTING.json` and `ROADMAP.circuits.json` list the same circuit ids with the same modes; `ROADMAP.circuits.md` equals its rendering | file sync |
| R7 | Each circuit has exactly one mode (mode1-4 or legacy control-plane), and its crate's tag matches | routing ↔ metadata |
| R8 | Every Mode 3 circuit and prototype names a `concept` that has `concepts/<concept>/CONCEPT.json` (Mode 3 stages inside a bin-concept, never in APPENDIX) | routing ↔ filesystem |
| R9 | No constraint is `lean_verified` unless `proofs/PROOF_RECEIPT.json` records `lake build --wfail` exit 0, an axiom audit without `sorryAx` (only permitted axioms), and proof-file and build-input sha256 values equal to the files on disk; a changed file demotes. Every constraint the board names exists in `proofs/CONSTRAINTS.json` | proof receipt + manifest |
| R10 | **APPENDIX parity check**: links only shared + Mode 2; no network/AI crates; source scan as Mode 2 | resolved dep graph + token scan |
| R11 | APPENDIX is read-only: no `appendix_folder` in ROUTING/ROADMAP; no script that targets APPENDIX or writes into `$BASELINE` | manifests + script scan |
| R12 | Concept shape: CONCEPT.json spec/name, `baseline.access = read-only`, binary crate is a mode1 member, every pinned baseline path exists under `docs/` | filesystem |
| R13 | Concept schema copies are byte copies of `modes/schemas/*` | bytes |
| R14 | With `SUPERGROK_BASELINE_DIR` set: the pinned baseline tree hash equals the baseline on disk | baseline (read-only) |
| R15 | xAI endpoint / key only in macOS-only modules; Mode 3 HTTP deps only as macOS target deps | shipped-file scan + dep graph |

Rules that live in the types (checked on every `seal()` / `verify()`):

- An envelope's `mode` is exactly one of three; Mode 3 envelopes **must** carry `staging`, others **must not**; Mode 2 has no `DRY` verdict; `PASS` with a failing constraint is refused; input/output are validated against the declared closed schemas.
- A certificate is issued only by a `mode1` binary, must cover ≥1 ERD id, and `provenance = generated` can never be `certified`.
- A prediction is always `generated` + `uncertified`, issued by a `mode3` binary, targets ≥1 ERD id that exists in the graph, and names its APPENDIX folder.
- Usefulness counts an element as backed only via a verified, current-graph-hash, certified, non-generated certificate (C-U1). Refuted, inconclusive, stale, tampered, or other-app records never back anything.

Policy: never blur latencies. A circuit that needs both heavy compute and xAI is two
circuits joined by an artifact on disk, not one binary.

## 5. Artifacts

All four have JSON Schemas in [`modes/schemas/`](../modes/schemas) and the generated examples validate against them (checked with `jsonschema` on the box).

### 5.1 Envelope (`supergrok-tracn.envelope.v1`) — every circuit run

`spec, circuit_id, circuit_version, mode, input_schema, output_schema, input, output,
verdict (PASS|FAIL|DRY), constraints[{constraint_id, holds, proof_status}], staging,
guidance{summary, next_actions, read_first}, telemetry{run_id, latency_class,
wall_time_us, transitions[{seq, from, to, at_us, detail}], counters}, content_hash`.
`content_hash` = sha256 of canonical JSON (sorted keys) of the deterministic body;
telemetry and guidance prose are excluded so Mode 2 hashes reproduce run to run
(verified by tests).

### 5.2 Certificate (`supergrok-tracn.certificate.v1`) {#certificates}

| Field | Meaning |
|---|---|
| `certificate_id` | `cert-` + 16 hex of sha256(claim_id, intake digest, source sha256, binary name@version, method id) — stable across re-runs |
| `claim` | `claim_id`, `text`, `kind` (`dataset_equals` · `graph_structure` · `sim_prediction`) |
| `erd` | app graph id, graph file, **graph sha256**, `entity_ids`, `relation_ids` covered |
| `intake` | intake id, schema, **digest sha256** of the canonical intake |
| `source` | `dataset`/`feed`/`system`/`simulation`, id, uri, version, **sha256** |
| `binary` | name, version, mode (`mode1`), **git commit** (baked by `build.rs`, `-dirty` if uncommitted), **content hash** of the executable |
| `method` | method id, ordered `steps[{seq, op, detail, ok}]`, `mode2_calls[{circuit_id, version, envelope_hash}]` |
| `result` | typed observation (expected vs observed, constraint table, predicate) |
| `verdict` | `certified` · `refuted` · `inconclusive` |
| `provenance` | `core` (system invariant) · `source` (pinned dataset/feed) · `simulated` (Mode 2 sim) · `generated` (never certified) |
| `timestamps` | `issued_at` (RFC 3339 UTC), `intake_observed_at`, `source_as_of` |
| `certificate_sha256` | sha256 over the canonical JSON of every other field (same idiom as the APPENDIX room `CERTIFICATE.json`) |

`opgrok-m1 trace <cert-id | pred-id | erd-id> --store <store>` re-derives the id,
recomputes the hash, and prints which binary (name, version, commit, executable hash)
produced it, the source and its hash, each method step, the Mode 2 envelopes it called,
and the exact command to reproduce it. Example output:
[`concepts/bin-concept-desk/docs/out/TRACE.txt`](../concepts/bin-concept-desk/docs/out/TRACE.txt).

### 5.3 Prediction (`supergrok-tracn.prediction.v1`) — Mode 3 only

ERD ids targeted, question, `predicted` (typed by the request's `predicted_schema`),
`provenance: generated`, `status: uncertified`, binary, model, request/response hashes,
`replay` flag, `concept` (the bin-concept it is staged in), `prediction_sha256`. Only the targeted ids and their
direct neighbours are sent to the model (minimal ERD slice).

### 5.4 Usefulness metric (`m2.erd.usefulness`)

Per app graph, over nodes + edges:
`usefulness = (certified + simulated) / total`, `backed_vs_generated = backed / (backed + generated_only)`, plus counts of refuted / inconclusive / uncovered. Element tags: `certified`, `simulated`, `refuted`, `inconclusive`, `generated`, `none`. Rendered into `ROADMAP.circuits.md` and the gateway ERD.

Current values (from `concepts/bin-concept-desk/docs/out/usefulness/` and `modes/examples/oscillator/out/usefulness/`): **`tracn.desk` 9/11 = 81.8 %** backed, 0 generated-only (100 % backed vs generated; was 6/11 = 54.5 % before the S0 `rule_holds` claims backed n.process, n.gap and n.model); **`supergrok.sandbox.oscillator` 3/5 = 60 %** (all simulated).

### 5.5 S0: the generic Mode 2 foundation

There are ten app-agnostic circuits, each parameterized by an app definition (ERD, grammar,
probes, bans, cutoff):
`m2.grammar.conform`, `m2.graph.collapse`, `m2.ban.scan`, `m2.cutoff.gate`, `m2.lineup.project`,
`m2.letter.subset`, `m2.pack.verify`, `m2.numerals.scan`, `m2.quote.in_bytes`, `m2.probe.route`.
`opgrok-m2 suite` runs all of them.

`opgrok-mode-gate concept new <APP>` scaffolds a new app with the generic starter definition and
runs the suite against it. Mode 1 certifies rules as claims (`rule_holds`, `grammar_conforms`,
`pack_verifies`; `feed_record_equals` is a type only until S1). The parity check adds Q7 (no defect
beyond the baseline app's), the layout profile, the sealed-file rule, and an additive-only
promotion list. The six APPENDIX apps are read-only conformance fixtures, not port targets.
Details, rule sources and fixture results: [`S0_FOUNDATION.md`](S0_FOUNDATION.md).

## 6. Lean integration

`proofs/` holds a Lake project (`lakefile.lean`, `lean-toolchain` = v4.12.0, `SupergrokTracn/*.lean`)
and `proofs/CONSTRAINTS.json`, the Rust-side constraint manifest. Three statements are written
against Nat/List models of Rust functions: `refill_le_cap` (C-TB1, token bucket), `backoff_le_cap`
(C-BO1) and `edgesClosed_sound` (C-G1, dangling-edge check). They are **`lean_verified` by
receipt**: `ops/ci/lean-receipt.sh` ran `lake build --wfail` (exit 0) and an axiom audit (no
`sorryAx`; only `propext` / `Quot.sound`), and wrote `proofs/PROOF_RECEIPT.json` with every proof
file's sha256. The proof is about the model, not the compiled Rust. Binding:

1. Lean model + theorem in `proofs/SupergrokTracn/`.
2. Manifest entry: constraint id → circuit, Rust symbol, Lean file/theorem, Rust tests that check the same property on concrete values.
3. Each run records a `ConstraintCheck` with `proof_status` from the manifest.
4. Promote to `lean_verified` only through `proofs/PROOF_RECEIPT.json` (`ops/ci/lean-receipt.sh`): it records `lake build --wfail` exit 0, an axiom audit with no `sorryAx` and only permitted axioms, and the sha256 of every proof file and build input. Gate rule R9 refuses `lean_verified` otherwise, and a changed proof file demotes it (`opgrok-mode-gate proofs status --write`). See `proofs/README.md`.
5. Later: close the model↔code gap with extraction or translation validation (e.g. Aeneas/Charon over MIR). Until then the proof is about the model.

## 7. Build and test record

Toolchain, paths and exact results: [`../ENVIRONMENT.md`](../ENVIRONMENT.md) and `SUPERGROK_TRACN.md` §Status.

## 8. How the APPENDIX apps consume certificates

See [`CANONICAL_APP_MODEL.md`](CANONICAL_APP_MODEL.md). In short, a room (`correction`, `desk`,
`dispute`, `preprint`, `prior`, `vdr`) keeps its own sealed pack and trust vocabulary. A
supergrok-tracn certificate maps onto it as evidence: `certified` + `source` can back a slot or
probe finding (the probe's `found` / `sourceId` / `quote` from SCHEMA-ERD-FRONTIER-PLAN §2.2).
`generated` maps to the room's **Draft / proposal coverage** and can never paint `Saved` (pack
`generatedSavedWrites` = 0, the concept form of `pcvcSavedWrites` = 0). `m2.graph.validate` turns
several of the plan's named defects (spine-as-node, dangling lineup) into deterministic checks.
A concept's docs reach APPENDIX only when the user takes an "APPENDIX parity READY" report and copies them by hand.
