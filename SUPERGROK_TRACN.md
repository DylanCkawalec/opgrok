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
  *predicted responses* for named ERD ids, always `generated` and always `uncertified`. Every Mode 3
  prototype is staged inside a bin-concept (`concepts/<bin-concept>/`), never in APPENDIX.
- **Mode 4 — Local Verification** (`opgrok-m4`): checks a bin-concept against the read-only
  APPENDIX baseline (parity, integrity, quality, baseline untouched). It writes only its own report.
  READY means "ready to ask the user", and nothing is copied. *Naming collision:* the user's
  future Mac xAI binary is also called "Mode 4". Here that is Mode 3's macOS-only live module.
- **bin-concepts** (`concepts/bin-concept-<app>/`): one Mode 1 binary per TRACN app. Its `docs/`
  mirrors `APPENDIX/<app>/docs` path for path, built from pinned inputs. First concept:
  `bin-concept-desk`. App model: [`docs/CANONICAL_APP_MODEL.md`](docs/CANONICAL_APP_MODEL.md).

## Two rules for this tree

1. **xAI is never called on Linux.** Linux builds contain no xAI endpoint and read no xAI key.
   Mode 3 on Linux is structure only (contracts, prompts, dry-run bodies, replay fixtures
   labelled as fixtures). The live client lives in macOS-only modules
   (`#![cfg(target_os = "macos")]`, `sys.platform` guard), and `--features http` is a compile
   error off macOS. Gate rule R15 enforces this on every shipped file.
2. **All new code lives on Linux** (this tree, `/workspace/bot/opgrok`). The Mac copy
   (`Desktop/bot:opgrok`) will be only a **changelog of Mode 4-approved docs**. A concept's docs go
   there, or into APPENDIX, after a READY Mode 4 report and the user's decision, and only by hand.

Rules, diagrams, schemas, the Lean plan: [`docs/ARCHITECTURE_MODES.md`](docs/ARCHITECTURE_MODES.md).
Board: [`ROADMAP.circuits.md`](ROADMAP.circuits.md) (generated from `ROADMAP.circuits.json`).
Routing: [`modes/ROUTING.json`](modes/ROUTING.json). Constraints: [`proofs/CONSTRAINTS.json`](proofs/CONSTRAINTS.json).

## Layout

```text
modes/
  artifact/        opgrok-circuit-artifact  shared: Envelope, Certificate, Prediction, PackCertificate, baseline tree hashing
  mode1-feeds/     opgrok-mode1-feeds       opgrok-m1  certify · trace · verify-cert · index
    datasets/      local deterministic datasets (synthetic fixtures)
  mode2-runtime/   opgrok-mode2-runtime     opgrok-m2  graph-check · simulate · usefulness · verify
  mode3-xai/       opgrok-mode3-xai         opgrok-m3  predict (--dry-run | --replay; live only on macOS)
  mode4-verify/    opgrok-mode4-verify      opgrok-m4  verify <concept> --baseline <APPENDIX>
  gate/            opgrok-mode-gate         check · roadmap-md [--check] · xai-audit · concept new|pin|layout
  schemas/         JSON Schemas: envelope, certificate, prediction, intake, pack-certificate
  examples/oscillator/   Mode 2 simulation example (graph, intake, out/)
  ROUTING.json     circuit -> mode -> crate/binary (-> concept for Mode 3)
concepts/
  bin-concept-template/  scaffold source (LAYOUT.json, crate/*.tmpl, binary-doc templates)
  bin-concept-desk/      CONCEPT.json · docs/ (mirrors APPENDIX/desk/docs) · inputs/ · crate/ (bin-concept-desk)
proofs/            Lean project (stated, not yet checked) + CONSTRAINTS.json
ROADMAP.circuits.{json,md}
ops/scripts/supergrok_concepts.sh   rebuild every concept + example from pinned inputs (no network)
ENVIRONMENT.md     paths, toolchain, rebuild/run per mode
```

The baseline is read-only and lives outside the repo at `/workspace/bot/APPENDIX-baseline/APPENDIX`
(pristine copy: `.../APPENDIX.orig`). Nothing in this tree writes to it. Tools take it as
`--baseline` or `SUPERGROK_BASELINE_DIR`.

## Run it

```bash
cargo build && cargo test                                         # includes the mode gate
ops/scripts/supergrok_concepts.sh --baseline /workspace/bot/APPENDIX-baseline/APPENDIX
./target/debug/bin-concept-desk trace n.measure --concept concepts/bin-concept-desk
./target/debug/opgrok-m4 verify concepts/bin-concept-desk --baseline /workspace/bot/APPENDIX-baseline/APPENDIX
SUPERGROK_BASELINE_DIR=/workspace/bot/APPENDIX-baseline/APPENDIX ./target/debug/opgrok-mode-gate check
```

Live Mode 3 exists only in a macOS build (`cargo build -p opgrok-mode3-xai --features http` on
macOS). It is never built or run on this Linux box.

## Status (box run, 2026-10-03 PT)

| Check | Result |
|---|---|
| `cargo build` (workspace, default features) | pass |
| `cargo test --workspace` | pass: 72 tests (artifact 15, concept-desk 1, gate 10 + 1 workspace integration, mode1 5 + 3 e2e, mode2 11, mode3 18, mode4 8); legacy crates have 0 tests |
| `opgrok-mode-gate check` | PASS (R1-R15); with `SUPERGROK_BASELINE_DIR` R14 drift also checked, PASS |
| `opgrok-mode-gate roadmap-md --check` | in sync |
| `opgrok-mode-gate xai-audit` | 0 shipped violations; 65 gitignored box-local files listed, not modified |
| `cargo build -p opgrok-mode3-xai --features http` on Linux | fails by design (`compile_error!`: live xAI is macOS-only) |
| `bin-concept-desk verify-pack` | pack verifies (4 members, 5 claim certificates), tamper fails closed |
| `opgrok-m4 verify concepts/bin-concept-desk` | READY: 15 of 15 checks pass; 70 docs listed; nothing copied |
| `opgrok-sg status` (legacy CLI) | unchanged, works |
| Toolchain, clippy, fmt, Python tests, Lean | see [`ENVIRONMENT.md`](ENVIRONMENT.md) |

Not done yet: Lean proofs checked; HTTP feeds for Mode 1 (`m1.feed.http`); `m2.graph.collapse`;
concepts for correction, dispute, preprint, prior and vdr; the gateway (`room.*`, `memory.*`)
as code; splitting the legacy factory binaries into modes.
