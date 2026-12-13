import Mathlib.Algebra.Polynomial.Roots
import Mathlib.Data.Fintype.BigOperators
import Mathlib.Algebra.Order.BigOperators.Group.Finset
import Mathlib.Data.Rat.Defs

/-! Finite combinatorics for the Phase 5A oracle argument.
The ambient finite type supplies the entire evaluation universe in lemmas 1–2 and 7.
For polynomials the evaluation set is a finset inside an arbitrary field. -/

namespace Stark
open Finset Polynomial

section Intersections
variable {α : Type*} [Fintype α] [DecidableEq α]

/-- Inclusion-exclusion without truncated subtraction. -/
theorem intersectionBound (A B : Finset α) :
    A.card + B.card ≤ Fintype.card α + (A ∩ B).card := by
  rw [← card_union_add_card_inter]
  exact Nat.add_le_add_right (card_le_univ _) _

/-- The inverse permutation maps S onto the positions whose successors lie in S. -/
theorem permutationIntersection (S : Finset α) (σ : Equiv.Perm α) :
    2 * S.card ≤ Fintype.card α + (S ∩ S.image σ.symm).card := by
  have h := intersectionBound S (S.image σ.symm)
  rwa [card_image_of_injective _ σ.symm.injective, ← two_mul] at h

end Intersections

section Code
variable {F : Type*} [Field F] {k : ℕ} {P R : F[X]}

/-- The degree of zero is bottom, so even the empty degree budget is meaningful. -/
theorem polynomialIdentity (D : Finset F)
    (hp : P.degree < k) (hr : R.degree < k) (size : k ≤ D.card)
    (agree : ∀ x ∈ D, P.eval x = R.eval x) : P = R := by
  classical
  by_contra ne
  have nz := sub_ne_zero.mpr ne
  have sub : D ⊆ (P - R).roots.toFinset := by
    intro x hx
    rw [Multiset.mem_toFinset, mem_roots nz, IsRoot, eval_sub, agree x hx, sub_self]
  have bound := size.trans ((card_le_card sub).trans (Multiset.toFinset_card_le _))
  have deg := (degree_sub_le P R).trans_lt (max_lt hp hr)
  exact (not_lt_of_ge ((Nat.cast_le.mpr bound).trans (card_roots nz))) deg

variable [DecidableEq F]

/-- The RS minimum-distance lower bound on distinct evaluation sites. -/
theorem rsDistance (D : Finset F) (_pos : 1 ≤ k) (fit : k ≤ D.card)
    (hp : P.degree < k) (hr : R.degree < k) (ne : P ≠ R) :
    D.card - k + 1 ≤ (D.filter fun x => P.eval x ≠ R.eval x).card := by
  have small : (D.filter fun x => P.eval x = R.eval x).card < k := by
    by_contra! large
    exact ne (polynomialIdentity _ hp hr large fun _ h => (mem_filter.mp h).2)
  have split := filter_card_add_filter_neg_card_eq_card (s := D) (fun x => P.eval x = R.eval x)
  change (D.filter fun x => P.eval x = R.eval x).card +
    (D.filter fun x => P.eval x ≠ R.eval x).card = D.card at split
  omega

/-- Two nearby polynomials cannot decode the same received word differently. -/
theorem uniqueDecoding (D : Finset F) (u : F → F) (e : ℕ)
    (pos : 1 ≤ k) (fit : k ≤ D.card) (hp : P.degree < k) (hr : R.degree < k)
    (pNear : (D.filter fun x => P.eval x ≠ u x).card ≤ e)
    (rNear : (D.filter fun x => R.eval x ≠ u x).card ≤ e)
    (radius : 2 * e < D.card - k + 1) : P = R := by
  by_contra ne
  have sub : (D.filter fun x => P.eval x ≠ R.eval x) ⊆
      (D.filter fun x => P.eval x ≠ u x) ∪ (D.filter fun x => R.eval x ≠ u x) := by
    intro x hx
    obtain ⟨xd, diff⟩ := mem_filter.mp hx
    by_cases eq : P.eval x = u x
    · exact mem_union_right _ (mem_filter.mpr ⟨xd, fun h => diff (eq.trans h.symm)⟩)
    · exact mem_union_left _ (mem_filter.mpr ⟨xd, eq⟩)
  have bound := (rsDistance D pos fit hp hr ne).trans
    ((card_le_card sub).trans ((card_union_le _ _).trans (Nat.add_le_add pNear rNear)))
  omega

