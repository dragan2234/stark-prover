import Stark.Backward

/-! The one-point quotient. All identities involving division are restricted
to the domain; the claim need not come from an honest polynomial. -/
namespace Stark
open Finset Polynomial
variable {F : Type*} [Field F]

def quotientWord (f : Word F) (z v : F) : Word F := fun x => (f x - v) / (x - z)
def timesX (D : Word F) : Word F := fun x => x * D x
def masked (f : Word F) (z v γ : F) : Word F := fun x => (x + γ) * quotientWord f z v x

noncomputable def rebuild (z v : F) (H : F[X]) := C v + (X - C z) * H

theorem denominator {D : Finset F} {z x : F} (off : z ∉ D) (hx : x ∈ D) :
    x - z ≠ 0 :=
  sub_ne_zero.mpr fun eq => off (eq ▸ hx)

theorem unmaskAt {D : Finset F} (f : Word F) {z : F} (v : F) (off : z ∉ D)
    {x : F} (hx : x ∈ D) :
    v + (x - z) * quotientWord f z v x = f x := by
  rw [quotientWord, mul_div_cancel₀ _ (denominator off hx), add_sub_cancel]

theorem maskMix (f : Word F) (z v γ : F) :
    masked f z v γ = mixture (timesX (quotientWord f z v))
      (fun _ : Unit => quotientWord f z v) (fun _ => γ) := by
  funext x
  simp [masked, mixture, affine, timesX, Fintype.sum_unique, add_mul]

/-- The shift of H is allowed one extra degree in the identity test. -/
theorem quotientIdentity (D : Word F) (S : Finset F) (n : ℕ) (R H : F[X])
    (hr : R.degree < n) (hh : H.degree < n) (many : n < S.card)
    (jointly : ∀ x ∈ S, R.eval x = x * D x ∧ H.eval x = D x) :
    R = X * H := by
  have hshift : (X * H).degree < ↑(n + 1) := by
    by_cases zero : H = 0
    · rw [zero, mul_zero, degree_zero]
      exact WithBot.bot_lt_coe _
    have small := (natDegree_lt_iff_degree_lt zero).mpr hh
    apply degree_le_natDegree.trans_lt
    rw [Nat.cast_lt, natDegree_X_mul zero]
    omega
  have bigger : R.degree < ↑(n + 1) := hr.trans (Nat.cast_lt.mpr (by omega))
  apply polynomialIdentity S bigger hshift many
  intro x hx
  rw [eval_mul, eval_X, (jointly x hx).2, (jointly x hx).1]

/-- A nonzero H forces n ≥ 2. This avoids a spurious n = 1 constant case. -/
theorem quotientDegree (n : ℕ) (R H : F[X]) (hr : R.degree < n) (eq : R = X * H) :
    H = 0 ∨ (2 ≤ n ∧ H.natDegree ≤ n - 2) := by
  by_cases zero : H = 0
  · exact Or.inl zero
  right
  rw [eq] at hr
  have h := (natDegree_lt_iff_degree_lt (mul_ne_zero X_ne_zero zero)).mpr hr
  rw [natDegree_X_mul zero] at h
  omega

theorem rebuildDegree (z v : F) (H : F[X]) (n : ℕ) (pos : 1 ≤ n)
    (small : H = 0 ∨ (2 ≤ n ∧ H.natDegree ≤ n - 2)) :
    (rebuild z v H).degree < n := by
  have const : (C v).degree < n := degree_C_le.trans_lt (by
    rw [← Nat.cast_zero (R := WithBot ℕ), Nat.cast_lt]
    omega)
  rcases small with zero | ⟨two, bound⟩
  · simpa [rebuild, zero] using const
  apply (degree_add_le _ _).trans_lt
  apply max_lt const
  apply degree_le_natDegree.trans_lt
  rw [Nat.cast_lt]
  apply natDegree_mul_le.trans_lt
  rw [natDegree_X_sub_C]
  omega

theorem atClaim (z v : F) (H : F[X]) : (rebuild z v H).eval z = v := by
  simp [rebuild]

theorem recoverOriginal (D S : Finset F) (n : ℕ) (f : Word F) (z v : F)
    (off : z ∉ D) (sub : S ⊆ D) (pos : 1 ≤ n) (many : n < S.card)
    (R H : F[X]) (hr : R.degree < n) (hh : H.degree < n)
    (jointly : ∀ x ∈ S, R.eval x = x * quotientWord f z v x ∧
      H.eval x = quotientWord f z v x) :
    ∃ P : F[X], P.degree < n ∧ P.eval z = v ∧ ∀ x ∈ S, P.eval x = f x := by
  have eq := quotientIdentity _ S n R H hr hh many jointly
  refine ⟨rebuild z v H, rebuildDegree _ _ _ _ pos (quotientDegree _ _ _ hr eq),
    atClaim _ _ _, ?_⟩
  intro x hx
  rw [rebuild, eval_add, eval_mul, eval_sub, eval_X, eval_C, eval_C, (jointly x hx).2]
  exact unmaskAt f v off (sub hx)

end Stark

#print axioms Stark.denominator
#print axioms Stark.unmaskAt
#print axioms Stark.maskMix
#print axioms Stark.quotientIdentity
#print axioms Stark.quotientDegree
#print axioms Stark.rebuildDegree
#print axioms Stark.atClaim
#print axioms Stark.recoverOriginal
