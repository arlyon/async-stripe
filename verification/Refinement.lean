import Backoff
import Duration
import Retry

open Aeneas Aeneas.Std Result stripe_client_core.request_strategy
open RequestStrategy Outcome
set_option maxHeartbeats 3000000

-- Use Aeneas total-correctness tactics without weakening our exact-result theorems.
theorem resultEqOk {α : Type} {x : Result α} {v : α} (h : x ⦃ y => y = v ⦄) : x = ok v := by
  cases x <;> simp_all [WP.spec_ok, WP.spec_vis, WP.spec_div]

namespace Refinement

def encode : Retry.Decision → Outcome
  | .stop => Stop
  | .send 0 => Continue none
  | .send (t+1) => Continue (some (whole (t+1)))

theorem statusCorrect (s : Std.U16) :
    retryable_status s = ok (Retry.eligible (some s.val) none) := by
  unfold retryable_status
  split <;> try rfl
  split_ifs <;> congr 1 <;> apply Bool.eq_iff_iff.mpr <;>
    simp_all [Retry.eligible, UScalar.eq_equiv]
  all_goals simp only [UScalar.val] at *; norm_num at *; omega

theorem eligibleCorrect (s : Option Std.U16) (b : Option Bool) :
    eligible s b = ok (Retry.eligible (s.map UScalar.val) b) := by
  rcases b with _ | (_ | _) <;> cases s <;>
    simp [eligible, statusCorrect, Retry.eligible, stripe_client_core.retry.is_success, massert]
  split <;> simp_all

-- Normalize the extracted monadic gate once, before reasoning about any strategy.
local macro "open_strategy" : tactic => `(tactic| (
  unfold RequestStrategy.test
  simp only [eligibleCorrect, bind_ok, Option.map_none, show Retry.eligible none none = true from rfl, ↓reduceIte]))

theorem gate (a : RequestStrategy) (s : Option Std.U16) (b : Option Bool) (k : Std.U32) :
    a.test s b k = if Retry.eligible (s.map UScalar.val) b then a.test none none k else ok Stop := by
  open_strategy

theorem sendCorrect (n k : Std.U32) :
    (ExponentialBackoff n).test none none k = ok (encode (Retry.checked n.val k.val true)) := by
  open_strategy
  simp only [Retry.checked, Retry.decide, Bool.true_and, decide_eq_true_eq]
  have zero : (0#uscalar : Std.U32).val = 0 := rfl
  split <;> simp_all [UScalar.eq_equiv]
  · split <;> simp_all [Retry.delay, encode]
  · rename_i _ hn
    by_cases lt : k.val < n.val
    · have hd : Retry.delay k.val = 2 ^ (k.val - 1) := by
        cases h : k.val <;> simp_all [Retry.delay]
      have pos : 0 < 2 ^ (k.val - 1) := by positivity
      simp only [lt, ↓reduceIte, hd, core.time.Duration.from_secs]
      have h := delaySpec k
      cases he : backoff_seconds k <;> simp_all [WP.spec_vis, WP.spec_div, WP.spec_ok]
      rename_i r
      cases r <;> simp_all [fromWhole, encode]
      · rw [ite_eq_right (Nat.not_lt.mpr h)]
      · have fits := h.2.2
        rw [h.2.1] at fits
        rw [ite_eq_left fits]
        split <;> simp_all
    · simp [lt, encode]

-- Equality to `ok` excludes arithmetic failure and divergence in the extracted decision.
theorem backoffCorrect (n k : Std.U32) (s : Option Std.U16) (b : Option Bool) :
    (ExponentialBackoff n).test s b k =
      ok (encode (Retry.checked n.val k.val (Retry.eligible (s.map UScalar.val) b))) := by
  rw [gate, sendCorrect]
  cases Retry.eligible (s.map UScalar.val) b
  · simp [Retry.checkedLimit, Retry.terminal, encode]
  · rfl

theorem immediateCorrect (a : RequestStrategy) (k : Std.U32) (s : Option Std.U16) (b : Option Bool)
    (ha : ∀ n, a ≠ ExponentialBackoff n) :
    a.test s b k = ok (if Retry.eligible (s.map UScalar.val) b &&
        k.val < (match a with | .Retry n => n.val | _ => 1)
      then Continue none else Stop) := by
  rw [gate]
  cases Retry.eligible (s.map UScalar.val) b
  · rfl
  simp only [Bool.true_and, decide_eq_true_eq, ↓reduceIte]
  have zero : (0#uscalar : Std.U32).val = 0 := rfl
  open_strategy
  cases a with
  | ExponentialBackoff n => exact (ha n rfl).elim
  | Once | Idempotent _ | Retry _ =>
    simp_all
    split <;> simp_all [UScalar.eq_equiv] <;> split <;> rfl

end Refinement
