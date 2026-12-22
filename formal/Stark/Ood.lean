import Stark.AirIdentity

/-! Honest-prover degree bounds and the out-of-domain identity for the `ood`
DEEP-ALI construction (experiment 069). Everything here is about an HONEST
prover and functional correctness: polynomial degrees and one algebraic identity
at the out-of-domain point. These are polynomial-model statements: they say
nothing about the word-level values the Rust prover commits on the LDE, and
nothing here is a soundness statement. The one-degree gap between the honest
quotient degree (≤ n - 2) and the FRI budget (< n) is left open on purpose
(see `oodHonestWithinFriBudget` and claim L9). -/
namespace Stark
open Finset Polynomial

variable {E : Type*} [Field E]

/-- One-point DEEP quotient at any point `w` (in particular the out-of-domain `z`
and the shifted point `ωz`; the statement needs no `w ∉ H`). The numerator
`T - C (T.eval w)` has `w` as a root, so `X - C w` divides it and the cofactor
drops one degree: `natDegree ≤ n - 2`. Polynomial-model lemma; it is the
affine-denominator analogue of `quotientDegree` (the word model with `R = X * H`,
plain `X`), which does not apply verbatim, so this is proved directly. The
"shift" to `ωz` is only the evaluation point, not a shift of the polynomial. -/
theorem oodQuotientDegree (n : ℕ) (T : E[X]) (w : E) (hT : T.degree < n) :
    ∃ Q : E[X], (X - C w) * Q = T - C (T.eval w) ∧
      (Q = 0 ∨ (2 ≤ n ∧ Q.natDegree ≤ n - 2)) := by
  have hroot : (T - C (T.eval w)).IsRoot w := by simp [Polynomial.IsRoot]
  obtain ⟨Q, hQ⟩ := dvd_iff_isRoot.mpr hroot
  refine ⟨Q, hQ.symm, ?_⟩
  by_cases hz : Q = 0
  · exact Or.inl hz
  right
  have hXw : (X - C w) ≠ (0 : E[X]) := X_sub_C_ne_zero w
  have hN : T - C (T.eval w) ≠ 0 := by rw [hQ]; exact mul_ne_zero hXw hz
  have hdegN : (T - C (T.eval w)).natDegree = 1 + Q.natDegree := by
    rw [hQ, natDegree_mul hXw hz, natDegree_X_sub_C]
  have heq : (T - C (T.eval w)).natDegree = T.natDegree := natDegree_sub_C
  have hTdeg : T.natDegree ≤ n - 1 := airTraceDegree hT
  rw [hdegN] at heq
  omega

/-- Generic: any fixed linear combination of polynomials of degree ≤ `d` keeps
degree ≤ `d`. Nothing here is specific to `ood`; the honest DEEP combination is
such a sum with `d = n - 2`. -/
theorem oodCombinationDegree {κ : Type*} [Fintype κ] (lam : κ → E) (Q : κ → E[X])
    (d : ℕ) (hQ : ∀ i, (Q i).degree ≤ (d : ℕ)) :
    (∑ i, C (lam i) * Q i).degree ≤ (d : ℕ) := by
  apply (degree_sum_le _ _).trans
  apply Finset.sup_le
  intro i _
  refine le_trans ?_ (hQ i)
  calc (C (lam i) * Q i).degree
      ≤ (C (lam i)).degree + (Q i).degree := degree_mul_le _ _
    _ ≤ 0 + (Q i).degree := add_le_add_right degree_C_le _
    _ = (Q i).degree := zero_add _

/-- The committed composition is the quotient `numerator / Z_H`, NOT the numerator.
If `comp * Z_H = N` with `N` of degree below `2|H|` (the numerator bound, from
`airNumeratorDegree`), then `comp` has degree below `|H|`: dividing by the
degree-`|H|` vanishing polynomial drops `2n` to `n`. The identification of `comp`
with the committed composition is by this defining equation; existence of such a
`comp` for an AIR-satisfying trace is not proved here (open under L4). -/
theorem oodCompositionDegree {H : Finset E} (comp N : E[X]) (pos : 1 ≤ H.card)
    (hid : comp * airVanishing H = N) (hN : N.degree < (2 * H.card : ℕ)) :
    comp.degree < (H.card : ℕ) := by
  by_cases hc : comp = 0
  · rw [hc, degree_zero]; exact WithBot.bot_lt_coe _
  have hZ : airVanishing H ≠ 0 := by
    intro h
    have hd := airVanishingDegree H
    rw [h, natDegree_zero] at hd
    omega
  have hNnat : N.natDegree = comp.natDegree + H.card := by
    rw [← hid, natDegree_mul hc hZ, airVanishingDegree]
  have hNle : N.natDegree ≤ 2 * H.card - 1 := airTraceDegree hN
  rw [hNnat] at hNle
  have hlt : comp.natDegree < H.card := by omega
  rw [degree_eq_natDegree hc]
  exact_mod_cast hlt

