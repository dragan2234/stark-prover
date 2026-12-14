# Common agreement along the actual query paths

**Conditional result for external review.** This is a derivation for the [ideal oracle model](protocol-model.md) at 7d02130. It has not been independently reviewed. It uses a published unique-decoding theorem and a backward path argument closely related to [GMW Theorems 5.2 and A.2](literature-map.md). No priority claim or Fiat–Shamir guarantee follows.

## Claim and assumptions

Let Q=2013265921⁴, m=bn, ρ=1/b, b≥4, w≥1, and M_j=m/2^j, K_j=n/2^j for j=0,…,r with integral budgets and M_r=16 for the grid. Assume a valid public statement that is false for the AIR, distinct base coset points, the degree and scope bounds in the model, and a prover bound to total words before each relevant fresh uniform challenge. Fix its private randomness. Each query is an independent uniform starting index after the terminal coefficients. No independence between levels, signs, columns or shifted rows is assumed.

Let d=1/2−ρ, I=1 for the one-point protocol and 0 otherwise. For one ideal interaction the following upper bound holds under those assumptions.

    Pr[accept] ≤ min(1, (1 + m + I·m + Σ_{j=1}^r M_j)/Q + (1−d)^q)
               = min(1, (1 + (2+I)m − M_r)/Q + (1/2+ρ)^q).

The width and round count do not divide d. The AIR shift costs a factor of two in counting missing positions. The sum of field errors is a geometric length sum. The proof below labels borrowed and derived steps.

## 1. A common set for every close witness

