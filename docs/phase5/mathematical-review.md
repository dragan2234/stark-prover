# 051 · Second derivation of the interactive bound

This is an AI-assisted reconstruction at fa66ac7 using the same repository and conversation. It is neither independent external peer review nor a kernel proof. The [historical derivation](joint-proximity.md) is unchanged. Status labels refer to the mathematics of the specified oracle game only. The [dependency register](proof-dependencies.md) identifies the interface to the Lean pilot.

## R1 · Code geometry — VERIFIED BY DIRECT DERIVATION

Let D have M distinct elements of a field E, with 1≤K≤M. Write V for evaluations of polynomials of degree <K, including zero. If P≠R then P−R is nonzero with degree at most K−1. Each distinct root divides out one linear factor, so at most K−1 evaluations agree. Conversely take zero and the product of X−x over K−1 chosen points, using 1 for the empty product. They disagree exactly M−K+1 times. This also checks K=1 and K=M. Relative minimum distance is (M−K+1)/M.

At real radius d put e=⌊Md⌋. At least (1−d)M agreements means at least M−e. If d≤(1−K/M)/2 then 2e≤M−K<M−K+1. The disagreement set of two candidate polynomials lies in the union of their two error sets against the received word. Hence two candidates in this ball are equal. This proof also works with a zero candidate.

## R2 · BCIKS — VERIFIED BY PUBLISHED THEOREM

