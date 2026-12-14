# Phase 5C · Formalization register

[Dependency diagram](proof-dependencies.md) · [Lean reproduction](../../formal/README.md) · [Historical review](mathematical-review.md)

## Kernel coverage

| Module | Count | Scope |
|---|---:|---|
| [Basic](../../formal/Stark/Basic.lean) | 10 | Unchanged Phase 5B finite counting, RS distance lower bound, uniqueness and arithmetic |
| [Affine](../../formal/Stark/Affine.lean) | 6 | [053](../experiments/053-affine-cancellation.md) translation, uniform image, exact zero count and union |
| [Agreement](../../formal/Stark/Agreement.lean) | 8 | [054](../experiments/054-actual-coordinate.md) polynomial mixture, common and no-common branches and restricted image transfer |
| [Folding](../../formal/Stark/Folding.lean) | 14 | [055](../experiments/055-fri-folding.md) signs, degrees, fibers, density and one step |
| **Total** | **38** | **28 added after 052** |

These are theorems with their stated parameters and hypotheses. Of 38, 33 use ordinary algebraic, finite counting and local witness hypotheses. Four take an explicit external agreement premise (noCommonBound, actualCoordinate, imageToCoefficients and recoveryOutside). One more, recoverStep, assumes the local recovery predicate for a particular scalar. Its conclusion is a parent polynomial, whereas the input predicate concerns decompositions of child polynomials. The local step neither assumes its own conclusion nor supplies a challenge distribution.

## Hypothesis boundary

For the notation of [050](joint-proximity.md), fix D,u,v and let m=|D|, Q=|F|, N=Q^|ι|. Restrict all mixtures to D. Let L count distinct restricted mixtures and G count those within e errors of the code. The public mathematical input imageGap is

    mL < GQ  →  ∃ jointly agreeing witnesses with ≤e missed sites.

The coefficient form BCIKS uses mN < Q·|closeDraws| instead. imageToCoefficients proves that imageGap suffices. This counts distinct functions on D even for dependent directions. commonBound uses no such premise. recoveryOutside takes imageGap and unique decoding parameters, and supplies one exceptional set E with Q|E|≤mN. Every draw outside E works for every close candidate, with agreement on all its matching positions. No fraction is computed in a finite field. All count comparisons are in the natural numbers.

The [published theorem](literature-map.md) is not kernel checked here. The user of recoveryOutside must supply the implication at the actual domain, tuple and radius. For e=floor(dM), k≤M and 2d≤1−k/M, the integer inequality 2e<M−k+1 follows. The elementary line proof remains a possible replacement at a smaller radius.

## Audit

Lean 4.19.0 with Mathlib v4.19.0. Run `bash verify.sh` in formal/. The source check compares declaration names with both the per-module #print axioms commands and the required names in [Audit.lean](../../formal/Audit.lean). The compiled audit requires theorem declarations and checks transitive dependencies independently. All 38 reports list propext and Quot.sound. All except intersectionBound, affineLaw, constantNonzero and mixtureLaw also list Classical.choice. No custom axioms, sorryAx, unverified declarations or new dependencies. BCIKS is an argument of a proposition, so its presence must be read from theorem types rather than the logical axiom list.

## Remaining obligations

1. Instantiate the abstract field and sign-closed domains for the protocol's actual squaring schedule, generators, indexing and degree budgets.
2. Prove or import imageGap in Lean, or formally prove the restricted elementary alternative.
3. Relate uniform scalar challenges to Unit-indexed vectors, propagate integer budgets down the projected sets and compose recoverStep from the terminal word through every adaptive round.
4. Recover the optional masked quotient and original word, with the claim fixed before the mask.
5. Connect unique trace decoding to base-field interpolation, faithful AIR semantics, the degree inventory, random cancellation and the shifted identity.
6. Formalize the interactive histories, conditional probabilities and union bound that combine these steps with tuple counting.

These six groups track open work, not compiler goals. The model-to-Rust correspondence, commitment binding and Fiat–Shamir analysis are additional obligations. No complete soundness theorem, concrete security level or external review is implied. No previous numerical bound changed.
