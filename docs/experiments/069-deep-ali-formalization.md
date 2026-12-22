# 069 · Formal specification and degree bounds for the `ood` DEEP-ALI construction

**Status:** done (check questions passed 2026-12-22, AI-assisted — see Check questions) · **Started:** 2026-12-22 · **Branch:** research/069-deep-ali-formalization (local, from main after #17 merged, not pushed) · **Agent:** Claude Code

Follow [RESEARCH_PROTOCOL.md](../../RESEARCH_PROTOCOL.md). The Question, Prior art, Stop criteria and Plan sections were committed before any Lean result.

Background reading: [069 literature review (Serbian)](../learning/069-deep-ali-sr.md), [066 `ood`](066-ood-air-check.md), [phase4/deep-fri.md](../phase4/deep-fri.md), [phase5/deep-formalization.md](../phase5/deep-formalization.md).

## Question

For the `ood` mode of [066](066-ood-air-check.md), can we give a machine-checked (Lean, no `sorry`/`admit`/new axioms) specification of the **honest** polynomial construction and prove its **degree bounds**: that trace columns of degree < n force the composition the verifier recomputes to have degree < n, that each DEEP quotient (T(x) − T(z))/(x − z) and (C(x) − C(z))/(x − z) then has degree ≤ n − 2, and that any fixed linear combination of them stays ≤ n − 2, hence strictly below the FRI low-degree bound n?

A yes gives a kernel-checked completeness/degree foundation for `ood` and pins the exact size of the "degree slack" (the honest combination is ≤ n − 2 while FRI accepts < n). It does **not** by itself prove protocol soundness; it is the degree layer such a proof would build on.

A no — a degree bound that fails in the model, or that cannot be stated without the `deep` mask — would mean `ood` as implemented is not degree-correct for an honest prover, which is a stronger problem than the slack and would redirect the work.

Scope limit, fixed up front: this experiment proves **honest-prover algebraic and degree facts only**. It does not claim soundness, a bit-security number, or that the one-degree slack is harmless. Those remain open (roadmap items 6 and 7).

## Prior art

Searched on 2026-12-22, with web search and the two primary sources read in the browser (WebFetch returns HTTP 403 for both IACR hosts).

| Source | What it shows | How our question differs |
|---|---|---|
| DEEP-FRI / DEEP-ALI, BGKS19 ([arXiv 1903.12243](https://arxiv.org/abs/1903.12243), [ePrint 2019/336](https://eprint.iacr.org/2019/336)) | The DEEP method and the DEEP-ALI protocol. Raises the **proximity parameter** the ALI linking step can certify from a constant < 1/8 of the code distance to one near the full distance (a reduction/code-distance guarantee, not end-to-end soundness). Paper not re-read in full here; constants taken from the abstract via search. | We do not reprove DEEP-FRI. We formalize the honest degree bookkeeping of one concrete DEEP-ALI instance (`ood`). |
| **Atapoor, Delpech de Saint Guilhem, Al Kindi, "STARK-based Signatures from the RPO Permutation"**, IACR CiC vol. 3 no. 2 (2026), = [ePrint 2024/1553](https://eprint.iacr.org/2024/1553), [CiC PDF](https://cic.iacr.org/p/3/2/38/pdf), DOI 10.62056/absgbn-3y. Read Section 4 (pp. 14–16) in the browser. | A full DEEP-ALI-over-AIR construction (Goldilocks field G) with explicit degree accounting and a soundness theorem. **Quotient degree (Eq. 2):** d_q = max_i { d_i·(β\|H\| − 1) − \|H_i\| }, β the ZK blow-up. **Segmentation (Eq. 3, §4.2.3):** q splits into f segments q_j of degree < ℓ, each padded by a randomizer t_i so that (per §4.2.3, read verbatim) every q̂_j has degree < β\|H\|, the same bound FRI tests. **DEEP step (§4.3):** out-of-domain claims ŵ_i(z), ŵ_i(g·z), q̂_j(z), plus a mask R(X) of degree < β\|H\|−1. **Output (§4, p.14):** the verifier accepts iff batched-FRI at degree bound d = β\|H\| accepts **and** the OOD claims satisfy Eq. (2) at the query point r (reconstructing q(r) via Eq. (4)) — the analogue of our `expected_composition(z) == C(z)`. **Theorem 2** (RbR soundness, **list-decoding** regime; proof App. B.1) and **Theorem 3** (RbR soundness, **unique-decoding** regime; proof App. B.2): round-by-round error ε = max{ε₁,…,ε_k} for Protocol 1 (Thm 3's ε_k = ((1+ρ⁺)/2)^{n_FRI}, ρ⁺ = (β\|H\|+2)/\|D\|). Both are soundness, not ZK (perfect HVZK is a separate §4 result). I did **not** locate a displayed Eq. (6), and do **not** assert that segmentation by itself eliminates degree slack — that is governed by the ε_2 term of Thm 2/3, not reproduced here. | Their construction removes the slack by segmenting and padding to fill β\|H\| exactly, under ZK blow-up β, a mask, Goldilocks, and the unique-decoding regime. **Our `ood` differs:** one composition of degree < n, one DEEP quotient of degree ≤ n − 2, FRI at degree < n, blowup 4, **no** blow-up, **no** segmentation, **no** mask. Their Theorem 3 therefore does **not** transfer to `ood` without establishing those premises; it tells us the principled fix for item 6 (fill the FRI budget exactly), which `ood` does not do. |
| ArkLib (Lean 4) ([repo](https://github.com/Verified-zkEVM/ArkLib), [blueprint](https://verified-zkevm.github.io/ArkLib/blueprint), [ROADMAP](https://github.com/Verified-zkEVM/ArkLib/blob/main/ROADMAP.md)) | Formalizes FRI and Batched FRI ("Complete", standard axioms only), a proximity gap, Reed–Solomon coding (incl. list decoding to the Johnson bound `ReedSolomon.listDecodable_reedSolomon`), Schwartz–Zippel, and a vanishing-polynomial "Quotient Zero Test" (q of degree ≤ d − \|H\|). ROADMAP lists "out-of-domain sampling, quotienting and combination" as formalized STIR components, no visible theorem names; the STIR protocol's round-by-round soundness is not yet formalized. | **No** DEEP-ALI, DEEP-FRI, or (f(x)−f(z))/(x−z) construction found, and no degree-slack theorem for our setup. ArkLib is a separate Lean project (not imported here). We do not duplicate its generic FRI/proximity work; we state honest-degree facts for `ood` in our own in-tree model, reusing our own lemmas. |
| This repository: [Deep.lean](../../formal/Stark/Deep.lean), [AirIdentity.lean](../../formal/Stark/AirIdentity.lean), [AirScope.lean](../../formal/Stark/AirScope.lean), [Folding.lean](../../formal/Stark/Folding.lean), [Agreement.lean](../../formal/Stark/Agreement.lean) | One-point DEEP quotient identity and degree (`quotientIdentity`, `quotientDegree` giving the n − 2 bound, `recoverOriginal`), AIR composition degree machinery (`airNumeratorDegree`, `airCompositionDegree`, `airTermDegree`, `airExprDegree`, `airTraceDegree`, `airShiftDegree`), vanishing/clear-at-point (`airVanishingDegree`, `airClearAt`), fold degree (`foldDegree`, `reconstructionDegree`), mixture degree (`mixDegree`). | These are the reusable pieces. 069 assembles them into one honest-`ood` degree statement and adds only the small combination-degree lemma and the wrappers; it does not reprove the one-point quotient or the AIR degree lemmas. |

**Verdict.** The DEEP-ALI technique and a full soundness analysis exist (BGKS19; CiC 2026 Thm 3), but for constructions that remove the degree slack (segmentation/mask, ZK blow-up) and whose premises are not established for `ood`. No in-tree or ArkLib formalization already states the honest-degree chain for our exact unmasked single-composition `ood`. The honest-degree result is therefore not equivalent to existing work, and most of its pieces already exist in-tree and will be reused rather than reproved. We proceed, claiming no soundness and no priority.

## Stop criteria

Fixed before any Lean is written. Not moved afterwards.

1. **A required honest-degree bound is false in the model.** If the DEEP quotient of an honest trace column of degree < n cannot be shown to have degree ≤ n − 2 (for n ≥ 2), or the honest composition cannot be bounded < n, in the Lean model, stop and report: `ood` would not be degree-correct and the slack question is moot.
2. **The bound needs the `deep` mask to hold.** If the combination degree ≤ n − 2 cannot be stated/closed without multiplying by a mask (x + γ), stop: that would mean `ood` as implemented (no mask) has no clean honest-degree statement, a redirect toward adding a mask or segmentation.
3. **An existing in-tree or ArkLib theorem already proves the exact honest-`ood` statement.** If, while inventorying, we find a lemma that already is the honest-`ood` degree chain (not just its pieces), stop that part and cite it instead of duplicating.
4. **No regression.** `cd formal && lake build && bash verify.sh` succeeds, with no `sorry`, no `admit`, no new axioms (checked via `#print axioms` / the existing `Audit.lean` / `axiomsweep`). `cargo test --workspace`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` still pass (no Rust is changed, but the workspace must stay green).
5. **Honest claim: do not overreach.** No theorem in 069 may be phrased as, or be presented as, protocol soundness, a proximity/soundness bound, or a statement that the slack is harmless. If a drafted statement cannot be read strictly as an honest-prover algebraic/degree fact, it is cut.

## Plan

No Rust changes. New Lean only, plus docs.

1. **Inventory (done in this file, "Lean inventory" below).** List the reusable lemmas and the exact gap 069 fills, so nothing is reproved.
2. **New module `formal/Stark/Ood.lean`**, importing `Stark.Deep` and `Stark.AirIdentity`. Section variables matching those modules (field E, index types). Prove the honest-degree chain: trace column < n ⇒ one-point DEEP quotient ≤ n − 2 (polynomial `(X − C w)` analogue of `quotientDegree`, proved directly — see Results); honest composition < n (wrap `airNumeratorDegree`/`airCompositionDegree`); fixed combination of quotients ≤ n − 2 (new small lemma from Mathlib `degree_sum_le`/`degree_C_mul`, in the spirit of `mixDegree`); hence combination degree < n (the FRI budget), with the slack ≤ n − 2 < n − 1 stated explicitly as a `theorem`, not a claim about soundness.
3. **State, do not prove, the outstanding obligation.** Add a documented note (a comment and an experiment-file entry), with no `sorry` and no theorem asserting it, naming the open soundness obligation: that a word FRI accepts at degree < n but not of the honest ≤ n − 2 form need not come from a trace of degree ≥ n. This is roadmap items 6/7, out of scope.
4. **Wire into the build:** add `import Stark.Ood` where the aggregate module expects it ([Stark.lean](../../formal/Stark.lean)); keep `Audit.lean`/`verify.sh` green.
5. **Register claims** in [docs/claims.md](../claims.md) in the same commit as the results: new entries for the honest-degree facts (status **proven** in the Lean model, scope "honest prover, degree only, no soundness"), plus an explicit **limitation** entry restating the slack obligation. No README claim without a register entry.
6. **Critic** in a fresh context (Sonnet), recorded below. Then the Explained section and three check questions. Stop and ask Dragan before marking done.

Time budget: the Lean is mostly assembly of existing lemmas; one session for the module, one review pass. Nothing pushed, published or merged without Dragan's approval.

## Lean inventory — reusable vs new

Separating **proven** (already in-tree, reuse as-is), **conditional** (reuse under stated hypotheses) and **outstanding** (to write, or explicitly not attempted).

**Proven in-tree, reused directly (no reproof):**
- [`Deep.quotientIdentity`](../../formal/Stark/Deep.lean) — R = X·H from joint agreement on enough points.
- [`Deep.quotientDegree`](../../formal/Stark/Deep.lean) — H = 0 ∨ (2 ≤ n ∧ H.natDegree ≤ n − 2). **This is the n − 2 bound.**
- [`Deep.recoverOriginal`](../../formal/Stark/Deep.lean), `rebuildDegree`, `atClaim` — rebuilt polynomial has degree < n, value v at z.
- [`AirIdentity.airNumeratorDegree`](../../formal/Stark/AirIdentity.lean) — the AIR **numerator** `airNumerator` (constraints × complement-vanishing) has degree **< 2·\|H\|**, *not* < \|H\|. The composition we commit is the quotient `C = numerator / Z_H`; its degree < \|H\| is a separate fact (statement 3b), from `C · Z_H = numerator` and `deg Z_H = \|H\|`. `airTermDegree`, `airExprDegree`, `airTraceDegree`, `airShiftDegree` bound the numerator and its pieces. [`airClearCheck`](../../formal/Stark/AirIdentity.lean) runs **check ⟹ cleared identity** (the soundness direction); honest completeness needs its converse under the same off-domain hypotheses.
- [`AirScope.airVanishingDegree`, `airClearAt`](../../formal/Stark/AirScope.lean) — vanishing-polynomial degree, clearing a scope at an off-domain point.
- Mathlib: `Polynomial.degree_sum_le`, `degree_C_mul`/`degree_smul_le`, `degree_add_le`, the (X − C z)-divides-(p − C (p.eval z)) lemma, `Lagrange`.

**Conditional (reused under explicit hypotheses):**
- [`Agreement.mixDegree`](../../formal/Stark/Agreement.lean) — mixture degree bound; pattern for the combination lemma, under the degree hypotheses on each component.
- [`Folding.foldDegree`, `reconstructionDegree`](../../formal/Stark/Folding.lean) — relate the combination's degree to what FRI preserves; used only to phrase "below the FRI budget", not to claim soundness.

**Outstanding — to write in `Ood.lean` (small, mostly assembly):**
- `oodTraceQuotientDegree`, `oodCombinationDegree`, `oodCompositionDegree` (wrapper), `oodIdentityAtZ` (wrapper), `oodHonestWithinFriBudget`. Proposed signatures below.

**Outstanding — explicitly NOT attempted (stated as open, no `sorry`):**
- Soundness of the degree slack (items 6/7): that FRI-acceptance at degree < n plus the honest check does not admit a trace of degree ≥ n. No theorem asserts this; it is documented as the open obligation.

### Proposed formal statements (to be refined against Mathlib during implementation)

Section variables as in `Deep.lean`/`AirIdentity.lean` (field `E`, `[Field E]`, polynomial ring `E[X]`, index types `ι`, `ρ`). These are drafts; exact hypotheses may tighten when matched to the existing lemma signatures.

```lean
-- 1. Honest one-point DEEP quotient at ANY off-domain point w (covers z and ωz):
--    degree ≤ n - 2. This is the POLYNOMIAL, affine-denominator (X - C w) analogue of
--    Deep.quotientDegree, which is the WORD model with R = X * H (plain X, not X - C w);
--    that lemma does not apply verbatim to the (X - C w) quotient, so this is proved
--    directly from Mathlib (w a root of T - C (T.eval w), then natDegree of the cofactor).
--    The "shift" to ωz is only in the evaluation point, not a polynomial shift, so the
--    same statement covers both the z and the ωz quotients and the composition quotient.
theorem oodQuotientDegree (n : ℕ) (T : E[X]) (w : E) (hT : T.degree < n) :
    ∃ Q : E[X], (X - C w) * Q = T - C (T.eval w) ∧
      (Q = 0 ∨ (2 ≤ n ∧ Q.natDegree ≤ n - 2))

-- 2. Any fixed linear combination of quotients keeps the degree bound (generic d).
--    New, immediate from Mathlib degree_sum_le / degree_C_mul_le (cf. Agreement.mixDegree).
theorem oodCombinationDegree {κ : Type*} [Fintype κ] (lam : κ → E) (Q : κ → E[X])
    (d : ℕ) (hQ : ∀ i, (Q i).degree ≤ (d : ℕ)) :
    (∑ i, C (lam i) * Q i).degree ≤ (d : ℕ)

-- 3a. The AIR NUMERATOR has degree < 2*|H|  (reuse airNumeratorDegree directly; NOT the
--     composition). Distinguishing numerator (< 2n) from composition (< n) is the point.
-- 3b. The composition QUOTIENT: if C * Z_H = numerator with deg(numerator) < 2|H| and
--     1 ≤ |H|, then deg C < |H|. Z_H = airVanishing H has degree exactly |H|, so the
--     division drops 2n to n. (Honest prover builds C by this exact division.)
theorem oodCompositionDegree {H : Finset E} (C N : E[X]) (pos : 1 ≤ H.card)
    (hid : C * airVanishing H = N) (hN : N.degree < (2 * H.card : ℕ)) :
    C.degree < (H.card : ℕ)

-- 4. Honest rows and composition satisfy the verifier's point check at the OOD point z.
--    All assumptions explicit: z ∉ H, every rule fits H (so each scope ⊆ H and Z_scope(z) ≠ 0),
--    and the honest division identity C * Z_H = airNumerator. This is the CONVERSE direction
--    of airClearCheck (which is check ⟹ identity); proved by dividing the identity by
--    Z_H(z) ≠ 0 via airClearAt. [Fintype ρ] [DecidableEq E] as in AirIdentity.
theorem oodIdentityAtZ {H : Finset E} {ω z : E} {A : ρ → AirRule E ι}
    {a : AirDraw E ρ} {C : E[X]} {T : ι → E[X]}
    (off : z ∉ H) (fits : ∀ i, (A i).fits H)
    (hid : C * airVanishing H = airNumerator H ω A T a) :
    airCheck ω A a (fun x => C.eval x) (fun j x => (T j).eval x) z

-- 5. Corollary: the honest DEEP combination lands strictly inside the FRI budget.
--    Makes the slack explicit: ≤ n - 2 and < n, with NO soundness claim.
theorem oodHonestWithinFriBudget {κ : Type*} [Fintype κ] (n : ℕ) (hn : 2 ≤ n)
    (lam : κ → E) (Q : κ → E[X]) (hQ : ∀ i, (Q i).degree ≤ (n - 2 : ℕ)) :
    (∑ i, C (lam i) * Q i).degree ≤ (n - 2 : ℕ) ∧ (∑ i, C (lam i) * Q i).degree < (n : ℕ)
```

The slack is the pair in statement 5: honest degree ≤ n − 2, FRI budget < n. 069 proves the left side; it does **not** prove that the gap (n − 2, n) is empty of cheating words — that is the open obligation. Statements 1 and 3b together distinguish the three objects the user's review flagged: the trace/composition **quotient** (≤ n − 2), the AIR **numerator** (< 2n), and the committed **composition** (< n).

## Results

New Lean module [`formal/Stark/Ood.lean`](../../formal/Stark/Ood.lean), **six** theorems, all kernel-checked. Final signatures (as compiled, after the critic pass below):

- **`oodQuotientDegree`** — for **any** point `w` (no `w ∉ H` needed; in particular `z` and `ωz`) and `T` with `T.degree < n`: there is a cofactor `Q` with `(X − C w) · Q = T − C (T.eval w)` and `Q = 0 ∨ (2 ≤ n ∧ Q.natDegree ≤ n − 2)`. Proved directly (`w` is a root ⇒ `dvd_iff_isRoot`, then `natDegree_mul` / `natDegree_X_sub_C` and `natDegree_sub_C`). Polynomial-model lemma — the `(X − C w)` analogue of the word-model `quotientDegree` (`R = X·H`), which does not apply verbatim. The shift to `ωz` is only the evaluation point, so one statement covers `z` and `ωz`.
- **`oodCombinationDegree`** — generic: `∀ i, (Q i).degree ≤ d ⟹ (∑ i, C (lam i) · Q i).degree ≤ d` (`degree_sum_le`, `degree_mul_le`, `degree_C_le`). Nothing `ood`-specific.
- **`oodCompositionDegree`** — `comp · airVanishing H = N`, `N.degree < 2|H|`, `1 ≤ |H| ⟹ comp.degree < |H|`. The committed composition is the **quotient** `N / Z_H`; since `deg Z_H = |H|`, the division drops the `airNumeratorDegree` bound 2n to n. Distinct from the numerator. `hid` (the defining equation) is a hypothesis; existence of `comp` for an AIR-satisfying trace is not proved here (open under L4).
- **`oodHonestCombinationDegree`** (added after the critic pass) — the **assembled chain**: if each `Q i` is literally the DEEP quotient of a trace column `T i` of degree `< n` at its own point `w i` (equation hypothesis, not a degree assumption), then `(∑ i, C (lam i) · Q i).degree ≤ n − 2`. This derives the per-column `≤ n − 2` bound from `T i`'s degree and feeds `oodCombinationDegree`, so the honest `≤ n − 2` is proved for actual DEEP quotients, not supplied.
- **`oodIdentityAtZ`** — under `z ∉ H`, `∀ i, (A i).scope ⊆ H`, and the honest **pointwise** identity `(comp · Z_H).eval z = (airNumerator …).eval z`, the honest rows/composition satisfy `airCheck … z`. The exact **converse** of the pointwise `airClearCheck` (check ⟹ identity): multiply by `Z_H(z) ≠ 0` and clear each scope with `airClearAt`. No trace-degree hypothesis; `hid` is the honest construction's identity, not an existence claim.
- **`oodHonestWithinFriBudget`** — honest combination degree `≤ n − 2 ∧ < n`. The explicit slack (arithmetic plus `oodCombinationDegree`).

Gate (`cd formal && lake build && bash verify.sh`): **exit 0**. The compiled audit reports every `ood` theorem on exactly `[propext, Quot.sound, Classical.choice]` — no `sorry`, no `admit`, no new axioms. Theorem count in `Audit.lean` rose from 121 to 127. No Rust files were changed (so `cargo` stays green by construction; stop criterion 4 holds).

Stop criteria outcome: none of 1–3 triggered (all honest-degree bounds hold in the model, no mask was needed, no in-tree/ArkLib lemma was the exact honest-`ood` chain); 4 holds; 5 respected (every statement reads as an honest-prover algebraic/degree/functional-correctness fact).

## Critic review

An independent critic (fresh context, Sonnet, read-only) reviewed the committed module and claims. It confirmed the Lean is correct and non-vacuous — in particular that `oodQuotientDegree` genuinely covers `ωz` (because `w` is arbitrary), that `oodCompositionDegree` really is about the quotient `N / Z_H` (not the numerator), and that L9/F20 are honestly scoped (no proximity or soundness claim). It raised, and I acted on, these points:

- **The honest chain was not assembled (MAJOR).** `oodHonestWithinFriBudget` took the per-column `≤ n − 2` bound as an opaque hypothesis, so F20's "honest combination lands at ≤ n − 2" was not proved for actual DEEP quotients. **Fixed** by adding `oodHonestCombinationDegree`, which derives the per-column bound from each trace column's degree (equation hypothesis) and feeds `oodCombinationDegree`.
- **`oodIdentityAtZ` used the full polynomial identity when the pointwise one suffices, and was not a true converse of the pointwise `airClearCheck` (MAJOR).** **Fixed** by weakening `hid` to the pointwise `(comp · Z_H).eval z = (airNumerator …).eval z`; now it is the exact converse.
- **"off-domain point w" over-attributed (MAJOR).** `oodQuotientDegree` has no `w ∉ H` hypothesis. **Fixed** the docstring and F20 to say "any `w`" and to mark the lemma polynomial-model only.
- **`(A i).fits H` over-hypothesised (MINOR).** Only `scope ⊆ H` was used. **Fixed** to take `∀ i, (A i).scope ⊆ H`, showing the identity is independent of the degree budget.
- **"honest" is only a hypothesis (MAJOR); `oodCombinationDegree` is generic; plan said "reuse `quotientDegree`" (MINOR).** Not code bugs — **addressed in wording**: F20 and the docstrings now state that `oodCompositionDegree`/`oodIdentityAtZ` take the honest defining identity as a hypothesis (existence is open under L4), that `oodCombinationDegree` is generic, and that `oodQuotientDegree` is proved directly, not reused.

After the fixes the gate still passes (exit 0, six theorems, allowed axioms only).

## Claims added/changed

- **F20** (new, **proven**, compiled audit): the six honest-prover degree/functional-correctness facts above, scope explicitly honest prover + polynomial degree + one algebraic identity, not soundness.
- **L9** (new, **limitation**): the honest ≤ n − 2 vs FRI < n gap is a completeness statement only; it does not prove the gap empty of cheating words, and `ood` still has no soundness proof or security estimate (cross-refs L2, L5, T7).

Registered in [docs/claims.md](../claims.md). No README claim added (RESEARCH_PROTOCOL rule 4).

## Explained for Dragan

Full Serbian walk-through in [docs/learning/069-deep-ali-sr.md](../learning/069-deep-ali-sr.md), section 5b. One-paragraph recap: the honest `ood` prover builds the composition `C` by dividing the AIR numerator (degree < 2n) by the domain vanishing `Z_H` (degree n), so `C` has degree < n; each DEEP quotient `(T − T(w))/(X − w)` drops exactly one degree to ≤ n − 2, for `w = z` and for the shifted point `w = ωz` alike; a fixed linear mix keeps that degree; and the honest rows satisfy the verifier's point check at `z`. The honest combination therefore sits at ≤ n − 2, one below the FRI budget of < n. That one-degree gap is the whole open question — we proved the honest side lands inside it, not that nothing dishonest can.

## Check questions

To confirm understanding before marking 069 done (please answer in your own words):

1. `airNumeratorDegree` gives degree **< 2n**, yet the committed composition has degree **< n**. Which object is which, and what single algebraic step turns the 2n bound into the n bound?
2. Why does the *same* theorem (`oodQuotientDegree`) cover both the `z` quotient and the `ωz` quotient — what exactly is "shifted", and what is not?
3. `airClearCheck` already exists. Why could we not just reuse it for `oodIdentityAtZ`, and what has to hold at `z` for the direction we actually needed to go through?

**Answers (Dragan, 2026-12-22 — correct, but AI-assisted; see note below):**

1. `airNumeratorDegree` is about the numerator `N`; the composition is the quotient `C = N / Z_H`. Since `deg Z_H = n`, exact division drops the degree by `n`, so `deg N < 2n` gives `deg C < n`. ✓
2. The theorem is generic for an arbitrary point `w` in `Q(X) = (T(X) − T(w))/(X − w)`; only the evaluation point `w` changes, while `T` and the variable `X` stay the same, so the same degree bound holds at both `z` and `ωz`. ✓
3. `airClearCheck` proves the opposite implication (successful check ⟹ cleared identity); `oodIdentityAtZ` derives the check *from* that identity. `z` must lie outside `H` and every scope must be a subset of `H` so the denominators are nonzero and the division is allowed. ✓

**Record correction (per L6/M10, RESEARCH_PROTOCOL §5/§7).** Dragan reported that these three answers were **AI-assisted, not written independently**. An earlier commit (`6374833`) wrongly described them as "Dragan's own words"; that characterization is withdrawn here. The answers are correct, so no question was missed and the protocol does not require a new check (§5 mandates a re-ask only for a missed question); but the recorded answers **do not establish independent mastery**, the same limitation recorded for Experiments 060 (M10) and 061. The status stays "done (check questions passed, AI-assisted)". The check questions here are also short-answer rather than the multiple-choice form §5 describes — noted for the next experiment.

**Understanding check:** pending. The agent stops and asks Dragan before committing the final result.

## External validation step

Due this experiment (066 drafted the last one; 067 and 068 were "not due").

- **Target:** an expert question to the authors of ePrint 2024/1553 / the ethSTARK–Plonky3 degree-accounting line, or an ethresear.ch post.
- **Draft:** "In an unmasked single-composition DEEP-ALI (one composition polynomial of degree < n, one out-of-domain point z, DEEP quotients (f(x)−f(z))/(x−z) of degree ≤ n−2 combined and tested by FRI for degree < n, blowup 4, no ZK blow-up and no quotient segmentation), is the one-degree gap between the honest quotient degree (≤ n−2) and the FRI bound (< n) soundness-relevant? Your construction removes the gap by segmenting and padding each segment to degree < β|H|; is segmentation (or a mask, as in our `deep` mode) necessary for soundness, or is the unmasked single-composition variant sound with a tighter FRI bound of n−1?"
- **Not sent.** Dragan decides whether and when to send it.
