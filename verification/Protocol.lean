import Refinement

open Aeneas Aeneas.Std Result stripe_client_core.request_strategy stripe_client_core.retry
open RequestStrategy Outcome
abbrev core.time.Duration.ticks (d : core.time.Duration) := ns d

-- Project the checked sum for the state machine. addResult excludes every
-- failure/divergence branch, and addExact specifies the result in Nat ticks.
def core.time.Duration.sum? (x y : core.time.Duration) : Option core.time.Duration :=
  Result.cases (motive := fun _ => Option core.time.Duration)
    (core.time.Duration.checked_add x y) id (fun _ _ => none) none

theorem addResult (x y : core.time.Duration) : core.time.Duration.checked_add x y = ok (x.sum? y) := by
  have h := addExact x y
  unfold core.time.Duration.sum? core.time.Duration.checked_add
  cases e : probe.core.time.Duration.checked_add x y <;> simp_all [WP.spec_vis, WP.spec_div]
  rfl

namespace Protocol
variable {R T E : Type}

def budget : RequestStrategy → Nat
  | .Retry n => n.val
  | .ExponentialBackoff n => min n.val 65
  | _ => 1

def waitFor (a : RequestStrategy) (k : Nat) : Option core.time.Duration :=
  match a, k with
  | .ExponentialBackoff _, i+1 => some (whole (2^i))
  | _, _ => none

-- The mathematical delay fits whenever the policy permits a positive retry.
theorem backoffTicks (n : U32) (k : Nat) (pos : 0 < k) (allowed : k < budget (.ExponentialBackoff n)) :
    ∃ d, waitFor (.ExponentialBackoff n) k = some d ∧ d.ticks = 2^(k-1) * 1000000000 := by
  cases k with
  | zero => omega
  | succ i =>
    have fits : 2^i < (2:Nat)^64 := by
      rw [Nat.pow_lt_pow_iff_right (by decide : 1 < 2)]
      simp only [budget] at allowed
      omega
    refine ⟨whole (2^i), rfl, ?_⟩
    simp [core.time.Duration.ticks, ns, whole]
    exact fits

theorem successRange (s : U16) : is_success s = ok (decide (200 ≤ s.val ∧ s.val < 300)) := by
  apply resultEqOk
  unfold is_success
  step*

theorem budgetBound (a : RequestStrategy) : budget a < 2^32 := by
  cases a <;> simp [budget]
  exact UScalar.hBounds _

theorem policy (a : RequestStrategy) (k : U32) (s : Option U16) (b : Option Bool) :
    a.test s b k = ok (if Retry.eligible (s.map UScalar.val) b && k.val < budget a
      then Continue (waitFor a k.val) else Stop) := by
  cases a with
  | ExponentialBackoff n =>
    rw [Refinement.backoffCorrect, Retry.checkedLimit]
    simp only [Retry.decide, Bool.and_eq_true, decide_eq_true_eq, budget]
    split_ifs
    · cases k.val with
      | zero => rfl
      | succ i =>
        have hp : 0 < 2^i := by positivity
        simp [Retry.delay, Refinement.encode, waitFor]
        split <;> simp_all
    all_goals first | rfl | grind
  | Once | Idempotent _ | Retry _ =>
    rw [Refinement.immediateCorrect _ _ _ _ (by simp)]
    rfl

def plan (a : RequestStrategy) (r : R) (k : U32) (s : Option U16) (b : Option Bool) :
    Option (Attempt R) :=
  if h : Retry.eligible (s.map UScalar.val) b ∧ k.val < budget a then
    some ⟨a, r, U32.ofNatCore (k.val+1) (by have := budgetBound a; change k.val+1 < 2^32; omega), waitFor a k.val⟩
  else none

theorem scheduled (a : RequestStrategy) (r : R) (k : U32) (s : Option U16) (b : Option Bool) :
    Attempt.schedule a r k s b = ok (plan a r k s b) := by
  have := budgetBound a
  apply resultEqOk
  unfold Attempt.schedule plan
  rw [policy]
  simp only [Bool.and_eq_true, decide_eq_true_eq]
  split <;> step*
  simp_all [UScalar.eq_equiv]

