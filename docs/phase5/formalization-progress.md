# Phase 5D · Formalization register

[Dependency diagram](proof-dependencies.md) · [Lean reproduction](../../formal/README.md) · [Historical review](mathematical-review.md)

## Kernel coverage

| Module | Count | Scope |
|---|---:|---|
| [Basic](../../formal/Stark/Basic.lean) | 10 | Unchanged Phase 5B finite counting, RS distance lower bound, uniqueness and arithmetic |
| [Affine](../../formal/Stark/Affine.lean) | 6 | [053](../experiments/053-affine-cancellation.md) translation, uniform image, exact zero count and union |
| [Agreement](../../formal/Stark/Agreement.lean) | 8 | [054](../experiments/054-actual-coordinate.md) polynomial mixture, common and no-common branches and restricted image transfer |
| [Folding](../../formal/Stark/Folding.lean) | 14 | [055](../experiments/055-fri-folding.md) signs, degrees, fibers, density and one step |
| [Schedule](../../formal/Stark/Schedule.lean) | 8 | [056](backward-induction.md) paths, sizes, thresholds and halving sum |
| [Backward](../../formal/Stark/Backward.lean) | 9 | Backward induction and adaptive fold counts |
| [Deep](../../formal/Stark/Deep.lean) | 8 | [057](deep-formalization.md) quotient identities, degree reduction and claim reconstruction |
| [Recovery](../../formal/Stark/Recovery.lean) | 5 | Protocol 3 and exceptional pairs of mask and fold tapes |
| [Projection](../../formal/Stark/Projection.lean) | 2 | [063 Projection Recovery](../experiments/063-projection-recovery.md) Agreement on S gives proximity and, given recovers, joint witnesses on S |
| [Decoder](../../formal/Stark/Decoder.lean) | 6 | [062 Canonical Trace Decoding](../experiments/062-canonical-trace-decoding.md) Optional word decoding and equality across successful trace recoveries |
| [BaseField](../../formal/Stark/BaseField.lean) | 3 | [064](../experiments/064-base-field-descent.md) Interpolation, decoded word descent and canonical trace family descent |
| [AirScope](../../formal/Stark/AirScope.lean) | 10 | Vanishing products, subgroup grid, scope inverses and nonzero complements |
| [AirIdentity](../../formal/Stark/AirIdentity.lean) | 14 | Shifted overlap, row expressions, strict degree bounds, local checks and four scope budgets |
| [AirCancellation](../../formal/Stark/AirCancellation.lean) | 8 | First-coordinate activity, exact counts and satisfaction given joint recovery |
| [AirRecovery](../../formal/Stark/AirRecovery.lean) | 10 | Fixed exceptions, projection and descent, Fibonacci equations and CPU scope model |
| **Total** | **121** | |

[065](../experiments/065-air-cancellation-shifted-identity.md) uses scopes contained in H, a strict degree budget for each cleared term, injective sites off H and a permutation representing multiplication by ω. At m + 2n ≤ 2·card S, checked current and successor rows determine the polynomial identity. A violating site selected from the committed decoder outputs gives one affine cancellation event of fraction 1/Q for uniform independent pairs. There is no such charge for valid outputs or a missing decoding. In the latter case qualifying recovery is impossible.

`airOfCanonicalRecovery` takes universal joint witnesses and a local check on each accepting start. `airOfProjection` supplies witnesses from a good projection, retains the accepting set and obtains base descent for embedded nodes and words. `airRecoveryOutside` quantifies first over good AIR draws, then over composition words with imageGap, then over good projections and all qualifying witnesses. Its projection budget is m/Q. It does not average over transcripts.

For a field embedding φ from F into E, baseFieldDescent uses k distinct embedded nodes with embedded values to identify a polynomial of degree below k over E as the coefficientwise image of a polynomial over F of degree below k. Under the decoder bounds below, decodedWordDescends derives enough nodes from the error budget. canonicalTraceDescends applies it to all successfully decoded columns when the domain and column values lie in the image of φ. The composition need not be base-valued.

