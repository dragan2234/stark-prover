import Stark.AirCancellation
import Stark.BaseField

/-! The trace word precedes the AIR draw, which precedes the composition word
and its separate projection draw. No probability over transcripts is assumed. -/
namespace Stark
open Finset Polynomial

variable {E ι ρ : Type*} [Field E] [DecidableEq E] [Fintype E]
  [Fintype ρ] [DecidableEq ρ]

/-- The only transcript-dependent input is the fixed trace word v.
Failed decoding rules out later qualifying recoveries and costs no draw. -/
noncomputable def committedAirBad (D H : Finset E) (e : ℕ) (ω : E)
    (A : ρ → AirRule E ι) (v : ι → Word E) : Finset (AirDraw E ρ) := by
  classical
  exact if ok : ∃ T : ι → E[X], ∀ j, decodeWord D H.card e (v j) = some (T j)
    then airBad H ω A ok.choose else ∅

variable {D H : Finset E} {e : ℕ} {ω : E} {A : ρ → AirRule E ι} {v : ι → Word E}

theorem committedAirBadDecoded (ω : E) (A : ρ → AirRule E ι) {T : ι → E[X]}
    (decoded : ∀ j, decodeWord D H.card e (v j) = some (T j)) :
    committedAirBad D H e ω A v = airBad H ω A T := by
  have ok : ∃ R : ι → E[X], ∀ j, decodeWord D H.card e (v j) = some (R j) :=
    ⟨T, decoded⟩
  have eq : ok.choose = T := funext fun j =>
    Option.some.inj ((ok.choose_spec j).symm.trans (decoded j))
  rw [committedAirBad, dif_pos ok, eq]

theorem committedAirBadNone (ω : E) (A : ρ → AirRule E ι) {j : ι}
    (missing : decodeWord D H.card e (v j) = none) :
    committedAirBad D H e ω A v = ∅ := by
  unfold committedAirBad
  split
  · rename_i ok
    have := ok.choose_spec j
    rw [missing] at this
    contradiction
  · rfl

theorem committedAirBadBound (D H : Finset E) (e : ℕ) (ω : E)
    (A : ρ → AirRule E ι) (v : ι → Word E) :
    (committedAirBad D H e ω A v).card * Fintype.card E ≤ Fintype.card (AirDraw E ρ) := by
  unfold committedAirBad
  split
  · apply airBadBound
  · simp

variable {α : Type*} [Fintype α] [DecidableEq α] [Fintype ι]

/-- All joint witnesses from later messages are covered, even when the accepting
sites and the composition word depend on the AIR draw. -/
theorem airOfCanonicalRecovery
    (pos : 1 ≤ H.card) (fit : H.card ≤ D.card) (radius : 2 * e < D.card - H.card + 1)
    (fits : ∀ i, (A i).fits H)
    {a : AirDraw E ρ} (outside : a ∉ committedAirBad D H e ω A v)
    (x : α → E) (σ : Equiv.Perm α) (inj : Function.Injective x)
    (shift : ∀ i, x (σ i) = ω * x i) (off : ∀ i, x i ∉ H)
    (u : Word E) (S : Finset α) (P : E[X]) (T : ι → E[X])
    (density : Fintype.card α + 2 * H.card ≤ 2 * S.card)
    (sub : S.image x ⊆ D) (budget : D.card - (S.image x).card ≤ e)
    (hp : P.degree < H.card) (ht : ∀ j, (T j).degree < H.card)
    (covers : S.image x ⊆ joint D u v P T)
    (test : ∀ i ∈ S, airCheck ω A a u v (x i)) :
    airSatisfied ω A T := by
  have decoded := recoveredTraceIsCanonical pos fit radius sub budget ht covers
  rw [committedAirBadDecoded ω A decoded] at outside
  exact airOfRecovery pos fits ht outside x σ inj shift off S density P hp u v
    (fun i hi => (mem_filter.mp (covers (mem_image_of_mem x hi))).2) test

