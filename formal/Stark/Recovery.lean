import Stark.Deep

namespace Stark
open Polynomial Finset
variable {F : Type*} [Field F] [DecidableEq F] [Fintype F] {s : Schedule F}

/-- No γ or later transcript appears in the mask's forbidden set. -/
noncomputable def maskBad (s : Schedule F) (f : Word F) (z v : F) :=
  badScalar (s.D 0) (s.K 0) (errorsAt s 0) (timesX (quotientWord f z v)) (quotientWord f z v)

def maskGap (s : Schedule F) (f : Word F) (z v : F) : Prop :=
  imageGap (s.D 0) (s.K 0) (errorsAt s 0) (timesX (quotientWord f z v))
    (fun _ : Unit => quotientWord f z v)

theorem maskCount (s : Schedule F) (f : Word F) (z v : F) (gap : maskGap s f z v) :
    (maskBad s f z v).card ≤ sizeAt s 0 := by
  have rate := s.rate 0 (Nat.zero_le _)
  exact scalarCount _ _ _ _ _ (s.positive 0 (Nat.zero_le _)) (by omega)
    (by unfold errorsAt sizeAt; omega) gap

omit [Fintype F] in
theorem maskSize (s : Schedule F) (S : Finset F)
    (large : sizeAt s 0 + 2 * s.K 0 ≤ 2 * S.card) :
    s.K 0 < S.card ∧ (s.D 0).card ≤ S.card + errorsAt s 0 := by
  have rate := s.rate 0 (Nat.zero_le _)
  have pos := s.positive 0 (Nat.zero_le _)
  unfold errorsAt sizeAt at *
  omega

/-- Recover from any masked witness matching the selected positions. -/
theorem maskRecovery (s : Schedule F) (f : Word F) (z v γ : F) (off : z ∉ s.D 0)
    (outside : γ ∉ maskBad s f z v) (S : Finset F) (sub : S ⊆ s.D 0)
    (large : sizeAt s 0 + 2 * s.K 0 ≤ 2 * S.card)
    (W : F[X]) (budget : W.degree < ↑(s.K 0))
    (agree : ∀ x ∈ S, W.eval x = masked f z v γ x) :
    ∃ P : F[X], P.degree < ↑(s.K 0) ∧ P.eval z = v ∧ ∀ x ∈ S, P.eval x = f x := by
  obtain ⟨many, dense⟩ := maskSize s S large
  rw [maskMix] at agree
  let mix := mixture (timesX (quotientWord f z v))
    (fun _ : Unit => quotientWord f z v) (fun _ => γ)
  have small : near (s.D 0) (s.K 0) (errorsAt s 0) mix W := by
    refine ⟨budget, ?_⟩
    have incl : ((s.D 0).filter fun x => W.eval x ≠ mix x) ⊆ s.D 0 \ S := by
      intro x hx
      obtain ⟨xd, miss⟩ := mem_filter.mp hx
      exact mem_sdiff.mpr ⟨xd, fun h => miss (agree x h)⟩
    apply (card_le_card incl).trans
    have count := card_sdiff_add_card_eq_card sub
    omega
  obtain ⟨R, H, hr, hh, _, covers⟩ := scalarGood _ _ _ _ _ _ outside W small
  apply recoverOriginal (s.D 0) S _ f z v off sub (s.positive _ (Nat.zero_le _))
    many R (H ()) hr (hh ())
  intro x hx
  have h := (mem_filter.mp (covers (mem_filter.mpr ⟨sub hx, agree x hx⟩))).2
  exact ⟨h.1, h.2 ()⟩

