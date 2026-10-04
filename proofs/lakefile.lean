import Lake
open Lake DSL

-- supergrok-tracn constraint proofs. Core Lean only (no Mathlib) so a cold
-- `lake build` stays small. NOT yet built in this tree: no Lean toolchain on the box.
package «supergrok-tracn-proofs» where

@[default_target]
lean_lib SupergrokTracn where
