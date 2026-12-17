# 064 · Base-Field Descent

**Status:** done (check questions passed 2026-12-18) · **Started:** 2026-12-18 · **Branch:** research/062-deep-ali · **Agent:** Codex

Follow the [research protocol](../../RESEARCH_PROTOCOL.md).

## Question

Does a successful canonical decoding of a base-valued trace on embedded base points guarantee a base-field polynomial of the same degree budget? A proof permits later arguments to interpret decoded trace columns over the base field. A counterexample would require changing that interface.

## Prior art

Searched 2026-12-18 for “Reed Solomon subfield coefficients Lagrange interpolation”, “subfield subcodes evaluation codes”, “map_interpolate”, “descend”, “base field” and “eval_interpolate_at_node” across IACR ePrint, arXiv, proceedings, ArkLib, Plonky3, simple-rbr-fri, Mathlib and the local formalization.

| Source | What it already shows | How our question differs |
|---|---|---|
| [Evaluation codes and subfields](https://arxiv.org/abs/1108.5475), [R6](../phase5/mathematical-review.md) | Evaluation-code background and the local paper derivation | Our domain and values both come from the base field. We need a checked decoder implication. |
| [ArkLib LagrangeLine](https://github.com/Verified-zkEVM/ArkLib/blob/deda469/ArkLib/ToMathlib/LinearAlgebra/LagrangeLine.lean) | Setting y to zero in eq_map_interpolate_add_C_mul_of_eval_eq gives the interpolation identity for supplied values. | We need to derive enough sites from decodeWord and recover the entire canonical family on Lean 4.19.0. |
| [Mathlib Lagrange](https://github.com/leanprover-community/mathlib4/blob/v4.19.0/Mathlib/LinearAlgebra/Lagrange.lean), [simple-rbr-fri survey](../phase5/theorem-overlap.md), [Plonky3 PCS](https://github.com/Plonky3/Plonky3/blob/main/fri/src/two_adic_pcs.rs) | Interpolation, folding and polynomial commitment infrastructure | The local decoder and its near predicate are the inputs here. |

**Verdict:** The standalone interpolation fact is known and the overlap was reported. No equivalent found for the combined canonical trace result. This is a local integration exercise.

## Stop criteria

- Stop if the complete decoder implication is already available, or a counterexample meets its hypotheses.
- Stop if the result requires additional field restrictions, weaker degree guarantees, assuming the desired coefficient property, changing the pinned toolchain or adding logical assumptions.

## Plan

Allow 45 minutes. Use interpolation over the base field, map coefficients and invoke polynomialIdentity at distinct embedded points. Derive enough agreement sites from canonical decoding and lift the result to a family of columns. Use Lean 4.19.0, run lake build and bash verify.sh in formal, record assumptions and request independent criticism. Defer all AIR work.

## Results

[BaseField.lean](../../formal/Stark/BaseField.lean) works with arbitrary fields F and E and a unital ring homomorphism φ from F to E. Such a map between fields is injective. A base point or value in E means an element of the image of φ. Polynomial.map φ applies φ to each coefficient.

### Interpolation

`baseFieldDescent` assumes a finite set S of distinct points in E with at least k members, degree P < k and both x and P(x) in the image of φ for every x in S. It produces Q over F with degree Q < k and Q.map φ = P. It needs neither finite fields nor a particular extension degree.

1. Select T ⊆ S with exactly k elements by Finset.exists_subset_card_eq. Interpolating at exactly k points gives the desired strict degree bound directly.
2. Use Function.invFun to choose base representatives of the nodes and evaluations. Function.invFun_eq applies only where membership in the image has been proved. Mapping the representatives back gives the original points, so distinct nodes remain distinct.
3. Construct Q using Lagrange.interpolate. Mathlib's degree_interpolate_lt and eval_interpolate_at_node establish the degree and nodal equations.
4. Polynomial.degree_map_le, eval_map and eval₂_at_apply transport these facts to E. [polynomialIdentity](../../formal/Stark/Basic.lean) identifies the polynomials on T. Equality holds as polynomials, including away from T.

### Decoder connection

`decodedWordDescends` uses decidable equality on E, a finite domain D of base points, a word u with base values on D, 1 ≤ k ≤ D.card, 2e < D.card − k + 1 and decodeWord D k e u = some P. By [decodeWord_some_iff](../../formal/Stark/Decoder.lean), P has degree below k and misses at most e positions. Subtracting the mismatches gives at least D.card − e ≥ k matching points. On these points P(x) = u(x), so baseFieldDescent applies. No condition is imposed on u outside D.

`canonicalTraceDescends` applies the word result to every column and selects a family T of base polynomials with degree below k and (T i).map φ = R i for each decoded trace polynomial R i. Its input is exactly the decoder equality supplied for every column by recoverCanonicalTrace, together with the numerical and base-field hypotheses. The argument places no restriction on the composition polynomial.

**Scope.** Successful decoding remains an input. Using projection recovery to obtain it still requires the good draw, a low-degree mixture candidate and sufficient actual agreement. The separate imageGap premise enters if recoveryOutside is used to justify the good draw. Concrete BabyBear embedding, domain and opening correspondence, commitment binding, AIR cancellation, shifted identity and interactive probability accounting remain outside this result.

**Verification.** On 2026-12-18, Lean 4.19.0 passed `lake build` and `bash verify.sh` in formal. The compiled audit checked 79 declarations. Each new theorem uses only propext, Classical.choice and Quot.sound. The Mathlib version is unchanged. The documented cache command and CI now include Mathlib.LinearAlgebra.Lagrange.

## Critic review

**Reviewer:** independent Codex agent in a fresh context · **Date:** 2026-12-18 · **Brief:** challenge the proof, assumptions, decoder connection and prior overlap.

| # | Finding | Response | Status |
|---|---|---|---|
| 1 | Too few matches, nonbase nodes or off-domain inputs could undermine descent. | The numerical hypotheses force D.card − e ≥ k. Nodes explicitly lie in the image. The proof uses values only on D. For k = 0 the standalone degree bound forces the zero polynomial. | Resolved |
| 2 | R6 already gives the interpolation argument. The unique radius is stronger than needed for interpolation. | The contribution is the checked decoder integration. Only the decoder applications use the radius to invoke the existing canonical API. | Resolved |
| 3 | The dependency diagram still marked abstract descent open. | [Updated the diagram](../phase5/proof-dependencies.md) to separate the proved implications from concrete protocol obligations. | Fixed |

## Claims added/changed

See the [claims register](../claims.md).

| ID | Claim | Status | Evidence | Falsified by |
|---|---|---|---|---|
| F4 | Compiled audit covers the new declarations | Proven | [Audit](../../formal/Audit.lean) | Verification failure |
| F13 | Descent from k distinct base nodes with base values | Proven under the interpolation hypotheses | [BaseField](../../formal/Stark/BaseField.lean) | Qualifying polynomial with no base preimage |
| F14 | Successful canonical trace outputs descend under the numerical and base-input conditions | Proven given success | [BaseField](../../formal/Stark/BaseField.lean) | A qualifying decoded coefficient outside the image |

## Explained for Dragan

The trace uses BabyBear values, but the verifier works in a larger field. Could decoding introduce coefficients that only exist in that larger field?

Take a polynomial of degree below three. Three distinct matching BabyBear points give us three pairs of BabyBear coordinates. Interpolating those pairs using only BabyBear arithmetic gives a polynomial of degree below three. We can read its coefficients in the larger field and compare it with the decoder output. Their difference has three roots and degree at most two unless it is zero. The two polynomials must therefore be identical.

A successful decoder supplies enough matching pairs even if some positions were wrong. This argument applies separately to every trace column. It does not check whether consecutive rows follow the VM rules.

## Check questions

1. For a polynomial of degree below k, what is sufficient for descent?
   - A. One base value repeated k times at one point
   - B. Base values at k distinct base points
   - C. Arbitrary extension values at k base points
2. Why are there enough matching points after successful decoding?
   - A. At most e positions disagree and D.card − e ≥ k
   - B. Every committed value is correct
   - C. The extension field has more elements
3. What does the trace result guarantee?
   - A. The composition has base coefficients
   - B. The trace satisfies the AIR
   - C. Each decoded trace polynomial is the image of a base polynomial of degree below k

<details><summary>Answers</summary>

1. B. Interpolation requires distinct nodes and uses base arithmetic for both coordinates.
2. A. Proximity bounds the mismatches and the numerical hypotheses give the required count.
3. C. The theorem concerns trace coefficients. AIR validity and composition coefficients are separate questions.

</details>

**Understanding check:** Dragan answered B, A, C correctly and approved the final implementation commit on 2026-12-18.

## External validation step

Not due: last drafted in [063](063-projection-recovery.md).