**Published theorem.** [Ben-Sasson, Carmon, Ishai, Kopparty and Saraf, Theorems 1.2 and 1.7](https://www.math.toronto.edu/swastik/GS-FRI.pdf), unique branch. Fix an RS code V of length M, dimension K over E and fixed words U₀,…,U_l. At 0<d≤(1−K/M)/2, if more than M/Q of the uniform affine image is within d of V, then there are P₀,…,P_l of degree <K agreeing with their respective words on a common set of size ≥(1−d)M. A uniform coefficient vector gives uniform image because each fiber is a coset of the same kernel. This includes dependent or zero directions.

**Direct derivation (actual-coordinate lemma).** Let e=⌊dM⌋, so 2e<M−K+1, the minimum number of disagreements between codewords by the polynomial root bound. Draw a uniform vector a after fixing the words. Except with probability at most M/Q, the following holds simultaneously for every degree-<K polynomial P matching U₀+ΣaᵢUᵢ at ≥M−e points. There are polynomials Pᵢ of degree <K such that P=P₀+ΣaᵢPᵢ and every matching position is a joint match for the original tuple.

- If no joint approximation exists, the theorem's contrapositive bounds the probability of any such P by M/Q.
- Otherwise fix a joint approximation before the coin. It is componentwise unique by 2e<M−K+1. Its combination is close for every a and is the only possible close P. At each of at most e sites outside the joint match, the discrepancy is a nonzero affine form in a. It is either a nonzero constant or vanishes on exactly a 1/Q fraction. Union bound over those sites gives ≤e/Q.

The cases are determined before the draw. Take their maximum. There is no conditioning on a favorable projection and no union over all candidate agreement subsets. The last point matters because later messages can depend on a.

## 2. The good paths are one set

**Direct derivation.** Let S be all starting indices that would pass every local equality in the completed tables. Define S_j={i mod M_j : i∈S}. Every child has 2^j preimages in the original domain, so |S_j|≥|S|/2^j. The sets are correlated. Suppose |S|≥(1−d)m and none of the exceptional draws below occurred.

The terminal polynomial P_r has degree <K_r by the prescribed number of coefficients. The terminal word agrees with it everywhere. Suppose the child word at level j+1 agrees with P_(j+1) on S_(j+1). This is the induction hypothesis, not a promise by the prover. At y=x² the parent U_j determines the two words

    A(y)=(U_j(x)+U_j(−x))/2,
    B(y)=(U_j(x)−U_j(−x))/(2x).

They are independent of the sign chosen and fixed before β_j. For each y indexed by S_(j+1) at least one passing path checks A(y)+β_j B(y) against that child. Hence the true fold agrees with P_(j+1) at ≥(1−d)M_(j+1) points. Apply step 1 on the child domain, at cost M_(j+1)/Q, to get polynomials A*, B* of degree <K_(j+1) matching both words on all those sites. Then

    P_j(X)=A*(X²)+X B*(X²)

has degree ≤2K_(j+1)−1=K_j−1 and matches U_j at both signs above each such site. In particular it matches on S_j. This proves the induction to j=0. Each lemma event was defined on the incoming word and challenge alone, before the prover chose a child. The proof does not fix S before the draw or apply a theorem to a domain chosen afterward.

## 3. Optional mask

**Direct derivation.** For version 2 the initial word is already f. For version 3 fix f, the off-base z and the prover's v before γ. Put D(x)=(f(x)−v)/(x−z). The initial word is XD+γD. Step 1 for the pair (XD,D) on D₀ costs m/Q and recovers R,H of degree <n agreeing with XD,D on S. Since R−XH has degree ≤n and |S|≥m/2+n>n, R=XH identically. Thus H has degree ≤n−2 (or is zero) and v+(X−z)H has degree <n and agrees with f on S. Only z outside the domain and claim-before-mask ordering are needed. No repeated DEEP theorem or extra bit gain is assumed.

## 4. Recover the AIR statement

**Direct derivation.** The tuple (C,T₁,…,T_w) was fixed before α. Step 1 costs m/Q and gives polynomials C*,Tᵢ* of degree <n agreeing simultaneously on S. The witness for each trace column is determined by that column alone whenever one exists within d. Define these decoders immediately after the trace root, before any AIR weights. If any decoder fails, the hypothesized large S is already impossible outside the projection and fold exceptions. Any decoded trace polynomial has coefficients in F because ≥n distinct base samples with base values determine it by interpolation.

For a fixed decodable trace, falsity implies some required relation fails at some h∈H. Choose the first such relation and point deterministically before drawing the AIR weights. With Z=Xⁿ−1 define

    N(X)=Σ (aᵢ+cᵢsᵢ(X)) Rᵢ(T*(X),T*(ωX)) · (Z/Zᵢ)(X).

The coefficient of that relation's independent aᵢ in N(h) is nonzero. Indeed h is in its scope and Z has simple roots, so (Z/Zᵢ)(h)≠0. Thus the exceptional event N(h)=0 costs at most 1/Q. This argument does not condition on the later existence of C* or S. For example a CPU transition has numerator degree at most 2(n−1) and clearing its divisor adds one. The [VM identities](../../crates/vm/src/air.rs) use a separate product column, so multiplying an opcode by that column is still quadratic. A Fibonacci transition has numerator degree at most n−1, gains n−1 from its weight and one from clearing. The degree table in the [model](protocol-model.md) gives deg N≤2n−1, also deg(C*Z)≤2n−1 even for adaptively chosen C*.

The shift σ(i)=i+b mod m permutes the domain. For i∈S∩σ⁻¹S the verifier checks C at i and both required trace rows equal their decoded values. Clearing the nonzero divisors shows C*Z−N vanishes there. Counting gives

    |S∩σ⁻¹S| ≥ 2|S|−m ≥ (1−2d)m = 2n.

Hence C*Z=N identically. Evaluating at h contradicts N(h)≠0. This uses only the sampled sign for AIR consistency. No second AIR test or independent successor is assumed.

## 5. Probability accounting

**Conditional result.** Every bad event has the stated bound for each admissible prefix, so averaging conditional probabilities and union bounding is valid under adaptive prover messages. Outside their union, |S|<(1−d)m. Given completed tables, q independent indices with replacement all land in S with probability (|S|/m)^q. Shared openings do not change this event. The terminal check has no further error. This proves the claim. Rounding down the allowable integer number of mismatches at each level never weakens an implication because |S_j| is integral.

## 6. Comparators and constants

**Direct derivation A — [Phase 4](../phase4/soundness-analysis.md).** At t=(1−2ρ)/(4(w+1)), use w+1 affinely independent close projections or charge 1/Q for a proper affine subspace. Invert their coefficient matrix off the union of the error sets, costing η=(w+1)t. Unique trace decoding follows from 2η<1−ρ. The AIR fails at fraction ≥1−2η−(2n−1)/m outside its 1/Q cancellation. For version 3 two good masks recover D and XD off a union of twice their error fraction, so use s=t/(1+I) and charge I/Q. Otherwise s=t.

For clarity, the old distance recurrence takes ε=s/(10r) and δ=9ε. At incoming distance >a with ε<a≤s, suppose L≥2 challenges have folds within a−ε of codewords. Two codewords determine an affine family. Every third lies on it because three agreement sets overlap on fraction ≥1−3(a−ε)>ρ. At more than fraction a of child sites the decoded even/odd pair differs from the input pair, or it would reconstruct an input approximation within a. Each such site disagrees for ≥L−1 challenges. Thus a(L−1)<L(a−ε), so L<a/ε≤10r. Charge 10r/Q per fold, including L<2. With ≤δ failing starting positions the child differs from the true fold on fraction ≤δ by equal fibers. The next distance exceeds a−ε−δ. After r steps this contradicts terminal distance zero. Thus the old total is capped at one with terms (2+I+10r²)/Q and (1−δ)^q.

**Direct derivation B — isolate joint decoding.** Replace only the initial affine span step by BCIKS. Set t=η=(1−2ρ)/4, projection cost m/Q. Keep the old mask, ε, δ and folding argument. The AIR lower bound still exceeds δ and 1−3s>ρ. This separates the width gain from the path gain.

**Conditional result C — revised GKL Corollary 6.** In step 1 for the initial tuple only, substitute the [November 28 normalized implication](literature-map.md). For λ=(n−1)/m, Δ=1−λ, h=1/16, use max(dm/Q,2Δmw/(9λh³Q)). The first term handles incidental cancellations. The second applies when no common witness exists. The grid checks λ≤(1−d−h)³ and 27h³λ≤1. This preserves d but introduces w in the probability. All child and mask terms still use BCIKS. The ambiguous early Theorem 6 is not used.

## 7. Independent elementary cross-check

**Direct derivation D.** Set d'=min(1/2−ρ,(1−ρ)/3), e=⌊d'M⌋. Then 3e<M−K+1 and Q>e+1. We prove step 1 at this radius with exception ≤(e+1)/(Q−1), independent of width.

On a line of coefficient vectors with L≥2 close points, interpolate their unique decoded polynomials affinely from two of them. At a third close point the predicted and actual polynomials coincide on ≥M−3e≥K sites, hence everywhere. Let J count sites where the received and predicted affine functions on the line are distinct as polynomials in the line parameter. Each such site disagrees at ≥L−1 of the L points. Thus J(L−1)≤Le. If L>e+1 then J≤e by integrality, making the entire line close.

If some coefficient vector is far, partition all other vectors by lines through it. Each has at most e+1 good points. The good fraction is ≤(e+1)(Q^l−1)/((Q−1)Q^l). Otherwise every vector is close. Its unique decoder is affine on every line by the same three-point argument. Subtract its value at zero to get a homogeneous map. The midpoint identity and invertibility of two give additivity, hence linearity over E. Its coefficients give a tuple of candidate polynomials. At each site where the tuple fails to agree, a random combination disagrees with probability ≥1−1/Q. Since the expected mismatch count is ≤e, there are ≤eQ/(Q−1)<e+1 bad sites. This gives a common witness. Incidental cancellations cost ≤e/Q as before. Substitute the resulting bound separately for every occurrence of step 1 with its own length. At b=4 this recovers d=1/4 without invoking a published gap. At b=8,16 it uses the smaller radius d'. No originality is asserted.

## Review boundary

**Unresolved.** This reasoning needs independent review of the AIR fidelity and polynomial degree inventory, the ideal-oracle abstraction and the passage to computational commitments and Fiat–Shamir. List-decoding radii can admit multiple witnesses and the argument would need a new way to fix the trace before the weights. Neither simulations nor the [numerical grid](../results/phase5/joint-proximity.csv) settle those questions.
