module
public import Aeneas
@[expose] public section

-- Only whole seconds can be constructed by this call graph.
structure core.time.Duration where
  seconds : Nat
  nanos : Nat
