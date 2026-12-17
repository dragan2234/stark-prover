# 062 · Canonical Trace Decoding

**Status:** done (check questions passed 2026-12-18) · **Started:** 2026-12-18 · **Branch:** research/062-deep-ali · **Agent:** Codex

This follows [Projection Recovery](063-projection-recovery.md), renumbered after the original 061 collision. The unnumbered [DEEP-ALI prototype](prototype-deep-ali.md) retains its original branch and content. See the [research protocol](../../RESEARCH_PROTOCOL.md).

## Question

For fixed committed columns, domain and decoding parameters, must all successful projection recoveries return the same trace polynomials even if later challenges and accepting sites vary? Provided the oracle has fixed the columns, a positive result fixes the optional decoder outputs before AIR weights. A negative result would block that order of reasoning.

## Prior art

Searched on 2026-12-18 for “Reed Solomon unique decoding Berlekamp Welch”, “STARK proximity”, “trace verifier commitments challenges”, “canonical”, “decoder_eq_some” and “uniqueDecoding” across IACR ePrint, arXiv, proceedings, ArkLib, Plonky3, simple-rbr-fri and the local theory.

| Source | What it already shows | How our question differs |
|---|---|---|
| [BCIKS](https://www.math.toronto.edu/swastik/GS-FRI.pdf), [local review R6](../phase5/mathematical-review.md) | Correlated agreement and the paper argument identifying decoded columns | Connect actual recovered witnesses to a decoder fixed before later choices in Lean. |
| [ArkLib Berlekamp–Welch](https://github.com/Verified-zkEVM/ArkLib/blob/deda469/ArkLib/Data/CodingTheory/BerlekampWelch/BerlekampWelch.lean#L98) | An algorithmic decoder returns the nearby polynomial under the unique radius | We need a specification for the local near predicate and simultaneous trace recovery across different projections. |
| [Plonky3](https://github.com/Plonky3/Plonky3/blob/main/fri/src/two_adic_pcs.rs) and [simple-rbr-fri survey](../phase5/theorem-overlap.md) | PCS operations and FRI agreement propagation | We compare individual trace polynomials after recovering a mixture. |

**Verdict:** Standard uniqueness and decoding results exist. No equivalent found for the combined local statement preserving projection equality, S and invariance of all recovered columns. This is an integration exercise.

## Stop criteria

- Stop if an existing theorem already supplies the combined statement or a counterexample satisfies all its hypotheses.
- Stop if proving it requires assuming every word decodes, fixing later challenges or sites in advance, losing the projection guarantees, changing Lean or adding logical assumptions.

## Plan

Allow 30 minutes. Define an optional specification decoder depending only on the word and public parameters. Characterize absence separately from unique recovery. Use uniqueDecoding, nearOfAgreementOn and recoverProjectionOn to identify arbitrary recovered columns and compare two recoveries. Preserve the original polynomial identity and joint agreement. Run lake build and bash verify.sh in formal on Lean 4.19.0. Record results and obtain independent criticism. Defer base-field descent and AIR arguments.

## Results

[Decoder.lean](../../formal/Stark/Decoder.lean) defines `decodeWord D k e u` using classical choice. The output is an optional polynomial. Its only inputs are the field word u, finite evaluation domain D, strict degree bound k and error budget e. This specifies a mathematical function without implementing an efficient decoder.

### Existence and uniqueness

[Stark.near](../../formal/Stark/Agreement.lean) requires degree below k and at most e mismatches on D. All results use a field with decidable equality. The trace family has a finite index type.

| Lean theorem | Guarantee and dependencies |
|---|---|
| `decodeWord_none_iff` | The output is none exactly when no nearby polynomial exists. Follows by splitting on existence, without a radius condition. |
| `nearUnique` | For 1 ≤ k ≤ D.card and 2e < D.card − k + 1, two nearby polynomials are equal by [uniqueDecoding](../../formal/Stark/Basic.lean). This proves at most one. |
| `decodeWord_some_iff` | Under the same numerical conditions, the output is some P exactly when P is nearby. Uses nearUnique to identify the chosen witness with P. |

Outside the unique radius, the function still selects a witness when one exists. No claim of uniqueness is made there.

### From projection to a fixed trace

Assume the numerical conditions above, S ⊆ D and D.card − S.card ≤ e. The trace is a fixed family v of committed words.

| Lean theorem | Guarantee and dependencies |
|---|---|
| `recoveredTraceIsCanonical` | Given any joint witnesses P, R on S with each Rᵢ of degree below k, [nearOfAgreementOn](../../formal/Stark/Projection.lean) gives proximity for each column. Then decodeWord_some_iff gives decodeWord D k e (v i) = some (R i) for every i. |
| `recoverCanonicalTrace` | Given recovers for the projection draw and W of degree below k matching the mixture on S, [recoverProjectionOn](../../formal/Stark/Projection.lean) supplies existence. The theorem retains both degree bounds, polynomial mixture equality and joint agreement on S, and identifies each trace witness with the decoder output. |
| `traceChallengeIndependent` | Apply recoveredTraceIsCanonical twice and use injectivity of some and function extensionality. Two families meeting the degree and joint agreement conditions for the same D, k, e, v are equal. Each may have its own offset word, offset polynomial and accepting set satisfying its own budget. |

**Scope.** The last statement quantifies over arbitrary resulting witnesses, so there is no need to fix later AIR weights, projection coefficients, masks or folds. It proves deterministic invariance across successful recoveries. It says nothing about the probability of success or equality of the compositions. A missing decoder output for even one column rules out such a recovery under these conditions.

**Remaining assumptions.** The oracle model must fix v before later challenges. Binding to the executable commitments remains external. To supply recovers via recoveryOutside requires a finite field, the numerical bounds, imageGap for the tuple and a draw outside the exceptional set. The caller must connect the actual FRI input to the projected word, establish its agreement and budget, and handle fold and optional mask exceptions. Base-field descent, AIR cancellation, the shifted identity and interactive probability composition remain open.

**Verification.** On 2026-12-18, `lake build` and `bash verify.sh` passed in formal on Lean 4.19.0. The compiled audit checked 76 declarations. Each new theorem uses only propext, Classical.choice and Quot.sound. No changes to dependencies or previously proved statements.

## Critic review

**Reviewer:** independent Codex agent in a fresh context · **Date:** 2026-12-18 · **Brief:** challenge correctness, prior overlap and the scope of independence.

| # | Finding | Response | Status |
|---|---|---|---|
| 1 | R6 already describes the mathematics. This is a direct corollary of local results. | Prior art and results limit the contribution to the Lean integration. The reviewer could not separately retrieve ArkLib. The builder inspected the local deda469 checkout, including decoder_eq_some. | Resolved |
| 2 | recovers can hold vacuously if no nearby mixture exists. | The theorem explicitly requires W of degree below k with agreement on S and the error budget. These supply the needed proximity. | Resolved |
| 3 | The theorem cannot establish transcript timing or probabilistic independence. | Tightened the question to specify optional outputs for already fixed columns. The scope section distinguishes deterministic equality from success probability. | Fixed |
| 4 | Register and teaching sections were pending at review time. | Added F11 and F12, updated F4 and supplied the explanation and check below. User confirmation remains a separate final gate. | Fixed |

## Claims added/changed

See the [claims register](../claims.md).

| ID | Claim | Status | Evidence | Falsified by |
|---|---|---|---|---|
| F4 | The compiled audit includes the decoder theorems | Proven | [Audit](../../formal/Audit.lean) | Verification failure |
| F11 | Failure characterizes absence, and successful decoding characterizes proximity within the unique radius | Proven with the stated bounds for success | [Decoder](../../formal/Stark/Decoder.lean) | A word violating the stated equivalences |
| F12 | All qualifying recoveries identify the same trace | Proven for joint witnesses, conditional on F10 to obtain them from a projection | [Decoder](../../formal/Stark/Decoder.lean) | Different trace outputs for the same fixed inputs under the hypotheses |

## Explained for Dragan

Imagine a column containing 16 values. We want a polynomial of degree below 4 that misses at most 4 values. Two candidates would each match at least 12 positions. They would agree with one another at 8 or more positions, enough to force equality. There might still be no candidate at all.

The decoder records that distinction. It returns none if no polynomial fits. A successful projection recovery provides a candidate for every column, so we know each decoder has an answer. Even if a second verifier chooses different coefficients and checks a different set of sites, any successful recovery must give the same trace polynomials.

That lets a later proof refer to the trace before the verifier draws AIR weights. The composition can still depend on those weights. We have yet to prove that the decoded coefficients lie in the base field or that the trace obeys the AIR.

## Check questions

1. What does the unique-decoding radius guarantee by itself?
   - A. Exactly one nearby polynomial for every word
   - B. At most one nearby polynomial
   - C. No errors in a committed word
2. What establishes existence for every column in recoverCanonicalTrace?
   - A. The radius alone
   - B. Sampling fresh coefficients
   - C. Joint witnesses supplied by successful projection recovery
3. With fixed columns and decoding parameters, what must coincide across successful recoveries?
   - A. The trace polynomials
   - B. The accepting sets
   - C. The composition polynomials

<details><summary>Answers</summary>

1. B. The radius rules out two distinct nearby candidates.
2. C. Joint agreement on enough sites supplies each nearby candidate.
3. A. The two accepting sets and composition words may differ.

</details>

**Understanding check:** Dragan answered B, C, A correctly and approved the final commit on 2026-12-18.

## External validation step

Not due: last drafted in [Projection Recovery](063-projection-recovery.md), the immediately preceding experiment.
