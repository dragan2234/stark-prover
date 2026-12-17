import Stark.Agreement

/-! Recover the composition and trace columns on the supplied accepting set. -/
namespace Stark
open Finset Polynomial

variable {F ι : Type*} [Field F] [DecidableEq F] [Fintype ι]

/-- All disagreements lie outside S, so the complement bounds their number. -/
theorem nearOfAgreementOn (D S : Finset F) (k e : ℕ) (u : Word F) (P : F[X])
    (sub : S ⊆ D) (budget : D.card - S.card ≤ e) (deg : P.degree < k)
    (agree : ∀ x ∈ S, P.eval x = u x) :
    near D k e u P := by
  have outside : (D.filter fun x => P.eval x ≠ u x) ⊆ D \ S := by
    intro x hx
    obtain ⟨hd, diff⟩ := mem_filter.mp hx
    exact mem_sdiff.mpr ⟨hd, fun hs => diff (agree x hs)⟩
  have count := card_sdiff_add_card_eq_card sub
  exact ⟨deg, (card_le_card outside).trans (by omega)⟩

/-- For a draw satisfying recovers, the witnesses explain W as a polynomial
and match the offset and all directions at every original accepting point. -/
theorem recoverProjectionOn (D S : Finset F) (k e : ℕ) (u : Word F)
    (v : ι → Word F) (a : ι → F) (W : F[X])
    (sub : S ⊆ D) (budget : D.card - S.card ≤ e)
    (good : recovers D k e u v a) (deg : W.degree < k)
    (agree : ∀ x ∈ S, W.eval x = mixture u v a x) :
    ∃ (P : F[X]) (R : ι → F[X]), P.degree < k ∧ (∀ i, (R i).degree < k) ∧
      W = polynomialMix P R a ∧ S ⊆ joint D u v P R := by
  obtain ⟨P, R, hp, hr, eq, covers⟩ :=
    good W (nearOfAgreementOn D S k e (mixture u v a) W sub budget deg agree)
  refine ⟨P, R, hp, hr, eq, ?_⟩
  intro x hx
  exact covers (mem_filter.mpr ⟨sub hx, agree x hx⟩)

end Stark

#print axioms Stark.nearOfAgreementOn
#print axioms Stark.recoverProjectionOn
