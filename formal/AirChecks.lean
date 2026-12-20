import Stark.AirRecovery

namespace Stark
open Finset Polynomial

variable {E ι ρ : Type*} [Field E] [DecidableEq E] [Fintype E]

-- A nonzero second weight polynomial vanishes at the only failing site.
-- The first coordinate still cuts the q² draws down to exactly q.
example (ω : E) (T : ι → E[X]) :
    let A : Unit → AirRule E ι := fun _ => ⟨{0}, X, .lit 1⟩
    (airBad {0} ω A T).card = Fintype.card E := by
  intro A
  have bad : ¬ airSatisfied ω A T := by
    intro ok
    simpa [A, AirExpr.poly] using ok () 0 (by simp [A])
  apply Nat.eq_of_mul_eq_mul_right (Fintype.card_pos (α := E))
  rw [airBadExact {0} bad]
  simp [AirDraw, Fintype.card_fun, Fintype.card_sum, pow_two]

-- At the violating site the second draw is unrestricted.
example (ω : E) (T : ι → E[X]) (a : AirDraw E Unit) :
    a ∈ airCancels {0} ω (fun _ : Unit => ⟨{0}, X, .lit 1⟩) T 0 ↔ a (.inl ()) = 0 := by
  simp [airCancels, airNumerator, airTerm, AirExpr.poly, airVanishing]

-- The identical residual imposes no obligation when its scope is empty.
example (ω : E) (T : ι → E[X]) :
    airBad {0} ω (fun _ : Unit => ⟨∅, X, .lit 1⟩) T = ∅ := by
  apply airBadEmpty
  simp [airSatisfied]

-- One missing column costs no draws and blocks every later joint recovery.
example [Fintype ρ] [DecidableEq ρ] [Fintype ι]
    (D H : Finset E) (e : ℕ) (ω : E) (A : ρ → AirRule E ι) (v : ι → Word E)
    (j : ι) (missing : decodeWord D H.card e (v j) = none)
    (pos : 1 ≤ H.card) (fit : H.card ≤ D.card) (radius : 2 * e < D.card - H.card + 1) :
    committedAirBad D H e ω A v = ∅ ∧
    ∀ (S : Finset E) (u : Word E) (P : E[X]) (T : ι → E[X]),
      S ⊆ D → D.card - S.card ≤ e → (∀ i, (T i).degree < H.card) →
      ¬ S ⊆ joint D u v P T := by
  refine ⟨committedAirBadNone ω A missing, ?_⟩
  intro S u P T sub budget deg covers
  have decoded := recoveredTraceIsCanonical pos fit radius sub budget deg covers j
  rw [missing] at decoded
  contradiction

-- A transposition moves one accepted site out. Both density and overlap are tight.
example (x : Fin 4 → E) (inj : Function.Injective x) (P N : E[X])
    (hp : P.degree < ↑(2 : ℕ)) (hn : N.degree < ↑(2 : ℕ))
    (h0 : P.eval (x 0) = N.eval (x 0)) (h1 : P.eval (x 1) = N.eval (x 1)) : P = N := by
  let S : Finset (Fin 4) := {0, 1, 2}
  let σ := Equiv.swap (2 : Fin 4) 3
  apply shiftedAirIdentity (n := 1) S σ x inj (by decide) hp hn
  have only : ∀ i ∈ S, σ i ∈ S → i = 0 ∨ i = 1 := by decide
  intro i hi hs
  rcases only i hi hs with rfl | rfl
  · exact h0
  · exact h1

end Stark
