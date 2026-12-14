# Recovering the original mixed word after one mask

## Order of play

Fix the initial word f on D₀, z∉D₀ and an arbitrary v, including a prover response chosen after z. Only then sample γ. Denote the degree budget by n=K₀ and m=|D₀|. The code represents f by a function on the whole field, but the input equality and output agreement are required only on the stated domain and subset. The verifier's stronger choice of z outside the base field suffices. No distributional benefit from z is claimed.

## Algebra independent of proximity

denominator proves x−z≠0 on D₀. quotientWord is the function D(x)=(f(x)−v)/(x−z), not a claim that D extends to a low-degree polynomial. unmaskAt gives v+(x−z)D(x)=f(x) on that domain. maskMix gives (x+γ)D(x)=xD(x)+γD(x), a Unit-indexed mixture with offset XD. This identity is distributivity and does not need division cancellation.

Suppose R and H have degree below n and jointly match XD and D on S. The difference R−XH has degree at most n. quotientIdentity invokes polynomialIdentity with budget n+1 and the same S of at least n+1 distinct sites. This proves R=XH as polynomials. quotientDegree splits off H=0. Otherwise natDegree(XH)=natDegree(H)+1, so n≥2 and natDegree(H)≤n−2. In particular n=1 forces H=0. No truncated subtraction can accidentally allow a nonzero constant H in that case.

rebuildDegree uses n≥1 to bound the constant v and the degree-one factor X−z in P=C(v)+(X−C(z))H. It handles zero H separately. atClaim evaluates at z, leaving just v. recoverOriginal combines these pieces with unmaskAt. The conclusion is degree <n, P(z)=v and P=f everywhere on S. The input word need never be evaluated at z.

## Agreement and its price

maskSize derives n<|S| and m≤|S|+⌊(m−2n)/2⌋ from m+2n≤2|S|, n≥1 and 2n≤m. maskBad is the set of scalars failing actual-coordinate recovery for (XD,D) at that radius. All its arguments are fixed before γ. Given maskGap, the restricted-image BCIKS hypothesis for this pair, maskCount bounds its size by m via scalarCount. The fraction is ≤m/Q. This bound holds pointwise in f,z,v.

maskRecovery takes a masked polynomial witness on S. Its mismatches are confined to D₀ minus S, so the witness is close. Outside maskBad, scalarGood recovers R,H on every site where the witness matches. In particular the same S works for quotientIdentity. protocolThree supplies the masked witness via protocolTwo for the realized folding transcript. This deterministic implication requires no distributional premise. It uses the explicit complements of the bad events.

## Combined adaptive count

adaptiveDeep quantifies over a folding strategy W indexed first by γ, then by a challenge tape. For each γ the incoming word at j must depend only on earlier tape entries. The mask event occupies at most m·Q^r pairs (γ,tape). For each γ, adaptiveFolds bounds the bad fold tapes by Q^r(m−M_r)/Q. Summing over Q possible masks and taking the union gives at most Q^r(m+(m−M_r)) exceptional pairs among Q^(r+1). This is a cardinality bound valid without independence between bad events. When r=0 the fold contribution vanishes.

The theorem takes explicit gap inputs for the mask and all incoming fold tuples. Its conclusions quantify over every consistent transcript and every sufficiently large passing subset outside one exceptional set. It does not include the initial randomized projection or AIR weights. A later interactive proof must condition on the previous transcript, use the appropriate distribution of future coins and average over prefixes. No promise of commitment extraction or Fiat–Shamir soundness enters this result.

## Example over F₁₇

Let D₀={1,2,4,8,9,13,15,16}, n=4, z=3 and f(X)=3+2X+X². Here 3 is outside D₀. The illustration needs only an off-domain point. The actual prover draws outside the base field. We have v=f(3)=1 mod 17 and D(x)=x+5 since (X−3)(X+5)=X²+2X+2 mod 17. With γ=4 the masked polynomial is X²+9X+3. At x=1 the quotient is 6 and the mask gives 13. Any six matching sites meet the density threshold, and six exceeds the five sites needed to identify R=XH. The reconstructed polynomial 1+(X−3)(X+5) equals f and evaluates to 1 at 3. With n=1 instead, a valid recovered quotient must vanish and P is the constant v.

## Exact Lean declarations

The following signatures use the section variables declared in the linked modules. Implicit field, equality and finiteness instances are supplied by Lean.

### [Deep](../../formal/Stark/Deep.lean)

