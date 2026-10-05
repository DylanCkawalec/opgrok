# supergrok-tracn

This tree is **supergrok-tracn**: Dylan's research copy of
[opgrok](https://github.com/DylanCkawalec/opgrok) used as a sandbox and test harness for
TRACN as a whole. It questions context, maps question matrices, verifies graph models,
stress-tests radical ideas, and crafts specialised context-window frames that collapse
into a private memory network. All of it stays on this box; the furthest any of it goes is the
master Google Drive folder (see [`STATE.md`](STATE.md) and [`tools/DRIVE-SYNC.md`](tools/DRIVE-SYNC.md)).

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
  AI. Graph validation, simulation, the ERD usefulness metric, and the ten generic S0 circuits
  parameterized by an app definition (`opgrok-m2 suite`; see `docs/S0_FOUNDATION.md`).
- **Mode 3 — Dynamic xAI Context & Research Gateway** (`opgrok-m3`): the only AI. Produces
  *predicted responses* for named ERD ids, always `generated` and always `uncertified`. Every Mode 3
  prototype is staged inside a bin-concept (`concepts/<bin-concept>/`), never in APPENDIX.
- **APPENDIX parity check — Local Verification** (the fourth mode; binary `opgrok-m4` until the `opgrok-parity` rename): checks a bin-concept against the read-only
  APPENDIX baseline (parity, integrity, quality, baseline untouched). It writes only its own report.
  Its verdict is "APPENDIX parity READY", meaning "ready to ask the user", and nothing is copied; it is
  not "PCVC Mode 4 READY" (reserved for real PCVC readiness, see the supervision `NAMING.md`). The bare name
  for this mode is retired because PCVC uses it for its production execution layer; the user's future Mac xAI
  binary is Mode 3's macOS-only live module.
- **bin-concepts** (`concepts/bin-concept-<app>/`): one Mode 1 binary per TRACN app. Its `docs/`
  mirrors `APPENDIX/<app>/docs` path for path, built from pinned inputs. First concept:
  `bin-concept-desk`. App model: [`docs/CANONICAL_APP_MODEL.md`](docs/CANONICAL_APP_MODEL.md).

## Two rules for this tree

1. **xAI is never called on Linux.** Linux builds contain no xAI endpoint and read no xAI key.
   Mode 3 on Linux is structure only (contracts, prompts, dry-run bodies, replay fixtures
   labelled as fixtures). The live client lives in macOS-only modules
   (`#![cfg(target_os = "macos")]`, `sys.platform` guard), and `--features http` is a compile
   error off macOS. Gate rule R15 enforces this on every shipped file.
2. **All new code lives on Linux** (this tree, `/workspace/bot/opgrok`), and nothing leaves it except to
   Google Drive. Never write to the owner's Mac (including `bot:opgrok` and `developer/opgrok`) or to APPENDIX
   (`tracn-private-apps/APPENDIX` and its sealed box copy), even with approval. The furthest a concept goes is its
   `bin-concept-<app>` folder in the master Drive folder `tracn-tools-concepts`, verified byte for byte against
   `CHECKSUMS.sha256` (`tools/DRIVE-SYNC.md`). "APPENDIX parity READY" is a report, never a promotion.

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
| `opgrok-mode-gate xai-audit` | 0 shipped violations; 63 gitignored box-local files listed (65 before `tests/test_opgrok.py` re-crafted box-local `core/binaries/test-api-craft` from the new mac-only template) |
| `cargo build -p opgrok-mode3-xai --features http` on Linux | fails by design (`compile_error!`: live xAI is macOS-only) |
| `bin-concept-desk verify-pack` | pack verifies (4 members, 5 claim certificates), tamper fails closed |
| `opgrok-m4 verify concepts/bin-concept-desk` | APPENDIX parity READY: 15 of 15 checks pass; 70 docs listed; nothing copied (historical result) |
| `opgrok-sg status` (legacy CLI) | unchanged, works |
| Toolchain | rustup 1.29.1, rustc/cargo 1.85.1 (pinned in `rust-toolchain.toml`), clippy 0.1.85, rustfmt 1.8.0; paths and versions in [`ENVIRONMENT.md`](ENVIRONMENT.md) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass (0 warnings after fixing 6; one of them pre-dated the branch) |
| `cargo fmt --all -- --check` | pass (after `cargo fmt --all`, its own commit; the base 95f3e82 already had 6 unformatted hunks) |
| `tests/test_opgrok.py` (venv, offline) | pass: 61 passed, 0 failed (at base it stopped at the web section: no fastapi) |
| `tests/test_harness_contract.py` (venv, offline) | fails, as at base: line 450 `abs_path` assert, from stale Mac `/Users/...` paths in box-local `core/binaries/test-harness-for-unit-checks` (gitignored, not modified) |
| Lean (`ops/ci/lean-receipt.sh`) | `lake build --wfail` exit 0 on Lean 4.12.0; axiom audit with no `sorryAx`; C-G1, C-TB1, C-BO1 are `lean_verified` by `proofs/PROOF_RECEIPT.json` (about the Nat/List models, not the compiled Rust) |

Not done yet: Lean models over u64 (exact saturation) and a Lean-to-Rust status/constants file; HTTP feeds for Mode 1 (`m1.feed.http`) and real `feed_record_equals` checks; R2 live adapters;
the gateway (`room.*`, `memory.*`)
as code; splitting the legacy factory binaries into modes. The six APPENDIX apps are already
built; they are read-only S0 conformance fixtures, not port targets. New apps start from
`opgrok-mode-gate concept new <APP>`.
