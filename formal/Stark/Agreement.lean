import Stark.Affine

/-! Unique-decoding version of actual-coordinate recovery. The only external
mathematical premise is passed as an argument, never added to the environment. -/
namespace Stark
open Finset Polynomial

variable {F ι : Type*} [Field F] [DecidableEq F] [Fintype ι]

/-- Words are inspected only on the distinct field points in D. -/
abbrev Word (F : Type*) := F → F

def agreement (D : Finset F) (u : Word F) (P : F[X]) :=
  D.filter fun x => P.eval x = u x

def near (D : Finset F) (k e : ℕ) (u : Word F) (P : F[X]) : Prop :=
  P.degree < k ∧ (D.filter fun x => P.eval x ≠ u x).card ≤ e

def mixture (u : Word F) (v : ι → Word F) (a : ι → F) : Word F :=
  fun x => affine (u x) (fun i => v i x) a

noncomputable def polynomialMix (P : F[X]) (R : ι → F[X]) (a : ι → F) :=
  P + ∑ i, C (a i) * R i

def joint (D : Finset F) (u : Word F) (v : ι → Word F) (P : F[X]) (R : ι → F[X]) :=
  D.filter fun x => P.eval x = u x ∧ ∀ i, (R i).eval x = v i x

def common (D : Finset F) (k e : ℕ) (u : Word F) (v : ι → Word F) : Prop :=
  ∃ P R, P.degree < (k : WithBot ℕ) ∧ (∀ i, (R i).degree < (k : WithBot ℕ)) ∧
    (D \ joint D u v P R).card ≤ e

def recovers (D : Finset F) (k e : ℕ) (u : Word F) (v : ι → Word F) (a : ι → F) : Prop :=
  ∀ W, near D k e (mixture u v a) W →
    ∃ (P : F[X]) (R : ι → F[X]), P.degree < k ∧ (∀ i, (R i).degree < k) ∧
      W = polynomialMix P R a ∧ agreement D (mixture u v a) W ⊆ joint D u v P R

omit [DecidableEq F] in
theorem mixtureLaw (u : Word F) (v : ι → Word F) (a b : ι → F) :
    mixture u v (a + b) = mixture u v a - mixture u v 0 + mixture u v b := by
  funext x
  exact affineLaw (u x) (fun i => v i x) a b

omit [DecidableEq F] in
theorem mixDegree {k : ℕ} (P : F[X]) (R : ι → F[X]) (a : ι → F)
    (hp : P.degree < k) (hr : ∀ i, (R i).degree < k) :
    (polynomialMix P R a).degree < k := by
  rw [degree_lt_iff_coeff_zero] at hp ⊢
  intro j hj
  have h : ∀ i, (R i).coeff j = 0 :=
    fun i => (degree_lt_iff_coeff_zero _ _).mp (hr i) j hj
  simp [polynomialMix, coeff_add, finset_sum_coeff, coeff_C_mul, hp j hj, h]

omit [DecidableEq F] in
theorem mixDiscrepancy (u : Word F) (v : ι → Word F) (P : F[X]) (R : ι → F[X])
    (a : ι → F) (x : F) :
    (polynomialMix P R a).eval x - mixture u v a x =
      affine (P.eval x - u x) (fun i => (R i).eval x - v i x) a := by
  simp only [polynomialMix, eval_add, eval_finset_sum, eval_mul, eval_C,
    mixture, affine, mul_sub, sum_sub_distrib]
  exact add_sub_add_comm _ _ _ _

variable [Fintype F] [DecidableEq ι]

open scoped Classical in
noncomputable def closeDraws (D : Finset F) (k e : ℕ) (u : Word F) (v : ι → Word F) :=
  univ.filter fun a => ∃ W, near D k e (mixture u v a) W

open scoped Classical in
noncomputable def exceptional (D : Finset F) (k e : ℕ) (u : Word F) (v : ι → Word F) :=
  univ.filter fun a => ¬ recovers D k e u v a

