module
public import StripeClientCore.Types
@[expose] public section
open Aeneas Aeneas.Std Result

-- External Rust contracts, not extra axioms or extracted stdlib implementations.
def core.num.U64.checked_pow (x : Std.U64) (k : Std.U32) : Result (Option Std.U64) :=
  if h : x.val ^ k.val < 2^64 then ok (some (U64.ofNatCore _ h)) else ok none

-- Historical control only: integer pow with overflow checks enabled.
def core.num.U64.pow (x : Std.U64) (k : Std.U32) : Result Std.U64 :=
  if h : x.val ^ k.val < 2^64 then ok (U64.ofNatCore _ h) else fail .integerOverflow

def core.time.Duration.from_secs (x : Std.U64) : Result core.time.Duration :=
  ok ⟨x.val, 0⟩

namespace core.time.Duration

def ticks (d : core.time.Duration) := d.seconds * 1000000000 + d.nanos

def as_nanos (d : core.time.Duration) : Result Std.U128 :=
  if h : d.ticks < 2^128 then ok (U128.ofNatCore _ h) else fail .integerOverflow

def sum? (a b : core.time.Duration) : Option core.time.Duration :=
  let subsec := a.nanos + b.nanos
  let carry := decide (subsec ≥ 1000000000)
  let seconds := a.seconds + b.seconds + (if carry then 1 else 0)
  if seconds < 2^64 ∧ subsec < 2000000000 then
    some ⟨seconds, if carry then subsec - 1000000000 else subsec⟩
  else none

def checked_add (a b : core.time.Duration) : Result (Option core.time.Duration) := ok (sum? a b)

end core.time.Duration
