# ENVIRONMENT: the Linux home of supergrok-tracn (opgrok)

This is where all new code lives. Nothing leaves the box except to the master Google Drive folder
`tracn-tools-concepts` (`tools/DRIVE-SYNC.md`); the owner's Mac (`bot:opgrok`, `developer/opgrok`) and APPENDIX
are never written, even with approval. Current rules and state: [`STATE.md`](STATE.md).

## 1. Paths (box)

| What | Path | Notes |
|---|---|---|
| Repo (branch `opgrok-modes`) | `/workspace/bot/opgrok` | stable home; `/workspace/opgrok-work/opgrok` is a symlink to it |
| Read-only baseline | `/workspace/bot/APPENDIX-baseline/APPENDIX` | `chmod -R a-w`; tools take it as `--baseline` / `SUPERGROK_BASELINE_DIR` |
| Pristine baseline copy | `/workspace/bot/APPENDIX-baseline/APPENDIX.orig` | `diff -r APPENDIX.orig APPENDIX` must be empty |
| Old paths | `/workspace/opgrok-work/{opgrok,APPENDIX,APPENDIX.orig}` | symlinks to the paths above |
| Review patch | `/workspace/opgrok-work/opgrok.patch` | `git diff 95f3e82 opgrok-modes` |
| Python venv | `/workspace/bot/opgrok/.venv` | gitignored |
| Rust toolchains | `~/.rustup`, `~/.cargo/bin` | rustup-managed; distro `/usr/bin/rustc` 1.85.1 is still there underneath |
| Lean | `~/.elan` | elan-managed |
| Lean build dir | `proofs/.lake/` | gitignored; the receipt `proofs/PROOF_RECEIPT.json` is committed |
| Plans | `/workspace/bot/plans/` | working copy of plans 01-04; plan 04, registry, 2530.html and SHIFT-LOG are also in the repo under `plans/` |
| Research briefs | `/workspace/bot/plans/research/<app>/` | pre-scaffold briefs (Cap today) |
| Done standard | `/workspace/bot/supervision/standards/DEFINITION-OF-DONE.md` | gates G1-G8; evidence in each concept's `PASS-LOG.md` |

`~/.bashrc` and `~/.profile` source `~/.cargo/env` and add `~/.elan/bin` to `PATH`.
In a non-login shell, run `export PATH="$HOME/.elan/bin:$HOME/.cargo/bin:$PATH"`.

## 2. Toolchain (installed 2026-10-03 PT)

| Tool | Version | How |
|---|---|---|
| rustup | 1.29.1 | `rustup-init` from static.rust-lang.org, sha256 checked against the published `.sha256` |
| rustc / cargo | 1.85.1 | `rust-toolchain.toml` pins `channel = "1.85.1"` (was the floating `stable`), `profile = "minimal"` |
| clippy | 0.1.85 | component in `rust-toolchain.toml` |
| rustfmt | 1.8.0-stable | component in `rust-toolchain.toml` |
| elan | 4.2.4 | release tarball, sha256 `42b94d42…1f63` checked |
| Lean / Lake | 4.12.0 / 5.0.0 | `proofs/lean-toolchain` = `leanprover/lean4:v4.12.0` |
| Python | 3.13.5 (system) | venv at `.venv` |
| venv packages | fastapi 0.115.0, starlette 0.38.6, pydantic 2.9.2, httpx 0.27.0, uvicorn 0.30.6, Jinja2 3.1.4, python-multipart 0.0.9, python-dotenv 1.2.4, jsonschema 4.26.0, pytest 9.1.1 | `pip install -r apps/web/requirements.txt jsonschema pytest` |
| jq | 1.7 | system |
| google-chrome | 154.0.8037.57 | system; frame screenshots in `supergrok_concepts.sh` |
| Pillow | 12.3.0 (system python3) | frame JPGs |
| unshare | util-linux | `unshare -rn` gives an offline network namespace for tests |

The only Python requirements file the tests use is `apps/web/requirements.txt`. `apps/` and
`tests/` are gitignored and box-local. The `_analysis/*` requirement files belong to vendored
third-party projects and are not installed.

Bumping Rust: change `channel` in `rust-toolchain.toml` and `rust-version` in `Cargo.toml` in one
commit, then rerun §4. `Cargo.lock` is gitignored (`.cargo/config.toml` falls back to MSRV-compatible
versions); `--locked` works against the local lockfile.

## 3. Rebuild

