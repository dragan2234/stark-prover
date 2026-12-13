# Experiment 002 — Reusing domain powers in composition

## Scope

The starting point is [Experiment 001](001-batch-inversion.md) with 1,024 products per Montgomery batch. Its historical million-row medians were 812.139 ms for composition and 5,684.402 ms for proving. The comparisons below use new controls from the same optimized executable as the candidates. O is the original scalar loop, A is Experiment 001, and B through D change the way the prover computes the two domain powers.

No cryptographic setting selects an implementation. The transcript, proof encoding, trace generator, FFT, FRI and verifier checks are unchanged. The verifier still computes powers directly at isolated queries.

## Why the powers can be streamed

Let the trace length be $n$, blowup $b$, extended size $N=bn$, coset offset $s$ a nonzero field element and $r$ a primitive root of order $N$. The [domain iterator](../../crates/polynomial/src/domain.rs) yields $x_i=sr^i$ in natural order. Define $u_i=x_i^n$ and $v_i=x_i^{n-1}$. Then

$$
u_0=s^n,\qquad u_{i+1}=u_i r^n,\qquad
v_0=s^{n-1},\qquad v_{i+1}=v_i r^{n-1}.
$$

Two setup exponentiations give $v_0$ and $r^{n-1}$. Multiplying those by $s$ and $r$ respectively also gives $u_0$ and $r^n$. Exact field arithmetic introduces no drift. Recurrence state starts once per domain and advances once per consumed point, including across chunk boundaries.

Since $r$ has order $bn$, $r^{nk}=1$ if and only if $b$ divides $k$. Thus $r^n$ has exact order $b$. The nonzero factor $s^n$ preserves this period. The vanishing evaluation $h_i=Z_H(x_i)=u_i-1$ repeats with exactly the same period. The boundary factors $x_i-1$ and $x_i-\ell$, with $\ell$ the last trace point, still depend on the individual point. The transition vanishing polynomial $h_i/(x_i-\ell)$ cannot generally be read from that table alone. Since $n-1$ is odd and $N$ is a power of two, $r^{n-1}$ has order $N$. A short periodic table for $v_i$ would therefore be incorrect.

These identities hold for every supported length and nonzero offset. Quotient evaluation still requires a coset disjoint from the trace subgroup. If an offset produces an intersection, the product inversion fails with the same error as the direct path. No attempt is made to divide by zero.

## Implementations

[Composition::evaluations_with_powers](../../crates/core/src/composition.rs) selects the strategy before the shared chunk loop. Each chunk first generates the vanishing factors and batch products. Its second pass uses the corresponding high powers for the degree shifts. The two streams retain separate positions and stay aligned even for partial chunks. The composition weights, quotient scaling and next-row indexing are shared.

| Method | Vanishing evaluation | Degree shift | Inversion strategy |
| --- | --- | --- | --- |
| O | Direct power | Direct power | Individual inverse per point |
| A | Direct power | Direct power | Experiment 001 batches |
| B | Stream $u_i$ and subtract 1 | Stream $v_i$ | Same as A |
| C | Table of $b$ values of $h_i$ | Stream $v_i$ | Same as A |
| D | Same table | Recover $x_i^{-1}$ from augmented batch | Same batch count as A |

For D let $d_i=h_i(x_i-1)(x_i-\ell)$. The inverse of $d_i$ alone does not directly supply $1/x_i$. Instead batch $x_i d_i$ and write $w_i=(x_i d_i)^{-1}$. Then

$$
x_i w_i=d_i^{-1},\qquad
(h_i+1)d_i w_i=x_i^{n-1}.
$$

This recovers both required values without another Fermat inversion. D recomputes $d_i$ in the second pass to avoid a second product buffer. It is mathematically valid but pays for extra multiplications.

### Operation and storage accounting

The direct variants call the field power routine $2N$ times for the domain. B, C and D call it twice per domain. This excludes exponentiation within Fermat inversion. At the largest workload O uses 4,194,304 inversions and A through D each use 4,096. Thus the optimized count of **two domain powers** still entails 4,098 total calls to the field power routine during composition when inversion is included.

