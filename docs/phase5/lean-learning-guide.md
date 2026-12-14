# Reading the Lean pilot

Lean 4 is a typed programming language and proof assistant. A theorem declares a proposition and supplies a term inhabiting that proposition. A tactic such as rw replaces equals by equals. The omega tactic solves the linear integer arithmetic left after the counting arguments. The kernel checks the resulting terms against the declared types, including the hypotheses. Mathlib supplies definitions and proved results for polynomials, roots, finite sets, sums, equivalences and rational arithmetic.

A test checks individual inputs. A proof checks a universally quantified implication for every input satisfying the declared types and hypotheses. A proof about an abstract permutation does not show that the Rust verifier computes that permutation. That needs a separate correspondence proof. Likewise, a count of tuples is a probability only after specifying a distribution.

The following signatures are taken from [Stark.lean](../../formal/Stark.lean), omitting the proof bodies. The source opens Finset and Polynomial. The first two declarations use a finite type α with decidable equality. The next three use a field F, natural k and polynomials P,R over F. The last two of those three use decidable equality on F. The last five declarations use finite α and arbitrary β as needed. Finset contains distinct entries, and a subtype packages a value with evidence of membership. The section variables are implicit parameters wherever used. See the [axiom audit and coverage table](../experiments/052-lean-formalization.md).

## 1. Intersection by counting twice

For A,B⊆U, |A|+|B|≤|U|+|A∩B|. Counting separately counts overlaps twice. Two six-element sets in eight positions share at least four. Rewrite the left side as union plus intersection and bound the union by the universe. This keeps the AIR count valid even when the informal lower bound is negative.

```lean
theorem intersectionBound (A B : Finset α) :
    A.card + B.card ≤ Fintype.card α + (A ∩ B).card
```

## 2. A shifted set

For a permutation σ, 2|S|≤|U|+|S∩σ⁻¹S|. A shift only rearranges positions. On indices modulo eight, S={0,…,5} shifted back by two overlaps S at 0,…,3. Apply the first theorem and use injectivity of the inverse to preserve cardinality. The inverse image identifies indices whose successors are decoded.

```lean
theorem permutationIntersection (S : Finset α) (σ : Equiv.Perm α) :
    2 * S.card ≤ Fintype.card α + (S ∩ S.image σ.symm).card
```

## 3. Polynomial identity

If deg P,deg R<k, agreement on ≥k distinct points forces equality. A nonzero difference cannot have that many roots. Over F₇ two linear polynomials matching at 1 and 2 coincide. The proof embeds the evaluation set in the distinct roots of P−R, compares to the root multiset with multiplicities and invokes the degree bound. The zero polynomial has degree bottom. The proof assumes only the difference is nonzero, for contradiction. This supplies the final AIR identity step and can also support the DEEP step.

```lean
theorem polynomialIdentity (D : Finset F)
    (hp : P.degree < k) (hr : R.degree < k) (size : k ≤ D.card)
    (agree : ∀ x ∈ D, P.eval x = R.eval x) : P = R
```

## 4. RS distance

Distinct degree-<k polynomials disagree at ≥m−k+1 of m distinct points when 1≤k≤m. Over F₇, X and 0 on {0,1,2,3,4} disagree four times for k=2. If at least k sites agreed, polynomialIdentity would contradict distinctness. Partition the domain into matching and mismatching sites and use integer arithmetic. This supplies the minimum-distance lower bound needed for decoding. The matching upper bound is proved on paper in R1.

```lean
theorem rsDistance (D : Finset F) (_pos : 1 ≤ k) (fit : k ≤ D.card)
    (hp : P.degree < k) (hr : R.degree < k) (ne : P ≠ R) :
    D.card - k + 1 ≤ (D.filter fun x => P.eval x ≠ R.eval x).card
```

## 5. Unique decoding

If two polynomials each miss at most e evaluations of the same received word and 2e<m−k+1, they coincide. For m=6,k=2,e=2, at most four sites could separate them but five are required. The proof puts every disagreement in the union of their error sets and applies rsDistance. This is the reason a trace witness can be fixed before a later challenge.

```lean
theorem uniqueDecoding (D : Finset F) (u : F → F) (e : ℕ)
    (pos : 1 ≤ k) (fit : k ≤ D.card) (hp : P.degree < k) (hr : R.degree < k)
    (pNear : (D.filter fun x => P.eval x ≠ u x).card ≤ e)
    (rNear : (D.filter fun x => R.eval x ≠ u x).card ≤ e)
    (radius : 2 * e < D.card - k + 1) : P = R
```

## 6. Projecting a set through bounded fibers

If every output has at most c preimages, |S|≤c|f(S)|. Five inputs under a two-to-one map occupy at least three outputs. Sum the sizes of selected fibers over the image and bound each by its full fiber. Exact equal fibers imply this hypothesis immediately. This is the counting ingredient in projecting passing starts onto FRI layers.

```lean
theorem fiberProjection [DecidableEq β] (f : α → β) (S : Finset α) (c : ℕ)
    (fibers : ∀ b, (univ.filter fun a => f a = b).card ≤ c) :
    S.card ≤ c * (S.image f).card
```

## 7. The AIR threshold

If |U|+2n≤2|S| then ≥2n sites lie in both S and its backward shift. For m=16,n=4, twelve accepted starts guarantee eight overlapping sites. Chain the density inequality with permutationIntersection and cancel the common universe size. This gives the number of roots needed for a degree ≤2n−1 identity.

```lean
theorem shiftedAgreement [DecidableEq α] (S : Finset α) (σ : Equiv.Perm α) (n : ℕ)
    (density : Fintype.card α + 2 * n ≤ 2 * S.card) :
    2 * n ≤ (S ∩ S.image σ.symm).card
```

## 8. Halving costs

For M_j=2M_(j+1) at every step before r, the child sum plus M_r equals M₀. The sequence 16,8,4,2 gives 8+4+2+2=16. The proof inducts on r, expands the last summand and collapses two copies of the last size using exact halving. This computes the field-error numerator without natural subtraction or an implicit floor.

```lean
theorem foldingSum (M : ℕ → ℕ) (r : ℕ)
    (half : ∀ j < r, M j = 2 * M (j + 1)) :
    (∑ j ∈ range r, M (j + 1)) + M r = M 0
```

## 9. Counting passing tuples

For q ordered samples the number landing entirely in S is |S|^q. With S={a,b} and q=2, aa, ab, ba and bb all count. A tuple carrying a proof that all entries pass is equivalent to a function from Fin q into the subtype of elements of S. Mathlib counts this function space. Repeated openings are allowed, as required by the ideal verifier.

```lean
theorem passingTuples [DecidableEq α] (S : Finset α) (q : ℕ) :
    Fintype.card {u : Fin q → α // ∀ i, u i ∈ S} = S.card ^ q
```

## 10. The rational query fraction

For a nonempty finite universe, the ratio of passing to all ordered tuples is (|S|/|U|)^q. Two acceptable positions among four and two queries give 4/16=1/4. Rewrite both cardinalities as powers, cast them to rationals and distribute exponentiation over division. At q=0 both tuple spaces have one empty tuple. Interpreting this ratio as an acceptance probability requires independent uniform draws and a fixed passing set.

```lean
theorem queryFraction [DecidableEq α] [Nonempty α] (S : Finset α) (q : ℕ) :
    (Fintype.card {u : Fin q → α // ∀ i, u i ∈ S} : ℚ) /
      Fintype.card (Fin q → α) = (S.card / (Fintype.card α : ℚ)) ^ q
```
