import StripeClientCore.Funs
import Retry
import Duration

open Aeneas Aeneas.Std Result stripe_client_core.request_strategy
open RequestStrategy Outcome

-- Negative control for 78427f35. `pow` here has Rust's overflow-checking semantics.
-- The actual optimized build is checked separately by backoff_bounds.rs.
theorem overflowBoundary :
    (ExponentialBackoff 66#u32).test none none 64#u32 =
        ok (Continue (some (whole (2^63)))) ∧
    (ExponentialBackoff 66#u32).test none none 65#u32 = fail .integerOverflow ∧
    Retry.checked 66 65 true = .stop := by
  have zero : (0#uscalar : Std.U32).val = 0 := rfl
  have sub64 : (64#u32 - 1#u32 : Result Std.U32) = ok 63#u32 := rfl
  have sub65 : (65#u32 - 1#u32 : Result Std.U32) = ok 64#u32 := rfl
  refine ⟨?_, ?_, by decide⟩
  all_goals
    unfold RequestStrategy.test
    simp [calculate_backoff, core.num.U64.pow, core.time.Duration.from_secs, fromWhole]
    split <;> simp_all