Let $L(e)$ be the bit length of $e$ plus its population count. [BabyBear::pow](../../crates/field/src/field.rs) performs one square per bit and one accumulator multiply per set bit, including the final square. Counts below describe Rust field operations, not machine instructions. With $K$ inversions the common multiplication budget is

$$
28N + K L(p-2) + 3(N-K).
$$

The 28 per point comprise one iterator update, two product multiplications, seven reciprocal-scaling multiplications, six quotient multiplications and twelve composition weight multiplications. The batch term vanishes for O. The extra counts include final iterator advances even when the resulting state will no longer be used.

| Method | Additional field multiplications beyond common budget | Extra heap payload vs A for power handling |
| --- | ---: | ---: |
| O, A | $N(L(n)+L(n-1))$ | 0 |
| B | $2L(n-1)+2+2N$ | 0 |
| C | $2L(n-1)+2+b+N$ | $4b$ bytes |
| D | $2L(n)+b+6N$ | $4b$ bytes |

B needs only constant-sized recurrence state. C and D allocate one table of 16 bytes at blowup four, at most 4 KiB at the supported maximum of 1,024. All three retain the same 16,380-byte batch scratch payload as A when the extended domain has at least 1,024 points. These figures exclude vector metadata, allocator rounding and the common output. O uses no batch scratch. Process RSS measures the entire proof and cannot resolve a 16-byte change.

Eliminating repeated domain exponentiation replaces $O(N\log n)$ domain-power work with $O(N+\log n)$ for B and $O(N+b+\log n)$ for C and D. This treats fixed-field inversion cost separately. The full prover still has $O(N\log N)$ complexity and $O(N)$ memory.

## Benchmark design

- Apple M1 Pro, 16 GiB unified memory, macOS 26.2, ARM64, rustc 1.98.1, LLVM 22.1.8. Cargo optimized bench profile, no custom compiler flags. All variants run sequentially with the same binary on one CPU thread. No SIMD or parallelism was added.
- The [Rust harness](../../benches/domain_powers.rs) generates the trace from (1,1), then times proving with default configuration. The composition timer includes setup, table generation, batch inversion, evaluation and temporary cleanup. The total timer includes witness validation and prover cleanup. It excludes trace generation, verification, encoding, proof hashing and process startup. Every run verifies its proof and checks its digest against the pre-Experiment 001 reference.
- A [Python driver](../../benches/run_powers.py) starts a fresh process per proof with macOS time -l to record peak resident bytes. The pilot tests A through D at 65,536 rows, reversing order on alternate passes. One warmup per method precedes three measured passes. The two smallest pilot composition medians advance.
- At each of four trace lengths, one warmup block precedes ten measured blocks. Odd blocks run O, A, B, A, C. Even blocks run C, A, B, A, O. Each finalist has an adjacent A control, alternating which comes first. Both use the same O control in the same block for cumulative comparisons. O is not always adjacent. The order reversal balances but cannot eliminate temporal noise.
- Raw files retain warmups (pair 0). No measured outlier is dropped. The candidate column identifies the paired comparison, position is within its pair, times are nanoseconds and RSS is bytes. Operation columns use the cost model above. Ranges in tables show **median [minimum, maximum]**. Savings, speedups and reductions are separate medians of paired differences, ratios and percentage reductions. A win means strictly less elapsed time. Percentages can differ from arithmetic on displayed medians.

See [pilot observations](002-pilot.csv) and [paired observations](002-paired.csv).

### Pilot at 65,536 rows

| Method | Composition ms | Prove ms | Peak MiB |
| ---: | ---: | ---: | ---: |
| D | 9.515 [9.512, 9.555] | 309.047 [307.711, 309.509] | 57.94 [57.45, 58.94] |
| C | 8.751 [8.675, 8.836] | 307.346 [307.237, 309.059] | 57.41 [57.27, 57.48] |
| B | 8.905 [8.756, 9.075] | 307.562 [306.263, 307.958] | 57.47 [57.27, 58.12] |
| A | 39.857 [39.691, 39.996] | 338.999 [338.063, 340.172] | 57.45 [57.28, 57.47] |

