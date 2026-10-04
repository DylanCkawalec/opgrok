# proofs/ — Lean constraint plan for supergrok-tracn

**Status: nothing in this folder has been machine-checked.** The box this was written on
has no Lean toolchain (an attempt to install `elan` was blocked by the environment's
safety review, so it was not retried). Every entry in `CONSTRAINTS.json` is therefore
`runtime_checked` or `lean_stated` — never `lean_verified`. `opgrok-mode-gate check`
refuses `lean_verified` unless `proofs/lake-build.log` records a successful build.

## How a Lean constraint binds to Rust

1. **State the model.** A Lean definition mirrors the Rust function over `Nat`/`List`
   (`refill`, `backoff`, `edgesClosed`). Keep it pure and small; core Lean only.
2. **Prove the bound** (`refill_le_cap`, `backoff_le_cap`, `edgesClosed_sound`).
3. **Register it** in `CONSTRAINTS.json`: constraint id, circuit, Rust symbol, Lean file +
   theorem, and the Rust tests that check the same property on concrete values.
4. **Run it in the envelope.** The circuit records a `ConstraintCheck { constraint_id,
   holds, proof_status }` on every run. `proof_status` comes from the manifest: the run
   checks the instance, the theorem (once built) covers the model.
5. **Promote** a constraint to `lean_verified` only after `lake build` passes; commit the
   log as `proofs/lake-build.log`.

What this does *not* give you: the Lean proof is about the model, not the compiled Rust.
Closing that gap needs either extraction (Lean → C/Rust) or a translation-validation
step (e.g. Aeneas/Charon over the Rust MIR). That is a later roadmap item.

## Build (when a toolchain is available)

```bash
cd proofs
lake build 2>&1 | tee lake-build.log
```
