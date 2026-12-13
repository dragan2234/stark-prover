# Design before implementation · One DEEP quotient

[DEEP-FRI, section 5.2, Lemma 5.3 and section 5.3](https://arxiv.org/pdf/1903.12243)
use a quotient to bind an off-domain claim, with a new out-of-domain
point and affine response polynomial at successive reductions. Theorem 5.5
uses a particular degree schedule. Our power-of-two budgets, truncated
terminal and batched input differ. Use only the one-point quotient
identity as a front end to the ordinary extension test. Call this
**DEEP preconditioning**, not the paper's full protocol.

In F₁₇, f=X²+3 and z=2 give f(z)=7 and (f−7)/(X−2)=X+2.
On any domain excluding 2 we can check this relation locally.
In the implementation sample z uniformly outside the entire base field
by rejection, after the trace and composition roots and projection draws.
For mixed word f, send v=f(z), bind its 16 bytes, then draw independent
quartic γ. Feed

    g(x)=(x+γ)(f(x)−v)/(x−z)

to extension FRI. A correct quotient has degree ≤n−2, so g has degree
≤n−1. At both signs of the initial sample, reconstruct f and apply the
same transformation. The composition check still uses the untransformed
base-domain openings. Use protocol byte 3 and insert v after the first
two roots. Bind the claim before the first folding challenge.

For fixed z, v and f, two distinct γ giving exact RS membership imply
by subtraction that D=(f−v)/(X−z) and XD both have degree below n on
the domain. Since m>n, this forces degree D≤n−2 and f=v+(X−z)D
everywhere. Therefore at most one γ can hide a bad exact claim.
No distance guarantee follows. No AIR polynomial is evaluated at z.

Compute the claim from n coset samples by interpolation. The verifier
needs only z, v, γ and the authenticated local pair. The experiment
tests correctness and cost without assuming a proximity improvement.

## Can you explain this yourself?

1. Why exclude the base field?
2. Why bind the claim before γ?
3. Does this inherit Theorem 5.5?

### Answers

1. It ensures every sampled denominator is nonzero.
2. Two different masks must refer to the same quotient for the argument.
3. No. The repeated reduction and degree schedule differ.
