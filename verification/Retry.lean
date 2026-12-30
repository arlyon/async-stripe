-- Run with `lean verification/Retry.lean`. Mathematical model, not extracted Rust.
-- The input counts completed attempts. No status denotes a transport failure or start.
import Std

namespace Retry

inductive Decision where
  | stop
  | send (waitSeconds : Nat)
  deriving DecidableEq, Repr
open Decision

def eligible (status : Option Nat) (header : Option Bool) : Bool :=
  match header with
  | some false => false
  | some true => match status with
    | none => true
    | some s => !(200 ≤ s && s < 300)
  | none => match status with
    | none => true
    | some s => [409,424,429,500,501,502,503,504].contains s

def delay : Nat → Nat
  | 0 => 0
  | n + 1 => 2 ^ n

-- A successful response returns directly, never re-entering the retry loop.
def decide (limit done : Nat) (allowed : Bool) : Decision :=
  if allowed && done < limit then send (delay done) else stop

theorem zero (n : Nat) (b : Bool) : decide 0 n b = stop := by simp [decide]
theorem initial (n : Nat) : decide (n+1) 0 (eligible none none) = send 0 := by
  simp [decide, eligible, delay]
theorem exhausted (n k : Nat) (b : Bool) (h : n ≤ k) : decide n k b = stop := by
  simp [decide, Nat.not_lt.mpr h]
theorem one (k : Nat) (b : Bool) : decide 1 (k+1) b = stop := exhausted _ _ _ (by omega)
theorem terminal (n k : Nat) : decide n k false = stop := by simp [decide]
theorem veto (n k : Nat) (s : Option Nat) : decide n k (eligible s (some false)) = stop := by
  simp [eligible, terminal]
theorem firstRetry (n : Nat) : decide (n+2) 1 true = send 1 := by
  simp [decide, delay]
theorem progression (k : Nat) : delay (k+2) = 2 * delay (k+1) := by
  simp [delay, Nat.pow_succ, Nat.mul_comm]

-- Each send consumes one attempt. With only retryable failures, exactly n sends occur.
def attempts (limit done : Nat) : Nat :=
  match h : decide limit done true with
  | stop => 0
  | send _ => 1 + attempts limit (done+1)
termination_by limit - done
decreasing_by
  unfold decide at h
  split at h <;> simp_all <;> omega

theorem remaining (n k : Nat) : attempts n k = n - k := by
  unfold attempts
  split <;> rename_i h <;> unfold decide at h
  · split at h <;> simp_all <;> omega
  · have lt : k < n := by split at h <;> simp_all
    rw [remaining n (k+1)]
    omega
termination_by n - k

theorem sends (n : Nat) : attempts n 0 = n := by simp [remaining]
theorem counterSafe (n k : Nat) (b : Bool) (t : Nat) (bound : n < 2^32)
    (h : decide n k b = send t) : k + 1 < 2^32 := by
  unfold decide at h
  split at h <;> simp_all <;> omega

theorem fitsSeconds (k : Nat) : delay k < 2^64 ↔ k ≤ 64 := by
  cases k with
  | zero => decide
  | succ m =>
    simp only [delay]
    rw [Nat.pow_lt_pow_iff_right (by decide : 1 < 2)]
    omega

theorem safeBudget (n k t : Nat) (b : Bool) (bound : n ≤ 65)
    (h : decide n k b = send t) : t < 2^64 := by
  unfold decide at h
  split at h <;> simp at h
  rw [← h, fitsSeconds]
  simp_all
  omega

theorem firstOverflow : decide 66 65 true = send (2^64) := by decide

-- Same observations as the generated-client loopback tests. Input is a script of
-- responses, with none for a broken transport. A stop consumes no further input.
def trace (limit done : Nat) (allowed : Bool) : List (Option Nat × Option Bool) → List Nat
  | [] => []
  | (status, header) :: rest =>
    match decide limit done allowed with
    | stop => []
    | send t => t :: trace limit (done+1) (eligible status header) rest

