import Mathlib

/-!
# Skipping characters is safe

The characters are numbers (their position in the font). `score` is the real score of each one,
and `limit` a value that its score can't exceed. This file proves that a search that skips the
characters with a limit under the best score finds the same character as the current search,
which compares all of them in order. This includes the ties, where the first one wins.

Written by an AI. Lean checks the proofs, but no human has reviewed yet that the definitions
and the theorems match the Rust code.
-/

namespace MathProofs

variable (score limit : ℕ → ℝ)

/-- Step of the current search: change the character only if the new one has a higher score -/
noncomputable def fullStep (best i : ℕ) : ℕ :=
  if score best < score i then i else best

/-- Like `fullStep`, but it also works if the characters are not in order.
If there is a tie, it keeps the one that appears first in the font -/
noncomputable def tieStep (best i : ℕ) : ℕ :=
  if score best < score i ∨ (score i = score best ∧ i < best) then i else best

/-- Step of the fast search: skip the character if its limit is under the best score -/
noncomputable def fastStep (best i : ℕ) : ℕ :=
  if limit i < score best then best else tieStep score best i

/-- `r` is the first character with the highest score of the list -/
def IsFirstBest (l : List ℕ) (r : ℕ) : Prop :=
  r ∈ l ∧ ∀ i ∈ l, score i < score r ∨ (score i = score r ∧ r ≤ i)

variable {score limit}

/-- There can only be one first best character -/
theorem IsFirstBest.unique {l : List ℕ} {r s : ℕ}
    (hr : IsFirstBest score l r) (hs : IsFirstBest score l s) : r = s := by
  rcases hr.2 s hs.1 with h | ⟨h, h'⟩ <;> rcases hs.2 r hr.1 with k | ⟨k, k'⟩
  · linarith
  · linarith
  · linarith
  · omega

/-- Skipping a character gives the same result as comparing it -/
theorem fastStep_eq_tieStep (h : ∀ i, score i ≤ limit i) (best i : ℕ) :
    fastStep score limit best i = tieStep score best i := by
  unfold fastStep
  split_ifs with hskip
  · have hlt : score i < score best := lt_of_le_of_lt (h i) hskip
    unfold tieStep
    rw [ite_eq_right]
    rintro (h1 | ⟨h1, -⟩) <;> linarith
  · rfl

/-- Comparing every character, in any order, finds the first best one -/
theorem foldl_tieStep (l : List ℕ) (start : ℕ) :
    IsFirstBest score (start :: l) (l.foldl (tieStep score) start) := by
  induction l generalizing start with
  | nil => simp [IsFirstBest]
  | cons a l ih =>
    obtain ⟨hmem, hbest⟩ := ih (tieStep score start a)
    simp only [List.foldl_cons]
    set r := l.foldl (tieStep score) (tieStep score start a)
    have hstep := hbest (tieStep score start a) (by simp)
    have hcases : tieStep score start a = a ∧
          (score start < score a ∨ (score a = score start ∧ a < start)) ∨
        tieStep score start a = start ∧
          ¬(score start < score a ∨ (score a = score start ∧ a < start)) := by
      unfold tieStep
      split_ifs with hc
      · exact Or.inl ⟨rfl, hc⟩
      · exact Or.inr ⟨rfl, hc⟩
    refine ⟨?_, ?_⟩
    · rcases hcases with ⟨e, -⟩ | ⟨e, -⟩ <;> rw [e] at hmem <;>
        simp only [List.mem_cons] at hmem ⊢ <;> tauto
    · intro i hi
      simp only [List.mem_cons] at hi
      rcases hi with rfl | rfl | hi
      · rcases hcases with ⟨e, hc⟩ | ⟨e, -⟩
        · rw [e] at hstep
          rcases hc with hc | ⟨hc, hc'⟩ <;> rcases hstep with hs | ⟨hs, hs'⟩
          · left; linarith
          · left; linarith
          · left; linarith
          · right; exact ⟨by linarith, by omega⟩
        · rwa [e] at hstep
      · rcases hcases with ⟨e, -⟩ | ⟨e, hc⟩
        · rwa [e] at hstep
        · rw [e] at hstep
          push Not at hc
          obtain ⟨hc1, hc2⟩ := hc
          rcases hc1.lt_or_eq with hlt | heq
          · left; rcases hstep with hs | ⟨hs, -⟩ <;> linarith
          · have := hc2 heq
            rcases hstep with hs | ⟨hs, hs'⟩
            · left; linarith
            · right; exact ⟨by linarith, by omega⟩
      · exact hbest i (by simp [hi])

/-- The current search, with the characters in order, finds the first best one -/
theorem foldl_fullStep (l : List ℕ) (first : ℕ) (hl : (first :: l).Pairwise (· < ·)) :
    l.foldl (fullStep score) first = l.foldl (tieStep score) first := by
  induction l generalizing first with
  | nil => rfl
  | cons a l ih =>
    obtain ⟨h1, h2⟩ := List.pairwise_cons.mp hl
    have hlt : first < a := h1 a (by simp)
    have e : fullStep score first a = tieStep score first a := by
      unfold fullStep tieStep
      have : ¬ a < first := by omega
      simp [this]
    simp only [List.foldl_cons, e]
    apply ih
    unfold tieStep
    split_ifs
    · exact h2
    · exact List.pairwise_cons.mpr
        ⟨fun x hx => h1 x (by simp [hx]), (List.pairwise_cons.mp h2).2⟩

/-- **The fast search finds the same character as the current one.**

* `first :: rest` are the characters in the order of the font
* `start` is the character that is compared first. It can be any of them
-/
theorem fast_search_eq_full_search (h : ∀ i, score i ≤ limit i)
    (first : ℕ) (rest : List ℕ) (hl : (first :: rest).Pairwise (· < ·))
    (start : ℕ) (hstart : start ∈ first :: rest) :
    (first :: rest).foldl (fastStep score limit) start = rest.foldl (fullStep score) first := by
  have e : fastStep score limit = tieStep score := by
    funext best i
    exact fastStep_eq_tieStep h best i
  rw [e, foldl_fullStep rest first hl]
  have hfast := foldl_tieStep (score := score) (first :: rest) start
  refine IsFirstBest.unique (l := first :: rest) ⟨?_, fun i hi => hfast.2 i (by simp [hi])⟩
    (foldl_tieStep rest first)
  rcases List.mem_cons.mp hfast.1 with hs | hs
  · rw [hs]; exact hstart
  · exact hs

end MathProofs
