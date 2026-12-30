import Response

open Aeneas Aeneas.Std Result stripe_client_core.retry stripe_client_core.stripe_request
open stripe_client_core.request_strategy Protocol Response
namespace Authorization
variable {R T E : Type}

-- Only startup creates a permit with no previous error (the initial send).
theorem start (m : StripeMethod) (a : RequestStrategy) (r : R) :
    Ready.start E m a r = ok (if 0 < budget a then
      some ⟨m, ⟨a, r, 1#u32, none⟩, none⟩ else none) := by
  unfold Ready.start
  rw [initial]
  split <;> simp [core.option.Option.map,
    Ready.start.closure.Insts.CoreOpsFunctionFnOnceTupleAttemptReady.call_once]

private theorem deadlineValid (p : Attempt R) (e : Event T E) (now : Time) (d : Delay R) (err : E)
    (h : Protocol.step p now e = .Wait d err) : valid d.deadline := by
  cases e <;> simp only [Protocol.step, afterFailure, Protocol.dispatch] at h
  all_goals repeat' first | contradiction | split at h
  all_goals
    rename_i deadline hd
    cases h
    exact (sumCorrect hd).1

-- Finish must pass the extracted transition through the replay gate. In particular,
-- a retry carries both the original method and the latest error to dispatch.
def decision (f : InFlight R) (e : Event T E) (now : Time) : Action R T E :=
    match Protocol.step f.attempt now e with
      | .Done result => .Done result
      | .Send p err => if allowed f.method now then .Send ⟨f.method, p, some err⟩ else .Done (.Err err)
      | .Wait d err => if allowed f.method now && allowed f.method d.deadline then
          .Wait ⟨f.method, d, err⟩ else .Done (.Err err)

theorem finish (f : InFlight R) (e : Event T E) (now : Time) (h : valid now) :
    f.finish e now = ok (decision f e now) := by
  simp only [decision, InFlight.finish, transition, bind_ok, Action.checked]
  cases he : Protocol.step f.attempt now e with
  | Done r => simp [terminal]
  | Send p err => simp only [immediate _ _ _ _ h]; split <;> simp
  | Wait d err => simp only [scheduled _ _ _ _ h (deadlineValid _ _ _ _ _ he)]; split <;> simp

-- A wakeup is not itself permission to release the native request.
theorem advance (w : Waiting R E) (now : Time) (h : valid now) (hd : valid w.delay.deadline) :
    Waiting.advance T w now = ok (if allowed w.method now then
      if now.ticks < w.delay.deadline.ticks then
        if allowed w.method w.delay.deadline then .Wait w else .Done (.Err w.error)
      else .Send ⟨w.method, w.delay.attempt, some w.error⟩
      else .Done (.Err w.error)) := by
  unfold Waiting.advance
  rw [resumeCorrect _ _ h hd]
  split <;> simp only [bind_ok, Action.checked, immediate _ _ _ _ h, scheduled _ _ _ _ h hd]
  all_goals cases allowed w.method now <;> cases allowed w.method w.delay.deadline <;> rfl

-- No assumption about Clone is needed to rule out dispatch at or past expiry.
theorem expired (clone : core.clone.Clone R) (p : Attempt R) (err : E) (now : Time)
    (h : valid now) (late : 86400000000000 ≤ now.ticks) :
    Ready.dispatch clone ⟨.Post, p, some err⟩ now = ok (.Err err) := by
  simp [Ready.dispatch, window _ now h, allowed, Nat.not_lt.mpr late]

-- Native cloning is an explicit transport assumption, not an unconditional axiom.
theorem dispatch (clone : core.clone.Clone R) (permit : Ready R E) (now : Time)
    (h : valid now) (same : clone.clone permit.attempt.request = ok permit.attempt.request) :
    Ready.dispatch clone permit now = ok (match permit.last_error with
      | some err => if allowed permit.method now then
          .Ok (⟨permit.method, permit.attempt⟩, permit.attempt.request) else .Err err
      | none => .Ok (⟨permit.method, permit.attempt⟩, permit.attempt.request)) := by
  unfold Ready.dispatch
  cases permit.last_error <;> simp only [same, window _ now h, bind_ok]
  split <;> simp

end Authorization