```bash
cd /workspace/bot/opgrok
export PATH="$HOME/.elan/bin:$HOME/.cargo/bin:$PATH"
B=/workspace/bot/APPENDIX-baseline/APPENDIX

cargo build --workspace --locked
ops/scripts/supergrok_concepts.sh --baseline $B   # concepts + oscillator example from pinned inputs, frames, board, gate, APPENDIX parity check
ops/ci/lean-receipt.sh                            # lake build --wfail + axiom audit -> proofs/PROOF_RECEIPT.json
./target/debug/opgrok-mode-gate proofs status     # effective Lean status per constraint (add --write [--promote])
```

## 4. Checks (exact commands)

```bash
cargo build --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings   # never --all-features on Linux: `http` is a compile_error! here
cargo fmt --all -- --check
./target/debug/opgrok-mode-gate check
SUPERGROK_BASELINE_DIR=$B ./target/debug/opgrok-mode-gate check
./target/debug/opgrok-mode-gate roadmap-md --check
env -u XAI_API_KEY unshare -rn .venv/bin/python tests/test_opgrok.py
env -u XAI_API_KEY unshare -rn .venv/bin/python tests/test_harness_contract.py
(cd $B/.. && diff -r APPENDIX.orig APPENDIX)
```

Results are in `SUPERGROK_TRACN.md` §Status.

## 5. Run each mode binary

All of these run from the repo root and are Linux-safe. None of them calls xAI.

| Mode | Binary | Example |
|---|---|---|
| 1 (known feeds) | `opgrok-m1` | `opgrok-m1 certify --intake concepts/bin-concept-desk/inputs/intake.json --manifest concepts/bin-concept-desk/inputs/feeds.json --store /tmp/store --now 2026-10-03T20:00:00-07:00` · `opgrok-m1 trace <cert-id\|pred-id\|erd-id> --store /tmp/store` |
| 1 (concept) | `bin-concept-desk` | `bin-concept-desk build --concept concepts/bin-concept-desk --now 2026-10-03T20:00:00-07:00` · `verify-pack --concept …` · `trace n.measure --concept …` |
| 2 (local compute) | `opgrok-m2` | `opgrok-m2 graph-check --graph concepts/bin-concept-desk/inputs/erd.graph.json` · `simulate --k 4 --c 0.4 --dt 0.001 --steps 10000` · `usefulness --graph … --store …` · `verify <envelope.json>` |
| 3 (xAI gateway) | `opgrok-m3` | Linux: `opgrok-m3 predict --request concepts/bin-concept-desk/inputs/m3-request.json --store concepts/bin-concept-desk/docs/out --dry-run` or `--replay concepts/bin-concept-desk/inputs/m3-reply.replay.json`. There is no live mode on Linux. |
| APPENDIX parity check (local verification) | `opgrok-m4` | `opgrok-m4 verify concepts/bin-concept-desk --baseline $B` (exit 0 APPENDIX parity READY, 2 APPENDIX parity NOT READY; `--no-write` prints only) |
| gate | `opgrok-mode-gate` | `check` · `roadmap-md [--check]` · `xai-audit` · `proofs status [--write [--promote]]` · `concept new\|pin\|layout` |
| legacy v1 | `opgrok-sg`, `opgrok-sg-harness`, `opgrok-sg-mcp` | unchanged (`opgrok-sg status`) |

## 6. No xAI on Linux

- Linux builds contain no xAI endpoint and read no xAI key. `cargo build -p opgrok-mode3-xai --features http`
  fails on Linux with a `compile_error!`. `ureq` is a macOS-only target dependency, and the live client is
  `modes/mode3-xai/src/mac_live.rs` (`#![cfg(target_os = "macos")]`). Python uses `core/toolkit/xai_mac_only.py`:
  `read_key()` returns `""` and `chat_url()` raises off darwin.
- Gate R15 scans every shipped file. `opgrok-mode-gate xai-audit` also lists gitignored box-local
  files that still name the endpoint (`apps/`, `tests/`, `ops/scripts/run*.sh`, old `core/binaries/*`, `_analysis/`).
  They are not shipped and not modified.
- **Never set or read `XAI_API_KEY` on this box.** Run the Python tests with `env -u XAI_API_KEY` and
  inside `unshare -rn` (no network). Note that `tests/test_opgrok.py:19` does
  `os.environ.setdefault("XAI_API_KEY", <placeholder literal>)` in its own process. That is a
  20-character test placeholder, not a real key, and with no network nothing can reach xAI.
- Live Mode 3 exists only in a macOS build on Dylan's Mac (`cargo build -p opgrok-mode3-xai --features http` there).
- The fourth binary, `opgrok-m4`, is the APPENDIX parity check: a Linux docs verifier whose verdict is
  "APPENDIX parity READY". It is not "PCVC Mode 4 READY", which is reserved for real PCVC readiness
  (supervision `NAMING.md`). The future Mac xAI binary is Mode 3's macOS-only live module
  (`modes/ROUTING.json` `naming_note`); it never runs on this box.