### Paired runs

| Rows | Method | Composition ms | Prove ms | Peak MiB |
| ---: | ---: | ---: | ---: | ---: |
| 4,096 | O | 4.087 [4.036, 4.160] | 22.604 [22.518, 22.752] | 6.00 [5.84, 6.11] |
| 4,096 | A for B | 1.870 [1.849, 2.894] | 20.343 [20.127, 43.422] | 5.95 [5.84, 6.11] |
| 4,096 | B | 0.560 [0.553, 0.608] | 19.061 [18.884, 19.769] | 6.06 [5.84, 6.27] |
| 4,096 | A for C | 1.876 [1.843, 1.968] | 20.345 [20.173, 44.217] | 5.98 [5.83, 6.23] |
| 4,096 | C | 0.552 [0.544, 0.580] | 19.032 [18.732, 19.248] | 6.02 [5.88, 6.30] |
| 65,536 | O | 75.436 [75.142, 77.483] | 373.785 [371.372, 418.508] | 57.37 [57.23, 57.48] |
| 65,536 | A for B | 39.579 [39.407, 39.907] | 338.108 [335.971, 352.397] | 57.38 [57.28, 58.98] |
| 65,536 | B | 8.814 [8.714, 8.950] | 307.572 [305.865, 310.082] | 57.47 [57.28, 59.27] |
| 65,536 | A for C | 39.484 [39.403, 40.155] | 337.628 [336.086, 339.393] | 57.45 [57.27, 59.30] |
| 65,536 | C | 8.726 [8.657, 9.269] | 307.226 [305.349, 309.178] | 57.46 [57.25, 59.38] |
| 262,144 | O | 322.251 [321.143, 323.573] | 1531.799 [1522.227, 1568.098] | 222.56 [221.11, 227.23] |
| 262,144 | A for B | 178.797 [178.020, 199.900] | 1387.551 [1383.804, 1448.948] | 221.23 [221.08, 226.64] |
| 262,144 | B | 35.054 [34.982, 35.243] | 1243.439 [1237.526, 1331.572] | 224.66 [221.25, 230.14] |
| 262,144 | A for C | 178.359 [178.005, 179.141] | 1384.839 [1380.111, 1471.538] | 221.29 [221.12, 230.27] |
| 262,144 | C | 34.709 [34.593, 35.950] | 1240.121 [1238.719, 1252.076] | 221.28 [221.12, 226.00] |
| 1,048,576 | O | 1369.131 [1366.557, 1375.416] | 6266.637 [6249.283, 6367.423] | 878.87 [774.53, 883.92] |
| 1,048,576 | A for B | 800.290 [797.571, 831.359] | 5699.363 [5677.126, 5789.913] | 878.80 [875.73, 884.59] |
| 1,048,576 | B | 139.877 [139.614, 142.750] | 5033.136 [5008.151, 5191.575] | 880.95 [789.55, 887.73] |
| 1,048,576 | A for C | 801.651 [797.275, 823.345] | 5706.469 [5678.476, 5804.519] | 877.27 [840.80, 889.91] |
| 1,048,576 | C | 138.524 [138.350, 139.227] | 5034.338 [5002.874, 5112.445] | 878.89 [723.52, 886.86] |

### Composition improvements

