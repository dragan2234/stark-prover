import Stark.Agreement
import Mathlib.Tactic.Ring

/-! Binary FRI. Characteristic different from two is expressed by a nonzero
field element. Parent evaluation sites occur in nonzero opposite pairs. -/
namespace Stark
open Polynomial Finset
variable {F : Type*} [Field F]

noncomputable def reconstruct (A B : F[X]) : F[X] :=
  A.comp (X ^ 2) + X * B.comp (X ^ 2)

def evenAt (U : Word F) (x : F) := (U x + U (-x)) / 2
def oddAt (U : Word F) (x : F) := (U x - U (-x)) / (2 * x)
def foldAt (U : Word F) (β x : F) := evenAt U x + β * oddAt U x

theorem reconstructEval (A B : F[X]) (x : F) :
    (reconstruct A B).eval x = A.eval (x^2) + x * B.eval (x^2) := by
  simp [reconstruct, eval_comp]

theorem evenEval (A B : F[X]) (two : (2 : F) ≠ 0) (x : F) :
    evenAt (fun t => (reconstruct A B).eval t) x = A.eval (x^2) := by
  rw [evenAt, div_eq_iff two]
  simp only [reconstructEval, neg_sq]
  ring

theorem oddEval (A B : F[X]) (two : (2 : F) ≠ 0) {x : F} (hx : x ≠ 0) :
    oddAt (fun t => (reconstruct A B).eval t) x = B.eval (x^2) := by
  rw [oddAt, div_eq_iff (mul_ne_zero two hx)]
  simp only [reconstructEval, neg_sq]
  ring

theorem foldEval (A B : F[X]) (β : F) (two : (2 : F) ≠ 0) {x : F} (hx : x ≠ 0) :
    foldAt (fun t => (reconstruct A B).eval t) β x = (A + C β * B).eval (x^2) := by
  rw [foldAt, evenEval A B two, oddEval A B two hx, eval_add, eval_mul, eval_C]

theorem foldDegree (A B : F[X]) (β : F) {k : ℕ}
    (ha : A.degree < k) (hb : B.degree < k) :
    (A + C β * B).degree < k := by
  simpa [polynomialMix, Fintype.sum_unique] using
    mixDegree A (fun _ : Unit => B) (fun _ => β) ha (fun _ => hb)

theorem reconstructionDegree (A B : F[X]) {k : ℕ} (pos : 1 ≤ k)
    (ha : A.degree < k) (hb : B.degree < k) :
    (reconstruct A B).degree < ↑(2 * k) := by
  have small (P : F[X]) (h : P.degree < k) : (P.comp (X^2)).natDegree < 2 * k - 1 := by
    rw [natDegree_comp, natDegree_X_pow]
    have hp : P.natDegree < k := by
      by_cases z : P = 0
      · simpa [z] using pos
      · exact (natDegree_lt_iff_degree_lt z).mpr h
    omega
  have a := small A ha
  have b := small B hb
  have bound := natDegree_add_le (A.comp (X^2)) (X * B.comp (X^2))
  have mul := natDegree_mul_le (p := (X : F[X])) (q := B.comp (X^2))
  rw [natDegree_X] at mul
  apply degree_le_natDegree.trans_lt
  rw [Nat.cast_lt]
  unfold reconstruct
  omega

/-- Both signs follow from agreement of the two component words at one child. -/
theorem recoverPair (U : Word F) (A B : F[X]) (two : (2 : F) ≠ 0)
    {x : F} (hx : x ≠ 0) (ha : A.eval (x^2) = evenAt U x)
    (hb : B.eval (x^2) = oddAt U x) :
    (reconstruct A B).eval x = U x ∧ (reconstruct A B).eval (-x) = U (-x) := by
  have h : x * oddAt U x = (U x - U (-x)) / 2 := by
    rw [eq_div_iff two, mul_comm x, mul_assoc, mul_comm x, oddAt,
      div_mul_cancel₀ _ (mul_ne_zero two hx)]
  rw [reconstructEval, reconstructEval, neg_sq, ha, hb, neg_mul, h, evenAt]
  constructor
  · rw [← add_div, div_eq_iff two]
    ring
  · rw [← sub_eq_add_neg, ← sub_div, div_eq_iff two]
    ring

