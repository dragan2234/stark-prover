# The oracle experiment at 7d02130

**Direct derivation from code.** This model covers the built-in Fibonacci and CPU AIRs for valid public inputs and experimental versions 2 and 3. The generic Air trait alone promises no degree bound. Lowercase n is padded height, m=bn, w is row width, q counts queries and Q is field size.

## Objects and code correspondence

| Object | Mathematical meaning | Rust path and symbol |
|---|---|---|
| F and E | F=F_p, p=2013265921, E=F[u]/(u⁴−11), Q=p⁴. Base points embed as constants. | [field](../../crates/field/src/field.rs) GENERATOR, [extension](../../crates/field/src/ext4.rs) BabyBearExt4, [field proof](../phase4/extension-fields.md) |
| Domain | g=31, R=g^((p−1)/m), ω=R^b. D₀=g⟨R⟩, x_i=gR^i, H=⟨ω⟩. D_j is D₀ raised to 2^j. | [config](../../crates/core/src/config.rs) StarkConfig::domain, [domain](../../crates/polynomial/src/domain.rs) new, point, square |
| Trace | T₁,…,T_w are arbitrary F-valued words on D₀. Honest columns interpolate H then extend to D₀. | [quartic](../../crates/core/src/quartic.rs) PublicInputs and [CPU](../../crates/vm/src/polynomial.rs) CpuAir, identities, leaf |
| Code | V_j=RS_E(D_j,K_j) with degree strictly below K_j=n/2^j and M_j=m/2^j points. Rate ρ=1/b throughout. | [experimental](../../crates/core/src/experimental.rs) fold_layer, interpolate, verify |
| Transcript | Public statement, dimensions and parameters are bound before roots and field draws. | [challenges](../../crates/core/src/challenge.rs) bind, draw, query and [transcript](../../crates/core/src/transcript.rs) field, index |
| Composition | C is an arbitrary E-valued word committed after AIR weights. Verifier checks a rational identity at the sampled sign. | quartic Weights::draw, sum, point, evaluate |
| Projection | f=C+Σ αᵢTᵢ with w free E coefficients, never a power sequence. | experimental projection, mix |
| Optional mask | z outside F, claim v, then γ, g₀=(X+γ)(f−v)/(X−z). | [deep](../../crates/core/src/deep.rs) outside, transform, Mask::bind, apply |
| Paths | Sample i, open both signs at each layer plus trace successor i+b mod m. | experimental queries, positions, trace_positions, prove, verify |

The group order p−1=15·2²⁷ supports m up to 2²⁷. The generator lies outside the power-of-two subgroup, so all divisors below are nonzero on D₀. The config requires powers of two n,b≥2, 1≤q≤256, m≤max_domain≤2²⁷ and power-of-two final_size between b and min(max_domain,1024). Defaults are b=4, q=32, final_size=16, max_domain=2²². The grid holds the last two fixed. The legacy config version field stays 1. The separate mode selects the protocol and path encoding.

## Order of play

1. Bind the experimental domain tag, AIR, version, settings, counts and statement. Fibonacci has w=2, six residuals and public endpoints. VM binds decoded program, exact instruction limit L and register endpoints, with n the next power of two ≥L+1 and w=37+program length. The 16-limb VM leaf is a row digest, not w. Commit all T together.
2. Draw independent pairs (aᵢ,cᵢ) in E per residual. For Z=Xⁿ−1, end h=ω^(n−1), the checked C(x) equals Σ(aᵢ+cᵢsᵢ(x))Rᵢ(T(x),T(ωx))/Zᵢ(x). Commit C, then draw α. In the following table degrees refer to polynomial inputs of degree <n. Bounds include invalid traces.

| Scope | Zᵢ | sᵢ | max degree of weighted residual times Z/Zᵢ |
|---|---|---|---:|
| Fibonacci linear step | Z/(X−h) | X^(n−1) | 2n−1 |
| CPU quadratic step | Z/(X−h) | 0 | 2n−1 |
| All rows, at most quadratic | Z | X | 2n−1 |
| Linear endpoint or deadline j | X−ω^j | X | 2n−1 |

3. Protocol 2 starts FRI with f. Protocol 3 draws z uniformly in E outside F, receives v before γ and starts with g₀. The prover computes v using every b-th sample. A dishonest prover may choose v adaptively. No AIR evaluation at z occurs.
4. For each fixed incoming word U on D_j and y=x², form A(y)=(U(x)+U(−x))/2, B(y)=(U(x)−U(−x))/(2x). Draw β_j and compare A+β_jB to the next word. The prover may choose that word after β_j. Bind each intermediate root before the next draw. Stop after r=max(1,log₂(m/final_size)) folds. The prover binds exactly K_r canonical E coefficients. Horner evaluation defines a terminal codeword at every position. The honest IFFT degree check is not an assumption on the prover.
5. Sample q indices independently with replacement in the ideal model. At round j the selected index is i mod M_j, the pair begins at i mod M_(j+1), and its partner differs by M_(j+1). The fold must equal the selected child value. Check C only at i using T_i and T_(i+b mod m), since x_(i+b)=ωx_i. Reconstruct both initial signs for folding. Independent paths and shared frontiers authenticate the same required values.

## Conditional model

Assume a fixed false statement, faithful AIR semantics, fixed total oracle tables at each commitment, binding canonical openings including VM prehashes, and fresh independent verifier coins conditional on each prefix. Prover private randomness can be fixed. Malformed openings reject. A passing position means all its prescribed equalities hold in those tables. Withholding any opening only reduces acceptance.

The executable uses deterministic BLAKE3, rejection of noncanonical limbs and a low-bit index mask. Uniform raw draws would give uniform samples, but hashing the transcript is not the ideal interaction. **Unresolved** — binding costs, oracle extraction, adaptive hash queries, grinding, many proofs and a formal Fiat–Shamir reduction. No security bits are inferred.
