# supergrok-tracn

This tree is **supergrok-tracn**: Dylan's research copy of
[opgrok](https://github.com/DylanCkawalec/opgrok) used as a sandbox and test harness for
TRACN as a whole. It questions context, maps question matrices, verifies graph models,
stress-tests radical ideas, and crafts specialised context-window frames that collapse
into a private memory network — all **before** anything is promoted into a TRACN app.

The v1.0.0 opgrok factory (`./opgrok`, `opgrok-sg`, `opgrok-sg-mcp`, `opgrok-sg-harness`,
`core/tools/*.py`) is unchanged and still works. Crate and binary names are unchanged.

## What gets built here

Modular binaries that are **predictable and measurable**. Each is one context tool for
agents, held in a measurable view container (the envelope). *The binary is the fact*:

- **Mode 1 — Known Feed & Agent Loops** (`opgrok-m1`): typed intake digest → verification
  against a pinned dataset/feed, calling Mode 2 compute in-process → sealed **certificate**
  (`certified` / `refuted` / `inconclusive`; provenance `core` / `source` / `simulated`).
  `opgrok-m1 trace <id>` explains exactly which binary produced a fact and how.
- **Mode 2 — Pure Local System Runtimes** (`opgrok-m2`): deterministic Rust, no network, no
  AI. Graph validation, simulation, the ERD usefulness metric.
- **Mode 3 — Dynamic xAI Context & Research Gateway** (`opgrok-m3`): the only AI. Produces
  *predicted responses* for named ERD ids — always `generated`, always `uncertified` — and
  every Mode 3 prototype is documented under `APPENDIX/<folder>/` before promotion.

Rules, diagrams, schemas, the Lean plan: [`docs/ARCHITECTURE_MODES.md`](docs/ARCHITECTURE_MODES.md).
Board: [`ROADMAP.circuits.md`](ROADMAP.circuits.md) (generated from `ROADMAP.circuits.json`).
Routing: [`modes/ROUTING.json`](modes/ROUTING.json). Constraints: [`proofs/CONSTRAINTS.json`](proofs/CONSTRAINTS.json).

## Layout

```text
modes/
  artifact/        opgrok-circuit-artifact  shared: Envelope, Certificate, Prediction, hashing
  mode1-feeds/     opgrok-mode1-feeds       opgrok-m1  certify · trace · verify-cert · index
    feeds.json     verified-feed manifest (sha256 pins)
    datasets/      local deterministic datasets (synthetic fixtures)
  mode2-runtime/   opgrok-mode2-runtime     opgrok-m2  graph-check · simulate · usefulness · verify
  mode3-xai/       opgrok-mode3-xai         opgrok-m3  predict (--dry-run | --replay | live w/ --features http)
  gate/            opgrok-mode-gate         check · roadmap-md [--check]
  schemas/         JSON Schemas: envelope, certificate, prediction, intake
  examples/        desk + oscillator ERDs, intakes, Mode 3 request, generated store/
  ROUTING.json     circuit -> mode -> crate/binary -> APPENDIX folder
proofs/            Lean project (stated, not yet checked) + CONSTRAINTS.json
ROADMAP.circuits.{json,md}
ops/scripts/supergrok_examples.sh   regenerate the whole example store (no network)
```

The Mode 3 staging ground and human view live in the sibling repo:
`APPENDIX/opgrok-gateway/` (gateway, template, static preview) and one initialised
prototype, `APPENDIX/m3-desk-not-seen/`. On the review box, APPENDIX is `/workspace/opgrok-work/APPENDIX`.

## Run it

```bash
cargo build
cargo test                                   # includes the mode gate
ops/scripts/supergrok_examples.sh            # intake -> certificates -> prediction -> usefulness
./target/debug/opgrok-m1 trace n.measure --store modes/examples/store
SUPERGROK_APPENDIX_DIR=../APPENDIX ./target/debug/opgrok-mode-gate check
```

Live Mode 3 (not exercised in this tree): `cargo build -p opgrok-mode3-xai --features http`,
set `XAI_API_KEY`, then `opgrok-m3 predict --request <req.json> --store <store>`.

## Status (box run, 2026-10-03 PT, rustc/cargo 1.85.1)

| Check | Result |
|---|---|
| `cargo build` (workspace, default features) | pass |
| `cargo test` | pass: 50 tests (artifact 13, gate 4 + 1 workspace integration, mode1 5 + 3 e2e, mode2 11, mode3 13); legacy crates have 0 tests |
| `opgrok-mode-gate check` | PASS, with and without `SUPERGROK_APPENDIX_DIR` |
| `opgrok-mode-gate roadmap-md --check` | in sync |
| `cargo build -p opgrok-mode3-xai --features http` | pass; live call never made; with no key it exits 1 with `XAI_API_KEY is not set` |
| `opgrok-sg status` (legacy CLI) | unchanged, works |
| `tests/test_opgrok.py`, `tests/test_harness_contract.py` | fail at baseline 95f3e82 too (missing `fastapi`; stale Mac paths / `partial_run` assert) |
| `cargo clippy`, `cargo fmt` | not run: not installed on the box (no rustup) |
| Lean `lake build` | not run: Lean not installed; statements are `lean_stated` only |

Not done yet: Lean proofs checked; Mode 3 live HTTP call; HTTP feeds for Mode 1
(`m1.feed.http`); `m2.graph.collapse`; splitting the legacy factory binaries into modes;
the generated-harness template still passes the xAI key to `curl` in argv.
