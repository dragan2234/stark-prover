import Stark.AirScope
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

variable {ι ρ : Type*}

/-- Formal substitution, including the degenerate multiplier zero. -/
noncomputable def airShift (ω : E) (P : E[X]) : E[X] := P.comp (C ω * X)

theorem airShiftEval (ω : E) (P : E[X]) (x : E) :
    (airShift ω P).eval x = P.eval (ω * x) := by
  simp [airShift, eval_comp]

theorem airShiftDegree (ω : E) (P : E[X]) : (airShift ω P).natDegree ≤ P.natDegree := by
  unfold airShift
  apply natDegree_comp_le.trans
  exact (Nat.mul_le_mul_left _ (natDegree_C_mul_le ω X)).trans (by simp)

/-- Row expressions provide both local evaluation and a syntactic degree bound.
Constants may include public statement data. -/
inductive AirExpr (E ι : Type*) where
  | lit (k : E)
  | cur (j : ι)
  | next (j : ι)
  | add (p q : AirExpr E ι)
  | sub (p q : AirExpr E ι)
  | mul (p q : AirExpr E ι)

def AirExpr.order : AirExpr E ι → ℕ
  | .lit _ => 0
  | .cur _ | .next _ => 1
  | .add p q | .sub p q => max p.order q.order
  | .mul p q => p.order + q.order

def AirExpr.value (u v : ι → E) : AirExpr E ι → E
  | .lit k => k
  | .cur j => u j
  | .next j => v j
  | .add p q => p.value u v + q.value u v
  | .sub p q => p.value u v - q.value u v
  | .mul p q => p.value u v * q.value u v

noncomputable def AirExpr.poly (ω : E) (T : ι → E[X]) : AirExpr E ι → E[X]
  | .lit k => C k
  | .cur j => T j
  | .next j => airShift ω (T j)
  | .add p q => p.poly ω T + q.poly ω T
  | .sub p q => p.poly ω T - q.poly ω T
  | .mul p q => p.poly ω T * q.poly ω T

theorem airExprEval (p : AirExpr E ι) (ω : E) (T : ι → E[X]) (x : E) :
    (p.poly ω T).eval x =
      p.value (fun j => (T j).eval x) (fun j => (T j).eval (ω * x)) := by
  induction p <;> simp_all only [AirExpr.poly, AirExpr.value, eval_C, eval_add, eval_sub,
    eval_mul, airShiftEval]

theorem airExprDegree (p : AirExpr E ι) (ω : E) (T : ι → E[X]) {d : ℕ}
    (deg : ∀ j, (T j).natDegree ≤ d) :
    (p.poly ω T).natDegree ≤ p.order * d := by
  induction p with
  | lit k => simp [AirExpr.poly, AirExpr.order]
  | cur j => simpa [AirExpr.poly, AirExpr.order] using deg j
  | next j => simpa [AirExpr.poly, AirExpr.order] using
      (airShiftDegree ω (T j)).trans (deg j)
  | add p q hp hq =>
    rw [AirExpr.poly, AirExpr.order]
    exact (natDegree_add_le _ _).trans (max_le
      (hp.trans (Nat.mul_le_mul_right _ (le_max_left _ _)))
      (hq.trans (Nat.mul_le_mul_right _ (le_max_right _ _))))
  | sub p q hp hq =>
    rw [AirExpr.poly, AirExpr.order]
    exact (natDegree_sub_le _ _).trans (max_le
      (hp.trans (Nat.mul_le_mul_right _ (le_max_left _ _)))
      (hq.trans (Nat.mul_le_mul_right _ (le_max_right _ _))))
  | mul p q hp hq =>
    rw [AirExpr.poly, AirExpr.order, add_mul]
    exact natDegree_mul_le.trans (Nat.add_le_add hp hq)