/-- A projection success retains its full joint and mixture conclusions and gives
a satisfying family over E whose trace coefficients descend along φ. -/
theorem airOfProjection {F : Type*} [Field F] (φ : F →+* E)
    (pos : 1 ≤ H.card) (fit : H.card ≤ D.card) (radius : 2 * e < D.card - H.card + 1)
    (fits : ∀ i, (A i).fits H)
    (nodes : ∀ z ∈ D, z ∈ Set.range φ) (values : ∀ j z, z ∈ D → v j z ∈ Set.range φ)
    {a : AirDraw E ρ} (outside : a ∉ committedAirBad D H e ω A v)
    (x : α → E) (σ : Equiv.Perm α) (inj : Function.Injective x)
    (shift : ∀ i, x (σ i) = ω * x i) (off : ∀ i, x i ∉ H)
    {u : Word E} {b : ι → E} (good : recovers D H.card e u v b)
    (S : Finset α) (W : E[X]) (density : Fintype.card α + 2 * H.card ≤ 2 * S.card)
    (sub : S.image x ⊆ D) (budget : D.card - (S.image x).card ≤ e)
    (hw : W.degree < H.card) (agree : ∀ i ∈ S, W.eval (x i) = mixture u v b (x i))
    (test : ∀ i ∈ S, airCheck ω A a u v (x i)) :
    ∃ (P : E[X]) (T : ι → E[X]) (B : ι → F[X]),
      P.degree < H.card ∧ (∀ j, (T j).degree < H.card) ∧
      W = polynomialMix P T b ∧ S.image x ⊆ joint D u v P T ∧
      (∀ j, decodeWord D H.card e (v j) = some (T j)) ∧ airSatisfied ω A T ∧
      (∀ j, (B j).degree < H.card) ∧ ∀ j, (B j).map φ = T j := by
  have sites : ∀ z ∈ S.image x, W.eval z = mixture u v b z := by
    intro z hz
    obtain ⟨i, hi, rfl⟩ := mem_image.mp hz
    exact agree i hi
  obtain ⟨P, T, hp, ht, eq, covers, decoded⟩ :=
    recoverCanonicalTrace pos fit radius sub budget good hw sites
  obtain ⟨B, hb, desc⟩ := canonicalTraceDescends φ pos fit radius nodes values decoded
  exact ⟨P, T, B, hp, ht, eq, covers, decoded,
    airOfCanonicalRecovery pos fit radius fits outside x σ inj shift off u S P T density
      sub budget hp ht covers test, hb, desc⟩

variable [DecidableEq ι]

/-- Fixed trace first. Only the projection exception set may depend on u.
The numerical radius and error budget follow from the rate and density here. -/
theorem airRecoveryOutside {F : Type*} [Field F] (φ : F →+* E)
    (H : Finset E) (ω : E) (A : ρ → AirRule E ι) (v : ι → Word E)
    (x : α → E) (σ : Equiv.Perm α) (inj : Function.Injective x)
    (shift : ∀ i, x (σ i) = ω * x i) (off : ∀ i, x i ∉ H)
    (pos : 1 ≤ H.card) (rate : 2 * H.card ≤ Fintype.card α) (fits : ∀ i, (A i).fits H)
    (nodes : ∀ i, x i ∈ Set.range φ) (values : ∀ j i, v j (x i) ∈ Set.range φ) :
    let D := univ.image x
    let e := (D.card - 2 * H.card) / 2
    ∃ bad : Finset (AirDraw E ρ),
      bad.card * Fintype.card E ≤ Fintype.card (AirDraw E ρ) ∧
      ∀ a ∉ bad, ∀ u : Word E, imageGap D H.card e u v →
      ∃ proj : Finset (ι → E), proj.card * Fintype.card E ≤ D.card * Fintype.card (ι → E) ∧
      ∀ b ∉ proj, ∀ (S : Finset α) (W : E[X]),
        Fintype.card α + 2 * H.card ≤ 2 * S.card →
        W.degree < H.card → (∀ i ∈ S, W.eval (x i) = mixture u v b (x i)) →
        (∀ i ∈ S, airCheck ω A a u v (x i)) →
        ∃ (P : E[X]) (T : ι → E[X]) (B : ι → F[X]),
          P.degree < H.card ∧ (∀ j, (T j).degree < H.card) ∧
          W = polynomialMix P T b ∧ S.image x ⊆ joint D u v P T ∧
          (∀ j, decodeWord D H.card e (v j) = some (T j)) ∧ airSatisfied ω A T ∧
          (∀ j, (B j).degree < H.card) ∧ ∀ j, (B j).map φ = T j := by
  intro D e
  have size : D.card = Fintype.card α := by
    unfold D
    rw [card_image_of_injective _ inj, card_univ]
  have fit : H.card ≤ D.card := by omega
  have radius : 2 * e < D.card - H.card + 1 := by unfold e; omega
  refine ⟨committedAirBad D H e ω A v, committedAirBadBound _ _ _ _ _ _, ?_⟩
  intro a ha u gap
  obtain ⟨proj, count, good⟩ := recoveryOutside D H.card e u v pos fit radius gap
  refine ⟨proj, count, ?_⟩
  intro b hb S W large hw agree test
  have budget : D.card - (S.image x).card ≤ e := by
    rw [card_image_of_injective S inj]
    unfold e
    omega
  refine airOfProjection φ pos fit radius fits ?_ ?_ ha x σ inj shift off (good b hb)
    S W large (image_mono x (subset_univ S)) budget hw agree test
  · intro z hz
    obtain ⟨i, _, rfl⟩ := mem_image.mp hz
    exact nodes i
  · intro j z hz
    obtain ⟨i, _, rfl⟩ := mem_image.mp hz
    exact values j i

end Stark

#print axioms Stark.committedAirBadDecoded
#print axioms Stark.committedAirBadNone
#print axioms Stark.committedAirBadBound
#print axioms Stark.airOfCanonicalRecovery
#print axioms Stark.airOfProjection
#print axioms Stark.airRecoveryOutside
