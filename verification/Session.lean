import StripeClientCore.Funs
open Aeneas Aeneas.Std Result stripe_client_core.pagination
namespace SessionProof
variable {P O V : Type} (store : CursorParams P)

theorem direction (search backward : Bool) : cursor_field search backward = ok
    (if search then toStr "page" else if backward then toStr "ending_before" else toStr "starting_after") := by
  cases search <;> cases backward <;> rfl

theorem current (s : Session P O) : Session.current store s =
    ok (s.path.map fun path => (path, s.params, s.overrides)) := by
  cases h : s.path <;> simp [Session.current, h]

-- Storage is parametric. The only dictionary law needed is single-key insertion.
structure Dictionary (P V : Type) (store : CursorParams P) where
  lookup : P → Str → Option V
  string : String → V
  insert : ∀ p field token, ∃ p', store.put p field token = ok p' ∧
    ∀ k, lookup p' k = if k = field then some (string token) else lookup p k

variable (dict : Dictionary P V store)

theorem next (s : Session P O) (path token : String) (active : s.path = some path) :
    ∃ t, Session.follow store s true (some token) false = ok t ∧
      t.path = some path ∧ t.field = s.field ∧ t.overrides = s.overrides ∧
      ∀ k, dict.lookup t.params k = if k = s.field then some (dict.string token) else dict.lookup s.params k := by
  obtain ⟨p', hp, lookup⟩ := dict.insert s.params s.field token
  exact ⟨{s with params := p'}, by simp [Session.follow, active, continuation, hp], active, rfl, rfl, lookup⟩

theorem stop (s : Session P O) (more repeated : Bool) (token : Option String)
    (h : more = false ∨ repeated = true ∨ token = none ∨ s.path = none) :
    Session.follow store s more token repeated = ok {s with path := none} := by
  cases s with
  | mk path params overrides field =>
    cases path <;> cases more <;> cases repeated <;> simp_all [Session.follow, continuation]

-- Arbitrarily many successful, continuing responses; failures/cancellation do
-- not call follow. The history contains consumed tokens, not buffered pages.
inductive Reach (store : CursorParams P) (start : Session P O) : List String → Session P O → Prop
  | initial : Reach store start [] start
  | step {xs s t token} : Reach store start xs s →
      Session.follow store s true (some token) false = ok t → Reach store start (token :: xs) t

theorem preserved {start s : Session P O} {xs : List String} {path : String}
    (active : start.path = some path) (trace : Reach store start xs s) :
    s.field = start.field ∧ s.overrides = start.overrides ∧
    Session.current store s = ok (some (path, s.params, start.overrides)) ∧
    ∀ k, dict.lookup s.params k = if k = start.field ∧ xs ≠ [] then xs.head?.map dict.string
      else dict.lookup start.params k := by
  induction trace with
  | initial => simp [current, active]
  | @step xs prev t token _ move ih =>
    obtain ⟨field, overrides, req, before⟩ := ih
    have hp : prev.path = some path := by
      rw [current] at req
      cases e : prev.path <;> simp_all
    obtain ⟨nextState, result, same, dir, cfg, after⟩ := next store dict prev path token hp
    rw [result] at move
    simp only [ok.injEq] at move
    subst t
    refine ⟨dir.trans field, cfg.trans overrides, by simp [current, same, cfg, overrides], ?_⟩
    intro k
    rw [after, field, before]
    split <;> simp_all
end SessionProof