theorem airTraceDegree {n : ℕ} {P : E[X]} (small : P.degree < n) :
    P.natDegree ≤ n - 1 := by
  by_cases h : P = 0
  · simp [h]
  have := (natDegree_lt_iff_degree_lt h).mpr small
  omega

/-- A public rule specifies its active trace sites, second weight and residual.
The two summands in AirDraw give independent coordinates for every rule. -/
structure AirRule (E ι : Type*) [Field E] where
  scope : Finset E
  weight : E[X]
  expr : AirExpr E ι

abbrev AirDraw (E ρ : Type*) := (ρ ⊕ ρ) → E

variable [DecidableEq E]

def AirRule.fits (r : AirRule E ι) (H : Finset E) : Prop :=
  r.scope ⊆ H ∧ r.weight.natDegree + r.expr.order * (H.card - 1) +
    (H \ r.scope).card < 2 * H.card

noncomputable def airTerm (H : Finset E) (ω : E) (r : AirRule E ι)
    (T : ι → E[X]) (a b : E) : E[X] :=
  (C a + C b * r.weight) * r.expr.poly ω T * airVanishing (H \ r.scope)

theorem airTermDegree {H : Finset E} (ω : E) (r : AirRule E ι)
    (T : ι → E[X]) (a b : E) (fits : r.fits H) (deg : ∀ j, (T j).degree < H.card) :
    (airTerm H ω r T a b).natDegree < 2 * H.card := by
  have wt : (C a + C b * r.weight).natDegree ≤ r.weight.natDegree :=
    (natDegree_add_le _ _).trans (max_le (by simp) (natDegree_C_mul_le _ _))
  have res := airExprDegree r.expr ω T (fun j => airTraceDegree (deg j))
  unfold airTerm
  apply natDegree_mul_le.trans_lt
  rw [airVanishingDegree]
  exact (Nat.add_le_add_right (natDegree_mul_le.trans (Nat.add_le_add wt res)) _).trans_lt fits.2

omit [DecidableEq E] in
theorem airCompositionDegree (H : Finset E) (P : E[X]) (pos : 1 ≤ H.card)
    (deg : P.degree < H.card) : (P * airVanishing H).degree < ↑(2 * H.card) := by
  apply degree_le_natDegree.trans_lt
  rw [Nat.cast_lt]
  apply natDegree_mul_le.trans_lt
  rw [airVanishingDegree]
  have := airTraceDegree deg
  omega

variable [Fintype ρ]

noncomputable def airNumerator (H : Finset E) (ω : E) (A : ρ → AirRule E ι)
    (T : ι → E[X]) (a : AirDraw E ρ) : E[X] :=
  ∑ i, airTerm H ω (A i) T (a (.inl i)) (a (.inr i))

/-- Neither this degree statement nor the term bound uses AIR satisfaction. -/
theorem airNumeratorDegree {H : Finset E} (ω : E) (A : ρ → AirRule E ι)
    (T : ι → E[X]) (a : AirDraw E ρ) (pos : 1 ≤ H.card)
    (fits : ∀ i, (A i).fits H) (deg : ∀ j, (T j).degree < H.card) :
    (airNumerator H ω A T a).degree < ↑(2 * H.card) := by
  apply degree_le_natDegree.trans_lt
  rw [Nat.cast_lt]
  apply lt_of_le_of_lt (b := 2 * H.card - 1) _ (by omega)
  unfold airNumerator
  apply natDegree_sum_le_of_forall_le
  intro i _
  have h := airTermDegree ω (A i) T (a (.inl i)) (a (.inr i)) (fits i) deg
  omega

/-- An actual point check on the committed words, before any decoding.
Divisors are cleared later only on sites outside the trace domain. -/
def airCheck (ω : E) (A : ρ → AirRule E ι) (a : AirDraw E ρ)
    (u : E → E) (v : ι → E → E) (x : E) : Prop :=
  u x = ∑ i, (a (.inl i) + a (.inr i) * (A i).weight.eval x) *
    (A i).expr.value (fun j => v j x) (fun j => v j (ω * x)) /
    (airVanishing (A i).scope).eval x

