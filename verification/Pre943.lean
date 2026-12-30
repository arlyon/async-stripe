import StripeClientCore.Funs
import Retry
import Duration

open Aeneas Aeneas.Std Result stripe_client_core.request_strategy

-- A concrete counterexample, not just a failure to discharge the general theorem.
theorem pre943Delayed :
    (RequestStrategy.ExponentialBackoff 1#u32).test none none 0#u32 =
      ok (Outcome.Continue (some (whole 1))) ∧
    Retry.checked 1 0 true = .send 0 := by
  constructor
  · unfold RequestStrategy.test
    simp [calculate_backoff, core.num.U64.pow, core.time.Duration.from_secs, fromWhole]
    split <;> rfl
  · rfl
