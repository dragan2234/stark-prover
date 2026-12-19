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

variable [DecidableEq E] {H U : Finset E}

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
#print axioms Stark.airScopeFactor
#print axioms Stark.airComplementNonzero
#print axioms Stark.airClearAt
