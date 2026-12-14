import Stark.Folding

namespace Stark
open Finset Polynomial
variable {F : Type*} [Field F] [DecidableEq F]

/-- Only levels 0,...,r are used. Domains may stop with a nonconstant budget. -/
structure Schedule (F : Type*) [Field F] [DecidableEq F] where
  r : ℕ
  D : ℕ → Finset F
  K : ℕ → ℕ
  two : (2 : F) ≠ 0
  positive : ∀ j ≤ r, 1 ≤ K j
  rate : ∀ j ≤ r, 2 * K j ≤ (D j).card
  nonzero : ∀ j < r, 0 ∉ D j
  closed : ∀ j < r, ∀ x ∈ D j, -x ∈ D j
  square : ∀ j < r, D (j+1) = (D j).image fun x => x^2
  halve : ∀ j < r, K j = 2 * K (j+1)

def project : ℕ → F → F
  | 0, x => x
  | j+1, x => (project j x)^2

def sites (S : Finset F) (j : ℕ) := S.image (project j)
def sizeAt (s : Schedule F) (j : ℕ) := (s.D j).card
def errorsAt (s : Schedule F) (j : ℕ) := (sizeAt s j - 2 * s.K j) / 2

/-- A fixed conversation, with a terminal word defined by its coefficients. -/
structure TranscriptFRI (s : Schedule F) where
  U : ℕ → Word F
  β : Fin s.r → F
  terminal : F[X]
  budget : terminal.degree < ↑(s.K s.r)
  last : ∀ x ∈ s.D s.r, terminal.eval x = U s.r x

def passes {s : Schedule F} (t : TranscriptFRI s) (x : F) : Prop :=
  ∀ j : Fin s.r, t.U (j.val+1) (project (j.val+1) x) =
    foldAt (t.U j.val) (t.β j) (project j.val x)

theorem siteZero (S : Finset F) : sites S 0 = S := by
  simp [sites, show project (F := F) 0 = id from rfl]

theorem siteNext (S : Finset F) (j : ℕ) :
    sites S (j+1) = (sites S j).image (fun x => x^2) := by
  rw [sites, sites, image_image]
  rfl

theorem sizeHalf (s : Schedule F) (j : ℕ) (hj : j < s.r) :
    sizeAt s j = 2 * sizeAt s (j+1) := by
  unfold sizeAt
  rw [s.square j hj]
  exact squareSize _ (s.closed j hj) (s.nonzero j hj) s.two

theorem scheduleCost (s : Schedule F) :
    (∑ j ∈ range s.r, sizeAt s (j+1)) + sizeAt s s.r = sizeAt s 0 :=
  foldingSum _ _ (sizeHalf s)

theorem sitesInside (s : Schedule F) {S : Finset F} (sub : S ⊆ s.D 0)
    (j : ℕ) (hj : j ≤ s.r) : sites S j ⊆ s.D j := by
  induction j with
  | zero => rwa [siteZero]
  | succ j ih =>
    rw [siteNext, s.square j hj]
    exact image_mono _ (ih (by omega))

theorem localPass {s : Schedule F} (t : TranscriptFRI s) {S : Finset F}
    (ok : ∀ x ∈ S, passes t x) (j : Fin s.r) (x : F) (hx : x ∈ sites S j.val) :
    t.U (j.val+1) (x^2) = foldAt (t.U j.val) (t.β j) x := by
  obtain ⟨a, ha, rfl⟩ := mem_image.mp hx
  exact ok a ha j

/-- Cross-multiplied threshold 1/2 + K/M is preserved at every level. -/
theorem siteDensity [Fintype F] (s : Schedule F) (S : Finset F)
    (large : sizeAt s 0 + 2 * s.K 0 ≤ 2 * S.card) (j : ℕ) (hj : j ≤ s.r) :
    sizeAt s j + 2 * s.K j ≤ 2 * (sites S j).card := by
  induction j with
  | zero => rwa [siteZero]
  | succ j ih =>
    have prev := ih (by omega)
    have h := projectedDensity (s.D j) (sites S j) (s.closed j hj) (s.nonzero j hj) s.two
    rw [← siteNext, ← s.square j hj] at h
    change (sites S j).card * sizeAt s (j+1) ≤ (sites S (j+1)).card * sizeAt s j at h
    rw [sizeHalf s j hj, ← Nat.mul_assoc, Nat.mul_comm _ 2] at h
    have pos : 0 < sizeAt s (j+1) := by
      unfold sizeAt
      have := s.positive (j+1) hj
      have := s.rate (j+1) hj
      omega
    have bound := Nat.le_of_mul_le_mul_right h pos
    rw [sizeHalf s j hj, s.halve j hj] at prev
    omega

theorem siteBudget [Fintype F] (s : Schedule F) (S : Finset F)
    (large : sizeAt s 0 + 2 * s.K 0 ≤ 2 * S.card) (j : ℕ) (hj : j ≤ s.r) :
    sizeAt s j ≤ (sites S j).card + errorsAt s j := by
  have := siteDensity s S large j hj
  unfold errorsAt
  omega

end Stark

#print axioms Stark.siteZero
#print axioms Stark.siteNext
#print axioms Stark.sizeHalf
#print axioms Stark.scheduleCost
#print axioms Stark.sitesInside
#print axioms Stark.localPass
#print axioms Stark.siteDensity
#print axioms Stark.siteBudget