theorem successStops (n k s : Nat) (lo : 200 ≤ s) (hi : s < 300) (h : Option Bool) :
    decide n k (eligible (some s) h) = stop := by
  rcases h with _ | (_ | _) <;> simp [eligible, lo, hi, decide]
  omega

example : trace 3 0 true [(some 429, none), (some 503, none), (some 200, none)] = [0,1,2] := by decide
example : trace 2 0 true [(some 400, some true), (some 200, none)] = [0,1] := by decide
example : trace 2 0 true [(some 500, some false), (some 200, none)] = [0] := by decide
example : trace 2 0 true [(some 500, none), (some 503, none), (some 200, none)] = [0,1] := by decide

-- Checked-duration policy in the overflow-fix worktree. The mathematical
-- schedule above remains uncapped so we can identify the exact first overflow.
def checked (n k : Nat) (allowed : Bool) : Decision :=
  if delay k < 2^64 then decide n k allowed else stop

theorem checkedLimit (n k : Nat) (b : Bool) :
    checked n k b = decide (min n 65) k b := by
  simp only [checked, fitsSeconds, decide, Bool.and_eq_true, decide_eq_true_eq]
  grind

theorem checkedPreserves (n k : Nat) (b : Bool) (h : n ≤ 65) :
    checked n k b = decide n k b := by rw [checkedLimit, Nat.min_eq_left h]

theorem checkedSafe (n k t : Nat) (b : Bool) (bound : n < 2^32)
    (h : checked n k b = send t) : k + 1 < 2^32 ∧ t < 2^64 := by
  rw [checkedLimit] at h
  exact ⟨counterSafe _ _ _ _ (by omega) h, safeBudget _ _ _ _ (by omega) h⟩

theorem checkedAttempts (n k : Nat) : attempts (min n 65) k = min n 65 - k := remaining _ _

theorem traceBound (n k : Nat) (b : Bool) (xs : List (Option Nat × Option Bool)) :
    (trace n k b xs).length ≤ n - k := by
  induction xs generalizing k b with
  | nil => simp [trace]
  | cons x xs ih =>
    obtain ⟨s, h⟩ := x
    simp only [trace]
    split <;> rename_i hd
    · simp
    · simp only [List.length_cons]
      have tail := ih (k+1) (eligible s h)
      unfold decide at hd
      split at hd <;> simp_all <;> omega

theorem checkedTraceBound (n : Nat) (xs : List (Option Nat × Option Bool)) :
    (trace (min n 65) 0 true xs).length ≤ min n 65 := by
  exact traceBound _ 0 _ _

theorem retryHeader (s : Nat) (failed : s < 200 ∨ 300 ≤ s) : eligible (some s) (some true) = true := by
  simp [eligible]
  omega

-- Base-four scripts, least significant digit first, shared with loopback.rs.
def script (i : Nat) : List (Option Nat × Option Bool) :=
  [i, i / 4, i / 16].map fun x => match x % 4 with
    | 0 => (some 200, none)
    | 1 => (some 429, none)
    | 2 => (some 400, some true)
    | _ => (some 500, some false)

end Retry

-- Executable oracle for verification/compare.rs. Emit a complete rectangular
-- domain plus the largest u32 limit; the Rust consumer verifies row order and count.
def main (args : List String) : IO Unit := do
  if args == ["http"] then
    for i in [:64] do
      let waits := Retry.trace 3 0 true (Retry.script i)
      IO.println s!"{i} {waits.length} {waits.sum}"
    return
  let patched := args == ["checked"]
  let limits := if patched then (List.range 68) ++ [4294967295] else List.range 66
  for n in limits do
    for k in [:68] do
      for (s, h) in [(none, none), (some 429, none), (some 503, some true),
                      (some 500, some false), (some 400, some true), (some 200, none)] do
        let result := (if patched then Retry.checked else Retry.decide) n k (Retry.eligible s h)
        let text := match result with
          | .stop => "stop"
          | .send t => toString t
        let status := (s.map toString).getD "-"
        let header := (h.map toString).getD "-"
        IO.println s!"{n} {k} {status} {header} {text}"
