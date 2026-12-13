# What the quartic protocol actually checks

## First principles

A polynomial of degree at most two over F₁₇ can agree with a distinct
quadratic on at most two points. A random **field** point catches a
difference with probability at least 15/17. A random point in an
eight-element evaluation set only gives 6/8. If a prover supplies arbitrary
tables instead of polynomials, the same reasoning needs a low-degree test.
Increasing the challenge field does not enlarge the evaluation set.

## Model and exact algebra

Consider one interactive execution with uniformly independent verifier
coins, fixed committed tables, binding authentication and the supplied
Fibonacci or VM statement. Assume the documented AIR faithfully describes
the intended machine. Write p=2013265921, Q=p⁴, m=bn, r the number of
folds, q the number of queries. log₂ Q = 123.627562. The base has 30.907
bits. A nonzero affine expression in independent quartic weights is zero
with probability at most 1/Q by conditioning on all but one active scalar.
For a fixed nonzero polynomial of degree D, uniform sampling from S
has root probability at most min(1,D/|S|) by the factor theorem.

1. **Composition.** Suppose all trace columns are exact degree below n.
   Their coefficients are base-field by interpolation. If a required
   relation fails at h in the trace subgroup, clear the combined quotient
   denominator by Z=Xⁿ−1. The resulting polynomial N is a weighted sum
   of each numerator times Z divided by its scope divisor. At h the
   failing relation has a nonzero coefficient of its independent constant
   weight, since Z has simple roots. Thus Pr[N(h)=0] ≤ 1/Q. This point
   is fixed before the weights. The degrees are at most 2n−1 for the
   shifted linear Fibonacci transition, shifted row, boundary and
   unshifted quadratic transition terms. If C has degree below n, then
   CZ−N also has degree ≤2n−1. Full agreement on m≥2n points implies
   identity and hence N(h)=0. For fixed exact polynomials with N(h)≠0,
   the probability of q sampled agreements is ≤((2n−1)/m)^q.
2. **Projection.** Fix the trace and C tables before the column weights.
   In the quotient vector space of all length-m words modulo RS(m,n),
   a nonzero column class admits at most one weight making the sum zero
   given all other weights. If only C is outside the code the sum cannot
   enter it. Thus exact membership can hide a bad word with probability
   ≤1/Q. This does not prove simultaneous proximity.
3. **FRI.** RS(m,n) has rate 1/b and minimum relative distance
   (m−n+1)/m by the root bound and a product with n−1 chosen roots.
   For an arbitrary table, split its unique degree-below-m interpolant
   into even and odd parts. If it is outside RS(m,n), one coefficient
   pair above the next budget is nonzero. At most one β cancels that
   pair. Conditioned on the preceding commitments, exact folding can
   erase this violation with probability ≤1/Q. Union bound over r folds.
   The verifier enforces the exact terminal dimension by construction.
4. **Conservative combined bound.** If every starting index would pass,
   every fold equals the next table everywhere, since reduction modulo
   each half-size is surjective. The preceding three arguments then
   bound false full consistency by (r+2)/Q, even with adaptive layer
   commitments. Otherwise at least one index fails. Conditional on this
   completed conversation, q independent samples with replacement miss
   all failing indices with probability (1−δ)^q where δ is their fraction.
   A valid but very weak single-session interactive bound is therefore
   min(1,(r+2)/Q+(1−1/m)^q). Repeated indices do not add independent
   information once observed. Deduplication after sampling preserves the
   same acceptance event.

For n=4096, b=4, r=10, q=32 the first term is about 2^−120.04
but the second is about 0.99805. This exact-consistency argument
intentionally sacrifices proximity information. It cannot certify even
80 bits. It is not an estimate of the actual failure probability.

## Literature and transfer limits

