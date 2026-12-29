import StripeClientCore.Funs
open Aeneas Aeneas.Std Result stripe_client_core.response
namespace Headers
set_option maxHeartbeats 2000000

def lower (x : Nat) := if 65 ≤ x ∧ x ≤ 90 then x + 32 else x
@[step] theorem byteLower (x : U8) : stripe_client_core.core.num.U8.to_ascii_lowercase x ⦃ y => y.val = lower x.val ⦄ := by
  unfold stripe_client_core.core.num.U8.to_ascii_lowercase
  split_ifs <;> simp [lift, UScalar.cast_fromBool]
  all_goals simp [lower] at *
  all_goals simp only [UScalar.val] at *; norm_num at *; simp_all
  split
  · have ascii : ∀ n : Fin 91, 65 ≤ n.val → n.val ||| 32 = n.val + 32 := by decide +kernel
    simp only [UScalar.val, U8.size, U8.numBits]
    norm_num
    exact ascii ⟨x.val, by omega⟩ (by simp; omega)
  · change x.val ||| 0 = x.val
    simp

def codes (x : Slice U8) (fold : Bool) := x.val.map fun b => if fold then lower b.val else b.val

theorem compare (x y : Slice U8) (fold : Bool) : field_matches x y fold ⦃ b =>
    b = decide (codes x fold = codes y false) ⦄ := by
  unfold field_matches
  simp only [bne_iff_ne, ne_eq, UScalar.eq_equiv, Slice.len_val]
  split
  · rename_i ne
    simp
    intro h
    exact ne (by simpa [codes, Slice.length] using congrArg List.length h)
  rename_i eq
  unfold field_matches_loop
  apply loop.spec_decr_nat (fun i => x.length - i.val)
    (fun i => (codes x fold).take i.val = (codes y false).take i.val)
  · intro i inv
    unfold field_matches_loop.body
    simp only [UScalar.lt_equiv, Slice.len_val]
    split
    · have hx : i.val < (codes x fold).length := by simp [codes]; scalar_tac
      have hy : i.val < (codes y false).length := by simp [codes]; scalar_tac
      have mismatch (ne : (codes x fold)[i.val] ≠ (codes y false)[i.val]) :
          false = decide (codes x fold = codes y false) := by
        simp
        intro same
        exact ne (by simp [same])
      have extend (same : (codes x fold)[i.val] = (codes y false)[i.val]) :
          (codes x fold).take (i.val+1) = (codes y false).take (i.val+1) := by
        rw [List.take_succ_eq_append_getElem hx, List.take_succ_eq_append_getElem hy, inv, same]
      cases fold <;> simp only [Bool.false_eq_true, ↓reduceIte] <;> step*
      all_goals first | apply mismatch | constructor; rotate_left; scalar_tac; rw [i3_post]; apply extend
      all_goals simp [codes] at *; grind [UScalar.eq_equiv]
    · simp only [WP.spec_ok]
      rw [List.take_of_length_le (by simp [codes]; scalar_tac), List.take_of_length_le (by simp [codes]; scalar_tac)] at inv
      simp [inv]
  · rfl

theorem exactCompare (x y : Slice U8) (fold : Bool) : field_matches x y fold =
    ok (decide (codes x fold = codes y false)) := by
  have h := compare x y fold
  cases he : field_matches x y fold <;> simp_all [WP.spec_ok, WP.spec_vis, WP.spec_div]

abbrev Field := Slice U8 × Slice U8

def matchesHint (p : Field) (b : Bool) :=
  decide (codes p.1 true = "stripe-should-retry".toList.map Char.toNat) &&
  decide (codes p.2 false = (if b then "true" else "false").toList.map Char.toNat)

def update (h : Option Bool) (p : Field) :=
  if h == some false || matchesHint p false then some false
  else if matchesHint p true then some true else h

theorem observe (s : U16) (h : Option Bool) (p : Field) :
    ResponseHead.observe ⟨s,h⟩ p.1 p.2 = ok ⟨s,update h p⟩ := by
  rcases h with _ | (_ | _) <;> simp [ResponseHead.observe, lift, exactCompare, update, matchesHint]
  all_goals simp [codes, Array.to_slice]; grind

-- An independent, order-insensitive specification over all supplied fields.
def guidance (xs : List Field) (h : Option Bool := none) : Option Bool :=
  if h == some false || xs.any (matchesHint · false) then some false
  else if xs.any (matchesHint · true) then some true else h

def readFields (s : U16) (xs : List Field) (h : Option Bool := none) : Result ResponseHead :=
  xs.foldlM (fun head p => head.observe p.1 p.2) ⟨s,h⟩

theorem parse (s : U16) (xs : List Field) (h : Option Bool) :
    readFields s xs h = ok ⟨s,guidance xs h⟩ := by
  induction xs generalizing h with
  | nil => rcases h with _ | (_ | _) <;> rfl
  | cons p xs ih =>
    change (do let head ← ResponseHead.observe ⟨s,h⟩ p.1 p.2; readFields head.status xs head.hint) = _
    rw [observe]
    simp [ih]
    rcases h with _ | (_ | _) <;> simp [guidance, update] <;> grind

theorem order (s : U16) (xs ys : List Field) (perm : xs.Perm ys) :
    readFields s xs = readFields s ys := by
  have same (b : Bool) : xs.any (matchesHint · b) = ys.any (matchesHint · b) := by
    apply Bool.eq_iff_iff.mpr
    simp only [List.any_eq_true, perm.mem_iff]
  simp only [parse, guidance, same]
end Headers
