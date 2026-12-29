import StripeClientCore.Funs
open Aeneas Aeneas.Std Result stripe_client_core.prepare stripe_client_core.request_strategy
namespace Materialize
set_option maxHeartbeats 1500000

def fits (s : String) := (utf8Bytes s).length ≤ Usize.max

theorem viewExact (s : String) (h : fits s) : text (view s) = s := by
  unfold view text
  rw [Slice.from_val, List.take_of_length_le h]
  simp only [utf8Bytes, List.map_map, Function.comp_def, UScalar.val]
  simp [String.fromUTF8!, s.isValidUTF8]

def trim (s : String) := String.ofList (s.toList.dropWhile (· == '/'))

def keyFor (s : RequestStrategy) (fresh : Option IdempotencyKey) :=
  match s with
  | .Once => none
  | .Idempotent k => some k
  | _ => fresh

variable {F : Type} (gen : core.ops.function.FnOnce F Unit (Option IdempotencyKey))

theorem select (s : RequestStrategy) (f : F) (k : Option IdempotencyKey)
    (fresh : gen.call_once f () = ok k) :
    RequestStrategy.select_key gen s f = ok (keyFor s k) := by
  cases s <;> simp [RequestStrategy.select_key, RequestStrategy.identity, keyFor,
    IdempotencyKey.Insts.CoreCloneClone.clone, alloc.string.String.Insts.CoreCloneClone.clone, fresh]

def target (p : Plan) := p.config.base ++ "/v1/" ++ trim p.request.path ++
  match p.request.query with | none => "" | some q => "?" ++ q

theorem build (p : Plan) (a : Option String) (s : Option RequestStrategy) (t : Option core.time.Duration)
    (f : F) (k : Option IdempotencyKey) (fresh : gen.call_once f () = ok k)
    (path : fits p.request.path) (normalized : fits (trim p.request.path))
    (query : ∀ q, p.request.query = some q → fits q) :
    materialize gen p a s t f = ok {
      plan := { p with account := a.or p.account, strategy := s.getD p.strategy, timeout := t.or p.timeout },
      url := target p, key := keyFor (s.getD p.strategy) k } := by
  have resolved : resolve p a s t = ok { p with
      account := a.or p.account, strategy := s.getD p.strategy, timeout := t.or p.timeout } := by
    cases a <;> cases s <;> cases t <;> simp [resolve]
  have prefixEq : text (toStr "/v1/") = "/v1/" := by decide +kernel
  have hp : text (view (trim p.request.path)) = trim p.request.path := viewExact _ normalized
  unfold trim at hp
  cases eq : p.request.query <;>
    simp [materialize, resolved, select gen _ _ _ fresh, alloc.string.String.Insts.CoreCloneClone.clone,
      alloc.string.String.push_str, alloc.string.String.push, alloc.string.String.as_str,
      alloc.string.String.Insts.CoreOpsDerefDerefStr.deref, prepare.relative_path, prefixEq,
      viewExact _ path, hp, target, trim, eq]
  rw [viewExact _ (query _ eq)]
  simp [String.push_eq_append, String.append_assoc]

private theorem optional (s : Option String) : optional_header s = ok (s.map view) := by
  cases s <;> simp [optional_header, alloc.string.String.as_str]

theorem fields (r : PreparedRequest) : r.fields = ok (Array.make 7#usize [
    (toStr "authorization", some (view r.plan.config.auth)),
    (toStr "user-agent", some (view r.plan.config.agent)),
    (toStr "stripe-version", some (view r.plan.config.version)),
    (toStr "client-id", r.plan.config.client.map view),
    (toStr "stripe-account", r.plan.account.map view),
    (toStr "idempotency-key", r.key.map view),
    (toStr "content-type", r.plan.request.body.map fun _ => toStr "application/x-www-form-urlencoded")]) := by
  cases hk : r.key <;> cases hb : r.plan.request.body <;>
    simp [PreparedRequest.fields, optional, hk, hb, IdempotencyKey.as_str,
      alloc.string.String.Insts.CoreOpsDerefDerefStr.deref, alloc.string.String.as_str]

theorem parts (r : PreparedRequest) : r.method = ok r.plan.request.method ∧
    PreparedRequest.impl.url r = ok (view r.url) ∧ r.body = ok (r.plan.request.body.map view) ∧
    r.into_parts = ok (r.plan.request.body, r.plan.strategy, r.plan.timeout) :=
  ⟨rfl, rfl, optional _, rfl⟩
end Materialize
