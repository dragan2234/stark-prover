import Stark.Schedule

namespace Stark
open Polynomial Finset
variable {F : Type*} [Field F] [DecidableEq F] [Fintype F]

/- Pull the one-direction exception back along the scalar parametrization. -/
open scoped Classical in
noncomputable def badScalar (D : Finset F) (k e : ℕ) (A B : Word F) : Finset F :=
  univ.filter fun β => ¬ recovers D k e A (fun _ : Unit => B) (fun _ => β)

theorem scalarCount (D : Finset F) (k e : ℕ) (A B : Word F)
    (pos : 1 ≤ k) (fit : k ≤ D.card) (rad : 2*e < D.card - k + 1)
    (gap : imageGap D k e A (fun _ : Unit => B)) :
    (badScalar D k e A B).card ≤ D.card := by
  classical
  have inject : (badScalar D k e A B).card ≤
      (exceptional D k e A (fun _ : Unit => B)).card := by
    apply card_le_card_of_injOn (fun b _ => b)
    · intro b hb
      exact mem_filter.mpr ⟨mem_univ _, (mem_filter.mp hb).2⟩
    · exact fun _ _ _ _ h => congrFun h ()
  have h := actualCoordinate D k e A (fun _ : Unit => B) pos fit rad
    (imageToCoefficients _ _ _ _ _ gap)
  rw [Fintype.card_fun, Fintype.card_unit, pow_one] at h
  exact inject.trans (Nat.le_of_mul_le_mul_right h Fintype.card_pos)

theorem scalarGood (D : Finset F) (k e : ℕ) (A B : Word F) (β : F)
    (outside : β ∉ badScalar D k e A B) :
    recovers D k e A (fun _ : Unit => B) (fun _ => β) := by
  classical
  by_contra fail
  exact outside (mem_filter.mpr ⟨mem_univ _, fail⟩)

/-- Choose both child words from the incoming table alone. -/
noncomputable def evenWord (U : Word F) := (componentWords U).choose
noncomputable def oddWord (U : Word F) := (componentWords U).choose_spec.choose

variable {s : Schedule F}

noncomputable def foldBad (s : Schedule F) (j : Fin s.r) (U : Word F) :=
  badScalar (s.D (j.val+1)) (s.K (j.val+1)) (errorsAt s (j.val+1)) (evenWord U) (oddWord U)

def foldGap (s : Schedule F) (j : Fin s.r) (U : Word F) : Prop :=
  imageGap (s.D (j.val+1)) (s.K (j.val+1)) (errorsAt s (j.val+1))
    (evenWord U) (fun _ : Unit => oddWord U)

theorem foldCount (s : Schedule F) (j : Fin s.r) (U : Word F)
    (gap : foldGap s j U) : (foldBad s j U).card ≤ sizeAt s (j.val+1) := by
  have rate := s.rate (j.val+1) j.isLt
  exact scalarCount _ _ _ _ _ (s.positive _ j.isLt) (by omega)
    (by unfold errorsAt sizeAt; omega) gap

def cleanFolds (t : TranscriptFRI s) : Prop :=
  ∀ j : Fin s.r, t.β j ∉ foldBad s j (t.U j.val)

/-- Recover on every projected set, starting with the actual terminal polynomial.
The completed path set need not have been selected before the challenges. -/
theorem backward (t : TranscriptFRI s) (S : Finset F) (sub : S ⊆ s.D 0)
    (ok : ∀ x ∈ S, passes t x) (large : sizeAt s 0 + 2 * s.K 0 ≤ 2 * S.card)
    (clean : cleanFolds t) (j : ℕ) (hj : j ≤ s.r) :
    ∃ P : F[X], P.degree < ↑(s.K j) ∧ ∀ x ∈ sites S j, P.eval x = t.U j x := by
  induction hj using Nat.decreasingInduction with
  | self =>
    exact ⟨t.terminal, t.budget, fun x hx => t.last x (sitesInside s sub _ le_rfl hx)⟩
  | of_succ j hj ih =>
    obtain ⟨W, hw, agrees⟩ := ih
    let i : Fin s.r := ⟨j, hj⟩
    have good := scalarGood _ _ _ _ _ _ (clean i)
    have dense := siteBudget s S large (j+1) hj
    unfold sizeAt at dense
    rw [s.square j hj, siteNext] at dense
    change recovers (s.D (j+1)) _ _ _ _ _ at good
    rw [s.square j hj] at good
    have localEq : ∀ x ∈ sites S j, W.eval (x^2) = foldAt (t.U j) (t.β i) x := by
      intro x hx
      have mem : x^2 ∈ sites S (j+1) := by
        rw [siteNext]
        exact mem_image_of_mem (fun y => y^2) hx
      exact (agrees _ mem).trans (localPass t ok i x hx)
    obtain ⟨P, hp, h⟩ := recoverStep (t.U j) (evenWord _) (oddWord _) (t.β i)
      (s.D j) (sites S j) W (s.K (j+1)) (errorsAt s (j+1)) (s.positive _ hj)
      s.two (s.nonzero j hj) (sitesInside s sub j (by omega))
      (componentWords (t.U j)).choose_spec.choose_spec good hw dense localEq
    rw [s.halve j hj]
    exact ⟨P, hp, fun x hx => (h x hx).1⟩

theorem protocolTwo (t : TranscriptFRI s) (S : Finset F) (sub : S ⊆ s.D 0)
    (ok : ∀ x ∈ S, passes t x) (large : sizeAt s 0 + 2 * s.K 0 ≤ 2 * S.card)
    (clean : cleanFolds t) :
    ∃ P : F[X], P.degree < ↑(s.K 0) ∧ ∀ x ∈ S, P.eval x = t.U 0 x := by
  simpa only [siteZero] using backward t S sub ok large clean 0 (Nat.zero_le _)