/-- Coefficient form of BCIKS 1.7, unique branch, for this fixed tuple.
The strict threshold is the close fraction > M/Q, with no division. -/
def BCIKS (D : Finset F) (k e : ℕ) (u : Word F) (v : ι → Word F) : Prop :=
  D.card * Fintype.card (ι → F) < (closeDraws D k e u v).card * Fintype.card F →
    common D k e u v

theorem noCommonBound (D : Finset F) (k e : ℕ) (u : Word F) (v : ι → Word F)
    (gap : BCIKS D k e u v) (none : ¬ common D k e u v) :
    (exceptional D k e u v).card * Fintype.card F ≤ D.card * Fintype.card (ι → F) := by
  classical
  have sub : exceptional D k e u v ⊆ closeDraws D k e u v := by
    intro a ha
    refine mem_filter.mpr ⟨mem_univ _, ?_⟩
    by_contra no
    exact (mem_filter.mp ha).2 (fun W h => (no ⟨W, h⟩).elim)
  exact (Nat.mul_le_mul_right _ (card_le_card sub)).trans
    (le_of_not_gt fun h => none (gap h))

theorem commonBound (D : Finset F) (k e : ℕ) (u : Word F) (v : ι → Word F)
    (pos : 1 ≤ k) (fit : k ≤ D.card) (radius : 2 * e < D.card - k + 1)
    (existsJoint : common D k e u v) :
    (exceptional D k e u v).card * Fintype.card F ≤ e * Fintype.card (ι → F) := by
  classical
  obtain ⟨P, R, hp, hr, count⟩ := existsJoint
  let S := D \ joint D u v P R
  let c := fun x => P.eval x - u x
  let b := fun x i => (R i).eval x - v i x
  have active : ∀ x ∈ S, c x ≠ 0 ∨ ∃ i, b x i ≠ 0 := by
    intro x hx
    obtain ⟨xd, miss⟩ := mem_sdiff.mp hx
    by_contra! h
    exact miss (mem_filter.mpr ⟨xd, sub_eq_zero.mp h.1, fun i => sub_eq_zero.mp (h.2 i)⟩)
  have sub : exceptional D k e u v ⊆ S.biUnion (fun x => zeroDraws (c x) (b x)) := by
    intro a ha
    by_contra outside
    apply (mem_filter.mp ha).2
    intro W hw
    have errors : (D.filter fun x => (polynomialMix P R a).eval x ≠ mixture u v a x) ⊆ S := by
      intro x hx
      obtain ⟨xd, diff⟩ := mem_filter.mp hx
      refine mem_sdiff.mpr ⟨xd, fun hj => diff ?_⟩
      obtain ⟨h0, h1⟩ := (mem_filter.mp hj).2
      apply sub_eq_zero.mp
      rw [mixDiscrepancy]
      simp [affine, h0, h1]
    have eq := uniqueDecoding D (mixture u v a) e pos fit hw.1
      (mixDegree P R a hp hr) hw.2 ((card_le_card errors).trans count) radius
    subst W
    refine ⟨P, R, hp, hr, rfl, ?_⟩
    intro x hx
    obtain ⟨xd, matchAt⟩ := mem_filter.mp hx
    by_contra miss
    apply outside
    refine mem_biUnion.mpr ⟨x, mem_sdiff.mpr ⟨xd, miss⟩, mem_filter.mpr ⟨mem_univ _, ?_⟩⟩
    exact (mixDiscrepancy u v P R a x).symm.trans (sub_eq_zero.mpr matchAt)
  exact (Nat.mul_le_mul_right _ (card_le_card sub)).trans
    ((cancellationUnion S c b active).trans (Nat.mul_le_mul_right _ count))