theorem initial (a : RequestStrategy) (r : R) : Attempt.start a r =
    ok (if 0 < budget a then some ⟨a, r, 1#u32, none⟩ else none) := by
  rw [Attempt.start, scheduled]
  have eligible : Retry.eligible none none = true := rfl
  have delay : waitFor a 0 = none := by cases a <;> rfl
  simp [plan, eligible, delay]
  split <;> rfl

abbrev Time := core.time.Duration

def valid (t : Time) := t.ticks < 2^64 * 1000000000

-- The runtime supplies clock readings; their conversion is extracted.
@[step] theorem ticksSpec (t : Time) : core.time.Duration.as_nanos t ⦃ x => x.val = t.ticks ⦄ := toNanos t

theorem resumeCorrect (w : Delay R) (now : Time) (_hn : valid now) (_hd : valid w.deadline) :
    w.resume now = ok (if now.ticks < w.deadline.ticks then .Err w else .Ok w.attempt) := by
  apply resultEqOk
  unfold Delay.resume
  step*

def dispatch (q : Attempt R) (now : Time) (err : E) : Next R T E :=
  match q.delay with
  | none => .Send q err
  | some delay => match now.sum? delay with
    | none => .Done (.Err err)
    | some deadline => .Wait ⟨deadline, q⟩ err

def afterFailure (p : Attempt R) (s : Option U16) (b : Option Bool) (err : E) (now : Time) : Next R T E :=
  match plan p.strategy p.request p.number s b with
  | some next => dispatch next now err
  | none => .Done (.Err err)

def step (p : Attempt R) (now : Time) : Event T E → Next R T E
  | .Success x => .Done (.Ok x)
  | .Fatal err => .Done (.Err err)
  | .Transport err => afterFailure p none none err now
  | .Rejected s b err => afterFailure p (some s) b err now

private theorem commute (q : Attempt R) (err : E) (delay : Option Time) (add : Time → Option Time) :
    (match delay with
      | none => ok (Next.Send q err)
      | some d => match add d with
        | none => ok (Next.Done (.Err err))
        | some t => ok (Next.Wait ⟨t, q⟩ err)) =
    ok (α := Next R T E) (match delay with
      | none => Next.Send q err
      | some d => match add d with
        | none => Next.Done (.Err err)
        | some t => Next.Wait ⟨t, q⟩ err) := by
  cases delay with
  | none => rfl
  | some d => simp only; cases add d <;> rfl

theorem transition (p : Attempt R) (e : Event T E) (now : Time) : p.finish e now = ok (step p now e) := by
  cases e <;> simp only [Attempt.finish, step, scheduled, bind_ok, afterFailure]
  all_goals
    split <;> rename_i h <;> simp only [h, dispatch, addResult, bind_ok]
  all_goals exact commute _ _ _ (core.time.Duration.sum? now)

-- A later send either requires no delay or was released by a valid clock reading.
def releases (q : Attempt R) (wake : Time) : Next R T E → Prop
  | .Done _ => False
  | .Send p _ => p = q
  | .Wait w _ => valid wake ∧ w.resume wake = ok (.Ok q)

theorem sumSpec (now d : Time) :
    match now.sum? d with
    | none => 2^64 * 1000000000 ≤ now.ticks + d.ticks
    | some deadline => valid deadline ∧ deadline.ticks = now.ticks + d.ticks := by
  have h := addExact now d
  rw [show probe.core.time.Duration.checked_add now d = ok (now.sum? d) from addResult now d] at h
  cases e : now.sum? d <;> rw [e] at h <;>
    simpa [WP.spec_ok, valid, core.time.Duration.ticks, and_comm] using h

theorem sumCorrect {now d deadline : Time} (hd : now.sum? d = some deadline) :
    valid deadline ∧ deadline.ticks = now.ticks + d.ticks := by
  have h := sumSpec now d
  rw [hd] at h
  exact h

theorem overflow (now d : Time) : now.sum? d = none ↔ 2^64 * 1000000000 ≤ now.ticks + d.ticks := by
  have h := sumSpec now d
  cases e : now.sum? d <;> simp [e, valid] at h ⊢ <;> omega

theorem dispatchSafe (p q : Attempt R) (now wake : Time) (err : E)
    (h : releases q wake (dispatch p now err : Next R T E)) :
    p = q ∧ ∀ d, p.delay = some d → now.ticks + d.ticks ≤ wake.ticks := by
  unfold dispatch at h
  split at h
  · simp_all [releases]
  · rename_i d he
    split at h <;> simp only [releases] at h
    · rename_i deadline hd
      have spec := sumCorrect hd
      obtain ⟨hw, hr⟩ := h
      rw [resumeCorrect (R := R) ⟨deadline, p⟩ wake hw spec.1] at hr
      split at hr <;> simp at hr
      grind

theorem advances (p q : Attempt R) (e : Event T E) (now wake : Time) (h : releases q wake (step p now e)) :
    q.strategy = p.strategy ∧ q.request = p.request ∧ q.number.val = p.number.val + 1 ∧
    q.number.val ≤ budget p.strategy ∧ q.delay = waitFor p.strategy p.number.val ∧
    (∀ d, q.delay = some d → now.ticks + d.ticks ≤ wake.ticks) := by
  cases e <;> simp [step, afterFailure, plan, releases] at h
  all_goals split_ifs at h <;> simp at h
  all_goals
    obtain ⟨same, safe⟩ := dispatchSafe _ _ _ _ _ h
    subst q
    exact ⟨rfl, rfl, U32.ofNatCore_val_eq _, by simp; omega, rfl, safe⟩

theorem noEarlySend (p q : Attempt R) (e : Event T E) (now wake : Time) (next : Next R T E)
    (h : p.finish e now = ok next) (hr : releases q wake next) (d : Time)
    (hd : waitFor p.strategy p.number.val = some d) : now.ticks + d.ticks ≤ wake.ticks := by
  rw [transition] at h
  simp at h
  subst next
  obtain ⟨_, _, _, _, delay, safe⟩ := advances _ _ _ _ _ hr
  exact safe d (delay.trans hd)

-- A prefix of sends authorized by the extracted transitions. Terminal outcomes
-- cannot extend a prefix. R includes the prepared body and idempotency header.
inductive Prefix (a : RequestStrategy) (r : R) : Nat → Attempt R → Prop where
  | first (p) : Attempt.start a r = ok (some p) → Prefix a r 1 p
  | more {i p} {X Y : Type} (q) (e : Event X Y) (now wake : Time) (next : Next R X Y) :
      Prefix a r i p → p.finish e now = ok next → releases q wake next → Prefix a r (i+1) q

theorem traceInvariant (a : RequestStrategy) (r : R) (i : Nat) (p : Attempt R)
    (h : Prefix a r i p) : p.strategy = a ∧ p.request = r ∧ p.number.val = i ∧
    1 ≤ i ∧ i ≤ budget a ∧ p.delay = waitFor a (i-1) := by
  induction h with
  | first p hp =>
    rw [initial] at hp
    split at hp <;> simp_all
    subst p
    cases a <;> simp_all [waitFor] <;> omega
  | more q e now wake next _ h hr ih =>
    rw [transition] at h
    simp at h
    subst next
    have ha := advances _ _ e now wake hr
    simp_all
    omega

-- Every nonterminal completion strictly decreases a natural number. This
-- rules out an infinite sequence of sends when the adapter completes each one.
def remaining (p : Attempt R) := budget p.strategy - p.number.val

theorem decreases (p q : Attempt R) (e : Event T E) (now wake : Time) (h : releases q wake (step p now e)) :
    remaining q < remaining p := by
  obtain ⟨same, _, inc, bound, _⟩ := advances p q e now wake h
  unfold remaining
  rw [same]
  omega

end Protocol