```lean
theorem denominator {D : Finset F} {z x : F} (off : z ∉ D) (hx : x ∈ D) :
    x - z ≠ 0

theorem unmaskAt {D : Finset F} (f : Word F) {z : F} (v : F) (off : z ∉ D)
    {x : F} (hx : x ∈ D) :
    v + (x - z) * quotientWord f z v x = f x

theorem maskMix (f : Word F) (z v γ : F) :
    masked f z v γ = mixture (timesX (quotientWord f z v))
      (fun _ : Unit => quotientWord f z v) (fun _ => γ)

theorem quotientIdentity (D : Word F) (S : Finset F) (n : ℕ) (R H : F[X])
    (hr : R.degree < n) (hh : H.degree < n) (many : n < S.card)
    (jointly : ∀ x ∈ S, R.eval x = x * D x ∧ H.eval x = D x) :
    R = X * H

theorem quotientDegree (n : ℕ) (R H : F[X]) (hr : R.degree < n) (eq : R = X * H) :
    H = 0 ∨ (2 ≤ n ∧ H.natDegree ≤ n - 2)

theorem rebuildDegree (z v : F) (H : F[X]) (n : ℕ) (pos : 1 ≤ n)
    (small : H = 0 ∨ (2 ≤ n ∧ H.natDegree ≤ n - 2)) :
    (rebuild z v H).degree < n

theorem atClaim (z v : F) (H : F[X]) : (rebuild z v H).eval z = v

theorem recoverOriginal (D S : Finset F) (n : ℕ) (f : Word F) (z v : F)
    (off : z ∉ D) (sub : S ⊆ D) (pos : 1 ≤ n) (many : n < S.card)
    (R H : F[X]) (hr : R.degree < n) (hh : H.degree < n)
    (jointly : ∀ x ∈ S, R.eval x = x * quotientWord f z v x ∧
      H.eval x = quotientWord f z v x) :
    ∃ P : F[X], P.degree < n ∧ P.eval z = v ∧ ∀ x ∈ S, P.eval x = f x
```

### [Recovery](../../formal/Stark/Recovery.lean)

```lean
theorem maskCount (s : Schedule F) (f : Word F) (z v : F) (gap : maskGap s f z v) :
    (maskBad s f z v).card ≤ sizeAt s 0

theorem maskSize (s : Schedule F) (S : Finset F)
    (large : sizeAt s 0 + 2 * s.K 0 ≤ 2 * S.card) :
    s.K 0 < S.card ∧ (s.D 0).card ≤ S.card + errorsAt s 0

theorem maskRecovery (s : Schedule F) (f : Word F) (z v γ : F) (off : z ∉ s.D 0)
    (outside : γ ∉ maskBad s f z v) (S : Finset F) (sub : S ⊆ s.D 0)
    (large : sizeAt s 0 + 2 * s.K 0 ≤ 2 * S.card)
    (W : F[X]) (budget : W.degree < ↑(s.K 0))
    (agree : ∀ x ∈ S, W.eval x = masked f z v γ x) :
    ∃ P : F[X], P.degree < ↑(s.K 0) ∧ P.eval z = v ∧ ∀ x ∈ S, P.eval x = f x

theorem protocolThree (t : TranscriptFRI s) (f : Word F) (z v γ : F)
    (off : z ∉ s.D 0) (outside : γ ∉ maskBad s f z v)
    (input : ∀ x ∈ s.D 0, t.U 0 x = masked f z v γ x)
    (S : Finset F) (sub : S ⊆ s.D 0) (ok : ∀ x ∈ S, passes t x)
    (large : sizeAt s 0 + 2 * s.K 0 ≤ 2 * S.card) (clean : cleanFolds t) :
    ∃ P : F[X], P.degree < ↑(s.K 0) ∧ P.eval z = v ∧ ∀ x ∈ S, P.eval x = f x

theorem adaptiveDeep (s : Schedule F) (f : Word F) (z v : F) (off : z ∉ s.D 0)
    (mg : maskGap s f z v) (W : F → Tape F s.r → Fin s.r → Word F)
    (prior : ∀ γ, predictable (W γ)) (fg : ∀ γ a j, foldGap s j (W γ a j)) :
    ∃ bad : Finset (F × Tape F s.r),
      bad.card ≤ Fintype.card (Tape F s.r) * (sizeAt s 0 + (sizeAt s 0 - sizeAt s s.r)) ∧
      ∀ γ (t : TranscriptFRI s), (γ, t.β) ∉ bad →
        (∀ j, W γ t.β j = t.U j.val) → (∀ x ∈ s.D 0, t.U 0 x = masked f z v γ x) →
        ∀ S ⊆ s.D 0, (∀ x ∈ S, passes t x) → sizeAt s 0 + 2 * s.K 0 ≤ 2 * S.card →
          ∃ P : F[X], P.degree < ↑(s.K 0) ∧ P.eval z = v ∧ ∀ x ∈ S, P.eval x = f x
```
