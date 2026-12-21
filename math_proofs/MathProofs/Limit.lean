import Mathlib

/-!
# The limits of the score

A block and a character are lists of pixels with the same size. This file proves that their
dot product is always between two limits, which only need the mean and the standard deviation:

`N * (mean b * mean c - std b * std c) ≤ dot b c ≤ N * (mean b * mean c + std b * std c)`

The numbers are exact (`ℝ`), so the rounding of `f32` is not included.

Written by an AI. Lean checks the proofs, but no human has reviewed yet that the definitions
and the theorems match the Rust code.
-/

namespace MathProofs

open Finset

variable {ι : Type*} [Fintype ι]

/-- Score of `dot_prod`: multiply each pixel by its equivalent and add everything -/
noncomputable def dot (b c : ι → ℝ) : ℝ := ∑ i, b i * c i

/-- Average of the pixels -/
noncomputable def mean (b : ι → ℝ) : ℝ := (∑ i, b i) / Fintype.card ι

/-- Standard deviation of the pixels -/
noncomputable def std (b : ι → ℝ) : ℝ := √((∑ i, (b i - mean b) ^ 2) / Fintype.card ι)

/-- Magnitude of the pixels -/
noncomputable def norm (b : ι → ℝ) : ℝ := √(∑ i, b i ^ 2)

/-- The highest dot product that a block and a character can have -/
noncomputable def maxDot (b c : ι → ℝ) : ℝ :=
  Fintype.card ι * (mean b * mean c + std b * std c)

/-- The lowest dot product that a block and a character can have -/
noncomputable def minDot (b c : ι → ℝ) : ℝ :=
  Fintype.card ι * (mean b * mean c - std b * std c)

/-- Split the dot product in two parts: the brightness (the means) and the shape (the rest) -/
theorem dot_eq_brightness_add_shape [Nonempty ι] (b c : ι → ℝ) :
    dot b c = Fintype.card ι * (mean b * mean c) + ∑ i, (b i - mean b) * (c i - mean c) := by
  have hN : (Fintype.card ι : ℝ) ≠ 0 := by positivity
  have hb : ∑ i, b i = Fintype.card ι * mean b := by unfold mean; field_simp
  have hc : ∑ i, c i = Fintype.card ι * mean c := by unfold mean; field_simp
  have h : ∑ i, (b i - mean b) * (c i - mean c)
      = dot b c - mean c * ∑ i, b i - mean b * ∑ i, c i + Fintype.card ι * (mean b * mean c) := by
    have e : ∀ i, (b i - mean b) * (c i - mean c)
        = b i * c i - mean c * b i - mean b * c i + mean b * mean c := fun i => by ring
    simp only [e, sum_add_distrib, sum_sub_distrib, ← mul_sum, sum_const, card_univ,
      nsmul_eq_mul, dot]
    ring
  rw [h, hb, hc]
  ring

/-- The shape part can't be bigger than the product of the standard deviations -/
theorem abs_shape_le [Nonempty ι] (b c : ι → ℝ) :
    |∑ i, (b i - mean b) * (c i - mean c)| ≤ Fintype.card ι * (std b * std c) := by
  have hN : (0 : ℝ) < Fintype.card ι := by positivity
  have hB : 0 ≤ ∑ i, (b i - mean b) ^ 2 := sum_nonneg fun i _ => sq_nonneg _
  have hC : 0 ≤ ∑ i, (c i - mean c) ^ 2 := sum_nonneg fun i _ => sq_nonneg _
  have hs : (Fintype.card ι * (std b * std c)) ^ 2
      = (∑ i, (b i - mean b) ^ 2) * ∑ i, (c i - mean c) ^ 2 := by
    unfold std
    rw [mul_pow, mul_pow, Real.sq_sqrt (by positivity), Real.sq_sqrt (by positivity)]
    field_simp
  apply abs_le_of_sq_le_sq _ (by unfold std; positivity)
  rw [hs]
  -- Cauchy-Schwarz
  exact sum_mul_sq_le_sq_mul_sq _ _ _

/-- No character can score more than its maximum -/
theorem dot_le_maxDot [Nonempty ι] (b c : ι → ℝ) : dot b c ≤ maxDot b c := by
  have h := (abs_le.mp (abs_shape_le b c)).2
  rw [dot_eq_brightness_add_shape, maxDot]
  linarith

/-- No character can score less than its minimum -/
theorem minDot_le_dot [Nonempty ι] (b c : ι → ℝ) : minDot b c ≤ dot b c := by
  have h := (abs_le.mp (abs_shape_le b c)).1
  rw [dot_eq_brightness_add_shape, minDot]
  linarith

/-- Score of `cos` -/
noncomputable def cosine (b c : ι → ℝ) : ℝ := dot b c / (norm b * norm c)

/-- The highest cosine similarity that a block and a character can have -/
noncomputable def maxCosine (b c : ι → ℝ) : ℝ := maxDot b c / (norm b * norm c)

/-- Dividing by the magnitudes keeps the limit, so it also works for `cos` -/
theorem cosine_le_maxCosine [Nonempty ι] (b c : ι → ℝ) : cosine b c ≤ maxCosine b c := by
  unfold cosine maxCosine
  exact div_le_div_of_nonneg_right (dot_le_maxDot b c) (by unfold norm; positivity)

end MathProofs
