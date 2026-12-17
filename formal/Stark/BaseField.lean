import Stark.Decoder
import Mathlib.LinearAlgebra.Lagrange

/-! Descend low-degree polynomials by interpolating at embedded base points. -/
namespace Stark
open Finset Polynomial

variable {F E : Type*} [Field F] [Field E] (φ : F →+* E)
variable {k : ℕ} {P : E[X]}

/-- At least k distinct base nodes with base values suffice. Select exactly
k so that the interpolant inherits the original strict degree budget. -/
theorem baseFieldDescent (S : Finset E) (size : k ≤ S.card) (deg : P.degree < k)
    (nodes : ∀ x ∈ S, x ∈ Set.range φ)
    (values : ∀ x ∈ S, P.eval x ∈ Set.range φ) :
    ∃ Q : F[X], Q.degree < k ∧ Q.map φ = P := by
  classical
  obtain ⟨T, sub, count⟩ := exists_subset_card_eq size
  let node := Function.invFun φ
  let value := fun x => node (P.eval x)
  have liftNode : ∀ x ∈ T, φ (node x) = x :=
    fun x hx => Function.invFun_eq (nodes x (sub hx))
  have inj : Set.InjOn node T := by
    intro x hx y hy eq
    exact (liftNode x hx).symm.trans ((congrArg φ eq).trans (liftNode y hy))
  let Q := Lagrange.interpolate T node value
  have low : Q.degree < k := by
    simpa only [count] using Lagrange.degree_interpolate_lt value inj
  refine ⟨Q, low, polynomialIdentity T (degree_map_le.trans_lt low) deg count.ge ?_⟩
  intro x hx
  calc
    (Q.map φ).eval x = (Q.map φ).eval (φ (node x)) := by rw [liftNode x hx]
    _ = φ (Q.eval (node x)) := by rw [eval_map, eval₂_at_apply]
    _ = φ (value x) := congrArg φ (Lagrange.eval_interpolate_at_node value inj hx)
    _ = P.eval x := Function.invFun_eq (values x (sub hx))

variable [DecidableEq E] {D : Finset E} {e : ℕ}

/-- A successful canonical decoding supplies at least k matching points.
Only the committed word on D must be base-valued. -/
theorem decodedWordDescends {u : Word E}
    (pos : 1 ≤ k) (fit : k ≤ D.card) (radius : 2 * e < D.card - k + 1)
    (nodes : ∀ x ∈ D, x ∈ Set.range φ) (values : ∀ x ∈ D, u x ∈ Set.range φ)
    (decoded : decodeWord D k e u = some P) :
    ∃ Q : F[X], Q.degree < k ∧ Q.map φ = P := by
  obtain ⟨deg, errors⟩ := (decodeWord_some_iff pos fit radius).mp decoded
  have size : k ≤ (agreement D u P).card := by
    have split := filter_card_add_filter_neg_card_eq_card (s := D) (fun x => P.eval x = u x)
    change (agreement D u P).card + (D.filter fun x => P.eval x ≠ u x).card = D.card at split
    omega
  apply baseFieldDescent φ _ size deg
  · exact fun x hx => nodes x (mem_filter.mp hx).1
  · intro x hx
    obtain ⟨hd, eq⟩ := mem_filter.mp hx
    rw [eq]
    exact values x hd

/-- Apply descent to the canonical outputs supplied by recoverCanonicalTrace.
No base-field condition is imposed on the composition polynomial. -/
theorem canonicalTraceDescends {ι : Type*} {v : ι → Word E} {R : ι → E[X]}
    (pos : 1 ≤ k) (fit : k ≤ D.card) (radius : 2 * e < D.card - k + 1)
    (nodes : ∀ x ∈ D, x ∈ Set.range φ) (values : ∀ i x, x ∈ D → v i x ∈ Set.range φ)
    (decoded : ∀ i, decodeWord D k e (v i) = some (R i)) :
    ∃ T : ι → F[X], (∀ i, (T i).degree < k) ∧ (∀ i, (T i).map φ = R i) := by
  have h := fun i => decodedWordDescends φ pos fit radius nodes (values i) (decoded i)
  exact ⟨fun i => (h i).choose, fun i => (h i).choose_spec.1, fun i => (h i).choose_spec.2⟩

end Stark

#print axioms Stark.baseFieldDescent
#print axioms Stark.decodedWordDescends
#print axioms Stark.canonicalTraceDescends
