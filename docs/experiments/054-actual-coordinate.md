# 054 · Actual-coordinate recovery

## Interface and assumptions

[Stark.Agreement](../../formal/Stark/Agreement.lean) represents a word by a field-valued function. Only values on the finite set D matter. Write M=|D|, Q=|F|, N=Q^|ι|. The offset u and directions v are fixed before sampling a. The code uses degree <k with 1≤k≤M, and e errors with 2e<M−k+1. In [050](../phase5/joint-proximity.md) take e=⌊dM⌋. The integer condition follows from 2d≤1−k/M.

The external hypothesis imageGap is the unique-radius implication of [BCIKS 1.7 in the source map](../phase5/literature-map.md). If the fraction of distinct restricted mixtures with a nearby polynomial **exceeds** M/Q, all inputs have polynomials jointly matching outside at most e sites. It says nothing about recovering the particular witness chosen afterward. Lean uses multiplication by positive cardinalities. For the published branch require k<M and positive radius d in its stated interval. When rounding gives e=0 use that original d with the same integer cutoff. No unconditional transfer to other parameter regimes is claimed.

## Counting with the right quantifiers

- mixtureLaw lifts the scalar translation law pointwise. imageToCoefficients counts the preimages of the full and good restricted images with uniformImage. The full count equals the number of distinct words times the common multiplicity. The good count is at most that multiplicity times the number of good words. This suffices in the strict direction even with duplicates. For instance over F₇ two identical nonzero directions yield seven presentations of each word.
- noCommonBound excludes the case without witnesses. A failure needs a close polynomial. Its count is at most MN/Q by contraposition of the coefficient hypothesis BCIKS. For a constant family of far words this count is zero.
- mixDegree distributes coefficients above the degree budget across the polynomial sum. mixDiscrepancy rewrites the difference at a site as one scalar affine function. For example over F₇, 2+3a vanishes at a=4.
- commonBound fixes joint witnesses, so their mixture is close for every draw. The Phase 5B uniqueDecoding proof forces every other close polynomial to be identical to it. An extra matching site must cancel a nonzero discrepancy, so cancellationUnion bounds exceptional draws by eN/Q without an external theorem.
- actualCoordinate selects the relevant case, using e≤M. recoveryOutside gives one bad set of size at most MN/Q for the fixed tuple and then quantifies over all other draws. The definition recovers quantifies over every close polynomial and returns a decomposition with joint agreement on **all** matching sites. No union over adaptive choices of polynomials or sets occurs.

## Small example

Take D={0,1,2,3} in F₇, k=1 and e=1. Let u=(0,0,0,2) and v=(0,0,0,3). Both decode to zero. At a=4 the combined word is zero everywhere, including the final site where the inputs disagree with their decoders. Exactly one of seven draws needs exclusion. The common-case count gives 1/7 and the general count gives 4/7. This distinction matters when a child polynomial is selected after the fold coin.

## Alternative and remaining work

The [elementary line proof](../phase5/mathematical-review.md) can replace the no-common branch for 3e<M−k+1, Q>e+1 and odd characteristic. A line with L close draws has at most Le/(L−1) sites with nonidentical discrepancies when L≥2. Thus L>e+1 forces the whole line close. Counting lines through a far point gives (e+1)/(Q−1), while an everywhere-close affine family needs the midpoint and expectation arguments. For positive e in that range, M≥3e+1 and Q≥M, hence Q(M−e−1)≥M and (e+1)/(Q−1)≤M/Q. At e=0 the exact linear-code membership argument gives ≤1/Q for a proper affine intersection. These observations are informal. The line partition, affine decoder and expectation steps remain unformalized. They cannot justify silently dropping the gap input at larger radii.

Run `cd formal && bash verify.sh`. The common and no-common cases are separate so only the latter uses the gap.

## Lean signatures

Section variables and definitions are in [Agreement.lean](../../formal/Stark/Agreement.lean). Proof bodies are omitted here.

```lean
theorem mixtureLaw (u : Word F) (v : ι → Word F) (a b : ι → F) :
    mixture u v (a + b) = mixture u v a - mixture u v 0 + mixture u v b

theorem mixDegree {k : ℕ} (P : F[X]) (R : ι → F[X]) (a : ι → F)
    (hp : P.degree < k) (hr : ∀ i, (R i).degree < k) :
    (polynomialMix P R a).degree < k

theorem mixDiscrepancy (u : Word F) (v : ι → Word F) (P : F[X]) (R : ι → F[X])
    (a : ι → F) (x : F) :
    (polynomialMix P R a).eval x - mixture u v a x =
      affine (P.eval x - u x) (fun i => (R i).eval x - v i x) a

theorem noCommonBound (D : Finset F) (k e : ℕ) (u : Word F) (v : ι → Word F)
    (gap : BCIKS D k e u v) (none : ¬ common D k e u v) :
    (exceptional D k e u v).card * Fintype.card F ≤ D.card * Fintype.card (ι → F)

theorem commonBound (D : Finset F) (k e : ℕ) (u : Word F) (v : ι → Word F)
    (pos : 1 ≤ k) (fit : k ≤ D.card) (radius : 2 * e < D.card - k + 1)
    (existsJoint : common D k e u v) :
    (exceptional D k e u v).card * Fintype.card F ≤ e * Fintype.card (ι → F)

theorem actualCoordinate (D : Finset F) (k e : ℕ) (u : Word F) (v : ι → Word F)
    (pos : 1 ≤ k) (fit : k ≤ D.card) (radius : 2 * e < D.card - k + 1)
    (gap : BCIKS D k e u v) :
    (exceptional D k e u v).card * Fintype.card F ≤ D.card * Fintype.card (ι → F)

theorem imageToCoefficients (D : Finset F) (k e : ℕ) (u : Word F) (v : ι → Word F)
    (gap : imageGap D k e u v) : BCIKS D k e u v

theorem recoveryOutside (D : Finset F) (k e : ℕ) (u : Word F) (v : ι → Word F)
    (pos : 1 ≤ k) (fit : k ≤ D.card) (radius : 2 * e < D.card - k + 1)
    (gap : imageGap D k e u v) :
    ∃ bad : Finset (ι → F), bad.card * Fintype.card F ≤ D.card * Fintype.card (ι → F) ∧
      ∀ a ∉ bad, recovers D k e u v a
```
