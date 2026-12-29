import Probe.Funs
open Aeneas Aeneas.Std Result
open probe probe.core.time
set_option maxHeartbeats 1500000

def ns (d : Duration) := d.secs.val * 1000000000 + d.nanos.inner.val
@[step] theorem fromSeconds (s : U64) : Duration.from_secs s ⦃ d => ns d = s.val * 1000000000 ⦄ := by
  simp [Duration.from_secs, core.num.niche_types.Nanoseconds.ZERO, ns]
@[step] theorem toNanos (d : Duration) : Duration.as_nanos d ⦃ n => n.val = ns d ⦄ := by
  unfold Duration.as_nanos NANOS_PER_SEC core.num.niche_types.Nanoseconds.as_inner ns
  step*
@[step] theorem normalized (s : U64) (n : U32) (h : n.val < 1000000000) :
    Duration.new s n ⦃ d => ns d = s.val * 1000000000 + n.val ⦄ := by
  unfold Duration.new NANOS_PER_SEC
  simp [h, core.num.niche_types.Nanoseconds.new_unchecked, ns]
@[step] theorem addExact (x y : Duration) : Duration.checked_add x y ⦃ z =>
    match z with
    | none => 2^64 * 1000000000 ≤ ns x + ns y
    | some d => ns d = ns x + ns y ∧ ns d < 2^64 * 1000000000 ⦄ := by
  have hx := x.nanos.valid
  have hy := y.nanos.valid
  unfold Duration.checked_add NANOS_PER_SEC core.num.niche_types.Nanoseconds.as_inner
  step*
  all_goals simp_all [ns, U64.max_eq]; omega

theorem roundtrip (s : U64) : (do let d ← make s; ticks d) ⦃ n => n.val = s.val * 1000000000 ⦄ := by
  unfold make ticks
  step*

-- Only representable durations are encoded by the protocol; the separate
-- mathematical decision rejects overflow before encoding.
def whole (n : Nat) : Duration :=
  ⟨U64.ofNatCore (n % 2^64) (Nat.mod_lt _ (by decide)), ⟨0#u32, by decide⟩⟩

theorem fromWhole (s : U64) : Duration.from_secs s = ok (whole s.val) := by
  simp [Duration.from_secs, core.num.niche_types.Nanoseconds.ZERO, whole, UScalar.eq_equiv]
