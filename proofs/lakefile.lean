import Lake
open Lake DSL

-- supergrok-tracn constraint proofs. Core Lean only (no Mathlib) so a cold
-- `lake build` stays small. Built by ops/ci/lean-receipt.sh (lake build --wfail), which writes PROOF_RECEIPT.json.
package «supergrok-tracn-proofs» where

@[default_target]
lean_lib SupergrokTracn where
