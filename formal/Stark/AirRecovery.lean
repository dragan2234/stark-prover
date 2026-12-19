import Stark.AirCancellation
import Stark.BaseField

/-! The trace word precedes the AIR draw, which precedes the composition word
and its separate projection draw. No probability over transcripts is assumed. -/
namespace Stark
open Finset Polynomial

section Recovery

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

end Recovery

section Builtins
variable {E ι : Type*} [Field E] [DecidableEq E]

/-- The six residuals in the order of `fibonacci::constraints`, with the
scopes and shifts used by the quartic `Air<2>` instance on `PublicInputs`. -/
noncomputable def fibonacciAir (H : Finset E) (last : E)
    (initial finalRow : Fin 2 → E) : Fin 6 → AirRule E (Fin 2)
  | 0 => ⟨H.erase last, X ^ (H.card - 1), .sub (.next 0) (.cur 1)⟩
  | 1 => ⟨H.erase last, X ^ (H.card - 1), .sub (.sub (.next 1) (.cur 0)) (.cur 1)⟩
  | 2 => ⟨{1}, X, .sub (.cur 0) (.lit (initial 0))⟩
  | 3 => ⟨{1}, X, .sub (.cur 1) (.lit (initial 1))⟩
  | 4 => ⟨{last}, X, .sub (.cur 0) (.lit (finalRow 0))⟩
  | 5 => ⟨{last}, X, .sub (.cur 1) (.lit (finalRow 1))⟩

/-- Membership of either endpoint already entails a nonempty trace grid. -/
theorem fibonacciAirFits (H : Finset E) (last : E) (initial finalRow : Fin 2 → E)
    (first : (1 : E) ∈ H) (hl : last ∈ H) :
    ∀ i, (fibonacciAir H last initial finalRow i).fits H := by
  simp [Fin.forall_fin_succ, fibonacciAir]
  refine ⟨airLinearStepFits H last _ hl ?_, airLinearStepFits H last _ hl ?_,
    airEndpointFits H 1 _ first ?_, airEndpointFits H 1 _ first ?_,
    airEndpointFits H last _ hl ?_, airEndpointFits H last _ hl ?_⟩
  all_goals exact le_rfl

/-- Satisfaction means the Fibonacci recurrence away from the last site
and both coordinates of the two public rows at their designated sites. -/
theorem fibonacciAirSatisfied (H : Finset E) (last ω : E)
    (initial finalRow : Fin 2 → E) (T : Fin 2 → E[X]) :
    airSatisfied ω (fibonacciAir H last initial finalRow) T ↔
      (∀ h ∈ H.erase last, (T 0).eval (ω * h) = (T 1).eval h) ∧
      (∀ h ∈ H.erase last, (T 1).eval (ω * h) = (T 0).eval h + (T 1).eval h) ∧
      (T 0).eval 1 = initial 0 ∧ (T 1).eval 1 = initial 1 ∧
      (T 0).eval last = finalRow 0 ∧ (T 1).eval last = finalRow 1 := by
  simp [airSatisfied, Fin.forall_fin_succ, fibonacciAir, airExprEval, AirExpr.value,
    sub_sub, sub_eq_zero]

/-- Abstract column locations for the non-memory CPU, with no packing hypothesis.
The halt opcode selector is separate from the halted state. -/
structure CpuAirCols (ι : Type*) where
  clock : ι
  pc : ι
  halted : ι
  haltOp : ι
  taken : ι
  target : ι
  result : ι
  reg : Fin 8 → ι
  dst : Fin 8 → ι

abbrev CpuEleven := Unit ⊕ Unit ⊕ Unit ⊕ Fin 8

/-- Grouped by scope, not the Rust transcript order. The final clock is included. -/
abbrev CpuAirIndex (p : ℕ) := CpuEleven ⊕ (Fin 8 ⊕ Unit) ⊕ Unit ⊕ Fin (p + 43) ⊕ CpuEleven