| Rows | Change | Saved ms | Speedup | Reduction % | Wins / 10 |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 4,096 | A → B | 1.312 | 3.344× | 70.10 [69.48, 78.99] | 10 |
| 4,096 | O → B | 3.529 | 7.315× | 86.33 [85.30, 86.52] | 10 |
| 4,096 | A → C | 1.325 | 3.390× | 70.50 [69.57, 71.84] | 10 |
| 4,096 | O → C | 3.537 | 7.404× | 86.49 [85.99, 86.80] | 10 |
| 65,536 | A → B | 30.734 | 4.493× | 77.74 [77.35, 77.97] | 10 |
| 65,536 | O → B | 66.650 | 8.609× | 88.38 [88.09, 88.66] | 10 |
| 65,536 | A → C | 30.764 | 4.524× | 77.89 [76.52, 78.11] | 10 |
| 65,536 | O → C | 66.754 | 8.674× | 88.47 [87.67, 88.50] | 10 |
| 262,144 | A → B | 143.763 | 5.100× | 80.39 [80.25, 82.41] | 10 |
| 262,144 | O → B | 287.143 | 9.184× | 89.11 [89.08, 89.18] | 10 |
| 262,144 | A → C | 143.616 | 5.141× | 80.55 [79.93, 80.62] | 10 |
| 262,144 | O → C | 287.564 | 9.270× | 89.21 [88.81, 89.27] | 10 |
| 1,048,576 | A → B | 659.672 | 5.709× | 82.48 [82.11, 83.16] | 10 |
| 1,048,576 | O → B | 1229.254 | 9.780× | 89.78 [89.57, 89.84] | 10 |
| 1,048,576 | A → C | 663.160 | 5.786× | 82.72 [82.62, 83.19] | 10 |
| 1,048,576 | O → C | 1230.380 | 9.880× | 89.88 [89.82, 89.94] | 10 |

### Total proving improvements

| Rows | Change | Saved ms | Speedup | Reduction % | Wins / 10 |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 4,096 | A → B | 1.243 | 1.065× | 6.09 [5.69, 54.47] | 10 |
| 4,096 | O → B | 3.568 | 1.187× | 15.77 [12.33, 16.82] | 10 |
| 4,096 | A → C | 1.388 | 1.073× | 6.79 [5.41, 56.66] | 10 |
| 4,096 | O → C | 3.596 | 1.189× | 15.92 [14.91, 17.18] | 10 |
| 65,536 | A → B | 31.312 | 1.102× | 9.26 [7.72, 12.56] | 10 |
| 65,536 | O → B | 65.975 | 1.215× | 17.70 [16.83, 26.37] | 10 |
| 65,536 | A → C | 30.607 | 1.100× | 9.07 [8.72, 9.31] | 10 |
| 65,536 | O → C | 66.798 | 1.218× | 17.89 [16.75, 26.59] | 10 |
| 262,144 | A → B | 145.748 | 1.117× | 10.51 [8.10, 12.94] | 10 |
| 262,144 | O → B | 287.689 | 1.232× | 18.81 [13.10, 20.43] | 10 |
| 262,144 | A → C | 142.649 | 1.115× | 10.32 [9.71, 15.76] | 10 |
| 262,144 | O → C | 287.474 | 1.232× | 18.81 [18.33, 20.93] | 10 |
| 1,048,576 | A → B | 669.842 | 1.133× | 11.74 [8.68, 12.46] | 10 |
| 1,048,576 | O → B | 1236.870 | 1.246× | 19.72 [17.09, 21.18] | 10 |
| 1,048,576 | A → C | 672.676 | 1.134× | 11.82 [10.33, 13.27] | 10 |
| 1,048,576 | O → C | 1236.472 | 1.246× | 19.74 [18.30, 21.43] | 10 |

### Composition field multiplications

| Rows | O | A | B | C | D |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 4,096 | 2,080,768 | 1,131,424 | 541,650 | 525,270 | 607,168 |
| 65,536 | 36,438,016 | 21,248,512 | 8,665,666 | 8,403,526 | 9,714,216 |
| 262,144 | 152,043,520 | 91,285,504 | 34,662,474 | 33,613,902 | 38,856,748 |
| 1,048,576 | 633,339,904 | 390,307,840 | 138,649,682 | 134,455,382 | 155,426,864 |

### Largest workload stage medians in ms

| Method | LDE | Trace tree | Composition | Composition tree | FRI | Prove |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| B | 1645.439 | 1075.910 | 139.877 | 1035.775 | 1135.768 | 5033.136 |
| C | 1643.964 | 1071.246 | 138.524 | 1032.216 | 1137.654 | 5034.338 |

