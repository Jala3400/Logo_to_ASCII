import MathProofs.Limit
import MathProofs.Skip

/-!
# The fast search is correct for `dot_prod`, `cos`, `min_diff` and `min_diff_sq`

Joins the other two files: the maximum score is a valid limit, so skipping the characters with a
maximum under the best score finds the same character as comparing all of them.

`min_diff` and `min_diff_sq` look for the lowest difference instead of the highest score. Their
score is the negative difference, so the highest score is the lowest difference, and the limit is
the negative minimum difference.

Written by an AI. Lean checks the proofs, but no human has reviewed yet that the definitions
and the theorems match the Rust code.
-/

namespace MathProofs

variable {ι : Type*} [Fintype ι] [Nonempty ι]

/-- `font i` are the pixels of the character `i` -/
theorem dot_prod_fast_search (block : ι → ℝ) (font : ℕ → ι → ℝ)
    (first : ℕ) (rest : List ℕ) (hl : (first :: rest).Pairwise (· < ·))
    (start : ℕ) (hstart : start ∈ first :: rest) :
    (first :: rest).foldl
        (fastStep (fun i => dot block (font i)) fun i => maxDot block (font i)) start
      = rest.foldl (fullStep fun i => dot block (font i)) first :=
  fast_search_eq_full_search (fun i => dot_le_maxDot block (font i)) first rest hl start hstart

/-- `font i` are the pixels of the character `i` -/
theorem cos_fast_search (block : ι → ℝ) (font : ℕ → ι → ℝ)
    (first : ℕ) (rest : List ℕ) (hl : (first :: rest).Pairwise (· < ·))
    (start : ℕ) (hstart : start ∈ first :: rest) :
    (first :: rest).foldl
        (fastStep (fun i => cosine block (font i)) fun i => maxCosine block (font i)) start
      = rest.foldl (fullStep fun i => cosine block (font i)) first :=
  fast_search_eq_full_search (fun i => cosine_le_maxCosine block (font i)) first rest hl start
    hstart

/-- `font i` are the pixels of the character `i` -/
theorem min_diff_sq_fast_search (block : ι → ℝ) (font : ℕ → ι → ℝ)
    (first : ℕ) (rest : List ℕ) (hl : (first :: rest).Pairwise (· < ·))
    (start : ℕ) (hstart : start ∈ first :: rest) :
    (first :: rest).foldl
        (fastStep (fun i => -diffSq block (font i)) fun i => -minDiffSq block (font i)) start
      = rest.foldl (fullStep fun i => -diffSq block (font i)) first :=
  fast_search_eq_full_search (fun i => neg_le_neg (minDiffSq_le_diffSq block (font i))) first
    rest hl start hstart

/-- `font i` are the pixels of the character `i` -/
theorem min_diff_fast_search (block : ι → ℝ) (font : ℕ → ι → ℝ)
    (first : ℕ) (rest : List ℕ) (hl : (first :: rest).Pairwise (· < ·))
    (start : ℕ) (hstart : start ∈ first :: rest) :
    (first :: rest).foldl
        (fastStep (fun i => -diff block (font i)) fun i => -minDiff block (font i)) start
      = rest.foldl (fullStep fun i => -diff block (font i)) first :=
  fast_search_eq_full_search (fun i => neg_le_neg (minDiff_le_diff block (font i))) first
    rest hl start hstart

end MathProofs
