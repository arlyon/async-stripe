module
public import Aeneas
@[expose] public section
open Aeneas Aeneas.Std
structure core.num.niche_types.Nanoseconds where
  inner : U32
  valid : inner.val < 1000000000
