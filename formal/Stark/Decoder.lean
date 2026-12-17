import Stark.Projection

/-! Decoding depends only on the committed word and public parameters.
The choice is canonical in the unique-decoding range. -/
namespace Stark
open Finset Polynomial

variable {F ι : Type*} [Field F] [DecidableEq F] [Fintype ι]

/-- Select a nearby polynomial if one exists. No transcript is an input. -/
noncomputable def decodeWord (D : Finset F) (k e : ℕ) (u : Word F) : Option F[X] := by
  classical
  exact if h : ∃ P, near D k e u P then some h.choose else none

variable {D S : Finset F} {k e : ℕ} {u : Word F} {P : F[X]}

/-- Absence of a witness is independent of the uniqueness radius. -/
theorem decodeWord_none_iff :
    decodeWord D k e u = none ↔ ¬ ∃ R, near D k e u R := by
  unfold decodeWord
  split <;> simp_all

/-- The radius gives at most one witness. Existence must come separately. -/
theorem nearUnique (pos : 1 ≤ k) (fit : k ≤ D.card) (radius : 2 * e < D.card - k + 1)
    {R : F[X]} (hp : near D k e u P) (hr : near D k e u R) : P = R :=
  uniqueDecoding D u e pos fit hp.1 hr.1 hp.2 hr.2 radius

theorem decodeWord_some_iff (pos : 1 ≤ k) (fit : k ≤ D.card)
    (radius : 2 * e < D.card - k + 1) :
    decodeWord D k e u = some P ↔ near D k e u P := by
  unfold decodeWord
  split
  · rename_i h
    rw [Option.some.injEq]
    exact ⟨fun eq => eq ▸ h.choose_spec, nearUnique pos fit radius h.choose_spec⟩
  · rename_i h
    exact ⟨by simp, fun hp => False.elim (h ⟨P, hp⟩)⟩

variable {v : ι → Word F} {R : ι → F[X]}

/-- Applies to every family witnessing joint agreement, regardless of how
the offset, coefficients, or accepting sites were chosen. -/
theorem recoveredTraceIsCanonical (pos : 1 ≤ k) (fit : k ≤ D.card)
    (radius : 2 * e < D.card - k + 1) (sub : S ⊆ D) (budget : D.card - S.card ≤ e)
    (deg : ∀ i, (R i).degree < k) (covers : S ⊆ joint D u v P R) :
    ∀ i, decodeWord D k e (v i) = some (R i) := by
  intro i
  apply (decodeWord_some_iff pos fit radius).mpr
  exact nearOfAgreementOn D S k e (v i) (R i) sub budget (deg i)
    fun _ hx => (mem_filter.mp (covers hx)).2.2 i

/-- Keep all projection guarantees and supply the previously optional
witness for each committed column. -/
theorem recoverCanonicalTrace (pos : 1 ≤ k) (fit : k ≤ D.card)
    (radius : 2 * e < D.card - k + 1) (sub : S ⊆ D) (budget : D.card - S.card ≤ e)
    {a : ι → F} {W : F[X]} (good : recovers D k e u v a) (deg : W.degree < k)
    (agree : ∀ x ∈ S, W.eval x = mixture u v a x) :
    ∃ (Q : F[X]) (T : ι → F[X]), Q.degree < k ∧ (∀ i, (T i).degree < k) ∧
      W = polynomialMix Q T a ∧ S ⊆ joint D u v Q T ∧
      ∀ i, decodeWord D k e (v i) = some (T i) := by
  obtain ⟨Q, T, hq, ht, eq, covers⟩ :=
    recoverProjectionOn D S k e u v a W sub budget good deg agree
  exact ⟨Q, T, hq, ht, eq, covers,
    recoveredTraceIsCanonical pos fit radius sub budget ht covers⟩

/-- Two successful continuations of the same committed trace can use different
composition words and different accepting sets. Only the trace outputs coincide. -/
theorem traceChallengeIndependent (pos : 1 ≤ k) (fit : k ≤ D.card)
    (radius : 2 * e < D.card - k + 1)
    {S' : Finset F} {u' : Word F} {P' : F[X]} {R' : ι → F[X]}
    (sub : S ⊆ D) (budget : D.card - S.card ≤ e)
    (deg : ∀ i, (R i).degree < k) (covers : S ⊆ joint D u v P R)
    (sub' : S' ⊆ D) (budget' : D.card - S'.card ≤ e)
    (deg' : ∀ i, (R' i).degree < k) (covers' : S' ⊆ joint D u' v P' R') :
    R = R' := by
  funext i
  have left := recoveredTraceIsCanonical pos fit radius sub budget deg covers i
  have right := recoveredTraceIsCanonical pos fit radius sub' budget' deg' covers' i
  exact Option.some.inj (left.symm.trans right)

end Stark

#print axioms Stark.decodeWord_none_iff
#print axioms Stark.nearUnique
#print axioms Stark.decodeWord_some_iff
#print axioms Stark.recoveredTraceIsCanonical
#print axioms Stark.recoverCanonicalTrace
#print axioms Stark.traceChallengeIndependent