/-- Version 3 has exactly one preconditioning mask before the ordinary folds. -/
theorem protocolThree (t : TranscriptFRI s) (f : Word F) (z v γ : F)
    (off : z ∉ s.D 0) (outside : γ ∉ maskBad s f z v)
    (input : ∀ x ∈ s.D 0, t.U 0 x = masked f z v γ x)
    (S : Finset F) (sub : S ⊆ s.D 0) (ok : ∀ x ∈ S, passes t x)
    (large : sizeAt s 0 + 2 * s.K 0 ≤ 2 * S.card) (clean : cleanFolds t) :
    ∃ P : F[X], P.degree < ↑(s.K 0) ∧ P.eval z = v ∧ ∀ x ∈ S, P.eval x = f x := by
  obtain ⟨W, budget, agree⟩ := protocolTwo t S sub ok large clean
  exact maskRecovery s f z v γ off outside S sub large W budget
    (fun x hx => (agree x hx).trans (input x (sub hx)))

/-- The product space is a scalar mask followed by an independent fold tape.
The folding strategy may vary with the scalar. -/
theorem adaptiveDeep (s : Schedule F) (f : Word F) (z v : F) (off : z ∉ s.D 0)
    (mg : maskGap s f z v) (W : F → Tape F s.r → Fin s.r → Word F)
    (prior : ∀ γ, predictable (W γ)) (fg : ∀ γ a j, foldGap s j (W γ a j)) :
    ∃ bad : Finset (F × Tape F s.r),
      bad.card ≤ Fintype.card (Tape F s.r) * (sizeAt s 0 + (sizeAt s 0 - sizeAt s s.r)) ∧
      ∀ γ (t : TranscriptFRI s), (γ, t.β) ∉ bad →
        (∀ j, W γ t.β j = t.U j.val) → (∀ x ∈ s.D 0, t.U 0 x = masked f z v γ x) →
        ∀ S ⊆ s.D 0, (∀ x ∈ S, passes t x) → sizeAt s 0 + 2 * s.K 0 ≤ 2 * S.card →
          ∃ P : F[X], P.degree < ↑(s.K 0) ∧ P.eval z = v ∧ ∀ x ∈ S, P.eval x = f x := by
  let n := Fintype.card (Tape F s.r)
  let cost := sizeAt s 0 - sizeAt s s.r
  let masks := maskBad s f z v ×ˢ (univ : Finset (Tape F s.r))
  let block := fun γ => ({γ} : Finset F) ×ˢ badTapes s (W γ)
  have mb : masks.card ≤ n * sizeAt s 0 := by
    unfold masks
    rw [card_product, card_univ, Nat.mul_comm]
    exact Nat.mul_le_mul_left _ (maskCount _ _ _ _ mg)
  have fb : (univ.biUnion block).card ≤ n * cost := by
    apply Nat.le_of_mul_le_mul_right _ (Fintype.card_pos (α := F))
    refine (Nat.mul_le_mul_right _ card_biUnion_le).trans ?_
    rw [sum_mul]
    calc
      _ ≤ ∑ _γ : F, n * cost := by
        apply sum_le_sum
        intro γ _
        simpa [block, n, cost] using adaptiveFolds s (W γ) (prior γ) (fg γ)
      _ = _ := by simp [Nat.mul_comm]
  refine ⟨masks ∪ univ.biUnion block, ?_, ?_⟩
  · rw [Nat.mul_add]
    exact (card_union_le _ _).trans (Nat.add_le_add mb fb)
  intro γ t safe realized input S sub ok large
  have outside : γ ∉ maskBad s f z v :=
    fun h => safe (mem_union_left _ (mem_product.mpr ⟨h, mem_univ _⟩))
  have folds : t.β ∉ badTapes s (W γ) := by
    intro h
    apply safe
    exact mem_union_right _ (mem_biUnion.mpr
      ⟨γ, mem_univ _, mem_product.mpr ⟨mem_singleton_self _, h⟩⟩)
  exact protocolThree t f z v γ off outside input S sub ok large
    (cleanOnTape t (W γ) realized folds)

end Stark

#print axioms Stark.maskCount
#print axioms Stark.maskSize
#print axioms Stark.maskRecovery
#print axioms Stark.protocolThree
#print axioms Stark.adaptiveDeep
