# 053 · Affine cancellation by finite counting

All six declarations are kernel checked with no external mathematical premise. The field can have any characteristic. The index type ι is finite, allowing zero directions as well as dependent ones. Counts use full Cartesian powers of the field, so dividing both sides by the positive population and field size gives the stated probability.

## Why uniformity survives dependence

For an affine map f between additive commutative groups, uniformFiber translates by −b for a representative b of the target fiber. Adding b reverses that map. uniformImage sums this common multiplicity over any subset of the finite image. Taking the whole image gives the denominator for the uniform distribution. For example, a+2b over F₅ hits each scalar five times despite the two directions spanning only one dimension. The affine law follows by distributing multiplication through the coordinate sum (affineLaw). The argument also applies to word-valued maps, which is what the projection needs.

## Counting zeroes

affineZeroCount constructs an input attaining any y by setting one active coordinate to (y−c)/bᵢ and the others to zero. The whole-field count then equals the zero fiber size times Q. For 1+2a+3b over F₅ exactly five of 25 draws vanish. constantNonzero covers the opposite case of a nonzero offset with all directions zero, such as the constant 3. The identically zero function is deliberately excluded.

## Several sites

cancellationUnion counts a union of zero fibers. Each site has an active coefficient or a nonzero constant, so the sum of the counts multiplied by Q is at most the number of sites times the population. Two identical nonconstant affine tests on F₅ still vanish together with probability 1/5, below the 2/5 union bound. No site independence is required. This is the incidental-match cost in the actual-coordinate argument.

Run `cd formal && bash verify.sh`. The original ten statements and proofs now live unchanged in Basic.lean. The public import Stark reexports them.

## Lean signatures

Section variables and definitions are in [Affine.lean](../../formal/Stark/Affine.lean). Proof bodies are omitted here.

```lean
theorem uniformFiber (f : A → B) (law : ∀ a b, f (a + b) = f a - f 0 + f b)
    (y : B) (hy : y ∈ univ.image f) :
    (univ.filter fun a => f a = y).card =
    (univ.filter fun a => f a = f 0).card

theorem uniformImage (f : A → B) (law : ∀ a b, f (a + b) = f a - f 0 + f b)
    (T : Finset B) (ht : T ⊆ univ.image f) :
    (univ.filter fun a => f a ∈ T).card =
    T.card * (univ.filter fun a => f a = f 0).card

theorem affineLaw (c : F) (b a t : ι → F) :
    affine c b (a + t) = affine c b a - affine c b 0 + affine c b t

theorem constantNonzero (c : F) (hc : c ≠ 0) (a : ι → F) :
    affine c 0 a ≠ 0

theorem affineZeroCount (c : F) (b : ι → F) (active : ∃ i, b i ≠ 0) :
    (zeroDraws c b).card * Fintype.card F = Fintype.card (ι → F)

theorem cancellationUnion {X : Type*} (S : Finset X) (c : X → F) (b : X → ι → F)
    (nonzero : ∀ x ∈ S, c x ≠ 0 ∨ ∃ i, b x i ≠ 0) :
    (S.biUnion fun x => zeroDraws (c x) (b x)).card * Fintype.card F ≤
    S.card * Fintype.card (ι → F)
```
