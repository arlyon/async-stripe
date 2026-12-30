import Headers
import Authorization
import Materialize

open Aeneas Aeneas.Std Result stripe_client_core.retry stripe_client_core.response
open stripe_client_core.prepare stripe_client_core.request_strategy Protocol Headers
namespace Replay
variable {R T E : Type}

def outcome (s : U16) (xs : List Field) (bad : Bool) (body : T) (err : E) : Event T E :=
  if 200 ≤ s.val ∧ s.val < 300 then .Success body
  else if bad && guidance xs != some true then .Fatal err
  else .Rejected s (guidance xs) err

-- No header validity, order, uniqueness or response encoding precondition.
theorem complete (f : InFlight R) (s : U16) (xs : List Field) (bad : Bool)
    (body : T) (err : E) (now : Time) :
    (do let head ← readFields s xs
        let e ← completed head bad body err
        f.finish e now) = f.finish (outcome s xs bad body err) now := by
  simp [parse, completed, Response.classification, outcome]
  split_ifs <;> simp

-- Interpret every raw field list through the actual authorization transition.
-- Interrupted bodies have no decoded payload. No hint is transport fallback.
open Authorization (decision)

theorem authorize (f : InFlight R) (s : U16) (xs : List Field) (bad : Bool)
    (body : T) (err : E) (now : Time) (clock : valid now) :
    (do let head ← readFields s xs
        let e ← completed head bad body err
        f.finish e now) = ok (decision f (outcome s xs bad body err) now) := by
  rw [complete, Authorization.finish _ _ _ clock]

theorem authorizeInterrupted (f : InFlight R) (s : U16) (xs : List Field)
    (err : E) (now : Time) (clock : valid now) :
    (do let head ← readFields s xs
        let e ← interrupted T head err
        f.finish e now) = ok (decision f (if (200 ≤ s.val ∧ s.val < 300) ∨ guidance xs = some false
          then .Fatal err else .Transport err) now) := by
  simp [parse, Response.interruption, Authorization.finish _ _ _ clock]

theorem interruptedVeto (f : InFlight R) (s : U16) (xs : List Field) (err : E) (now : Time)
    (veto : ∃ p ∈ xs, matchesHint p false = true) :
    (do let head ← readFields s xs
        let e ← interrupted T head err
        f.finish e now) = ok (.Done (.Err err)) := by
  have stop : guidance xs = some false := by simp [guidance, List.any_eq_true, veto]
  simp [parse, stop, Response.interruption, InFlight.finish, transition, Protocol.step, Action.checked, Next.check]

theorem completeVeto (f : InFlight R) (s : U16) (xs : List Field) (bad : Bool)
    (body : T) (err : E) (now : Time) (veto : ∃ p ∈ xs, matchesHint p false = true) :
    (do let head ← readFields s xs
        let e ← completed head bad body err
        f.finish e now) = ok (.Done (if 200 ≤ s.val ∧ s.val < 300 then .Ok body else .Err err)) := by
  have stop : guidance xs = some false := by simp [guidance, List.any_eq_true, veto]
  rw [complete]
  unfold outcome
  split_ifs <;> simp [InFlight.finish, transition, Protocol.step, afterFailure, plan,
    Retry.eligible, stop, Action.checked, Next.check]

-- The concrete materialized identity, query, configuration and body survive
-- every reachable prefix, not just adjacent attempts.
theorem identity {F : Type} (gen : core.ops.function.FnOnce F Unit (Option IdempotencyKey))
    (p : Plan) (a : Option String) (s : Option RequestStrategy) (t : Option Time)
    (f : F) (k : Option IdempotencyKey) (fresh : gen.call_once f () = ok k)
    (path : Materialize.fits p.request.path) (normalized : Materialize.fits (Materialize.trim p.request.path))
    (query : ∀ q, p.request.query = some q → Materialize.fits q)
    (r : PreparedRequest) (built : materialize gen p a s t f = ok r)
    (i : Nat) (attempt : Attempt PreparedRequest) (trace : Prefix r.plan.strategy r i attempt) :
    attempt.request.plan.request = p.request ∧ attempt.request.plan.config = p.config ∧
    attempt.request.plan.account = a.or p.account ∧ attempt.request.plan.timeout = t.or p.timeout ∧
    attempt.strategy = s.getD p.strategy ∧ attempt.request.url = Materialize.target p ∧
    attempt.request.key = Materialize.keyFor (s.getD p.strategy) k := by
  obtain ⟨strategy, same, _⟩ := traceInvariant _ _ _ _ trace
  rw [Materialize.build gen p a s t f k fresh path normalized query] at built
  simp only [ok.injEq] at built
  rw [strategy, same, ← built]
  exact ⟨rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩
end Replay
