# proofs/ — Lean constraint plan for supergrok-tracn

**Status: nothing in this folder has been machine-checked.** The box this was written on
has no Lean toolchain (an attempt to install `elan` was blocked by the environment's
safety review, so it was not retried). Every entry in `CONSTRAINTS.json` is therefore
`runtime_checked` or `lean_stated` — never `lean_verified`. `opgrok-mode-gate check`
refuses `lean_verified` unless `proofs/PROOF_RECEIPT.json` proves it (rule R9, below).

## How a Lean constraint binds to Rust

1. **State the model.** A Lean definition mirrors the Rust function over `Nat`/`List`
   (`refill`, `backoff`, `edgesClosed`). Keep it pure and small; core Lean only.
2. **Prove the bound** (`refill_le_cap`, `backoff_le_cap`, `edgesClosed_sound`).
3. **Register it** in `CONSTRAINTS.json`: constraint id, circuit, Rust symbol, Lean file +
   theorem, and the Rust tests that check the same property on concrete values.
4. **Run it in the envelope.** The circuit records a `ConstraintCheck { constraint_id,
   holds, proof_status }` on every run. `proof_status` comes from the manifest: the run
   checks the instance, the theorem (once built) covers the model.
5. **Promote by receipt, never by hand.** `ops/ci/lean-receipt.sh` runs `lake build --wfail`
   (a `sorry` is a warning, so a plain `lake build` would pass it). It then runs `#print axioms` for every
   theorem named in `CONSTRAINTS.json` and writes `PROOF_RECEIPT.json`, which records both exit
   codes, the axioms of each theorem, and the sha256 of every `.lean` file and build input.
   `opgrok-mode-gate proofs status --write --promote` then sets `lean_verified` where the receipt
   holds. Gate R9 refuses `lean_verified` when the receipt is missing, the build was not `--wfail`,
   either step failed, a theorem uses `sorryAx` or an axiom not in `propext`, `Quot.sound` and
   `Classical.choice` (plus a constraint's own `lean.permitted_axioms`), or when the proof file, its
   `lean.imports` or a build input has changed since the receipt. That last case is a demotion, which
   `proofs status --write` applies. A log line such as "Build completed successfully" proves nothing.
   The receipt has no timestamp, so `git diff --exit-code proofs/PROOF_RECEIPT.json` after a rebuild detects a hand-edited receipt.

What this does *not* give you: the Lean proof is about the model, not the compiled Rust.
Closing that gap needs either extraction (Lean → C/Rust) or a translation-validation
step (e.g. Aeneas/Charon over the Rust MIR). That is a later roadmap item.

## Build (when a toolchain is available)

```bash
ops/ci/lean-receipt.sh                                   # exit 0 only if build + audit pass
./target/debug/opgrok-mode-gate proofs status            # effective status per constraint
./target/debug/opgrok-mode-gate proofs status --write --promote
```