## Decision and interpretation

**C is the new default.** It had the lowest median composition time in the pilot and at every paired workload. The periodic table saves nearly one multiplication per point relative to B, using just 16 bytes of table payload at the default blowup. B and C were close. The largest composition medians differed by 1.353 ms, and B's whole-proof median was 1.202 ms lower on that workload. This difference is small relative to the run-to-run spread. The measurements support C for the targeted stage and a clear gain over A. They do not establish a consistent whole-proof advantage over B.

D also removed repeated exponentiation. In the pilot it took 9.515 ms versus 8.751 ms for C. It needs extra products to augment and unpack the inverse. The operation counts support a higher arithmetic cost, though these timings alone cannot attribute the difference to a particular CPU mechanism. D did not advance beyond pilot timing.

At 1,048,576 rows the median paired saving from A to C was **663.160 ms for composition** and **672.676 ms for the proof**. From O to C, savings were **1,230.380 ms** and **1,236.472 ms**, respectively. C improved both timers in all 40 comparisons against its adjacent A controls. Largest-workload peak RSS medians were 877.27 MiB for those controls and 878.89 MiB for C. The overlapping ranges and low RSS outliers do not support a material process-memory change. The small 4,096-row controls include unusually slow runs that widen the percentage ranges. All observations were retained.

**Next bottleneck.** LDE is the largest individually timed stage at 1,643.964 ms, about 32.7% of C's largest-workload total. The two initial Merkle trees together took approximately 2,103 ms by summing their medians, about 41.8%. FRI includes further tree construction and its hash-only time is unknown. Composition now takes about 2.75%. The next controlled experiment should target the recursive FFT's allocation and copying within LDE. Use the same proof-byte checks and measure transform, LDE, full proving and memory costs independently. See [Experiment 003](003-in-place-fft.md) for the subsequent FFT measurements.

## Correctness and reproduction

The [composition unit tests](../../crates/core/src/composition.rs) compare both recurrence streams and the periodic vanishing table against direct exponentiation at every point of selected domains. A separate test checks the exact order of the step and wraparound at every supported pair of trace and blowup exponents up to the BabyBear limit without allocating huge vectors. The [integration tests](../../tests/domain_powers.rs) compare complete evaluations on multiple offsets, including a rotated coset, using batch sizes 1, 7, 1,023, 1,024 and 1,025. They exercise partial chunks, oversized chunks, intersecting domains, alternate Fibonacci seeds, verification and byte-level proof equivalence.

The test-only counters in [field.rs](../../crates/field/src/field.rs) record actual calls to multiplication, exponentiation and inversion in a separate release test. They are absent from benchmark binaries. Identical dimensions and cosets give the same counts for any trace rows because row values never determine the loop schedule or the denominators. The count test uses constant rows to isolate composition and compares the counters with the model. The [counter results](002-counts.csv) include all five strategies at all four workloads, including D at sizes where it did not advance to paired timing.

From the repository root on macOS with Python 3.10+ and access to macOS time -l, run

```sh
cargo fmt --check
cargo test
cargo test --release
cargo clippy --all-targets -- -D warnings
STARK_COUNT_POWERS=1 cargo test -p stark-core --release --lib composition_operation_counts -- --nocapture
python3 benches/run_powers.py pilot
python3 benches/run_powers.py paired B C
python3 benches/summarize_powers.py target/experiment-002
```

The default output directory for new runs is target/experiment-002. To regenerate the tables from archived measurements, run `python3 benches/summarize_powers.py`. Each run checks proof digests against the archived Experiment 001 scalar baseline.

### Validation results

All 50 tests passed in both debug and release modes, including the 44 pre-existing tests. Formatting checks and Clippy with warnings denied passed. All 20 instrumented operation-count tuples matched the model. All 236 timed and warmup proofs verified and matched the original proof digest for their workload. After enabling C, the release CLI regenerated proofs for all four sizes. Direct file comparison with both the original scalar files and the Experiment 001 files confirmed identical bytes, including the 580,008-byte million-row proof.