def cpuInitial (c : CpuAirCols ι) (initial : Fin 8 → E) : CpuEleven → AirExpr E ι
  | .inl _ => .cur c.clock
  | .inr (.inl _) => .cur c.pc
  | .inr (.inr (.inl _)) => .cur c.halted
  | .inr (.inr (.inr j)) => .sub (.cur (c.reg j)) (.lit (initial j))

def cpuTransition (E : Type*) (c : CpuAirCols ι) [Field E] : CpuEleven → AirExpr E ι
  | .inl _ => .add (.sub (.sub (.next c.clock) (.cur c.clock)) (.lit 1)) (.cur c.halted)
  | .inr (.inl _) => .sub (.next c.halted) (.cur c.haltOp)
  | .inr (.inr (.inl _)) =>
    .sub (.add (.sub (.sub (.next c.pc) (.cur c.pc)) (.lit 1)) (.cur c.haltOp))
      (.mul (.cur c.taken) (.sub (.sub (.cur c.target) (.cur c.pc)) (.lit 1)))
  | .inr (.inr (.inr j)) =>
    .sub (.sub (.next (c.reg j)) (.cur (c.reg j)))
      (.mul (.cur (c.dst j)) (.sub (.cur c.result) (.cur (c.reg j))))

/-- The program-dependent all-row relations are supplied separately.
Last and deadline may coincide, with different constraint indices. -/
noncomputable def cpuAir {p : ℕ} (H : Finset E) (last deadline limit : E)
    (c : CpuAirCols ι) (initial finalRow : Fin 8 → E) (rows : Fin (p + 43) → AirExpr E ι) :
    CpuAirIndex p → AirRule E ι
  | .inl j => ⟨{1}, X, cpuInitial c initial j⟩
  | .inr (.inl (.inl j)) => ⟨{last}, X, .sub (.cur (c.reg j)) (.lit (finalRow j))⟩
  | .inr (.inl (.inr _)) => ⟨{last}, X, .sub (.cur c.clock) (.lit limit)⟩
  | .inr (.inr (.inl _)) => ⟨{deadline}, X, .sub (.cur c.halted) (.lit 1)⟩
  | .inr (.inr (.inr (.inl j))) => ⟨H, X, rows j⟩
  | .inr (.inr (.inr (.inr j))) => ⟨H.erase last, 0, cpuTransition E c j⟩

theorem cpuAirIndexCard (p : ℕ) : Fintype.card (CpuAirIndex p) = p + 75 := by
  simp [CpuAirIndex, CpuEleven, Fintype.card_sum]
  omega

theorem cpuAirFits {p : ℕ} (H : Finset E) (last deadline limit : E)
    (c : CpuAirCols ι) (initial finalRow : Fin 8 → E) (rows : Fin (p + 43) → AirExpr E ι)
    (first : (1 : E) ∈ H) (hl : last ∈ H) (hd : deadline ∈ H)
    (quadratic : ∀ j, (rows j).order ≤ 2) :
    ∀ i, (cpuAir H last deadline limit c initial finalRow rows i).fits H := by
  rintro (j | ((j | _) | (_ | (j | j))))
  · apply airEndpointFits H 1 _ first
    rcases j with (_ | (_ | (_ | k))) <;> exact le_rfl
  · exact airEndpointFits H last _ hl le_rfl
  · exact airEndpointFits H last _ hl le_rfl
  · exact airEndpointFits H deadline _ hd le_rfl
  · exact airAllFits H _ (card_pos.mpr ⟨1, first⟩) (quadratic j)
  · apply airStepFits H last _ hl
    rcases j with (_ | (_ | (_ | k))) <;> simp [cpuTransition, AirExpr.order]

end Builtins

end Stark

#print axioms Stark.committedAirBadDecoded
#print axioms Stark.committedAirBadNone
#print axioms Stark.committedAirBadBound
#print axioms Stark.airOfCanonicalRecovery
#print axioms Stark.airOfProjection
#print axioms Stark.airRecoveryOutside
#print axioms Stark.fibonacciAirFits
#print axioms Stark.fibonacciAirSatisfied
#print axioms Stark.cpuAirIndexCard
#print axioms Stark.cpuAirFits
