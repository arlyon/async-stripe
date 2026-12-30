import Protocol
import Pages

open Aeneas Aeneas.Std Result stripe_client_core.retry stripe_client_core.response
open stripe_client_core.stripe_request Protocol
namespace Response
variable {R T E : Type}

theorem classification (s : U16) (hint : Option Bool) (invalid : Bool) :
    classify s hint invalid = ok (if 200 ≤ s.val ∧ s.val < 300 then .Deliver
        else if invalid && hint != some true then .Malformed else .Reject s hint) := by
  unfold classify
  simp only [successRange, bind_ok, decide_eq_true_eq]
  grind

-- A body failure must not erase a known success or a veto. Without either,
-- the existing transport retry policy still applies, independent of body bytes.
theorem interruption (s : U16) (hint : Option Bool) (err : E) :
    interrupted T ⟨s, hint⟩ err = ok (if (200 ≤ s.val ∧ s.val < 300) ∨ hint = some false
      then .Fatal err else .Transport err) := by
  simp only [interrupted, successRange, bind_ok, decide_eq_true_eq]
  rcases hint with _ | (_ | _) <;> simp <;> split <;> simp_all

-- Compose the classification with the public transition, for every strategy,
-- remaining budget and clock reading, not just an isolated parser decision.
theorem noReplay (f : InFlight R) (s : U16) (hint : Option Bool) (err : E) (now : Time)
    (stop : (200 ≤ s.val ∧ s.val < 300) ∨ hint = some false) :
    (do let e ← interrupted T ⟨s, hint⟩ err; f.finish e now) = ok (.Done (.Err err)) := by
  simp only [interruption, ite_eq_left stop, bind_ok, InFlight.finish, transition, Protocol.step,
    Action.checked, Next.check]

def allowed (method : StripeMethod) (t : Time) : Bool :=
  match method with
  | .Post => decide (t.ticks < 24 * 60 * 60 * 1000000000)
  | _ => true

theorem window (method : StripeMethod) (now : Time) (_h : valid now) :
    within_window method now = ok (allowed method now) := by
  apply resultEqOk
  unfold within_window allowed
  step*

theorem immediate (p : Attempt R) (err : E) (m : StripeMethod) (now : Time) (h : valid now) :
    (Next.Send p err : Next R T E).check m now =
      ok (if allowed m now then .Send p err else .Done (.Err err)) := by
  simp only [Next.check, window m now h, bind_ok]
  split <;> rfl

theorem scheduled (w : Delay R) (err : E) (m : StripeMethod) (now : Time)
    (h : valid now) (hd : valid w.deadline) :
    (Next.Wait w err : Next R T E).check m now = ok
      (if allowed m now && allowed m w.deadline then .Wait w err else .Done (.Err err)) := by
  simp only [Next.check, window m now h, window m w.deadline hd, bind_ok]
  cases allowed m now <;> cases allowed m w.deadline <;> rfl

theorem lateWake (w : Delay R) (err : E) (wake : Time) (h : valid wake)
    (hd : valid w.deadline) (late : 86400000000000 ≤ wake.ticks) :
    (Next.Wait w err : Next R T E).check .Post wake = ok (.Done (.Err err)) := by
  rw [scheduled w err .Post wake h hd]
  simp [allowed, Nat.not_lt.mpr late]

theorem terminal (result : core.result.Result T E) (m : StripeMethod) (now : Time) :
    (Next.Done result : Next R T E).check m now = ok (.Done result) := by rfl

-- A window check cannot manufacture a send. Thus all releases still satisfy
-- the existing request identity, attempt budget and timing invariants.
theorem restricted (next checked : Next R T E) (m : StripeMethod) (now wake : Time)
    (q : Attempt R) (h : valid now) (hd : ∀ w e, next = .Wait w e → valid w.deadline)
    (hc : next.check m now = ok checked) (hr : releases q wake checked) : checked = next := by
  cases next with
  | Send p err => rw [immediate p err m now h] at hc; split at hc <;> simp at hc <;> subst checked <;> simp_all [releases]
  | Wait w err => rw [scheduled w err m now h (hd w err rfl)] at hc; split at hc <;> simp at hc <;> subst checked <;> simp_all [releases]
  | Done r => rw [terminal] at hc; simp_all

-- A retry cannot advance the page cursor: each authorized attempt has the
-- exact prepared request. Only delivery is allowed to drain a decoded page.
theorem pageReplay (request : stripe_client_core.prepare.Plan) (i : Nat)
    (p : Attempt stripe_client_core.prepare.Plan) (h : Prefix request.strategy request i p)
    (items : List T) (more : Bool) :
    p.request.request = request.request ∧ p.request.config = request.config ∧
    p.request.account = request.account ∧ i ≤ budget request.strategy ∧
    Pages.drain more items = ok (items, if more then .Fetch else .End) := by
  obtain ⟨_, same, _, _, bound, _⟩ := traceInvariant _ _ _ _ h
  rw [same]
  exact ⟨rfl, rfl, rfl, bound, Pages.ordered more items⟩

end Response
