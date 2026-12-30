import StripeClientCore.Funs
open stripe_client_core.request_strategy
open Aeneas Aeneas.Std Result
@[step] theorem delaySpec (k : U32) : backoff_seconds k ⦃ r =>
    match r with
    | none => k.val = 0 ∨ 2^64 ≤ 2^(k.val-1)
    | some d => 0 < k.val ∧ d.val = 2^(k.val-1) ∧ d.val < 2^64 ⦄ := by
  unfold backoff_seconds
  step*
  · right
    apply Nat.pow_le_pow_right (by decide)
    scalar_tac
  · have bound : 2^(k.val-1) < 2^64 := by
      rw [Nat.pow_lt_pow_iff_right (by decide : 1 < 2)]
      scalar_tac
    simp only [Nat.shiftLeft_eq, one_mul] at *
    have modEq : 2^(k.val-1) % U64.size = 2^(k.val-1) := Nat.mod_eq_of_lt (by rw [U64.size, U64.numBits]; exact bound)
    grind
