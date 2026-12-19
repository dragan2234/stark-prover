import Stark.AirIdentity
import Stark.Affine

/-! One failing trace site fixes an affine hyperplane before the AIR draw. -/
namespace Stark
open Finset Polynomial
variable {E ι ρ : Type*} [Field E]

/-- Satisfaction is pointwise on the declared scopes, independent of weights. -/
def airSatisfied (ω : E) (A : ρ → AirRule E ι) (T : ι → E[X]) : Prop :=
  ∀ i, ∀ h ∈ (A i).scope, ((A i).expr.poly ω T).eval h = 0

variable [DecidableEq E]

noncomputable def airCoeffs (H : Finset E) (ω : E) (A : ρ → AirRule E ι)
    (T : ι → E[X]) (h : E) : (ρ ⊕ ρ) → E :=
  let b := fun i => ((A i).expr.poly ω T).eval h * (airVanishing (H \ (A i).scope)).eval h
  Sum.elim b (fun i => (A i).weight.eval h * b i)

theorem airActive {H : Finset E} {ω h : E} {A : ρ → AirRule E ι} {T : ι → E[X]}
    {i : ρ} (inside : h ∈ (A i).scope) (fails : ((A i).expr.poly ω T).eval h ≠ 0) :
    airCoeffs H ω A T h (.inl i) ≠ 0 :=
  mul_ne_zero fails (airComplementNonzero inside)

variable [Fintype ρ]

theorem airEvalAffine (H : Finset E) (ω : E) (A : ρ → AirRule E ι)
    (T : ι → E[X]) (h : E) (a : AirDraw E ρ) :
    (airNumerator H ω A T a).eval h = affine 0 (airCoeffs H ω A T h) a := by
  rw [airNumerator, eval_finset_sum, affine, zero_add, Fintype.sum_sum_type, ← sum_add_distrib]
  apply sum_congr rfl
  intro i _
  simp only [airTerm, eval_mul, eval_add, eval_C, airCoeffs, Sum.elim_inl, Sum.elim_inr,
    add_mul, mul_assoc]

variable [DecidableEq ρ] [Fintype E]

noncomputable def airCancels (H : Finset E) (ω : E) (A : ρ → AirRule E ι)
    (T : ι → E[X]) (h : E) : Finset (AirDraw E ρ) :=
  univ.filter fun a => (airNumerator H ω A T a).eval h = 0

/-- Exact integer count for a violated rule. No constraint on the other coordinates. -/
theorem airCancellationCount (H : Finset E) {ω h : E} {A : ρ → AirRule E ι}
    {T : ι → E[X]} {i : ρ} (inside : h ∈ (A i).scope)
    (fails : ((A i).expr.poly ω T).eval h ≠ 0) :
    (airCancels H ω A T h).card * Fintype.card E = Fintype.card (AirDraw E ρ) := by
  have active : ∃ j, airCoeffs H ω A T h j ≠ 0 := ⟨.inl i, airActive inside fails⟩
  simpa only [airCancels, airEvalAffine, zeroDraws] using
    affineZeroCount 0 (airCoeffs H ω A T h) active

def airFailure (ω : E) (A : ρ → AirRule E ι) (T : ι → E[X]) (h : E) : Prop :=
  ∃ i, h ∈ (A i).scope ∧ ((A i).expr.poly ω T).eval h ≠ 0

/-- Pick a single site from a fixed trace. A valid trace pays no exception. -/
noncomputable def airBad (H : Finset E) (ω : E) (A : ρ → AirRule E ι) (T : ι → E[X]) :
    Finset (AirDraw E ρ) := by
  classical
  exact if fail : ∃ h, airFailure ω A T h then airCancels H ω A T fail.choose else ∅

theorem airBadEmpty (H : Finset E) {ω : E} {A : ρ → AirRule E ι} {T : ι → E[X]}
    (valid : airSatisfied ω A T) : airBad H ω A T = ∅ := by
  have no : ¬ ∃ h, airFailure ω A T h := by
    rintro ⟨h, i, hi, ne⟩
    exact ne (valid i h hi)
  rw [airBad, dif_neg no]

