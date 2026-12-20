# 065 · AIR cancellation and shifted identity

**Status:** done (check questions passed 2026-12-20) · **Started:** 2026-12-20 · **Branch:** research/065-air-cancellation-shifted-identity · **Agent:** Codex

Follow the [research protocol](../../RESEARCH_PROTOCOL.md). The reviewed base and fetched main both resolve to `bb7e60ac24ded37704975f040403c818b94df6d1` from PR #14.

## Question

Can one fix an AIR exception set of relative size at most 1/|E| from the committed trace alone, before the AIR weights, so that every later qualifying recovery satisfies all scoped constraints? A positive answer connects [joint proximity §4](../phase5/joint-proximity.md) to the canonical decoder. A negative answer would require revisiting that order of choices.

## Prior art

Searched on 2026-12-20 for “STARK AIR constraint polynomial random linear combination”, “DEEP ALI soundness”, “quotienting”, “shiftedAirIdentity”, “canonicalTrace”, and “AIR cancellation” in IACR ePrint, arXiv, ITCS proceedings, the local ArkLib deda469, Plonky3-lean 9ca9e91 and simple-rbr-fri 5d99bc7 snapshots, Plonky3 and this repository.

| Source | Existing result | Local question |
|---|---|---|
| [ethSTARK](https://eprint.iacr.org/2021/582), [DEEP-FRI preprint](https://arxiv.org/abs/1903.12243), [ITCS 2020](https://doi.org/10.4230/LIPIcs.ITCS.2020.5) | Weighted constraint composition and algebraic linking | Explicit finite cancellation count for independent weight pairs with our shifted overlap threshold |
| [ArkLib batching](https://verified-zkevm.github.io/ArkLib/docs/ArkLib/ProofSystem/BatchedFri/Security.html), [quotienting](https://verified-zkevm.github.io/ArkLib/docs/ArkLib/ProofSystem/Stir/Quotienting.html), [simple-rbr-fri](https://github.com/zksecurity/simple-rbr-fri) | Joint agreement, finite-set polynomial division and FRI recovery | Apply our decoder before AIR randomness and derive the scope implication |
| [Plonky3 verifier](https://github.com/Plonky3/Plonky3/blob/main/uni-stark/src/verifier.rs), [overlap review](../phase5/theorem-overlap.md) | Next-row openings and quotient checks, including work on formal verification | Use a dense set of actual sites, with no independent successor sample |
| [Local derivation](../phase5/mathematical-review.md), [decoder](../../formal/Stark/Decoder.lean) | Paper argument and checked canonical trace choice | Check their composition in Lean 4.19.0 |

**Verdict.** The algebra is known. No equivalent of the combined local Lean implication was found in the material searched. This experiment makes no priority claim.

## Stop criteria

- Stop for an equivalent checked implication, a counterexample satisfying the premises or a substantial mathematical obstruction.
- Stop if the count needs the later composition, draw, candidate or accepting set to choose the failing site, if the strict degree bound needs validity, or if checking needs a new logical assumption or a weakened interface.
- Leave concrete refinement open if it needs a separate semantics development. Retain the abstract theorem as the priority.

## Plan

Budget up to 90 minutes of focused proof work. First use shiftedAgreement and polynomialIdentity. Next prove finite scope factorization and nonvanishing, shifted evaluation and unconditional degree arithmetic, then the cleared numerator bound. Express a fixed site's evaluation in affine coordinates and apply affineZeroCount. Use a single failing site if one exists and an empty exception set otherwise. Instantiate with canonical decoding, universal later recovery, projection and descent, retaining imageGap as a separate premise. Validate the built-in scope budgets against Rust source where justified.

Build each changed module incrementally using the pinned toolchain. Check boundary cases, extend the compiled audit and run `bash verify.sh` in formal. Run Rust regression tests for any changed implementation correspondence. Record limitations and seek a fresh critic before finalizing.

## Results

### Fixed inputs and order of choices

Let H be a finite trace grid of n ≥ 1 distinct field elements and x an injective map from m positions to the extension field E. Write D for its image. Assume that D misses H, 2n ≤ m, and that the public permutation σ satisfies x(σ i) = ω x(i). Set e = ⌊(m − 2n)/2⌋. These choices imply 2e < m − n + 1. Write Q for the size of E. Require every rule to satisfy `fits`, meaning Uᵢ ⊆ H and the strict degree budget below. For the combined descent statement, fix a field map φ from F to E and require all evaluation sites and committed column values on D to lie in its image. The identity map suffices when only extension-field conclusions are needed.

1. Fix the committed column words v, the public grid and rules. [committedAirBad](../../formal/Stark/AirRecovery.lean) uses only these inputs and the decoder budget. If any column fails to decode, the set is empty. A large enough joint recovery would supply that missing decoding, a contradiction. Otherwise use the uniquely decoded family T.
2. If any scoped relation fails for T, choose **one** such site h before drawing the pairs (aᵢ,bᵢ). No composition, projection, passing set or recovered witness enters that choice. For a valid trace the exceptional set is empty.
3. For **every** draw outside this fixed set and **every** later composition word u, assume `imageGap D n e u v` to bound a separate projection exception set. This second set can depend on u. For every projection outside it, every later S and every polynomial W of degree below n matching the mixed word on S, require m + 2n ≤ 2|S| and the stated local AIR checks.
4. [airRecoveryOutside](../../formal/Stark/AirRecovery.lean) gives joint witnesses on S and the polynomial mixture equality. The recovered trace equals the fixed decoder output and satisfies the scoped relations. For embedded nodes and base-valued trace words, the trace polynomials have preimages of degree below n under the coefficient map. No analogous claim is made for the composition. No existence of a successful continuation is assumed in the count.

### Algebra

[AirScope](../../formal/Stark/AirScope.lean) defines Zᵤ as the product of X − h over the distinct sites of U. For U ⊆ H, Z_H = Zᵤ Z_{H∖U}, and the complementary factor is nonzero on U. For n distinct nth roots, Z_H = Xⁿ − 1. Clearing a divisor uses an explicit off-grid premise.

[AirIdentity](../../formal/Stark/AirIdentity.lean) interprets row expressions at both T(X) and T(ωX). Addition and subtraction take the larger syntactic degree, multiplication adds degrees, and a column contributes one. Each rule specifies a scope Uᵢ, a weight polynomial sᵢ and a row expression of order dᵢ. Trace columns and P have degree below n. Each scope Uᵢ must be a subset of H. The checked budget is

    degₙ(sᵢ) + dᵢ(n − 1) + |H ∖ Uᵢ| < 2n,
    N = Σᵢ (aᵢ + bᵢ sᵢ) Rᵢ(T(X), T(ωX)) Z_{H∖Uᵢ}.

Here degₙ denotes Lean’s `natDegree`, zero for the zero polynomial. The numerator degree proof works on invalid traces. The recovered composition P also gives deg(P Z_H) < 2n. At every i in S whose successor is in S, joint agreement and the actual rational check `airCheck` imply equality after clearing. By shiftedAgreement there are at least 2n such positions, hence 2n distinct field points. [shiftedAirIdentity](../../formal/Stark/AirIdentity.lean) applies polynomialIdentity to give P Z_H = N. It requires no extra random successor and no second sign test.

[AirCancellation](../../formal/Stark/AirCancellation.lean) writes N(h) as a linear form in **both** coordinates per relation. Its coefficient for a failed rule's first coordinate is Rᵢ(h) Z_{H∖Uᵢ}(h) ≠ 0. The second weight may vanish. By affineZeroCount the number of cancelling draws times Q is exactly the size of the full draw space. Uniform independent coordinates therefore give a 1/Q exception for that selected failure. The count is for this specific cancellation event. Other checks can still reject these draws. Outside it, P Z_H = N would force N(h) = 0, which excludes an invalid trace. [airOfCanonicalRecovery](../../formal/Stark/AirRecovery.lean) proves this implication for all qualifying joint witnesses without imageGap. The latter is needed only for the separate m/Q projection count in the combined theorem.

### Scope and implementation boundaries

| Scope | Active set | sᵢ | Order at most | Cleared degree at most |
|---|---|---|---:|---:|
| First, last or deadline | One designated site | X | 1 | 2n − 1 |
| LinearStep | H without last | Xⁿ⁻¹ | 1 | 2n − 1 |
| Step | H without last | 0 | 2 | 2n − 1 |
| All | H | X | 2 | 2n − 1 |

The [built-in models](../../formal/Stark/AirRecovery.lean) cover all six [Fibonacci expressions](../../crates/core/src/fibonacci.rs) and characterize their two shifted recurrences and four endpoints. Interpreting ωh as the following row requires the concrete ordering of H. The [non-memory CPU](../../crates/vm/src/polynomial.rs) model groups p + 75 relations by scope for a p-instruction program. It represents 11 initial, nine final including the clock, one deadline and 11 [transition expressions](../../crates/vm/src/air.rs). Its p + 43 all-row expressions are inputs with an explicit order bound of two. Deadline and last may coincide. Grouping preserves separate indices but does not identify transcript draw order.

The comparison with the [quartic weights](../../crates/core/src/quartic.rs) is by source inspection. Concrete column layout, all-row emission, field embedding, grid, openings, commitment binding, projection instantiation and probability composition across histories remain open. No memory-mode or DEEP-ALI correspondence, interactive security theorem, Fiat–Shamir reduction or certified security level follows.

### Boundary example

For a hand check take E = F = 𝔽₁₁ with the identity map, H = {1, −1}, ω = last = −1 and D = {±2, ±3, ±4, ±5}. Use the inclusion of these eight positions and their negation permutation. Take S = D ∖ {2, 3}. Then m + 2n = 12 = 2·card S, e = 2 and the overlap is exactly {±4, ±5}. The zero Fibonacci trace with zero endpoints, zero composition and W = 0 meets every local equation and mixture check. The zero polynomials also witness joint agreement on all of D, so the consequent of imageGap holds. The projection bound 8/11 leaves good draws. This example realizes the threshold with a multiplicative shift. The independent Lean example uses an abstract transposition to test the overlap argument.

### Verification

On 2026-12-20 the pinned Lean 4.19.0 and Mathlib v4.19.0 project passed incremental builds and `cd formal && bash verify.sh`. The [compiled audit](../../formal/Audit.lean) checked all 121 declarations against the existing three permitted logical dependencies. [AirChecks](../../formal/AirChecks.lean) covers tight shifted overlap, a vanishing second weight with exact count, an unrestricted second coordinate, an empty scope and a missing column. The old theorem sources and lockfile are unchanged.

The [targeted Rust log](../results/065-rust.txt) records the selected tests. The command `cargo test --offline --locked --test phase4 --test vm -- fibonacci_versions vm_versions cpu_residuals_and_boundaries` passed all three selected regressions. Rust is unchanged. These executions check examples only.

## Critic review

**Reviewer** · independent Codex agent in a fresh context, 2026-12-20. The reviewer read the repository and experiment draft, challenged quantifier order, nonvacuity, scope algebra, Rust mapping and prior overlap, and did not rerun verification.

| # | Finding | Response | Status |
|---|---|---|---|
| 1 | A degree budget alone would permit a failure outside H. The draft needed the subset hypothesis and embedded-input premises up front. | Spelled out both. Lean already uses the subset to infer that Z_H vanishes at the failure. | Fixed |
| 2 | A transposition tests overlap but does not exhibit a concrete multiplicative shift. | Added the 𝔽₁₁ hand check and distinguished grid ordering from the shifted recurrence equations. | Fixed |
| 3 | The prior paper argument is already in R6. The CPU check cannot establish emission order or execution correctness. | The contribution is the local Lean integration. The all-row premise and missing Rust refinement are explicit. | Resolved |

## Claims added/changed

See the [claims register](../claims.md).

| ID | Claim | Status | Evidence | Falsified by |
|---|---|---|---|---|
| F4 | Compiled audit and boundary checks | Proven | [Gate](../../formal/verify.sh) | Failure to verify |
| F15 | Strict degrees, clearing and shifted identity | Proven under stated algebraic inputs | [Identity](../../formal/Stark/AirIdentity.lean) | A qualifying term of degree at least 2n |
| F16 | Fixed-trace AIR exception count and deterministic recovery | Proven in the finite model | [Cancellation](../../formal/Stark/AirCancellation.lean) | An uncovered qualifying invalid recovery |
| F17 | Projection and descent integration | Conditional on imageGap and stated inputs | [Recovery](../../formal/Stark/AirRecovery.lean) | A qualifying draw outside the bounds without the conclusion |
| F18 | Fibonacci equations and grouped CPU budgets | Proven for modeled rules with CPU order premise | [Models](../../formal/Stark/AirRecovery.lean) | A mismatch of modeled scopes and conclusions |
| F19 | Non-memory comparison and selected tests | Measured | [Log](../results/065-rust.txt) | A disagreement in the inspected path |
| L4 | Protocol and implementation correspondence remain open | Limitation | [Register](../phase5/formalization-progress.md) | Checked protocol refinement |
| L6 | Fresh-context AI critics are internal review; no novelty claim | Limitation | [Critic review](#critic-review) | An external audit or review |

## Explained for Dragan

An AIR rule is an equation that should hold on certain trace rows. A transition uses the current row and the next. An endpoint rule might apply on just one row.

Imagine a fixed trace with a failed equation at h. After clearing denominators its residual still has a nonzero coefficient at h. Fix every random weight except the first weight for this equation. Exactly one value of that remaining weight makes the sum zero. That explains 1/Q. Choosing h after seeing the weights would let the choice change with the draw and would lose this argument.

The verifier checks different points, away from the trace grid. On enough starts we also recover the next row. At 2n distinct such points both sides of the cleared equation agree. Their difference has degree below 2n and must vanish everywhere. Back at h the composition side vanishes because it contains Z_H. The failed rule would force cancellation there. Outside the exceptional set that is impossible.

This argument begins with fixed trace words and requires enough successful checks. Showing how actual commitments fix these words and how often the full verifier reaches those conditions still requires separate work.

## Check questions

1. Why select a failed site before the weights?
   - A. One fixed set must cover every later successful recovery.
   - B. The composition can then be chosen before the trace.
   - C. The residuals become constants.
2. Why do exactly 2n distinct overlapping points suffice?
   - A. Consecutive rows are independent samples.
   - B. A nonzero difference of degree below 2n cannot have 2n roots.
   - C. Every check tests two independent signs.
3. What follows under the recovery hypotheses and exclusions?
   - A. Complete Rust STARK and Fiat–Shamir security.
   - B. A universal proof of imageGap.
   - C. Scoped satisfaction of the decoded trace. Counting the projection exceptions still uses imageGap.

<details><summary>Answers</summary>

1. A. The fixed decoder supplies a failure without using a later response.
2. B. Distinct roots force the polynomial identity.
3. C. The projection hypothesis remains an argument of the theorem.

</details>

**Understanding check.** Dragan answered A, B, C correctly on 2026-12-20.

## External validation step

Not due. Last drafted in [063](063-projection-recovery.md).
