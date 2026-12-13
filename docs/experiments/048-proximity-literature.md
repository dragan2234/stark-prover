# 048 · Which proximity statements match this prover?

## Question and method

Can a common set of coordinates survive a random affine projection? We checked the numbered results in the [primary-source map](../phase5/literature-map.md), comparing quantifiers, parameter conventions and source versions. The map records access gaps. This is a targeted review, not a novelty search.

## Findings

**Published theorem.** BCIKS 1.7 gives simultaneous agreement including the affine offset without a width multiplier. Theorem 1.2 alone only distinguishes how many affine words are close. GKL's revised Corollary 6 gives an alternative with a width multiplier in the error probability.

**Direct derivation.** At length 16,384 and dimension 4,096 the BCIKS unique radius used here permits 6,144 errors. A shared set with 4,096 errors falls inside it. A projection of a tuple without such a set succeeds with probability at most 16,384/p⁴ under uniform independent weights.

**Unresolved at this step.** Mere existence of a shared set does not identify which coordinates a verifier accepts. Check whether uniqueness plus a bound on cancellations outside that set suffices. Treat later folded tables as adaptive. See [049](049-theorem-transfer.md) and [050](050-joint-proximity.md).

## Review procedure

Compare the displayed index range on page 23 of the November 5 GKL text with Corollary 6 on page 21 of November 28. Check the strict probability inequality of BCIKS 1.7 and the acceptance event of GMW Construction 4.4 before importing any numerical guarantee. No timing experiment is relevant.
