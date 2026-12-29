module
public import StripeClientCore.Types
public import Probe.Funs
@[expose] public section
open Aeneas Aeneas.Std Result

abbrev core.time.Duration.from_secs := probe.core.time.Duration.from_secs
abbrev core.time.Duration.as_nanos := probe.core.time.Duration.as_nanos
abbrev core.time.Duration.checked_add := probe.core.time.Duration.checked_add

-- Rust String is represented by Lean String, whereas a borrowed str is a
-- byte slice. Only allocated, representable strings enter the SDK.
def utf8Bytes (s : String) : List U8 :=
  s.toByteArray.data.toList.map fun b => ⟨b.toNat, by cases b; simp only [UInt8.toNat_ofBitVec, UScalarTy.U8_numBits_eq, Nat.reducePow]; omega⟩

def view (s : String) : Str :=
  Slice.from ((utf8Bytes s).take Usize.max) (by simp)

def text (s : Str) : String :=
  String.fromUTF8! ⟨(s.val.map fun b => UInt8.ofNat b.val).toArray⟩

def alloc.string.String.as_str (s : String) : Result Str := ok (view s)
def alloc.string.String.Insts.CoreOpsDerefDerefStr.deref := alloc.string.String.as_str
def alloc.string.String.Insts.CoreCloneClone.clone (s : String) : Result String := ok s
def alloc.string.String.push_str (s : String) (t : Str) : Result String := ok (s ++ text t)
def alloc.string.String.push (s : String) (c : Char) : Result String := ok (s.push c)

-- str::trim_start_matches('/') uses the opaque standard Pattern machinery.
def prepare.relative_path (path : Str) : Result Str :=
  ok (view (String.ofList ((text path).toList.dropWhile (· == '/'))))

-- Historical controls only: integer pow with overflow checks enabled.
def core.num.U64.pow (x : Std.U64) (k : Std.U32) : Result Std.U64 :=
  if h : x.val ^ k.val < 2^64 then ok (U64.ofNatCore _ h) else fail .integerOverflow
