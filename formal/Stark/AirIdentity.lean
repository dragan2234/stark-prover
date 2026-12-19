import Stark.Basic

/-! The overlap of accepting positions determines a cleared polynomial identity. -/
namespace Stark
open Finset Polynomial

variable {E α : Type*} [Field E]

/-- An accepting start and its (possibly dependent) successor suffice.
Only the evaluation map on positions needs to be injective. -/
theorem shiftedAirIdentity [Fintype α] [DecidableEq α] {n : ℕ}
    (S : Finset α) (σ : Equiv.Perm α) (x : α → E) (inj : Function.Injective x)
    (density : Fintype.card α + 2 * n ≤ 2 * S.card)
    {P N : E[X]} (hp : P.degree < ↑(2 * n)) (hn : N.degree < ↑(2 * n))
    (localEq : ∀ i ∈ S, σ i ∈ S → P.eval (x i) = N.eval (x i)) : P = N := by
  classical
  apply polynomialIdentity ((S ∩ S.image σ.symm).image x) hp hn
  · rw [card_image_of_injective _ inj]
    exact shiftedAgreement S σ n density
  · intro y hy
    obtain ⟨i, hi, rfl⟩ := mem_image.mp hy
    obtain ⟨hs, hnext⟩ := mem_inter.mp hi
    obtain ⟨j, hj, rfl⟩ := mem_image.mp hnext
    exact localEq _ hs (by simpa using hj)

end Stark

#print axioms Stark.shiftedAirIdentity
