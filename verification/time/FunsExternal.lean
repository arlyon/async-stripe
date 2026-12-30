module
public import Probe.Types
@[expose] public section
open Aeneas Aeneas.Std Result
namespace core.num.niche_types.Nanoseconds
def as_inner (n : core.num.niche_types.Nanoseconds) : Result U32 := ok n.inner
def new_unchecked (n : U32) : Result core.num.niche_types.Nanoseconds :=
  if h : n.val < 1000000000 then ok ⟨n,h⟩ else fail .integerOverflow
def ZERO : Result core.num.niche_types.Nanoseconds := ok ⟨0#u32, by decide⟩
end core.num.niche_types.Nanoseconds