theorem airBadExact (H : Finset E) {ω : E} {A : ρ → AirRule E ι} {T : ι → E[X]}
    (invalid : ¬ airSatisfied ω A T) :
    (airBad H ω A T).card * Fintype.card E = Fintype.card (AirDraw E ρ) := by
  have fail : ∃ h, airFailure ω A T h := by
    by_contra no
    exact invalid fun i h hi => by
      by_contra ne
      exact no ⟨h, i, hi, ne⟩
  obtain ⟨i, hi, ne⟩ := fail.choose_spec
  rw [airBad, dif_pos fail]
  exact airCancellationCount H hi ne

theorem airBadBound (H : Finset E) (ω : E) (A : ρ → AirRule E ι) (T : ι → E[X]) :
    (airBad H ω A T).card * Fintype.card E ≤ Fintype.card (AirDraw E ρ) := by
  by_cases ok : airSatisfied ω A T
  · simp [airBadEmpty H ok]
  exact (airBadExact H ok).le

/-- Every composition polynomial satisfying the identity works for the same good draw. -/
theorem airSatisfiedOfIdentity {H : Finset E} {ω : E} {A : ρ → AirRule E ι}
    {T : ι → E[X]} {a : AirDraw E ρ} (fits : ∀ i, (A i).fits H)
    (outside : a ∉ airBad H ω A T) (P : E[X])
    (identity : P * airVanishing H = airNumerator H ω A T a) :
    airSatisfied ω A T := by
  intro i h hi
  by_contra ne
  have fail : ∃ y, airFailure ω A T y := ⟨h, i, hi, ne⟩
  obtain ⟨j, hj, _⟩ := fail.choose_spec
  apply outside
  rw [airBad, dif_pos fail]
  apply mem_filter.mpr
  refine ⟨mem_univ _, ?_⟩
  rw [← identity, eval_mul, (airVanishingAt H _).mpr ((fits j).1 hj), mul_zero]

/-- Conditional AIR satisfaction for arbitrary later accepting sites and
composition. A single local check at the start is enough on each overlap. -/
theorem airOfRecovery {α : Type*} [Fintype α] [DecidableEq α]
    {H : Finset E} {ω : E} {A : ρ → AirRule E ι} {T : ι → E[X]}
    (pos : 1 ≤ H.card) (fits : ∀ i, (A i).fits H) (deg : ∀ j, (T j).degree < H.card)
    {a : AirDraw E ρ} (outside : a ∉ airBad H ω A T)
    (x : α → E) (σ : Equiv.Perm α) (inj : Function.Injective x)
    (shift : ∀ i, x (σ i) = ω * x i) (off : ∀ i, x i ∉ H)
    (S : Finset α) (density : Fintype.card α + 2 * H.card ≤ 2 * S.card)
    (P : E[X]) (hp : P.degree < H.card) (u : E → E) (v : ι → E → E)
    (covers : ∀ i ∈ S, P.eval (x i) = u (x i) ∧ ∀ j, (T j).eval (x i) = v j (x i))
    (test : ∀ i ∈ S, airCheck ω A a u v (x i)) :
    airSatisfied ω A T := by
  apply airSatisfiedOfIdentity fits outside P
  apply shiftedAirIdentity S σ x inj density (airCompositionDegree H P pos hp)
    (airNumeratorDegree ω A T a pos fits deg)
  intro i hi hn
  apply airClearCheck fits (off i) (test i hi) (covers i hi).1 (covers i hi).2
  rw [← shift i]
  exact (covers (σ i) hn).2

end Stark

#print axioms Stark.airActive
#print axioms Stark.airEvalAffine
#print axioms Stark.airCancellationCount
#print axioms Stark.airBadEmpty
#print axioms Stark.airBadExact
#print axioms Stark.airBadBound
#print axioms Stark.airSatisfiedOfIdentity
#print axioms Stark.airOfRecovery
