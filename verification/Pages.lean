import StripeClientCore.Funs

open Aeneas Aeneas.Std Result stripe_client_core.pagination stripe_client_core.prepare
open stripe_client_core.request_strategy

namespace Pages
variable {T : Type}

-- `front` is the result of removing the front item from the response queue.
theorem buffered (x : T) (more : Bool) : advance (some x) more = ok (.Yield x) := by rfl

theorem exhausted (more : Bool) : advance (T := T) none more =
    ok (if more then .Fetch else .End) := by cases more <;> rfl

theorem cursor (more seen : Bool) (token : Option T) :
    continuation more token seen = ok (if more && !seen then token else none) := by
  cases more <;> cases seen <;> rfl

theorem direction (back : Bool) (first last : Option T) :
    list_edge back first last = ok (if back then first else last) := by cases back <;> rfl

-- Interpret the actual extracted decision for every item and at the page boundary.
-- Model FIFO storage as a list. The driver supplies the next page only on Fetch.
def drain (more : Bool) : List T → Result (List T × Action T)
  | [] => do
      let a ← advance none more
      ok ([], a)
  | x :: xs => do
      let a ← advance (some x) more
      match a with
      | .Yield y =>
        let rest ← drain more xs
        ok (y :: rest.1, rest.2)
      | _ => ok ([], a)

theorem ordered (more : Bool) (xs : List T) : drain more xs =
    ok (xs, if more then .Fetch else .End) := by
  induction xs with
  | nil => simp [drain, exhausted]
  | cons x xs ih => simp [drain, buffered, ih]

-- An arbitrary finite sequence of continuing responses followed by a final
-- response. This includes empty intermediate search pages and repeated items.
def traverse (last : List T) : List (List T) → Result (List T)
  | [] => do
      let p ← drain false last
      ok p.1
  | page :: rest => do
      let p ← drain true page
      match p.2 with
      | .Fetch =>
        let tail ← traverse last rest
        ok (p.1 ++ tail)
      | _ => ok p.1

theorem traversal (last : List T) (pages : List (List T)) :
    traverse last pages = ok (pages.flatten ++ last) := by
  induction pages with
  | nil => simp [traverse, ordered]
  | cons page rest ih => simp [traverse, ordered, ih]

-- No override can change the method, path, query, body, authentication,
-- version or client. All three override axes are independent.
theorem preparation (p : Plan) (account : Option String) (strategy : Option RequestStrategy)
    (timeout : Option core.time.Duration) :
    resolve p account strategy timeout = ok {
      config := p.config, request := p.request,
      account := account.or p.account,
      strategy := strategy.getD p.strategy,
      timeout := timeout.or p.timeout } := by
  cases account <;> cases strategy <;> cases timeout <;> simp [resolve]

theorem identity (s : RequestStrategy) : s.identity = ok (match s with
    | .Once => Identity.Omit
    | .Idempotent key => Identity.Reuse key
    | .Retry _ | .ExponentialBackoff _ => Identity.Fresh) := by cases s <;> rfl

end Pages
