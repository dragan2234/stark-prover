# Backward recovery across a truncated binary schedule

## Statement and representation

For every finite schedule and fixed conversation, take **any** set S of passing starting positions with 2|S|≥M₀+2K₀. Outside the specified bad draws, every level j admits a polynomial of degree <K_j agreeing with its incoming word on the image S_j of those starts. This includes a subset surviving additional AIR checks. It does not require S to be fixed before the challenges.

Schedule stores r and natural-indexed domains and budgets, with constraints only on 0…r. Each nonterminal D_j excludes zero, is closed under negation and squares onto the next, with 2≠0 in the field. K_j=2K_(j+1), 1≤K_j and 2K_j≤M_j. sizeHalf derives M_j=2M_(j+1) using squareSize. A transcript supplies U_j, r scalar draws and terminal coefficients represented by a polynomial of degree below K_r. Its final word must be the evaluation of those coefficients. This models how the verifier defines the last word. There is no degree premise about the initial word for a positive-length schedule.

## Local checks and density

project applies squaring j times, and sites takes its image on S. siteZero and siteNext unfold this definition. sitesInside proves containment by induction. passes requires the exact fold equality for each j on the path starting at x. To prove localPass, unpack a projected site's preimage and specialize that starting path's equality. One such path suffices.

siteDensity uses projectedDensity from 055, which uses the 052 fiber count. Cancel the positive child size in the cross product to obtain |S_j|≤2|S_(j+1)|. Halving both the domain size and degree budget preserves 2|S_j|≥M_j+2K_j. siteBudget converts this to M_j≤|S_j|+e_j with e_j=⌊(M_j−2K_j)/2⌋. These integer inequalities also apply to odd terminal sizes. There is no rounding up of permissible errors.

## Backward construction

For any incoming table the chosen even and odd words depend on that table alone. badScalar contains exactly the scalars where the 054 recovers predicate fails for this pair and the child parameters. cleanFolds says none of the actual draws lies in its corresponding set. scalarGood extracts recovery by negating the defining failure. This step does not rely on BCIKS.

backward uses descending induction from r. At r the transcript's polynomial matches on the full domain. This also handles r=0. At j assume a child witness W on S_(j+1). For x∈S_j, its square lies in S_(j+1), so W(x²) equals the child word there. localPass identifies this with the true fold. siteBudget and scalarGood now supply recoverStep with the needed agreement count and the actual-coordinate predicate. It constructs the parent matching **both** signs. The degree bound becomes <2K_(j+1)=K_j. protocolTwo specializes to j=0. The quantification gives a witness at every level without requiring the prover to fix these witnesses before the challenges.

## Counting the adaptive bad events

scalarCount injects bad scalars into bad Unit-indexed coefficient vectors by the constant function β. There are Q such vectors in total. Applying imageToCoefficients and actualCoordinate and cancelling Q bounds the number of bad draws by the child size. foldCount checks the integer unique-radius condition from the schedule and applies this result. The explicit foldGap input is the restricted-image form of BCIKS from [054](../experiments/054-actual-coordinate.md) for the chosen pair at the child level. For e=0 it is an exact membership implication. No list-radius result is assumed.

Represent independent uniform challenges by a uniform tape a∈F^r. A function W(a,j) is predictable when tapes agreeing strictly before j give the same incoming word at j. Fix any earlier transcript and prover private coins. This allows every subsequent table to adapt to the preceding challenges.

For the jth event inject a bad tape a together with a free scalar b into (a[j←b],a_j). The map is an involution. Its second output is a bad scalar for the modified tape since the incoming word is unchanged. Thus Q times the bad tape count is ≤Q^r M_(j+1). This is adaptiveCount. As a tiny example, on two draws in F₅ forbid the first value at the second draw. Five of 25 tapes fail, even though the forbidden value varies with the prefix.

adaptiveFolds sums these bounds over j without requiring disjointness. scheduleCost telescopes the sum of the child sizes to M₀−M_r. cleanOnTape links a realized transcript to a tape. adaptiveRecovery combines the count and the induction. The exceptional tape set is fixed for W before the selection of any transcript consistent with W and any set of passing starts. Arbitrary later terminal responses are allowed. The bound is a finite uniform count for folds, not a security claim about a hash transcript.

## Two rounds by hand

In F₁₇ take D₀=F₁₇×, D₁={1,2,4,8,9,13,15,16}, D₂={1,4,13,16}. Sizes 16,8,4 and budgets 4,2,1 give e=4,2,1 respectively. Use β₀=5 and β₁=3. Take U₀=3+2X+X²+X³. Its first components are 3+Y and 2+Y, giving U₁=13+6Y. The next components are 13 and 6, giving terminal 31≡14. These honest components match everywhere and the unique-radius condition rules out any other close folded polynomial.

Choose S=D₀ minus {1,16,2,3}. Its 12 positions meet the threshold exactly. S₁ loses only 1 since the negatives of 2 and 3 remain. S₂ is all four sites. Working backward from 14, recovery on S₂ yields the pair 13,6 and reconstructs 13+6Y on S₁. Then the recovered components 3+Y,2+Y reconstruct U₀ on S. At x=4 the child index is 16. Its value 13+6·16≡7 is the fold of 6 and 15 at ±4. The example illustrates selected passing paths, not an exhaustive test of dishonest strategies.

## Boundary

The schedule is algebraic. Matching the concrete Rust configuration, commitment openings, degree inventory and full transcript to these types remains external. The proof does not include affine agreement itself, the initial projection, mask, AIR contradiction, query probability composition or Fiat–Shamir security.