[Ben-Sasson et al., ICALP 2018, Theorem 2 and Remark 5](https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ICALP.2018.14)
give an interactive proximity result for FRI including smooth multiplicative
domains. Its rejection bound depends on distance, rate and field size.
[Ben-Sasson et al., ITCS 2020, sections 5–6](https://arxiv.org/pdf/1903.12243)
analyze proximity improvements using out-of-domain values and list decoding.
Neither result by itself bounds this implementation's complete acceptance
probability. A tighter transfer requires a joint proximity analysis for
the randomly batched columns and C, consistency at shifted rows, the
truncated terminal check, and a Fiat–Shamir reduction accounting for all
adaptive oracle calls. We do not substitute an exact-code argument for
those missing distance estimates.

Merkle binding assumes collision resistance of indexed BLAKE3 leaves,
internal hashes and the VM row prehash with fixed encodings. In an ideal
256-bit hash model the birthday union term for H distinct inputs is
H(H−1)/2²⁵⁷. This is a model calculation, not a concrete BLAKE3 guarantee.
Fiat–Shamir uses deterministic tagged hash updates. The
[CFRG Fiat–Shamir draft](https://datatracker.ietf.org/doc/html/draft-irtf-cfrg-fiat-shamir)
motivates explicit codecs and domain separation. Our construction is custom.
Grinding, many sessions, hash assumptions and adaptive transcript choices
preclude directly assigning the interactive bound to the executable proof.

## Parameter screen

Run `python3 scripts/phase4/parameters.py` for the [grid](../results/phase4/044.csv).
Degrees 2 and 6 are hypothetical. The common proxy b^−q corresponds to
assuming passing fraction 1/b. No such assumption has been established.
Under that proxy alone, the number of queries is as follows.

| Target bits | b=2 | b=4 | b=8 | b=16 |
|---:|---:|---:|---:|---:|
|80|80|40|27|20|
|96|96|48|32|24|
|100|100|50|34|25|
|128|128|64|43|32|

At default b=4, q=32 even this proxy gives 64 bits. None of the four
targets is established. A single quartic draw cannot supply 128 uniform
bits. Larger fields or independently repeated complete interactive checks
can reduce algebraic errors, subject to a new analysis of dependencies,
query and hash terms. Merely adding samples cannot repair a loose
projection or transcript bound.

## Can you explain this yourself?

1. Why does full agreement imply a polynomial identity?
2. Why is q log₂ b only a proxy?
3. Does a 256-bit Merkle digest imply 128-bit protocol security?

### Answers

1. The difference degree is strictly below the number of distinct roots.
2. The passing fraction of a false proof is unknown.
3. No. It concerns one component and depends on a hash model.

## Protocol 3 amendment

The [one-quotient design](deep-fri.md) adds a claim and a fresh random
linear mask before FRI. For fixed prior words, z and claim, at most one
mask can map an invalid exact instance into the code by the two-mask
subtraction argument. Add 1/Q to the interactive full-consistency term.
The failure-fraction limitation remains. No DEEP proximity theorem is
imported and there is no demonstrated bit gain.

## A conservative distance argument for the measured schedules

This is a separate elementary derivation for the interactive model above,
included to expose the losses in moving from proximity to a statement.
It is deliberately weaker than the proximity results one might hope to use.
It has not received independent review. It needs b>2. Write w for the trace
width and use relative Hamming distances. Set

    ρ = 1/b,  t = (1−2ρ)/(4(w+1)),  η = (w+1)t,
    s = t for protocol 2 or t/2 for protocol 3,
    ε = s/(10r),  δ = 9ε.

Here a passing *position* requires all its local checks to pass. This
includes the sampled AIR equality, both initial signs and every later
fold. We bound the probability that a false claim has at most δ failing
positions, then apply the exact independent query calculation.

### Decoding several tables

For fixed trace and C, consider the set of projection vectors making
the mixed word t-close to some degree-below-n polynomial. If the set
does not affinely span the w-dimensional space, it lies in an affine
hyperplane and the probability of such a draw is at most 1/Q.
Otherwise choose w+1 affinely independent good vectors. Their polynomials
simultaneously agree with the corresponding mixtures except on a union
of at most ηm points. Inverting the matrix whose rows are (1, vector)
recovers polynomials for C and all columns on this same good set.

Each trace polynomial is uniquely determined by the trace **before**
composition weights are drawn, whenever such a decoding exists. Indeed
2η < 1−ρ, so distinct nearby codewords would contradict minimum distance.
The trace coefficients are base-field elements because any n agreeing
base points determine them. Conditioning on the existence of the later
mixtures could bias the weights. Instead define the trace decoder from
the first commitment alone, and bound cancellation for that fixed output.

For a false statement the decoded trace violates a relation. Except with
probability 1/Q the cleared numerator test above gives a nonzero polynomial.
On all but at most 2ηm positions, decoded C and both trace rows match
the tables (the shift permutes positions). At most 2n−1 remaining
positions can satisfy the polynomial equality. Thus the failing fraction
is at least 1−2η−(2n−1)/m > δ. Consequently, outside the two exceptional
events, either more than δ positions fail or the mixed word is farther
than t.

For protocol 3, if two distinct masks give s-close words, subtract their
polynomials and divide by the mask difference to recover a polynomial
for D. Subtract the corresponding constant multiple of D to recover one
for XD. Both match off a common exceptional set of fraction at most 2s.
The identity XD holds as polynomials since the difference has degree at
most n and agreement exceeds n points. Thus D has degree ≤n−2 and
v+(X−z)D is t-close to the mixed word. This contradicts distance above t.
Charge at most another 1/Q for the single possible good mask.

### Tracking distances through adaptive folds

At a round with input farther than a, where ε < a ≤ s, consider challenges
whose **true fold** is within a−ε of a codeword. Suppose there are L≥2.
Pick two of the corresponding nearby polynomials. Interpolating them
affinely in β gives A+βB, both coefficients polynomials within the next
degree budget. Every other nearby polynomial must equal this prediction:
the three good sets overlap on fraction at least 1−3(a−ε)>ρ, and the
true folds depend affinely on β. This proves equality by the root bound.

At a squared position where the even/odd values of the input differ as
a pair from (A,B), at most one of the L challenges can agree. The fraction
of such positions is greater than a, since otherwise A(X²)+XB(X²) would
approximate the input within a. Counting disagreements in the L folds
therefore gives a(L−1) < L(a−ε), hence L < a/ε ≤ 10r. The conditional
probability of an exceptional draw is at most 10r/Q. The same bound covers
L≤1. This reasoning fixes the incoming table before β and makes no
assumption about how the next table is chosen.

If at most δ original positions fail globally, each committed next word
(or terminal polynomial evaluation) differs from its true fold on at most
fraction δ. Indeed the index map to every squared domain is uniform.
Outside exceptional draws the distance remains strictly above
a−ε−δ by the triangle inequality. Start at s and decrease a by ε+δ
per round. After r rounds the distance would be strictly positive, yet
the terminal polynomial is a codeword. Taking the union bound gives

    Pr[false acceptance] ≤ min(1, (2 + I_deep + 10r²)/Q + (1−δ)^q).

This bound concerns one ideal interaction with binding oracles. At b=4,
n=4096, r=10 and q=32, protocol 2 gives δ=0.00375 for width 2 and
about 0.000256 for width 43. The query terms are about 0.887 and 0.992.
These weak upper bounds do not estimate attack cost. They identify
the width loss from the union of decoding sets and the round loss from
adding local distances. Improving these two steps would be more useful
than increasing the field size alone. At b=2 use the earlier weak bound.

The [distance calculator](../../scripts/phase4/distance.py) reproduces the [numerical grid](../results/phase4/047-distance.csv).