/-- One exceptional set for the fixed tuple, before any close witness is selected. -/
theorem actualCoordinate (D : Finset F) (k e : ℕ) (u : Word F) (v : ι → Word F)
    (pos : 1 ≤ k) (fit : k ≤ D.card) (radius : 2 * e < D.card - k + 1)
    (gap : BCIKS D k e u v) :
    (exceptional D k e u v).card * Fintype.card F ≤ D.card * Fintype.card (ι → F) := by
  by_cases h : common D k e u v
  · exact (commonBound D k e u v pos fit radius h).trans
      (Nat.mul_le_mul_right _ (by omega))
  · exact noCommonBound D k e u v gap h

/-- Restrict the pushforward to D. Values of word extensions off D play no role. -/
def restrictedMix (D : Finset F) (u : Word F) (v : ι → Word F) (a : ι → F) :
    ↥D → F := fun x => mixture u v a x.val

/-- BCIKS as a threshold on distinct restricted words, without weighting by
the number of presentations of a word. -/
def imageGap (D : Finset F) (k e : ℕ) (u : Word F) (v : ι → Word F) : Prop :=
  (univ.image (restrictedMix D u v)).card * D.card <
    ((closeDraws D k e u v).image (restrictedMix D u v)).card * Fintype.card F →
      common D k e u v

theorem imageToCoefficients (D : Finset F) (k e : ℕ) (u : Word F) (v : ι → Word F)
    (gap : imageGap D k e u v) : BCIKS D k e u v := by
  classical
  let f := restrictedMix D u v
  let good := closeDraws D k e u v
  let mult := (univ.filter fun a => f a = f 0).card
  have law : ∀ a b, f (a + b) = f a - f 0 + f b := by
    intro a b
    funext x
    exact congrFun (mixtureLaw u v a b) x.val
  have all : Fintype.card (ι → F) = (univ.image f).card * mult := by
    have h := uniformImage f law (univ.image f) (Subset.refl _)
    have heq : (univ.filter fun a => f a ∈ univ.image f) = univ :=
      filter_true_of_mem fun a ha => mem_image_of_mem f ha
    rw [heq, card_univ] at h
    exact h
  have le : good.card ≤ (good.image f).card * mult := by
    refine le_trans (card_le_card ?_) (uniformImage f law (good.image f)
      (image_mono f (subset_univ good))).le
    exact fun a ha => mem_filter.mpr ⟨mem_univ _, mem_image_of_mem f ha⟩
  intro h
  apply gap
  apply lt_of_not_ge; intro small
  apply (not_le.mpr h)
  change good.card * Fintype.card F ≤ D.card * Fintype.card (ι → F)
  rw [all]
  refine (Nat.mul_le_mul_right _ le).trans ?_
  change (good.image f).card * Fintype.card F ≤ (univ.image f).card * D.card at small
  exact (show (good.image f).card * mult * Fintype.card F =
    (good.image f).card * Fintype.card F * mult by ac_rfl).le.trans
    ((Nat.mul_le_mul_right mult small).trans (le_of_eq (by ac_rfl)))

/-- The same count bound, with recovery spelled out outside one fixed set. -/
theorem recoveryOutside (D : Finset F) (k e : ℕ) (u : Word F) (v : ι → Word F)
    (pos : 1 ≤ k) (fit : k ≤ D.card) (radius : 2 * e < D.card - k + 1)
    (gap : imageGap D k e u v) :
    ∃ bad : Finset (ι → F), bad.card * Fintype.card F ≤ D.card * Fintype.card (ι → F) ∧
      ∀ a ∉ bad, recovers D k e u v a := by
  classical
  refine ⟨exceptional D k e u v, actualCoordinate D k e u v pos fit radius
    (imageToCoefficients D k e u v gap), ?_⟩
  intro a ha
  by_contra failed
  exact ha (mem_filter.mpr ⟨mem_univ _, failed⟩)
end Stark

#print axioms Stark.mixtureLaw
#print axioms Stark.mixDegree
#print axioms Stark.mixDiscrepancy
#print axioms Stark.noCommonBound
#print axioms Stark.commonBound
#print axioms Stark.actualCoordinate
#print axioms Stark.imageToCoefficients
#print axioms Stark.recoveryOutside
