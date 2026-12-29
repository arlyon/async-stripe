module
public import StripeClientCore.Types
public import Probe.Funs
@[expose] public section
open Aeneas Aeneas.Std Result

abbrev core.time.Duration.from_secs := probe.core.time.Duration.from_secs
abbrev core.time.Duration.as_nanos := probe.core.time.Duration.as_nanos
abbrev core.time.Duration.checked_add := probe.core.time.Duration.checked_add

-- Historical controls only: integer pow with overflow checks enabled.
def core.num.U64.pow (x : Std.U64) (k : Std.U32) : Result Std.U64 :=
  if h : x.val ^ k.val < 2^64 then ok (U64.ofNatCore _ h) else fail .integerOverflow