theorem airClearCheck {H : Finset E} {ω x : E} {A : ρ → AirRule E ι}
    {a : AirDraw E ρ} {u : E → E} {v : ι → E → E} {T : ι → E[X]} {P : E[X]}
    (fits : ∀ i, (A i).fits H) (off : x ∉ H) (test : airCheck ω A a u v x)
    (comp : P.eval x = u x) (here : ∀ j, (T j).eval x = v j x)
    (there : ∀ j, (T j).eval (ω * x) = v j (ω * x)) :
    (P * airVanishing H).eval x = (airNumerator H ω A T a).eval x := by
  unfold airCheck at test
  rw [eval_mul, comp, test, sum_mul, airNumerator, eval_finset_sum]
  apply sum_congr rfl
  intro i _
  rw [airClearAt (fits i).1 off]
  simp only [airTerm, eval_mul, eval_add, eval_C, airExprEval, here, there]

section ScopeBudgets
/-- The endpoint may also be the deadline. Scopes need not be disjoint. -/
theorem airEndpointFits (H : Finset E) (z : E) (p : AirExpr E ι)
    (hz : z ∈ H) (deg : p.order ≤ 1) : (AirRule.mk {z} X p).fits H := by
  have sub : ({z} : Finset E) ⊆ H := singleton_subset_iff.mpr hz
  have count := card_sdiff_add_card_eq_card sub
  have bound := Nat.mul_le_mul_right (H.card - 1) deg
  simp only [card_singleton, one_mul] at count bound
  refine ⟨sub, ?_⟩
  simp only [natDegree_X]
  omega

theorem airLinearStepFits (H : Finset E) (last : E) (p : AirExpr E ι)
    (hl : last ∈ H) (deg : p.order ≤ 1) :
    (AirRule.mk (H.erase last) (X ^ (H.card - 1)) p).fits H := by
  have count := card_sdiff_add_card_eq_card (erase_subset last H)
  have size := card_pos.mpr ⟨last, hl⟩
  have bound := Nat.mul_le_mul_right (H.card - 1) deg
  rw [card_erase_of_mem hl] at count
  rw [one_mul] at bound
  refine ⟨erase_subset _ _, ?_⟩
  simp only [natDegree_X_pow]
  omega

theorem airStepFits (H : Finset E) (last : E) (p : AirExpr E ι)
    (hl : last ∈ H) (deg : p.order ≤ 2) :
    (AirRule.mk (H.erase last) 0 p).fits H := by
  have count := card_sdiff_add_card_eq_card (erase_subset last H)
  have size := card_pos.mpr ⟨last, hl⟩
  have bound := Nat.mul_le_mul_right (H.card - 1) deg
  rw [card_erase_of_mem hl] at count
  refine ⟨erase_subset _ _, ?_⟩
  simp only [natDegree_zero]
  omega

theorem airAllFits (H : Finset E) (p : AirExpr E ι)
    (pos : 1 ≤ H.card) (deg : p.order ≤ 2) :
    (AirRule.mk H X p).fits H := by
  have bound := Nat.mul_le_mul_right (H.card - 1) deg
  refine ⟨Subset.rfl, ?_⟩
  simp [natDegree_X]
  omega

end ScopeBudgets

end Stark

#print axioms Stark.shiftedAirIdentity
#print axioms Stark.airShiftEval
#print axioms Stark.airShiftDegree
#print axioms Stark.airExprEval
#print axioms Stark.airExprDegree
#print axioms Stark.airTraceDegree
#print axioms Stark.airTermDegree
#print axioms Stark.airCompositionDegree
#print axioms Stark.airNumeratorDegree
#print axioms Stark.airClearCheck
#print axioms Stark.airEndpointFits
#print axioms Stark.airLinearStepFits
#print axioms Stark.airStepFits
#print axioms Stark.airAllFits