## Exact Lean declarations

The following signatures use the section variables declared in the linked modules. Implicit field, equality and finiteness instances are supplied by Lean.

### [Schedule](../../formal/Stark/Schedule.lean)

```lean
theorem siteZero (S : Finset F) : sites S 0 = S

theorem siteNext (S : Finset F) (j : ℕ) :
    sites S (j+1) = (sites S j).image (fun x => x^2)

theorem sizeHalf (s : Schedule F) (j : ℕ) (hj : j < s.r) :
    sizeAt s j = 2 * sizeAt s (j+1)

theorem scheduleCost (s : Schedule F) :
    (∑ j ∈ range s.r, sizeAt s (j+1)) + sizeAt s s.r = sizeAt s 0

theorem sitesInside (s : Schedule F) {S : Finset F} (sub : S ⊆ s.D 0)
    (j : ℕ) (hj : j ≤ s.r) : sites S j ⊆ s.D j

theorem localPass {s : Schedule F} (t : TranscriptFRI s) {S : Finset F}
    (ok : ∀ x ∈ S, passes t x) (j : Fin s.r) (x : F) (hx : x ∈ sites S j.val) :
    t.U (j.val+1) (x^2) = foldAt (t.U j.val) (t.β j) x

theorem siteDensity [Fintype F] (s : Schedule F) (S : Finset F)
    (large : sizeAt s 0 + 2 * s.K 0 ≤ 2 * S.card) (j : ℕ) (hj : j ≤ s.r) :
    sizeAt s j + 2 * s.K j ≤ 2 * (sites S j).card

theorem siteBudget [Fintype F] (s : Schedule F) (S : Finset F)
    (large : sizeAt s 0 + 2 * s.K 0 ≤ 2 * S.card) (j : ℕ) (hj : j ≤ s.r) :
    sizeAt s j ≤ (sites S j).card + errorsAt s j
```

### [Backward](../../formal/Stark/Backward.lean)

```lean
theorem scalarCount (D : Finset F) (k e : ℕ) (A B : Word F)
    (pos : 1 ≤ k) (fit : k ≤ D.card) (rad : 2*e < D.card - k + 1)
    (gap : imageGap D k e A (fun _ : Unit => B)) :
    (badScalar D k e A B).card ≤ D.card

theorem scalarGood (D : Finset F) (k e : ℕ) (A B : Word F) (β : F)
    (outside : β ∉ badScalar D k e A B) :
    recovers D k e A (fun _ : Unit => B) (fun _ => β)

theorem foldCount (s : Schedule F) (j : Fin s.r) (U : Word F)
    (gap : foldGap s j U) : (foldBad s j U).card ≤ sizeAt s (j.val+1)

theorem backward (t : TranscriptFRI s) (S : Finset F) (sub : S ⊆ s.D 0)
    (ok : ∀ x ∈ S, passes t x) (large : sizeAt s 0 + 2 * s.K 0 ≤ 2 * S.card)
    (clean : cleanFolds t) (j : ℕ) (hj : j ≤ s.r) :
    ∃ P : F[X], P.degree < ↑(s.K j) ∧ ∀ x ∈ sites S j, P.eval x = t.U j x

theorem protocolTwo (t : TranscriptFRI s) (S : Finset F) (sub : S ⊆ s.D 0)
    (ok : ∀ x ∈ S, passes t x) (large : sizeAt s 0 + 2 * s.K 0 ≤ 2 * S.card)
    (clean : cleanFolds t) :
    ∃ P : F[X], P.degree < ↑(s.K 0) ∧ ∀ x ∈ S, P.eval x = t.U 0 x

theorem adaptiveCount {r : ℕ} (i : Fin r) (bad : Tape F r → Finset F) (c : ℕ)
    (prefixOnly : ∀ a b, (∀ j, j < i → a j = b j) → bad a = bad b)
    (bound : ∀ a, (bad a).card ≤ c) :
    (univ.filter fun a => a i ∈ bad a).card * Fintype.card F ≤
      Fintype.card (Tape F r) * c

theorem adaptiveFolds (s : Schedule F) (W : Tape F s.r → Fin s.r → Word F)
    (prior : predictable W) (gap : ∀ a j, foldGap s j (W a j)) :
    (badTapes s W).card * Fintype.card F ≤
      Fintype.card (Tape F s.r) * (sizeAt s 0 - sizeAt s s.r)

theorem cleanOnTape (t : TranscriptFRI s) (W : Tape F s.r → Fin s.r → Word F)
    (realized : ∀ j, W t.β j = t.U j.val) (outside : t.β ∉ badTapes s W) :
    cleanFolds t

theorem adaptiveRecovery (s : Schedule F) (W : Tape F s.r → Fin s.r → Word F)
    (prior : predictable W) (gap : ∀ a j, foldGap s j (W a j)) :
    ∃ bad : Finset (Tape F s.r),
      bad.card * Fintype.card F ≤ Fintype.card (Tape F s.r) * (sizeAt s 0 - sizeAt s s.r) ∧
      ∀ t : TranscriptFRI s, (∀ j, W t.β j = t.U j.val) → t.β ∉ bad →
        ∀ S ⊆ s.D 0, (∀ x ∈ S, passes t x) → sizeAt s 0 + 2 * s.K 0 ≤ 2 * S.card →
          ∃ P : F[X], P.degree < ↑(s.K 0) ∧ ∀ x ∈ S, P.eval x = t.U 0 x
```