theorem signInvariant (U : Word F) (x : F) :
    evenAt U (-x) = evenAt U x ∧ oddAt U (-x) = oddAt U x := by
  simp [evenAt, oddAt, add_comm, div_neg, ← neg_div, neg_sub]

variable [DecidableEq F]

/-- Any sign-closed nonzero domain, including an even multiplicative coset. -/
theorem squareFiber (D : Finset F) (closed : ∀ x ∈ D, -x ∈ D) (nz : 0 ∉ D)
    (two : (2 : F) ≠ 0) {x : F} (hx : x ∈ D) :
    (D.filter fun z => z^2 = x^2) = {x, -x} ∧
      (D.filter fun z => z^2 = x^2).card = 2 := by
  have distinct : x ≠ -x := by
    intro eq
    have h : 2 * x = 0 := by rw [two_mul, ← sub_neg_eq_add, ← eq, sub_self]
    exact nz ((mul_eq_zero.mp h).resolve_left two ▸ hx)
  have pair : (D.filter fun z => z^2 = x^2) = {x, -x} := by
    ext z
    simp only [mem_filter, sq_eq_sq_iff_eq_or_eq_neg, mem_insert, mem_singleton]
    exact ⟨And.right, fun h => ⟨h.elim (fun e => e.symm ▸ hx)
      (fun e => e.symm ▸ closed x hx), h⟩⟩
  exact ⟨pair, pair ▸ card_pair distinct⟩

theorem squareSize (D : Finset F) (closed : ∀ x ∈ D, -x ∈ D) (nz : 0 ∉ D)
    (two : (2 : F) ≠ 0) :
    D.card = 2 * (D.image fun x => x^2).card := by
  rw [card_eq_sum_card_image (fun x : F => x^2) D]
  have h : ∀ y ∈ D.image (fun x => x^2), (D.filter fun z => z^2 = y).card = 2 := by
    intro y hy
    obtain ⟨x, hx, rfl⟩ := mem_image.mp hy
    exact (squareFiber D closed nz two hx).2
  exact (sum_congr rfl h).trans (by simp [Nat.mul_comm])

omit [DecidableEq F] in
/-- The two component words exist before choosing a folding coefficient.
On nonsquares use an arbitrary default. -/
theorem componentWords (U : Word F) :
    ∃ A B : Word F, ∀ x, A (x^2) = evenAt U x ∧ B (x^2) = oddAt U x := by
  classical
  let root : F → F := fun y =>
    if h : ∃ x : F, x^2 = y then h.choose else 0
  refine ⟨fun y => evenAt U (root y), fun y => oddAt U (root y), ?_⟩
  intro x
  have sq : (root (x^2))^2 = x^2 := by
    have h : ∃ z : F, z^2 = x^2 := ⟨x, rfl⟩
    unfold root
    rw [dif_pos h]
    exact h.choose_spec
  dsimp only
  rcases sq_eq_sq_iff_eq_or_eq_neg.mp sq with h | h
  · rw [h]
    exact ⟨rfl, rfl⟩
  · rw [h]
    exact signInvariant U x

/-- Sign closure follows for a coset whenever its subgroup contains −1. -/
theorem cosetClosed (H : Finset F) (g : F) (minus : (-1 : F) ∈ H)
    (mul : ∀ a ∈ H, ∀ b ∈ H, a * b ∈ H) :
    ∀ x ∈ H.image (fun z => g * z), -x ∈ H.image (fun z => g * z) := by
  intro x hx
  obtain ⟨a, ha, rfl⟩ := mem_image.mp hx
  exact mem_image.mpr ⟨-1 * a, mul _ minus _ ha, by simp⟩

