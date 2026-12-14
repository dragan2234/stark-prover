import Stark.Basic

/-! Counting uniform draws. All probability statements use integer cross products. -/
namespace Stark
open Finset

section Image
variable {A B : Type*} [AddCommGroup A] [Fintype A] [AddCommGroup B] [DecidableEq B]

/-- Every occupied fiber is a translate of the fiber through zero. -/
theorem uniformFiber (f : A → B) (law : ∀ a b, f (a + b) = f a - f 0 + f b)
    (y : B) (hy : y ∈ univ.image f) :
    (univ.filter fun a => f a = y).card =
    (univ.filter fun a => f a = f 0).card := by
  obtain ⟨b, _, rfl⟩ := mem_image.mp hy
  apply card_nbij' (fun a => a - b) (fun a => a + b)
  · intro a ha
    have h := law (a - b) b
    rw [sub_add_cancel, (mem_filter.mp ha).2] at h
    exact mem_filter.mpr ⟨mem_univ _, sub_eq_zero.mp (add_eq_right.mp h.symm)⟩
  · intro a ha
    simp [law, (mem_filter.mp ha).2]
  · intro a _
    exact sub_add_cancel a b
  · intro a _
    exact add_sub_cancel_right a b

/-- The count for any subset of the image has the same multiplicity factor.
No rank or independence hypothesis on the directions is needed. -/
theorem uniformImage (f : A → B) (law : ∀ a b, f (a + b) = f a - f 0 + f b)
    (T : Finset B) (ht : T ⊆ univ.image f) :
    (univ.filter fun a => f a ∈ T).card =
    T.card * (univ.filter fun a => f a = f 0).card := by
  rw [← sum_card_fiberwise_eq_card_filter]
  exact (sum_congr rfl (fun y hy => uniformFiber f law y (ht hy))).trans (by simp)

end Image

variable {F ι : Type*} [Field F] [Fintype ι]

def affine (c : F) (b a : ι → F) : F := c + ∑ i, a i * b i

theorem affineLaw (c : F) (b a t : ι → F) :
    affine c b (a + t) = affine c b a - affine c b 0 + affine c b t := by
  simp [affine, add_mul, sum_add_distrib, add_assoc, add_left_comm, add_comm]

theorem constantNonzero (c : F) (hc : c ≠ 0) (a : ι → F) :
    affine c 0 a ≠ 0 := by simpa [affine] using hc

variable [Fintype F] [DecidableEq F] [DecidableEq ι]

def zeroDraws (c : F) (b : ι → F) : Finset (ι → F) :=
  univ.filter fun a => affine c b a = 0

/-- Exact zero count times the field size equals the size of the draw space. -/
theorem affineZeroCount (c : F) (b : ι → F) (active : ∃ i, b i ≠ 0) :
    (zeroDraws c b).card * Fintype.card F = Fintype.card (ι → F) := by
  obtain ⟨j, hj⟩ := active
  have onto : (univ : Finset F) ⊆ univ.image (affine c b) := by
    intro y _
    refine mem_image.mpr ⟨fun i => if i = j then (y-c) / b j else 0, mem_univ _, ?_⟩
    simp [affine, ite_mul, div_mul_cancel₀ _ hj]
  have h := uniformImage _ (affineLaw c b) univ onto
  rw [← uniformFiber _ (affineLaw c b) 0 (onto (mem_univ _))] at h
  simpa [zeroDraws, Nat.mul_comm] using h.symm

/-- A union bound, allowing identical coordinates and pure constant discrepancies. -/
theorem cancellationUnion {X : Type*} (S : Finset X) (c : X → F) (b : X → ι → F)
    (nonzero : ∀ x ∈ S, c x ≠ 0 ∨ ∃ i, b x i ≠ 0) :
    (S.biUnion fun x => zeroDraws (c x) (b x)).card * Fintype.card F ≤
    S.card * Fintype.card (ι → F) := by
  refine (Nat.mul_le_mul_right _ card_biUnion_le).trans ?_
  rw [sum_mul]
  calc
    _ ≤ ∑ _x ∈ S, Fintype.card (ι → F) := by
      apply sum_le_sum
      intro x hx
      by_cases h : ∃ i, b x i ≠ 0
      · exact (affineZeroCount _ _ h).le
      · have hc := (nonzero x hx).resolve_right h
        have hb : b x = 0 := funext fun i => by
          by_contra ne
          exact h ⟨i, ne⟩
        simp [hb, zeroDraws, constantNonzero _ hc]
    _ = _ := by simp

end Stark

#print axioms Stark.uniformFiber
#print axioms Stark.uniformImage
#print axioms Stark.affineLaw
#print axioms Stark.constantNonzero
#print axioms Stark.affineZeroCount
#print axioms Stark.cancellationUnion