end Code

section Counting
variable {α β : Type*} [Fintype α]

/-- Count the selected points by their images. Only an upper bound on fibers is needed. -/
theorem fiberProjection [DecidableEq β] (f : α → β) (S : Finset α) (c : ℕ)
    (fibers : ∀ b, (univ.filter fun a => f a = b).card ≤ c) :
    S.card ≤ c * (S.image f).card := by
  calc
    S.card = ∑ b ∈ S.image f, (S.filter fun a => f a = b).card :=
      card_eq_sum_card_image f S
    _ ≤ ∑ _b ∈ S.image f, c := by
      apply sum_le_sum
      intro b _
      exact (card_le_card (filter_subset_filter _ (subset_univ S))).trans (fibers b)
    _ = c * (S.image f).card := by simp [Nat.mul_comm]

/-- Enough accepted starts leave at least 2n positions with decoded successors. -/
theorem shiftedAgreement [DecidableEq α] (S : Finset α) (σ : Equiv.Perm α) (n : ℕ)
    (density : Fintype.card α + 2 * n ≤ 2 * S.card) :
    2 * n ≤ (S ∩ S.image σ.symm).card := by
  exact Nat.le_of_add_le_add_left (density.trans (permutationIntersection S σ))

/-- Exact halving on the first r steps implies the additive telescoping identity. -/
theorem foldingSum (M : ℕ → ℕ) (r : ℕ)
    (half : ∀ j < r, M j = 2 * M (j + 1)) :
    (∑ j ∈ range r, M (j + 1)) + M r = M 0 := by
  induction r with
  | zero => simp
  | succ r ih =>
    rw [sum_range_succ, add_assoc, ← two_mul, ← half r (Nat.lt_succ_self r)]
    exact ih (fun j hj => half j (Nat.lt_succ_of_lt hj))

/-- Ordered passing tuples can repeat coordinates. A tuple is a function on Fin q. -/
theorem passingTuples [DecidableEq α] (S : Finset α) (q : ℕ) :
    Fintype.card {u : Fin q → α // ∀ i, u i ∈ S} = S.card ^ q := by
  let equiv : {u : Fin q → α // ∀ i, u i ∈ S} ≃ (Fin q → ↥S) :=
    { toFun := fun u i => ⟨u.val i, u.property i⟩
      invFun := fun v => ⟨fun i => (v i).val, fun i => (v i).property⟩
      left_inv := fun _ => rfl
      right_inv := fun _ => rfl }
  rw [Fintype.card_congr equiv, Fintype.card_fun, Fintype.card_fin, Fintype.card_coe]

/-- The rational passing fraction for a nonempty universe of uniform tuples. -/
theorem queryFraction [DecidableEq α] [Nonempty α] (S : Finset α) (q : ℕ) :
    (Fintype.card {u : Fin q → α // ∀ i, u i ∈ S} : ℚ) /
      Fintype.card (Fin q → α) = (S.card / (Fintype.card α : ℚ)) ^ q := by
  rw [passingTuples, Fintype.card_fun, Fintype.card_fin, Nat.cast_pow, Nat.cast_pow, div_pow]

end Counting
end Stark

-- Audit every exported proof in the default build.
#print axioms Stark.intersectionBound
#print axioms Stark.permutationIntersection
#print axioms Stark.polynomialIdentity
#print axioms Stark.rsDistance
#print axioms Stark.uniqueDecoding
#print axioms Stark.fiberProjection
#print axioms Stark.shiftedAgreement
#print axioms Stark.foldingSum
#print axioms Stark.passingTuples
#print axioms Stark.queryFraction