/-- Selected sites cannot be sparser after squaring. Cross multiplication
keeps this valid even for empty sets. -/
theorem projectedDensity [Fintype F] (D S : Finset F)
    (closed : ∀ x ∈ D, -x ∈ D) (nz : 0 ∉ D) (two : (2 : F) ≠ 0) :
    S.card * (D.image fun x => x^2).card ≤
      (S.image fun x => x^2).card * D.card := by
  have h : ∀ y : F, (univ.filter fun z : F => z^2 = y).card ≤ 2 := by
    intro y
    by_cases has : ∃ x : F, x^2 = y
    · obtain ⟨x, rfl⟩ := has
      have sub : (univ.filter fun z : F => z^2 = x^2) ⊆ ({x, -x} : Finset F) := by
        intro z hz
        simpa only [mem_insert, mem_singleton] using
          sq_eq_sq_iff_eq_or_eq_neg.mp (mem_filter.mp hz).2
      exact (card_le_card sub).trans ((card_insert_le _ _).trans (by simp))
    · have empty : (univ.filter fun z : F => z^2 = y) = ∅ := by
        ext z
        simp [show z^2 ≠ y from fun h => has ⟨z, h⟩]
      simp [empty]
  rw [squareSize D closed nz two]
  exact (Nat.mul_le_mul_right _ (fiberProjection _ S 2 h)).trans (le_of_eq (by ac_rfl))

/-- Local recovery from one good scalar draw. The child witness may be
chosen after β. No assertion about the probability of a good draw here. -/
theorem recoverStep (U A B : Word F) (β : F) (D S : Finset F) (W : F[X])
    (k e : ℕ) (pos : 1 ≤ k) (two : (2 : F) ≠ 0) (nz : 0 ∉ D) (sub : S ⊆ D)
    (components : ∀ x, A (x^2) = evenAt U x ∧ B (x^2) = oddAt U x)
    (good : recovers (D.image fun x => x^2) k e A (fun _ : Unit => B) (fun _ => β))
    (budget : W.degree < k)
    (dense : (D.image fun x => x^2).card ≤ (S.image fun x => x^2).card + e)
    (matchesFold : ∀ x ∈ S, W.eval (x^2) = foldAt U β x) :
    ∃ P : F[X], P.degree < ↑(2 * k) ∧
      ∀ x ∈ S, P.eval x = U x ∧ P.eval (-x) = U (-x) := by
  let sq := fun x : F => x^2
  let mix := mixture A (fun _ : Unit => B) (fun _ => β)
  have eq : ∀ x ∈ S, W.eval (sq x) = mix (sq x) := by
    intro x hx
    simp [sq, mix, mixture, affine, Fintype.sum_unique, (components x).1,
      (components x).2, matchesFold x hx, foldAt]
  have small : near (D.image sq) k e mix W := by
    refine ⟨budget, ?_⟩
    have incl : ((D.image sq).filter fun y => W.eval y ≠ mix y) ⊆
        D.image sq \ S.image sq := by
      intro y hy
      obtain ⟨yd, miss⟩ := mem_filter.mp hy
      refine mem_sdiff.mpr ⟨yd, ?_⟩
      intro ys
      obtain ⟨x, hx, rfl⟩ := mem_image.mp ys
      exact miss (eq x hx)
    apply (card_le_card incl).trans
    have count := card_sdiff_add_card_eq_card (image_mono sq sub)
    change (D.image sq).card ≤ (S.image sq).card + e at dense
    omega
  obtain ⟨P, R, hp, hr, _, covers⟩ := good W small
  refine ⟨reconstruct P (R ()), reconstructionDegree _ _ pos hp (hr ()), ?_⟩
  intro x hx
  have hj := (mem_filter.mp (covers (mem_filter.mpr
    ⟨mem_image_of_mem sq (sub hx), eq x hx⟩))).2
  exact recoverPair U P (R ()) two (fun z => nz (z ▸ sub hx))
    (hj.1.trans (components x).1) ((hj.2 ()).trans (components x).2)

end Stark

#print axioms Stark.reconstructEval
#print axioms Stark.evenEval
#print axioms Stark.oddEval
#print axioms Stark.foldEval
#print axioms Stark.foldDegree
#print axioms Stark.reconstructionDegree
#print axioms Stark.recoverPair
#print axioms Stark.signInvariant
#print axioms Stark.squareFiber
#print axioms Stark.squareSize
#print axioms Stark.componentWords
#print axioms Stark.cosetClosed
#print axioms Stark.projectedDensity
#print axioms Stark.recoverStep
