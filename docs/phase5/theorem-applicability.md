# Applicability to the Rust oracle model

Read the [numbered source statements](literature-map.md) and [protocol correspondence](protocol-model.md) together. **Direct derivation** covers these hypothesis checks. APPLICABLE concerns a specified mathematical step under ideal coins, never an executable security level.

| Result | Status | Hypotheses tested against the implementation |
|---|---|---|
| BCIKS 1.2 and 1.7 unique branch | APPLICABLE | D_j⊂E distinct, M_j≤Q, degree K_j−1, rate 1/b. Use d=1/2−1/b>0 for b>2, below (1−ρ)/2. Fixed C,T before w independent coefficients. A,B fixed before one β. Uniform image follows from equal kernel fibers. Covers dependent columns and the offset. |
| BCIKS 1.7 list branch | CONDITIONALLY APPLICABLE | For (1−ρ)/2<d<1−√ρ the same affine input qualifies with the larger ε_J in the map. Multiple witnesses prevent our unique decoder step. No list-based protocol bound here. |
| GKL November 5 Theorem 6 | UNRESOLVED | Nonzero coset and w≥1 hold. h=1/16 and d=1/2−ρ satisfy both restrictions on this grid. The last display omits the offset. No use of that ambiguous conclusion. |
| GKL November 28 Theorem 6 | UNRESOLVED | Arbitrary linear code, maximal agreement domains and affine coins fit. The size/probability notation differs between statement and proof. We do not use that display. |
| GKL November 28 Corollary 6 | APPLICABLE | Use the explicit normalized implication for the initial projection. Δ=1−ρ+1/m, λ=ρ−1/m>0. h=1/16 works since ρ^(1/3)+1/16≤1/2+ρ at ρ=1/4,1/8,1/16. Width costs probability. Avoid λ=0 on dimension-one terminal codes. |
| GMW 5.2 and A.2 | CONDITIONALLY APPLICABLE | Multiplicative coset, K≤M/2, factors 2 with product dividing m, uniform query paths and full terminal membership fit. Powers=(1,β) and Gen=(1,α₁,…,α_w) need MCA for the chosen radius. Implicit batch oracle is fixed by inputs and coins. Checking its openings is equivalent to local batching there. Terminal coefficients define a full valid table. Extra AIR and optional quotient need their own argument. |
| BBHR Theorem 2 | NOT APPLICABLE | Rate and smooth group after rescaling fit the smooth remark for initial K>16. Odd characteristic excludes the binary additive statement. Truncated schedule and mixed AIR require separate proof. |
| DEEP-FRI 5.5 | NOT APPLICABLE | Only one off-domain claim, no repeated affine responses, incompatible initial degree and stopping schedule. No list-size substitution remedies that. |
| Diamond–Gruen 3.1 | NOT APPLICABLE | Our random map outputs a scalar word from w+1 rows. It does not take a line of two interleaved arrays. |
| Ben-Sasson et al. 2025 1.3 | CONDITIONALLY APPLICABLE | A binary fold is a line on the child domain. Need Δ/3≤γ≤Δ/2−1/M_child and integer a satisfying the map. At b=4, γ=1/4 is strictly below Δ/3. Even when eligible this gives pair distance with loss, not path inclusion. |
| Chiesa et al. 2026 1.1 | NOT APPLICABLE | Q and domains fit but no pair of independent random slope and intercept per binary mix. The DEEP slope is fixed. |
| Fiat–Shamir or concrete claims | UNRESOLVED | All pre-draw conditioning arguments need independent ideal coins. No hash-to-interaction theorem is applied. |

## Accounting before the path argument

**Conditional result.** For a fixed tuple with no simultaneous decoding at radius d, BCIKS charges M/Q for a close projection. With a joint witness, a coordinate outside the common agreement set cancels with probability ≤1/Q because its discrepancy is nonzero affine in the new coins. A union over ≤dM such coordinates costs ≤dM/Q. Uniqueness identifies every nearby codeword with the mixed witness. The cases depend only on the pre-draw tuple, so charge the maximum M/Q. This is an agreement-set guarantee for the actual draw, not a posterior distribution conditioned on closeness.

At n=4096, b=4, the initial charge is 16384/Q, the ten binary folds cost (8192+…+16)/Q=16368/Q and terminal membership costs zero. An independent AIR cancellation costs 1/Q. Thus the protocol 2 exception budget is 32753/Q. Protocol 3 also needs a line on m points, adding 16384/Q. See the [full derivation](joint-proximity.md) for why the same surviving fraction propagates without assuming independent layers. The older distance argument remains valid as a weaker fallback.