/-- Assembled honest chain: if each `Q i` is literally the DEEP quotient of a trace
column `T i` of degree < n at its own point `w i` (the honest construction's defining
equation), then the fixed linear combination has degree ≤ n - 2. This connects
`oodQuotientDegree` (per column) to `oodCombinationDegree` (the mix) with no opaque
degree assumption: the ≤ n - 2 bound is derived from `T i`'s degree, not supplied. -/
theorem oodHonestCombinationDegree {κ : Type*} [Fintype κ] (n : ℕ)
    (lam : κ → E) (T : κ → E[X]) (w : κ → E) (Q : κ → E[X])
    (hT : ∀ i, (T i).degree < n)
    (hQ : ∀ i, (X - C (w i)) * Q i = T i - C ((T i).eval (w i))) :
    (∑ i, C (lam i) * Q i).degree ≤ (n - 2 : ℕ) := by
  apply oodCombinationDegree
  intro i
  by_cases hz : Q i = 0
  · rw [hz, degree_zero]; exact bot_le
  have hXw : (X - C (w i)) ≠ (0 : E[X]) := X_sub_C_ne_zero (w i)
  have hdegN : (T i - C ((T i).eval (w i))).natDegree = 1 + (Q i).natDegree := by
    rw [← hQ i, natDegree_mul hXw hz, natDegree_X_sub_C]
  have heq : (T i - C ((T i).eval (w i))).natDegree = (T i).natDegree := natDegree_sub_C
  have hTdeg : (T i).natDegree ≤ n - 1 := airTraceDegree (hT i)
  rw [hdegN] at heq
  have hle : (Q i).natDegree ≤ n - 2 := by omega
  rw [degree_eq_natDegree hz]
  exact_mod_cast hle

/-- The honest DEEP combination lands strictly inside the FRI low-degree budget:
degree ≤ n - 2, hence < n. Arithmetic plus `oodCombinationDegree`. The pair makes
the one-degree slack explicit. Completeness only; it does NOT claim the gap
`(n - 2, n)` is empty of cheating words, which is the open soundness obligation (L9). -/
theorem oodHonestWithinFriBudget {κ : Type*} [Fintype κ] (n : ℕ) (hn : 2 ≤ n)
    (lam : κ → E) (Q : κ → E[X]) (hQ : ∀ i, (Q i).degree ≤ (n - 2 : ℕ)) :
    (∑ i, C (lam i) * Q i).degree ≤ (n - 2 : ℕ) ∧
      (∑ i, C (lam i) * Q i).degree < (n : ℕ) := by
  have h := oodCombinationDegree lam Q (n - 2) hQ
  refine ⟨h, lt_of_le_of_lt h ?_⟩
  have hlt : (n - 2 : ℕ) < n := by omega
  exact_mod_cast hlt

variable {ι ρ : Type*} [DecidableEq E] [Fintype ρ]

/-- Honest completeness of the verifier's out-of-domain check, the exact converse of
the pointwise `airClearCheck` (check ⟹ cleared identity). Hypotheses: `z ∉ H`, every
rule's scope ⊆ `H` (so its vanishing is nonzero at `z`), and the honest cleared
identity evaluated at `z`. No trace-degree hypothesis is needed. Proved by multiplying
through by `Z_H(z) ≠ 0` and clearing each scope with `airClearAt`. The honest polynomial
identity `comp * Z_H = airNumerator` implies this pointwise hypothesis; it is taken as a
hypothesis here (the honest construction), not derived from AIR-satisfaction. -/
theorem oodIdentityAtZ {H : Finset E} {ω z : E} {A : ρ → AirRule E ι}
    {a : AirDraw E ρ} {comp : E[X]} {T : ι → E[X]}
    (off : z ∉ H) (sub : ∀ i, (A i).scope ⊆ H)
    (hid : (comp * airVanishing H).eval z = (airNumerator H ω A T a).eval z) :
    airCheck ω A a (fun x => comp.eval x) (fun j x => (T j).eval x) z := by
  have hZ : (airVanishing H).eval z ≠ 0 := airVanishingOff off
  unfold airCheck
  apply mul_right_cancel₀ hZ
  rw [← eval_mul, hid, sum_mul, airNumerator, eval_finset_sum]
  apply Finset.sum_congr rfl
  intro i _
  rw [airClearAt (sub i) off]
  simp only [airTerm, eval_mul, eval_add, eval_C, airExprEval]

end Stark

#print axioms Stark.oodQuotientDegree
#print axioms Stark.oodCombinationDegree
#print axioms Stark.oodCompositionDegree
#print axioms Stark.oodHonestCombinationDegree
#print axioms Stark.oodHonestWithinFriBudget
#print axioms Stark.oodIdentityAtZ
