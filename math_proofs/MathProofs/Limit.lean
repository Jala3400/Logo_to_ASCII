import Mathlib

/-!
# The limits of the score

A block and a character are lists of pixels with the same size. This file proves that their
dot product is always between two limits, which only need the mean and the standard deviation:

`N * (mean b * mean c - std b * std c) ≤ dot b c ≤ N * (mean b * mean c + std b * std c)`

It also proves the lowest sum of squared differences that they can have:

`N * ((mean b - mean c) ^ 2 + (std b - std c) ^ 2) ≤ diffSq b c`

And the lowest sum of absolute differences, the highest of two limits:

`max (N * |mean b - mean c|) √(N * ((mean b - mean c) ^ 2 + (std b - std c) ^ 2)) ≤ diff b c`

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

/-- Score of `min_diff_sq`: add the squared differences of the pixels -/
noncomputable def diffSq (b c : ι → ℝ) : ℝ := ∑ i, (b i - c i) ^ 2

/-- The lowest squared difference that a block and a character can have -/
noncomputable def minDiffSq (b c : ι → ℝ) : ℝ :=
  Fintype.card ι * ((mean b - mean c) ^ 2 + (std b - std c) ^ 2)

/-- The sum of the squared pixels only depends on the mean and the standard deviation -/
theorem sum_sq_eq [Nonempty ι] (b : ι → ℝ) :
    ∑ i, b i ^ 2 = Fintype.card ι * (mean b ^ 2 + std b ^ 2) := by
  have hN : (Fintype.card ι : ℝ) ≠ 0 := by positivity
  have h := dot_eq_brightness_add_shape b b
  have hs : std b ^ 2 = (∑ i, (b i - mean b) ^ 2) / Fintype.card ι := by
    unfold std
    exact Real.sq_sqrt (by positivity)
  simp only [dot, ← sq] at h
  rw [h, hs]
  field_simp

/-- No character can have a squared difference lower than its minimum.
The squared difference is the sum of the squares minus twice the dot product, so it is a
consequence of the maximum of the dot product -/
theorem minDiffSq_le_diffSq [Nonempty ι] (b c : ι → ℝ) : minDiffSq b c ≤ diffSq b c := by
  have hdiff : diffSq b c = ∑ i, b i ^ 2 + ∑ i, c i ^ 2 - 2 * dot b c := by
    have e : ∀ i, (b i - c i) ^ 2 = b i ^ 2 + c i ^ 2 - 2 * (b i * c i) := fun i => by ring
    simp only [diffSq, dot, e, Finset.sum_add_distrib, Finset.sum_sub_distrib, ← Finset.mul_sum]
  have hmin : minDiffSq b c = ∑ i, b i ^ 2 + ∑ i, c i ^ 2 - 2 * maxDot b c := by
    rw [sum_sq_eq b, sum_sq_eq c, minDiffSq, maxDot]
    ring
  rw [hdiff, hmin]
  linarith [dot_le_maxDot b c]

/-- Score of `min_diff`: add the absolute differences of the pixels -/
noncomputable def diff (b c : ι → ℝ) : ℝ := ∑ i, |b i - c i|

/-- The lowest absolute difference that a block and a character can have -/
noncomputable def minDiff (b c : ι → ℝ) : ℝ :=
  max (Fintype.card ι * |mean b - mean c|) √(minDiffSq b c)

/-- The total difference can't be smaller than the difference of the totals -/
theorem mean_le_diff [Nonempty ι] (b c : ι → ℝ) :
    Fintype.card ι * |mean b - mean c| ≤ diff b c := by
  have hN : (0 : ℝ) < Fintype.card ι := by positivity
  have hb : ∑ i, b i = Fintype.card ι * mean b := by unfold mean; field_simp
  have hc : ∑ i, c i = Fintype.card ι * mean c := by unfold mean; field_simp
  calc Fintype.card ι * |mean b - mean c|
      = |Fintype.card ι * mean b - Fintype.card ι * mean c| := by
        rw [← mul_sub, abs_mul, abs_of_pos hN]
    _ = |∑ i, (b i - c i)| := by rw [sum_sub_distrib, hb, hc]
    _ ≤ diff b c := abs_sum_le_sum_abs _ _

/-- A sum of absolute values is at least the square root of the sum of their squares -/
theorem sqrt_diffSq_le_diff (b c : ι → ℝ) : √(diffSq b c) ≤ diff b c := by
  have h0 : 0 ≤ diff b c := sum_nonneg fun i _ => abs_nonneg _
  have hsq : diffSq b c ≤ diff b c ^ 2 := by
    have e : diffSq b c = ∑ i, |b i - c i| ^ 2 := by simp only [diffSq, sq_abs]
    rw [e, diff]
    exact sum_sq_le_sq_sum_of_nonneg fun i _ => abs_nonneg _
  calc √(diffSq b c) ≤ √(diff b c ^ 2) := Real.sqrt_le_sqrt hsq
    _ = diff b c := Real.sqrt_sq h0

/-- No character can have an absolute difference lower than its minimum -/
theorem minDiff_le_diff [Nonempty ι] (b c : ι → ℝ) : minDiff b c ≤ diff b c :=
  max_le (mean_le_diff b c)
    ((Real.sqrt_le_sqrt (minDiffSq_le_diffSq b c)).trans (sqrt_diffSq_le_diff b c))

end MathProofs
