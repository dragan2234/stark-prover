# 069 · Formal specification and degree bounds for the `ood` DEEP-ALI construction

**Status:** in progress (preregistration) · **Started:** 2026-12-22 · **Branch:** research/069-deep-ali-formalization (local, from main after #17 merged, not pushed) · **Agent:** Claude Code

Follow [RESEARCH_PROTOCOL.md](../../RESEARCH_PROTOCOL.md). The Question, Prior art, Stop criteria and Plan sections are committed before any Lean result. This file is the preregistration; Results, Critic review, Claims, Explained and Check questions are pending.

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
| **Atapoor, Delpech de Saint Guilhem, Al Kindi, "STARK-based Signatures from the RPO Permutation"**, IACR CiC vol. 3 no. 2 (2026), = [ePrint 2024/1553](https://eprint.iacr.org/2024/1553), [CiC PDF](https://cic.iacr.org/p/3/2/38/pdf), DOI 10.62056/absgbn-3y. Read Section 4 (pp. 14–16) in the browser. | A full DEEP-ALI-over-AIR construction (Goldilocks field G) with explicit degree accounting and a soundness theorem. **Quotient degree (Eq. 2):** d_q = max_i { d_i·(β\|H\| − 1) − \|H_i\| }, β the ZK blow-up. **Segmentation (Eq. 3, §4.2.3):** q splits into f segments q_j of degree < ℓ, each padded by a randomizer t_i so that every q̂_j has degree < β\|H\| — the same bound as the witness ŵ_i, so FRI tests one uniform degree **with no slack**. **DEEP step (§4.3):** out-of-domain claims ŵ_i(z), ŵ_i(g·z), q̂_j(z), plus a mask R(X) of degree < β\|H\|−1. **Theorem 3** (RbR soundness, unique decoding): round-by-round error ε = max{ε₁,…,ε_k} for their Protocol 1, with ε_k = ((1+ρ⁺)/2)^{n_FRI}, rate ρ⁺ = (β\|H\|+2)/\|D\|; proof in App. B.2. Theorem 2: perfect HVZK. | Their construction removes the slack by segmenting and padding to fill β\|H\| exactly, under ZK blow-up β, a mask, Goldilocks, and the unique-decoding regime. **Our `ood` differs:** one composition of degree < n, one DEEP quotient of degree ≤ n − 2, FRI at degree < n, blowup 4, **no** blow-up, **no** segmentation, **no** mask. Their Theorem 3 therefore does **not** transfer to `ood` without establishing those premises; it tells us the principled fix for item 6 (fill the FRI budget exactly), which `ood` does not do. |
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
2. **New module `formal/Stark/Ood.lean`**, importing `Stark.Deep` and `Stark.AirIdentity`. Section variables matching those modules (field E, index types). Prove the honest-degree chain: trace column < n ⇒ one-point DEEP quotient ≤ n − 2 (reuse `quotientDegree`); honest composition < n (wrap `airNumeratorDegree`/`airCompositionDegree`); fixed combination of quotients ≤ n − 2 (new small lemma from Mathlib `degree_sum_le`/`degree_C_mul`, in the spirit of `mixDegree`); hence combination degree < n (the FRI budget), with the slack ≤ n − 2 < n − 1 stated explicitly as a `theorem`, not a claim about soundness.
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
- [`AirIdentity.airNumeratorDegree`, `airCompositionDegree`, `airTermDegree`, `airExprDegree`, `airTraceDegree`, `airShiftDegree`](../../formal/Stark/AirIdentity.lean) — AIR composition degree bookkeeping.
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
-- 1. Honest one-point DEEP quotient of a trace column: degree ≤ n - 2.
--    Reuses Deep.quotientDegree; no new proximity content.
theorem oodTraceQuotientDegree (n : ℕ) (T : E[X]) (z : E) (hT : T.degree < n) :
    ∃ Q : E[X], (X - C z) * Q = T - C (T.eval z) ∧
      (Q = 0 ∨ (2 ≤ n ∧ Q.natDegree ≤ n - 2))

-- 2. Any fixed linear combination of quotients keeps the ≤ n - 2 bound.
--    New, but immediate from Mathlib degree lemmas (cf. Agreement.mixDegree).
theorem oodCombinationDegree (n : ℕ) {κ : Type*} [Fintype κ]
    (lam : κ → E) (Q : κ → E[X]) (hn : 2 ≤ n)
    (hQ : ∀ i, (Q i).degree ≤ (n - 2 : ℕ)) :
    (∑ i, C (lam i) * Q i).degree ≤ (n - 2 : ℕ)

-- 3. Honest composition stays below n (wrapper over AirIdentity).
--    Signature to be matched to airNumeratorDegree / airCompositionDegree.
theorem oodCompositionDegree
    (H : Finset E) (ω : E) (A : ρ → AirRule E ι) (T : ι → E[X]) (n : ℕ)
    (hT : ∀ j, (T j).degree < n) (hpos : 1 ≤ H.card) :
    (airNumerator H ω A T).degree < n   -- exact LHS per the existing lemma

-- 4. Honest claims satisfy the verifier's identity at z (completeness of the check).
--    Wrapper over AirIdentity.airCheck / airClearCheck for the honest rows at z, ωz.
theorem oodIdentityAtZ /- honest rows at z, ωz -/ :
    expectedComposition = claimedComposition   -- shape to match airCheck

-- 5. Honest combination lands strictly inside the FRI low-degree budget.
--    This makes the slack explicit: ≤ n - 2 < n, with no soundness claim.
theorem oodHonestWithinFriBudget (n : ℕ) (hn : 2 ≤ n) /- honest combination C_comb -/ :
    C_comb.degree ≤ (n - 2 : ℕ) ∧ C_comb.degree < n
```

The slack is the pair in statement 5: honest degree ≤ n − 2, FRI budget < n. 069 proves the left side; it does **not** prove that the gap (n − 2, n) is empty of cheating words — that is the open obligation.

## Results

Pending. Nothing run yet beyond reading the sources.

## Critic review

Pending (fresh Sonnet context, after results).

## Claims added/changed

Pending. Expected: honest-degree facts (**proven**, Lean-only, scope: honest prover, degree, no soundness), plus a **limitation** entry restating the slack obligation. Registered in [docs/claims.md](../claims.md) in the results commit, not now.

## Explained for Dragan

Pending (written with the results).

## Check questions

Pending.

**Understanding check:** pending. The agent stops and asks Dragan before committing the final result.

## External validation step

Due this experiment (066 drafted the last one; 067 and 068 were "not due").

- **Target:** an expert question to the authors of ePrint 2024/1553 / the ethSTARK–Plonky3 degree-accounting line, or an ethresear.ch post.
- **Draft:** "In an unmasked single-composition DEEP-ALI (one composition polynomial of degree < n, one out-of-domain point z, DEEP quotients (f(x)−f(z))/(x−z) of degree ≤ n−2 combined and tested by FRI for degree < n, blowup 4, no ZK blow-up and no quotient segmentation), is the one-degree gap between the honest quotient degree (≤ n−2) and the FRI bound (< n) soundness-relevant? Your construction removes the gap by segmenting and padding each segment to degree < β|H|; is segmentation (or a mask, as in our `deep` mode) necessary for soundness, or is the unmasked single-composition variant sound with a tighter FRI bound of n−1?"
- **Not sent.** Dragan decides whether and when to send it.
