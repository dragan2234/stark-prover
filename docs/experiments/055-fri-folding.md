# 055 · Binary FRI on paired domains

[Stark.Folding](../../formal/Stark/Folding.lean) contains fourteen checked declarations. Algebraic identities use a field F and assume 2≠0 and x≠0 wherever division requires them. Field finiteness is only needed for the ambient fiber count in projectedDensity. No gap theorem is assumed for the algebra.

## Algebra

Write P=A(X²)+XB(X²). reconstructEval evaluates the composition. evenEval and oddEval evaluate P at opposite signs, clear the respective nonzero denominators and normalize the ring expressions. The sign change cancels either the odd part or the even part. foldEval then identifies the fold with evaluation of A+βB at x². In F₁₇ let A=3+X, B=2, x=2. The pair 11,3 gives even value 7 and odd coefficient 2. Folding with β=5 yields 0 at 4.

foldDegree uses the single-direction polynomial mixture from 054 to preserve degree <k. reconstructionDegree gives degree <2k for positive k, including zero components. Substitution doubles natural degree, then multiplication by X adds at most one. For k=2 the largest degrees are two and three in the recombination. These results start from supplied components. They do not implement a coefficient splitter for an arbitrary polynomial.

## From one square to both signs

signInvariant shows the fractional expressions for an arbitrary received word are unchanged under x↦−x. componentWords chooses a root for every square, with irrelevant values off the squares. Both components can therefore be fixed before β. recoverPair clears the denominators to recover both U(x) and U(−x) from component agreement. In the preceding example, 7±2·2 returns 11 and 3 even though the two values share one child.

cosetClosed uses closure under multiplication by −1. squareFiber uses equality of squares to characterize every fiber over a represented child as exactly {x,−x}. The nonzero domain and 2≠0 ensure distinctness. squareSize sums these two-element fibers. projectedDensity uses the Phase 5B fiberProjection inequality on the whole field with upper bound two and the exact domain size to conclude |S|·|D²|≤|S²|·|D|. For S⊆D and D nonempty this is the density comparison. In F₁₇ the subgroup {1,4,13,16} squares to {1,16}. Any three of its elements hit both children. Instantiating the Rust offsets and root orders for all levels remains separate work.

## One local recovery step

recoverStep takes the received parent U, its component words A,B, a scalar β, and a child polynomial W of degree <k. It assumes the single-direction recovery predicate from 054 for this draw, evaluated on the entire child domain. A Unit-indexed vector represents the scalar. For selected S⊆D assume W matches the true fold there and the projected set omits at most e child sites. Those hypotheses imply that W is close by a complement count. Applying recovers gives polynomial witnesses for both components at every selected square. recoverPair and reconstructionDegree then give one parent polynomial of degree <2k matching both signs above S.

For example take the four-point subgroup above, S={1,4,13}, A=3, B=2 and β=5. The child W=13 matches at both squares. With k=1,e=0 the reconstructed 3+2X matches at all four parent sites. The good-draw predicate holds in this example because the folded constant is exact and unique.

The good-draw premise is local. The statement proves no bound on adaptive failure by itself. A future induction must fix the component words, account for each challenge, connect every selected parent path to the child and seed recovery from the final polynomial. The [progress register](../phase5/formalization-progress.md) separates these obligations. Run `cd formal && bash verify.sh`.

## Lean signatures

Section variables and definitions are in [Folding.lean](../../formal/Stark/Folding.lean). Proof bodies are omitted here.

```lean
theorem reconstructEval (A B : F[X]) (x : F) :
    (reconstruct A B).eval x = A.eval (x^2) + x * B.eval (x^2)

theorem evenEval (A B : F[X]) (two : (2 : F) ≠ 0) (x : F) :
    evenAt (fun t => (reconstruct A B).eval t) x = A.eval (x^2)

theorem oddEval (A B : F[X]) (two : (2 : F) ≠ 0) {x : F} (hx : x ≠ 0) :
    oddAt (fun t => (reconstruct A B).eval t) x = B.eval (x^2)

theorem foldEval (A B : F[X]) (β : F) (two : (2 : F) ≠ 0) {x : F} (hx : x ≠ 0) :
    foldAt (fun t => (reconstruct A B).eval t) β x = (A + C β * B).eval (x^2)

theorem foldDegree (A B : F[X]) (β : F) {k : ℕ}
    (ha : A.degree < k) (hb : B.degree < k) :
    (A + C β * B).degree < k

theorem reconstructionDegree (A B : F[X]) {k : ℕ} (pos : 1 ≤ k)
    (ha : A.degree < k) (hb : B.degree < k) :
    (reconstruct A B).degree < ↑(2 * k)

theorem recoverPair (U : Word F) (A B : F[X]) (two : (2 : F) ≠ 0)
    {x : F} (hx : x ≠ 0) (ha : A.eval (x^2) = evenAt U x)
    (hb : B.eval (x^2) = oddAt U x) :
    (reconstruct A B).eval x = U x ∧ (reconstruct A B).eval (-x) = U (-x)

theorem signInvariant (U : Word F) (x : F) :
    evenAt U (-x) = evenAt U x ∧ oddAt U (-x) = oddAt U x

theorem squareFiber (D : Finset F) (closed : ∀ x ∈ D, -x ∈ D) (nz : 0 ∉ D)
    (two : (2 : F) ≠ 0) {x : F} (hx : x ∈ D) :
    (D.filter fun z => z^2 = x^2) = {x, -x} ∧
      (D.filter fun z => z^2 = x^2).card = 2

theorem squareSize (D : Finset F) (closed : ∀ x ∈ D, -x ∈ D) (nz : 0 ∉ D)
    (two : (2 : F) ≠ 0) :
    D.card = 2 * (D.image fun x => x^2).card

theorem componentWords (U : Word F) :
    ∃ A B : Word F, ∀ x, A (x^2) = evenAt U x ∧ B (x^2) = oddAt U x

theorem cosetClosed (H : Finset F) (g : F) (minus : (-1 : F) ∈ H)
    (mul : ∀ a ∈ H, ∀ b ∈ H, a * b ∈ H) :
    ∀ x ∈ H.image (fun z => g * z), -x ∈ H.image (fun z => g * z)

theorem projectedDensity [Fintype F] (D S : Finset F)
    (closed : ∀ x ∈ D, -x ∈ D) (nz : 0 ∉ D) (two : (2 : F) ≠ 0) :
    S.card * (D.image fun x => x^2).card ≤
      (S.image fun x => x^2).card * D.card

theorem recoverStep (U A B : Word F) (β : F) (D S : Finset F) (W : F[X])
    (k e : ℕ) (pos : 1 ≤ k) (two : (2 : F) ≠ 0) (nz : 0 ∉ D) (sub : S ⊆ D)
    (components : ∀ x, A (x^2) = evenAt U x ∧ B (x^2) = oddAt U x)
    (good : recovers (D.image fun x => x^2) k e A (fun _ : Unit => B) (fun _ => β))
    (budget : W.degree < k)
    (dense : (D.image fun x => x^2).card ≤ (S.image fun x => x^2).card + e)
    (matchesFold : ∀ x ∈ S, W.eval (x^2) = foldAt U β x) :
    ∃ P : F[X], P.degree < ↑(2 * k) ∧
      ∀ x ∈ S, P.eval x = U x ∧ P.eval (-x) = U (-x)
```