Checked the [July 7, 2020 author PDF](https://www.math.toronto.edu/swastik/GS-FRI.pdf), Theorem 1.2 on printed page 3 and Theorem 1.7 on page 5. Their n,k,q are M,K−1,Q. The evaluation set is any M-element subset of the finite field, so M≤Q. The rate is (k+1)/M. Theorem 1.2 gives an all-or-at-most-ε dichotomy on each affine space for 0<d<1−√ρ. The unique interval includes its upper endpoint (1−ρ)/2 and uses ε=M/Q. Above it the paper gives K²/((2 min(1−√ρ−d,√ρ/20))⁷Q). We never invoke this latter regime.

Theorem 1.7 adds simultaneous agreement for the offset and all directions on ≥(1−d)M sites when the close fraction is **strictly greater** than ε. In the unique interval the maximal domain and witnesses are unique. For fixed U₀,…,U_l and uniform a∈E^l the pushforward to U₀+span(U₁,…,U_l) is uniform since every fiber is a translate of the kernel. No rank assumption. In the singleton case closeness gives the witness directly with zero directions. Here Q=p⁴, D_j⊂F_p⊂E, K_j/M_j=ρ, and 0<1/2−ρ≤(1−ρ)/2<1−√ρ for the grid. This covers child dimensions down to one. Without joint agreement the close fraction is at most M/Q, including equality.

## R3 · The actual-coordinate event — VERIFIED BY DIRECT DERIVATION

For a fixed pre-coin tuple call a draw bad if **some** close polynomial P for its mixture cannot be decomposed into degree-<K witnesses agreeing with every input on **all** sites where P matches. If there is no common approximation within e errors, R2 bounds bad draws by M/Q. Otherwise choose a common tuple before the draw. By R1 its mixture is the only close P for every draw. A site outside its joint agreement has nonzero discrepancy vector. The affine discrepancy has either no root or exactly Q^(l−1) roots, by solving for one active coefficient after fixing the others. There are at most e such sites. Thus bad probability ≤e/Q in this other case. The cases partition prefixes, so use the maximum. This step is necessary because a shared set of the right size alone need not contain the accepted sites.

## R4 · Backward induction — VERIFIED BY DIRECT DERIVATION

Write D_j={g^(2^j) R^(2^j i)} with R of order m and g the coset offset. The powered generator has order M_j=m/2^j. At j<r, M_j is even and its half power is −1 in odd characteristic. Squaring identifies exactly the two signs, sends index i to i mod M_(j+1) and is onto. A fixed level-j index therefore has exactly 2^j original preimages.

First fix an entire pre-query conversation. Define S using only the prescribed local equalities of the bound words. For a level-j point write S_j for the image of S there. Counting yields |S|≤2^j|S_j|. If |S|≥(1−d)m, all S_j retain that density. No randomness of S is needed. The truncated terminal coefficients define P_r of degree <K_r even when every coefficient vanishes. Their evaluation matches the terminal word throughout S_r.

Induct downwards. Assume the child matches P on S_(j+1). Before β_j the parent U determines A=(U(x)+U(−x))/2 and B=(U(x)−U(−x))/(2x) on y=x². Replacing x by −x leaves both unchanged. For each child in S_(j+1), a passing path equates the true fold A+β_j B to the child and thus to P. R3 applies on the entire child domain. Outside its bad event we get A*,B* matching both words there on every site of S_(j+1). Then A*(X²)+XB*(X²) has degree at most 2(K_(j+1)−1)+1=K_j−1 and takes values A±xB=U(±x) above those sites. This includes S_j. The induction does not require checking AIR at both signs.

The risk of circularity is the dependence of P and S on β_j. R3 excludes failure for **all** such P at once and uses no sampled subset in its definition. Thus the bad event is measurable immediately after β_j, although its consequence is used after later commitments. One must not condition the challenge distribution on S. No independence of local checks is used.

## R5 · One-point mask — VERIFIED BY DIRECT DERIVATION

Treat D=(f−v)/(X−z) as a table until polynomiality is established. Fix f,z,v before γ with z outside D₀. For protocol 3, R4 gives a close polynomial for XD+γD. R3 at length m gives R,H matching XD,D on S. The polynomial R−XH has degree ≤n and ≥m/2+n>n roots. Hence R=XH, so H is zero or has degree ≤n−2. Then v+(X−z)H matches f on S and has degree <n. No claim about f off S or the meaning of v for an arbitrary table is required. Protocol 2 skips this event.

## R6 · AIR count and degrees — VERIFIED BY DIRECT DERIVATION

The projection tuple is fixed before α. Apply R3 to the witness for f, obtaining C* and all Tᵢ* matching on S. By R1 each Tᵢ* must be its column's unique decoder defined from the trace alone. Interpolation on n matching base points over F yields base coefficients. If any trace decoder fails, a large S outside the preceding exceptions is impossible. Otherwise the following inventory applies to decoded inputs even when the trace is invalid.

Let a program have P instructions and let N=n−1. Substitution X↦ωX preserves the degree ceiling N. Each row column has degree ≤N. In the table, the last column includes both the random weight and multiplication by Z/Z_scope, with Z=Xⁿ−1.

| Source and group | Count | Residual degree ≤ | Weight degree ≤ | Clearing degree | Total ≤ |
|---|---:|---:|---:|---:|---:|
| Fibonacci recurrence | 2 | N | N | 1 | 2n−1 |
| Fibonacci endpoints | 4 | N | 1 | N | 2n−1 |
| VM binding | P+23 | 2N | 1 | 0 | 2n−1 |
| VM CPU | 15 | 2N | 1 | 0 | 2n−1 |
| VM control | 5 | 2N | 1 | 0 | 2n−1 |
| VM transitions | 11 | 2N | 0 | 1 | 2n−1 |
| VM first, last, deadline | 11+9+1 | N | 1 | N | 2n−1 |

Recounted [Fibonacci](../../crates/core/src/fibonacci.rs), [VM](../../crates/vm/src/air.rs), [VM scopes](../../crates/vm/src/polynomial.rs) and [weights](../../crates/core/src/quartic.rs). Binding uses P fetch bits, sum and address, ten opcode and eight destination equalities and three operand/target equalities. Only bit checks and selector times register require degree two there. CPU uses ten bit checks, opcode sum, halt bit, halted fetch, product and result. The result uses a separate product column. Control uses four zero/inverse checks and a branch decision. Transitions use clock, halt, PC and eight guarded writes. Branch and write intermediates are columns. Substituting their definitions recursively would give the wrong inventory. Total VM count is P+75.

Choose a failed scoped relation and trace point h deterministically from the decoded trace before weights, assuming no valid witness for the statement. Its constant draw has nonzero coefficient in the cleared numerator N_air(h), since the residual is nonzero and the root of Z is simple. Thus cancellation costs ≤1/Q. Independently of when C* is chosen, C*Z−N_air has degree ≤2n−1. For σ(i)=i+b mod m the preimage of S has size |S|. Inclusion-exclusion gives |S∩σ⁻¹S|=2|S|−|S∪σ⁻¹S|≥2|S|−m≥2n. At all these indices the local check sees decoded current and successor rows and decoded C. The domain avoids Z's roots. Clearing gives ≥2n distinct zeros. The resulting identity evaluated at h contradicts noncancellation. No extra independent coin is attributed to the shift.

## R7 · Bound — CONDITIONALLY VALID

Assume exactly the [oracle model](protocol-model.md), including faithful AIR semantics and a fixed false statement. Fix private randomness. At each draw, for each prior history, the relevant tuple is fixed. Average each conditional bound over histories before summing. The AIR event is empty for undecodable traces. Projection costs m/Q, the optional mask I·m/Q and the folds Σ M_j/Q for j=1,…,r. Since M_(j−1)−M_j=M_j, this sum telescopes to (m−M_r)/Q. Terminal membership costs zero. Outside the union a large S is impossible. For each completed prefix at most |S|^q of m^q ordered query vectors can pass. Sampling with replacement includes repeated indices. Thus

    Pr[accept] ≤ min(1, (1+(2+I)m−M_r)/Q + (1/2+ρ)^q).

This also holds after averaging private randomness. For integral meetings at the threshold, the contradiction uses ≥2n roots against degree ≤2n−1. No extra slack is needed. This calculation cannot charge ideal bounds to deterministic transcript hashes.

## R8 · Elementary substitute — VERIFIED BY DIRECT DERIVATION

Set d'=min(1/2−ρ,(1−ρ)/3), e=⌊d'M⌋. Assume odd characteristic, Q>e+1, l≥1 and 3e<M−K+1. On any line with L≥2 close parameters interpolate an affine polynomial-valued map from two decoders. Each third decoder agrees with that map on ≥M−3e≥K positions, hence identically. At each of J sites where the two affine functions of the parameter differ, at most one parameter cancels. Thus J(L−1)≤Le, giving J≤e for L>e+1. In this case every point on the line is close.

Through a far vector there are (Q^l−1)/(Q−1) lines partitioning the remaining vectors. At most e+1 good points per line gives good fraction ≤(e+1)/(Q−1). With no far vector, the unique decoder is affine on every line by the same argument. Subtract its value at zero. Homogeneity along lines through zero and the midpoint identity give additivity by multiplying by two. Hence it is linear. The original affine map yields component polynomial witnesses. At a failed site their combination disagrees with probability ≥1−1/Q. Expected mismatch count ≤e forces ≤eQ/(Q−1)<e+1 joint failures, hence at most e. The R3 incidental cancellation argument costs ≤e/Q. This proves the alternative at d', also when e=0. The shift still works since d'≤d.

Prior work includes [BCIKS §§4–6](https://www.math.toronto.edu/swastik/GS-FRI.pdf) on line and affine agreement and [Ben-Sasson, Carmon, Haböck, Kopparty and Saraf, Theorem 1.3](https://www.math.toronto.edu/swastik/rs-proximity-gaps-2025.pdf) on joint line distance with an a/(a−1) loss for a close parameters under their additional range and size hypotheses. That theorem does not directly justify the entire small-radius case. No originality claim.

## Clarifications and limits

**REQUIRES CLARIFICATION.** In historical §4 the sentence about an undecodable trace lists projection and fold exceptions only. For version 3 the sufficient exclusion also includes the mask exception. Use “outside the projection, optional mask and fold exceptions.” The final bound already charges that term. In §7 the midpoint argument uses invertibility of 2, so keep the odd-characteristic hypothesis. The old comparison in §6A uses the [Phase 4](../phase4/soundness-analysis.md) schedule, whereas §6B changes the joint decoding input alone. These are comparison calculations, not premises of R7.

**UNRESOLVED.** No external review, hash extraction theorem, computational commitment loss, Fiat–Shamir reduction, arbitrary AIR semantics theorem or extension to nonunique decoding follows from this reconstruction. The alternate GKL display ambiguity remains outside the proof. No incorrect numerical term was identified in the central conditional claim.
