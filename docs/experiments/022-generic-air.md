# 022 · Can one verifier handle two families of pair constraints?

The research-only air2 module supports 1–64 independent pairs of height n with public initial and final rows, Fibonacci (b,a+b) or quadratic (a²+b,a). Rule supplies transition evaluation and degree. Statement fixes dimensions, boundary data and configuration. Witness generation is separate. No arbitrary constraint compiler.

Each column interpolates to degree ≤ n−1. For transition degree d, divide the residual by (Xⁿ−1)/(X−last), yielding degree ≤(d−1)(n−1). Each endpoint quotient divides by its own linear factor, degree ≤n−2. Thus the maximum is n−2 or n−1. The 4n coset avoids all poles and supports products through 2(n−1). The honest projected pair and weighted sum of six quotients per instance fit the existing strict degree bound n. Each binary fold halves the bound with ceiling, ending at ≤4 coefficients for 16 evaluations.

AIR2 binds rule, dimensions, endpoints and ordered pair roots before sampling independent projection weights and constraint coefficients. Two more commitments bind the projected pair and aggregate quotient before coordinate-wise FRI. At each of 32 sampled positions authenticate each pair and its successor and check the projection and quotient against FRI's authenticated side. The prover batches denominator inversions and uses periodic powers. The typed verifier uses direct powers and inversions. The AIR2 envelope prefixes roots to a version-2 inner encoding, with no v1 decoder changes. No untrusted-byte AIR2 parser, extension challenges, masking or formal security analysis. Projection cancellations and random constraint batching need analysis.

The integer oracle checks both recurrences at n=2,16,512. Altered statements, witnesses and openings fail. Ten alternating CPU blocks at n=4096 with eight workers compared previous FFT and bridge. Median ms for Fibonacci width 2 were 7.290 → 7.022 and width 8 were 12.688 → 12.214. Quadratic 7.217 → 7.082 and 13.601 → 12.751. Encodings matched across FFTs (260560 and 348208 bytes). Descriptive smoke test only. Accept as a scoped framework, retain v1 as the reference.

```sh
cargo test -p stark-core --release --features research --lib pair_oracle
sh benches/phase2/wide.sh
python3 benches/phase2/wide.py 022-check 12 2,8 10 cpuold cpu
```

See [methods and units](../phase-2-reproduction.md) and [raw observations](../results/phase2/).