For fixed D, k, e and committed columns, decodeWord returns none exactly when no nearby polynomial exists. With 1 ≤ k ≤ D.card and 2e < D.card − k + 1, any two nearby witnesses coincide. The radius alone gives no existence guarantee. Under the projection hypotheses, recoverCanonicalTrace supplies witnesses on the original S. The separate traceChallengeIndependent theorem equates all such trace families even if the offsets and accepting sets differ. It assumes the same committed words in both continuations.

The deterministic theorems backward, protocolTwo and protocolThree use explicitly defined exclusions of bad draws. They do not assume that the initial word has a polynomial witness. For a zero-round schedule the terminal constraint itself supplies the base case. For arbitrary rounds, each induction step uses recoverStep and the actual-coordinate predicate obtained by excluding the scalar event.

The original four declarations with explicit gap premises are noCommonBound, actualCoordinate, imageToCoefficients and recoveryOutside. The fold and mask results with a gap are scalarCount, foldCount, adaptiveFolds, adaptiveRecovery, maskCount and adaptiveDeep. Experiment 065 adds airRecoveryOutside with imageGap for each later composition tuple. In particular, deterministic recovery alone does not establish that exceptions are rare. The adaptive bounds count uniform tapes for predictable incoming words, with the initial prefix held fixed.

## Hypothesis boundary

For the notation of [050](joint-proximity.md), fix D,u,v and let m=|D|, Q=|F|, N=Q^|ι|. Restrict all mixtures to D. Let L count distinct restricted mixtures and G count those within e errors of the code. The public mathematical input imageGap is

    mL < GQ  →  ∃ jointly agreeing witnesses with ≤e missed sites.

The coefficient form BCIKS uses mN < Q·|closeDraws| instead. imageToCoefficients proves that imageGap suffices. This counts distinct functions on D even for dependent directions. commonBound uses no such premise. recoveryOutside takes imageGap and unique decoding parameters, and supplies one exceptional set E with Q|E|≤mN. Every draw outside E works for every close candidate, with agreement on all its matching positions. No fraction is computed in a finite field. All count comparisons are in the natural numbers.

The [published theorem](literature-map.md) is not kernel checked here. The user of recoveryOutside must supply the implication at the actual domain, tuple and radius. For e=floor(dM), k≤M and 2d≤1−k/M, the integer inequality 2e<M−k+1 follows. The elementary line proof remains a possible replacement at a smaller radius.

## Audit

Lean 4.19.0 with Mathlib v4.19.0. Run `bash verify.sh` in formal/. The source check compares declaration names with both the per-module #print axioms commands and the required names in [Audit.lean](../../formal/Audit.lean). The compiled audit requires theorem declarations and checks transitive dependencies independently. The audit checks all 121 declarations against propext, Quot.sound and Classical.choice. [Boundary examples](../../formal/AirChecks.lean) run in the same gate. No new dependencies were introduced. BCIKS is an argument of a proposition, so its presence must be read from theorem types rather than the logical axiom list.

## Remaining obligations

1. Model the actual base-field embedding, coset schedule, indices, degree budgets and verifier openings. Show that passing executable checks imply the abstract path equations under appropriate binding assumptions.
2. Prove or import the published common-agreement premise in Lean, or retain it explicitly in the conditional statement. The elementary alternative has its own open proof obligations.
3. Instantiate airRecoveryOutside with the committed tuple, actual openings and concrete shift. Relate ordered Rust residuals and weight indices to the Lean rules, including the supplied CPU all-row expressions. Trace descent alone does not transport arbitrary extension-field rules to base-field execution semantics.
4. Compose conditional counts across the whole interactive strategy. The fold tapes and optional mask are covered for a fixed prefix. The per-prefix AIR and projection counts still need composition with the off-domain point, response, mask, folds and final queries across histories.

These are work packages, not unsolved kernel goals. The Rust refinement, computational commitments and Fiat–Shamir transformation are separate from the ideal interaction. No complete soundness theorem or concrete security level is claimed. No numerical correction was needed.
