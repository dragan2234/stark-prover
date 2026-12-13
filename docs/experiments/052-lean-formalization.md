# 052 · Kernel-checked pilot

## Outcome

All nine requested topics compiled as ten theorems in [Stark.lean](../../formal/Stark.lean). The count and rational fraction of passing tuples have separate declarations. No proof of the final acceptance bound is claimed. [Reproduction instructions](../../formal/README.md) and [illustrated theorem statements](../phase5/lean-learning-guide.md) accompany the project.

The Apple Silicon workspace had no installed Lean or Mathlib cache. An ignored local Lean 4.19.0 release (6caaee842e94), Lake 5.0.0 and Mathlib v4.19.0 (c44e0c8ee63ca166450922a373c7409c5d26b00b) were used. The compiled cache helper failed a macOS loader check. Running its Lean source through the interpreter downloaded 1,226 cached artifacts. The final lake build succeeded. No full Mathlib rebuild or Rust benchmarks were needed.

## Kernel and axiom audit

Each theorem was compiled by Lean and checked by its kernel. The source ends with ten #print axioms commands. Their transitive outputs are recorded here. P means propositional extensionality (propext), C means Classical.choice, and Q means quotient soundness (Quot.sound). These are Lean's standard logical dependencies. Field and finiteness hypotheses are explicit theorem parameters. No custom axiom, sorryAx or admitted step appears.

| Stark theorem | Dependencies | Result |
|---|---|---|
| intersectionBound | P, Q | Checked |
| permutationIntersection | P, C, Q | Checked |
| polynomialIdentity | P, C, Q | Checked |
| rsDistance | P, C, Q | Checked |
| uniqueDecoding | P, C, Q | Checked |
| fiberProjection | P, C, Q | Checked |
| shiftedAgreement | P, C, Q | Checked |
| foldingSum | P, C, Q | Checked |
| passingTuples | P, C, Q | Checked |
| queryFraction | P, C, Q | Checked |

## Phase 5A coverage

| Claim from [050](../phase5/joint-proximity.md) or the [model](../phase5/protocol-model.md) | Kernel coverage |
|---|---|
| Field representation, cosets, dimensions, transcript and AIR correspondence | Informal model only |
| RS distinct roots, agreement, minimum distance and uniqueness | Identity, distance lower bound and uniqueness checked. Attainment by product polynomial remains informal. |
| §1 affine image and BCIKS | Published input and uniform-image proof remain outside Lean |
| §1 actual-coordinate guarantee | Uniqueness component checked. Affine cancellation and quantifiers informal. |
| §2 terminal polynomial, even/odd fold and backward induction | Projection count checked for bounded fibers. Concrete fibers and path reconstruction informal. |
| §3 DEEP mask | Identity lemma available. Mask instantiation informal. |
| §4 decode trace before weights and bound AIR cancellation | Uniqueness checked. Base-field recovery, weight order and probability informal. |
| §4 degree inventory, successor and clearing | Permutation intersection, 2n threshold and polynomial identity checked separately. Their AIR instantiation is informal. |
| §5 probability | Halving sum, tuple count and rational ratio checked. Prefix conditioning, exceptional-event union and final theorem informal. |
| §6 old, joint-only and GKL comparisons | Numerical and paper arguments only |
| §7 elementary alternative | Generic uniqueness and root tools only. Affine-line proof informal. |
| Review boundary | No formal computational or Fiat–Shamir guarantee |

## Outstanding work

Zero missing pilot lemmas. For planning, group the remaining main interactive proof into eight work packages. These are mathematical milestones, not a count of Lean goals in a partially elaborated file.

1. Model the field embedding, cosets, powers, shifts, dimensions and concrete fibers.
2. Prove or formally import affine common agreement, including the distribution on the image.
3. Prove the actual-coordinate lemma with its exceptional draw bound.
4. Define passing paths and prove terminal-to-initial recovery for adaptive folds.
5. Prove the optional quotient recovery with its challenge schedule.
6. Bind the trace decoder before weights and prove the scoped AIR degree and cancellation facts.
7. Compose the AIR identity contradiction with simultaneous agreement.
8. Model the adaptive interaction and combine conditional probabilities into the final inequality.

The alternate line proof, the list-decoding extension, executable refinement and Fiat–Shamir analysis are separate projects. The recommended next step is a small formal development of the actual-coordinate implication from a precisely stated common-agreement premise, keeping that premise visible until independently discharged.