/-- Random tapes list independent uniform field draws. An event at i may use
the entire earlier history but its forbidden set must be fixed before draw i. -/
abbrev Tape (F : Type*) (r : ℕ) := Fin r → F

def predictable {r : ℕ} {L : Type*} (W : Tape F r → Fin r → L) : Prop :=
  ∀ i a b, (∀ j, j < i → a j = b j) → W a i = W b i

omit [Field F] in
/-- Replace one draw by a free field element and retain the old bad draw.
This injects failing tapes × F into a union with at most c entries per tape. -/
theorem adaptiveCount {r : ℕ} (i : Fin r) (bad : Tape F r → Finset F) (c : ℕ)
    (prefixOnly : ∀ a b, (∀ j, j < i → a j = b j) → bad a = bad b)
    (bound : ∀ a, (bad a).card ≤ c) :
    (univ.filter fun a => a i ∈ bad a).card * Fintype.card F ≤
      Fintype.card (Tape F r) * c := by
  let swap : Tape F r × F → Tape F r × F :=
    fun p => (Function.update p.1 i p.2, p.1 i)
  have inv : Function.Involutive swap := by
    rintro ⟨a,b⟩
    simp [swap]
  let targets := fun a : Tape F r => ({a} : Finset (Tape F r)) ×ˢ bad a
  have inject : ((univ.filter fun a => a i ∈ bad a) ×ˢ (univ : Finset F)).card ≤
      (univ.biUnion targets).card := by
    apply card_le_card_of_injOn swap _ inv.injective.injOn
    rintro ⟨a,b⟩ hab
    have h : a i ∈ bad a := (mem_filter.mp (mem_product.mp hab).1).2
    have same := prefixOnly a (Function.update a i b)
      (fun j hj => (Function.update_of_ne (ne_of_lt hj) b a).symm)
    rw [same] at h
    exact mem_biUnion.mpr ⟨_, mem_univ _, mem_product.mpr ⟨mem_singleton_self _, h⟩⟩
  rw [card_product, card_univ] at inject
  refine (inject.trans card_biUnion_le).trans ?_
  calc
    _ ≤ ∑ _a : Tape F r, c := by
      apply sum_le_sum
      intro a _
      simpa [targets] using bound a
    _ = _ := by simp

/-- Incoming words indexed by tapes. No future word is fixed by this definition. -/
noncomputable def badTapes (s : Schedule F) (W : Tape F s.r → Fin s.r → Word F) :=
  univ.biUnion fun j : Fin s.r => univ.filter fun a : Tape F s.r => a j ∈ foldBad s j (W a j)

theorem adaptiveFolds (s : Schedule F) (W : Tape F s.r → Fin s.r → Word F)
    (prior : predictable W) (gap : ∀ a j, foldGap s j (W a j)) :
    (badTapes s W).card * Fintype.card F ≤
      Fintype.card (Tape F s.r) * (sizeAt s 0 - sizeAt s s.r) := by
  have cost : sizeAt s 0 - sizeAt s s.r = ∑ j : Fin s.r, sizeAt s (j.val+1) := by
    have h := scheduleCost s
    rw [Finset.sum_range] at h
    omega
  unfold badTapes
  refine (Nat.mul_le_mul_right _ card_biUnion_le).trans ?_
  rw [sum_mul, cost, mul_sum]
  apply sum_le_sum
  intro j _
  exact adaptiveCount j (fun a => foldBad s j (W a j)) _
    (fun a b h => congrArg (foldBad s j) (prior j a b h))
    (fun a => foldCount s j _ (gap a j))

/-- A realized conversation can have arbitrary later messages. Only its
incoming words must coincide with those produced on this tape. -/
theorem cleanOnTape (t : TranscriptFRI s) (W : Tape F s.r → Fin s.r → Word F)
    (realized : ∀ j, W t.β j = t.U j.val) (outside : t.β ∉ badTapes s W) :
    cleanFolds t := by
  intro j fail
  apply outside
  apply mem_biUnion.mpr
  refine ⟨j, mem_univ _, mem_filter.mpr ⟨mem_univ _, ?_⟩⟩
  rwa [realized]

/-- The bad set is chosen before the realized transcript and passing subset. -/
theorem adaptiveRecovery (s : Schedule F) (W : Tape F s.r → Fin s.r → Word F)
    (prior : predictable W) (gap : ∀ a j, foldGap s j (W a j)) :
    ∃ bad : Finset (Tape F s.r),
      bad.card * Fintype.card F ≤ Fintype.card (Tape F s.r) * (sizeAt s 0 - sizeAt s s.r) ∧
      ∀ t : TranscriptFRI s, (∀ j, W t.β j = t.U j.val) → t.β ∉ bad →
        ∀ S ⊆ s.D 0, (∀ x ∈ S, passes t x) → sizeAt s 0 + 2 * s.K 0 ≤ 2 * S.card →
          ∃ P : F[X], P.degree < ↑(s.K 0) ∧ ∀ x ∈ S, P.eval x = t.U 0 x := by
  exact ⟨badTapes s W, adaptiveFolds s W prior gap, fun t realized outside S sub ok large =>
    protocolTwo t S sub ok large (cleanOnTape t W realized outside)⟩

end Stark

#print axioms Stark.scalarCount
#print axioms Stark.scalarGood
#print axioms Stark.foldCount
#print axioms Stark.backward
#print axioms Stark.protocolTwo
#print axioms Stark.adaptiveCount
#print axioms Stark.adaptiveFolds
#print axioms Stark.cleanOnTape
#print axioms Stark.adaptiveRecovery
