import Stark.Basic

/-! Scope polynomials are products over distinct points, including the empty product. -/
namespace Stark
open Finset Polynomial
variable {E : Type*} [Field E]

noncomputable def airVanishing (H : Finset E) : E[X] := ∏ h ∈ H, (X - C h)

theorem airVanishingDegree (H : Finset E) : (airVanishing H).natDegree = H.card := by
  exact natDegree_finset_prod_X_sub_C_eq_card H id

theorem airVanishingAt (H : Finset E) (x : E) :
    (airVanishing H).eval x = 0 ↔ x ∈ H := by
  classical
  simp [airVanishing, eval_prod, prod_eq_zero_iff, sub_eq_zero]

theorem airVanishingOff {H : Finset E} {x : E} (off : x ∉ H) :
    (airVanishing H).eval x ≠ 0 :=
  mt (airVanishingAt H x).mp off

/-- Identify the product with the subgroup zerofier when the supplied grid
already contains n distinct nth roots. Constructing that grid is separate. -/
theorem airVanishingGrid (H : Finset E) (pos : 0 < H.card)
    (roots : ∀ h ∈ H, h ^ H.card = 1) :
    airVanishing H = X ^ H.card - 1 := by
  rw [← C_1]
  apply eq_of_dvd_of_natDegree_le_of_leadingCoeff
  · have nz := X_pow_sub_C_ne_zero pos (1 : E)
    apply (Multiset.prod_X_sub_C_dvd_iff_le_roots nz H.val).mpr
    apply (Multiset.le_iff_subset H.nodup).mpr
    intro h hh
    rw [mem_roots nz, IsRoot, eval_sub, eval_pow, eval_X, eval_C, roots h hh, sub_self]
  · rw [airVanishingDegree, natDegree_X_pow_sub_C]
  · exact (monic_prod_X_sub_C id H).trans (leadingCoeff_X_pow_sub_C pos).symm

theorem airSingleton (z : E) : airVanishing {z} = X - C z := by
  simp [airVanishing]

variable [DecidableEq E] {H U : Finset E}

/-- A step excludes only the last trace point. -/
theorem airStepFactor {last : E} (hl : last ∈ H) :
    airVanishing (H.erase last) * (X - C last) = airVanishing H := by
  unfold airVanishing
  exact prod_erase_mul _ _ hl

theorem airStepInverse {last x : E} (hl : last ∈ H) (off : x ∉ H) :
    ((airVanishing (H.erase last)).eval x)⁻¹ =
      (x - last) * ((airVanishing H).eval x)⁻¹ := by
  have nz := airVanishingOff (H := H.erase last) (x := x) fun hx => off (mem_erase.mp hx).2
  have factor := congrArg (eval x) (airStepFactor hl)
  rw [eval_mul, eval_sub, eval_X, eval_C] at factor
  apply mul_left_cancel₀ nz
  rw [mul_inv_cancel₀ nz, ← mul_assoc, factor, mul_inv_cancel₀ (airVanishingOff off)]

theorem airScopeFactor (sub : U ⊆ H) :
    airVanishing H = airVanishing U * airVanishing (H \ U) := by
  unfold airVanishing
  rw [mul_comm, prod_sdiff sub]

theorem airComplementNonzero {h : E} (inside : h ∈ U) :
    (airVanishing (H \ U)).eval h ≠ 0 :=
  airVanishingOff fun bad => (mem_sdiff.mp bad).2 inside

/-- Cancel a scope denominator only at an off-domain point. -/
theorem airClearAt (sub : U ⊆ H) {x : E} (off : x ∉ H) (r : E) :
    r / (airVanishing U).eval x * (airVanishing H).eval x =
      r * (airVanishing (H \ U)).eval x := by
  have nz := airVanishingOff (H := U) (x := x) fun h => off (sub h)
  rw [airScopeFactor sub, eval_mul, ← mul_assoc, div_mul_cancel₀ _ nz]

end Stark

#print axioms Stark.airVanishingDegree
#print axioms Stark.airVanishingAt
#print axioms Stark.airVanishingOff
#print axioms Stark.airVanishingGrid
#print axioms Stark.airSingleton
#print axioms Stark.airStepFactor
#print axioms Stark.airStepInverse
#print axioms Stark.airScopeFactor
#print axioms Stark.airComplementNonzero
#print axioms Stark.airClearAt
