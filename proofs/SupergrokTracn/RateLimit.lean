/-
  C-TB1 and C-BO1 — Nat models of `opgrok_mode3_xai::limiter::{refill, backoff_delay}`.
  The Rust functions use saturating u64 arithmetic; saturation only lowers the
  pre-`min` value, so the `≤ cap` bound is the same statement.
  STATUS: see proofs/PROOF_RECEIPT.json (ops/ci/lean-receipt.sh: lake build --wfail + axiom audit).
  The theorem is about this model, not the compiled Rust.
-/
namespace SupergrokTracn

/-- `refill tokens cap rate dt = min cap (tokens + rate * dt)` -/
def refill (tokens cap rate dt : Nat) : Nat := min cap (tokens + rate * dt)

theorem refill_le_cap (tokens cap rate dt : Nat) : refill tokens cap rate dt ≤ cap := by
  unfold refill
  exact Nat.min_le_left _ _

/-- Taking a token from a bucket that is within capacity keeps it within capacity. -/
theorem take_le_cap (tokens cap cost : Nat) (h : tokens ≤ cap) : tokens - cost ≤ cap :=
  Nat.le_trans (Nat.sub_le _ _) h

/-- `backoff base cap n = min cap (base * 2^n)` -/
def backoff (base cap n : Nat) : Nat := min cap (base * 2 ^ n)

theorem backoff_le_cap (base cap n : Nat) : backoff base cap n ≤ cap := by
  unfold backoff
  exact Nat.min_le_left _ _

end SupergrokTracn
