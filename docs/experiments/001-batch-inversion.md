# Experiment 001 — Montgomery batch inversion in the Fibonacci prover

## Question

How much proving time can we save by amortizing field inversions across the extended domain, while preserving every evaluation and every proof byte?

The historical million-row run in [results.csv](../results.csv) used 6.361 s for proving, including 1.384 s for composition, and peaked at 894.5 MiB. This experiment records a fresh pre-change baseline and uses adjacent scalar controls for all reported paired comparisons. The historical harness measured multiple proofs and extra standalone operations per process. Its peak RSS has a different measurement boundary.

## Original evaluation

For trace length $n$, the default blowup gives $N=4n$ coset points. Write $\ell$ for the last trace point. At each coset point $x$, define

$$
h=x^n-1,\quad f=x-1,\quad l=x-\ell,\quad d=hfl.
$$

[Composition::quotients](../../crates/core/src/composition.rs) originally called [BabyBear::inverse](../../crates/field/src/field.rs) once on $d$ per point. The product already combines three factors. From $v=d^{-1}$, the function recovers the three reciprocal vanishing factors

$$
l^2fv=l/h,\qquad hlv=1/f,\qquad hfv=1/l.
$$

Each factor scales two constraints. The prover then applies the original degree-adjusted weights. All factors are nonzero on the disjoint coset. At $n=2^{20}$, the scalar loop makes 4,194,304 calls to Fermat inversion by exponentiation to $p-2$. The verifier still uses this pointwise path for sampled queries.

The original domain loop remains available as `Composition::evaluations_reference`. The two paths share constraint scaling and weighted summation. The reference uses one scalar inversion per point. This lets the [timed prover](../../crates/core/src/prover.rs) select either implementation in the same binary without introducing a transcript parameter.

## Batched evaluation

For a nonempty chunk of $m$ products $d_0,\ldots,d_{m-1}$, form inclusive prefixes $P_i=\prod_{j=0}^{i}d_j$. Store the first $m-1$ prefixes and invert only $P_{m-1}$. On the reverse pass, maintain $u=1/P_i$. For $i=m-1,\ldots,1$, emit $P_{i-1}u=1/d_i$ and set $u\leftarrow ud_i=1/P_{i-1}$. The final $u$ equals $1/d_0$.

`BabyBear::batch_inverse` updates the input in place and reuses caller-owned prefix scratch. Empty input succeeds. A zero anywhere makes the product zero and returns `None` before any input is overwritten. Scratch contents are disposable. The composition routine translates failure into the original error for a point on the trace domain. A requested chunk size of zero is invalid. A chunk larger than the domain is capped at the domain size. The final partial chunk uses the same algorithm.

This is Montgomery's inversion trick over the existing canonical BabyBear representation. Modular multiplication, FFT, FRI, transcript, serialization, verifier logic and cryptographic settings are unchanged. Execution stays on one CPU thread.

### Cost model

For batch size $B$, let $K=\lceil N/B\rceil$. There are $K$ Fermat inversions instead of $N$. Each chunk adds $m-1$ forward and $2(m-1)$ backward multiplications. Thus the exact added product count is $3(N-K)$. Counts in the CSV are derived from the loops for valid inputs and exclude multiplications internal to Fermat exponentiation. They count composition only. The rest of the prover is unchanged.

With inversion cost $I$ and multiplication cost $M$, this part changes from $NI$ to $KI+3(N-K)M$. Both are linear in domain size for fixed field and batch size. The two existing power evaluations per point remain. Whole-prover time remains $O(N\log N)$ and memory remains $O(N)$.

The prover reuses three buffers across chunks. It saves $x,h$ for each point, one product overwritten by its inverse, and one prefix for all but the first element. For $b=\min(B,N)$, the requested scratch payload is $16b-4$ bytes, excluding vector metadata and allocator rounding. The common output occupies $4N$ bytes. Temporary scratch is released before building the composition tree and later FRI trees. Process RSS includes these later stages, so RSS differences cannot isolate scratch usage.

| Batch | Scratch payload at a sufficiently large domain |
| ---: | ---: |
| 64 | 1,020 B |
| 256 | 4,092 B |
| 1,024 | 16,380 B |
| 4,096 | 65,532 B |
| 16,384 | 262,140 B |
| 65,536 | 1,048,572 B |
| Full pilot domain | 4,194,300 B |
| Full extended domain at 1,048,576 rows, theoretical | 67,108,860 B |

## Measurement procedure

- Apple M1 Pro, 16 GiB unified memory, macOS 26.2, aarch64-apple-darwin, rustc 1.98.1, LLVM 22.1.8. Cargo's optimized bench profile with no custom profile or flags. Both arms of each pair use the same executable.
- Default statement starts at (1,1). Blowup 4, 32 queries, final cap 16, version 1. No SIMD or parallelism was added.
- [The Rust benchmark](../../benches/batch_inversion.rs) times one proof per process with `Instant`. Composition covers its complete domain evaluation, including temporary allocations. Total covers the proving API including witness validation and cleanup. Trace generation, verification, serialization, proof hashing and process startup are outside both timers. Verification and digest comparison are mandatory for accepting a result.
- macOS `/usr/bin/time -l` reports the process maximum resident set size in bytes for each proof. Processes run sequentially. Each new process has fresh allocator state. A discarded warmup primes the machine and executable before measurement. This does not model repeated allocation in a persistent server.
- Fresh baseline before editing the library used one warmup and three measured proofs per size. Pilot used the scalar control and all seven batch choices at 65,536 rows, one warmup and three measured observations each, reversing order each repetition. Full domain in the pilot means 262,144 products.
- The two lowest median pilot composition times selected 1,024 and 256. Each finalist has its own adjacent scalar control at each size. After one discarded warmup pair, ten pairs alternate scalar-first on odd pairs and batched-first on even pairs. The 1,024 comparison precedes the 256 comparison in each repetition. Comparisons across finalists are descriptive, with no claim of statistical significance.
- The raw files include warmups as pair zero. Batch zero denotes scalar evaluation. Position starts at zero. In paired runs the candidate identifies the comparison even on a scalar row. Timings are nanoseconds. Tables use milliseconds and binary MiB. No measured outliers are discarded.
- Each cell with a range shows **median [minimum, maximum]**. For scalar time $s_i$ and optimized time $o_i$, savings, speedup and reduction are separate medians of $s_i-o_i$, $s_i/o_i$ and $100(1-o_i/s_i)$. They may differ from arithmetic on the two displayed medians. Positive reductions mean faster. Wins count pairs with strictly lower optimized time.

Raw observations are available for the [fresh baseline](001-baseline.csv), [pilot](001-pilot.csv) and [paired runs](001-paired.csv).

### Fresh scalar baseline

| Rows | Batch | Composition ms | Prove ms | Peak MiB | Inversions | Extra multiplies |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4,096 | 0 | 4.232 [4.165, 4.332] | 22.719 [22.532, 23.252] | 5.80 [5.80, 5.80] | 16,384 | 0 |
| 65,536 | 0 | 75.971 [75.944, 75.996] | 372.185 [371.808, 419.591] | 57.22 [57.22, 57.23] | 262,144 | 0 |
| 262,144 | 0 | 324.476 [323.787, 328.346] | 1551.246 [1522.934, 1561.353] | 221.09 [221.08, 221.11] | 1,048,576 | 0 |
| 1,048,576 | 0 | 1375.273 [1375.179, 1378.560] | 6247.937 [6233.965, 6424.260] | 879.45 [810.09, 882.41] | 4,194,304 | 0 |

### Pilot at 65,536 rows

| Rows | Batch | Composition ms | Prove ms | Peak MiB | Inversions | Extra multiplies |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 65,536 | 0 | 75.464 [75.434, 75.569] | 372.020 [371.263, 372.073] | 57.14 [57.12, 57.20] | 262,144 | 0 |
| 65,536 | 64 | 40.787 [40.768, 40.815] | 337.987 [337.211, 338.417] | 57.33 [57.33, 58.66] | 4,096 | 774,144 |
| 65,536 | 256 | 40.397 [40.186, 40.425] | 336.817 [335.211, 337.649] | 57.16 [57.11, 57.27] | 1,024 | 783,360 |
| 65,536 | 1,024 | 40.224 [40.029, 41.012] | 345.677 [338.209, 347.005] | 57.47 [57.28, 60.16] | 256 | 785,664 |
| 65,536 | 4,096 | 40.794 [40.349, 42.110] | 340.609 [339.743, 367.160] | 57.45 [57.16, 58.02] | 64 | 786,240 |
| 65,536 | 16,384 | 41.118 [40.334, 41.413] | 338.153 [337.657, 338.596] | 57.33 [57.30, 57.33] | 16 | 786,384 |
| 65,536 | 65,536 | 40.653 [40.201, 63.166] | 341.404 [337.961, 360.304] | 58.84 [58.17, 60.61] | 4 | 786,420 |
| 65,536 | 262,144 | 40.766 [40.764, 41.056] | 338.222 [337.908, 338.468] | 57.30 [57.28, 57.64] | 1 | 786,429 |

### Composition in paired runs

| Rows | Batch | Scalar ms | Batched ms | Saved ms | Speedup | Paired reduction % | Wins / 10 |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4,096 | 256 | 4.072 [4.041, 4.196] | 1.909 [1.880, 1.963] | 2.178 | 2.146× | 53.41 [51.67, 53.84] | 10 |
| 4,096 | 1,024 | 4.070 [4.029, 4.193] | 1.931 [1.888, 1.981] | 2.159 | 2.113× | 52.68 [51.38, 54.69] | 10 |
| 65,536 | 256 | 75.659 [75.241, 76.431] | 40.376 [40.189, 40.850] | 35.429 | 1.880× | 46.80 [45.71, 46.99] | 10 |
| 65,536 | 1,024 | 75.862 [75.132, 78.586] | 40.344 [40.054, 40.767] | 35.409 | 1.876× | 46.69 [45.79, 49.03] | 10 |
| 262,144 | 256 | 322.040 [321.353, 324.615] | 182.790 [182.115, 189.875] | 139.048 | 1.760× | 43.19 [40.99, 43.80] | 10 |
| 262,144 | 1,024 | 321.938 [320.962, 325.066] | 181.921 [181.718, 208.545] | 140.017 | 1.770× | 43.49 [35.16, 44.04] | 10 |
| 1,048,576 | 256 | 1370.450 [1367.989, 1397.039] | 813.305 [812.582, 877.596] | 557.189 | 1.686× | 40.68 [35.90, 41.64] | 10 |
| 1,048,576 | 1,024 | 1369.198 [1367.859, 1395.074] | 812.139 [811.076, 820.634] | 557.064 | 1.687× | 40.71 [40.01, 41.62] | 10 |

### Total proving in paired runs

| Rows | Batch | Scalar ms | Batched ms | Saved ms | Speedup | Paired reduction % | Wins / 10 |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4,096 | 256 | 22.477 [22.122, 22.631] | 20.315 [19.982, 22.159] | 2.212 | 1.109× | 9.83 [-0.17, 10.79] | 9 |
| 4,096 | 1,024 | 22.394 [22.251, 22.712] | 20.275 [20.088, 26.766] | 2.211 | 1.109× | 9.80 [-19.55, 10.51] | 9 |
| 65,536 | 256 | 373.255 [370.067, 441.926] | 336.476 [335.632, 370.198] | 35.914 | 1.107× | 9.64 [2.13, 24.05] | 10 |
| 65,536 | 1,024 | 373.990 [368.997, 376.393] | 337.294 [334.419, 339.043] | 35.894 | 1.106× | 9.60 [9.25, 10.85] | 10 |
| 262,144 | 256 | 1529.953 [1522.173, 1641.003] | 1384.309 [1378.196, 1428.766] | 148.132 | 1.107× | 9.69 [8.52, 12.93] | 10 |
| 262,144 | 1,024 | 1525.826 [1518.097, 1580.087] | 1383.819 [1380.347, 1435.701] | 138.069 | 1.100× | 9.08 [6.35, 11.07] | 10 |
| 1,048,576 | 256 | 6261.063 [6224.854, 6463.106] | 5694.858 [5671.652, 5901.814] | 570.075 | 1.100× | 9.13 [5.66, 11.34] | 10 |
| 1,048,576 | 1,024 | 6253.008 [6231.769, 6300.405] | 5684.402 [5664.360, 5772.581] | 560.476 | 1.098× | 8.96 [8.13, 10.01] | 10 |

### Process memory and composition operation counts

| Rows | Batch | Scalar peak MiB | Batched peak MiB | Scalar inversions | Batched inversions | Extra multiplies |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4,096 | 256 | 5.88 [5.72, 5.98] | 5.87 [5.73, 5.97] | 16,384 | 64 | 48,960 |
| 4,096 | 1,024 | 5.84 [5.72, 6.16] | 5.87 [5.69, 6.14] | 16,384 | 16 | 49,104 |
| 65,536 | 256 | 57.30 [57.16, 59.64] | 57.25 [57.12, 57.66] | 262,144 | 1,024 | 783,360 |
| 65,536 | 1,024 | 57.27 [57.14, 59.80] | 57.30 [57.16, 58.28] | 262,144 | 256 | 785,664 |
| 262,144 | 256 | 222.96 [220.98, 234.70] | 221.65 [220.95, 225.27] | 1,048,576 | 4,096 | 3,133,440 |
| 262,144 | 1,024 | 222.34 [220.95, 227.66] | 221.41 [220.94, 229.45] | 1,048,576 | 1,024 | 3,142,656 |
| 1,048,576 | 256 | 878.10 [746.14, 883.39] | 876.10 [759.69, 884.41] | 4,194,304 | 16,384 | 12,533,760 |
| 1,048,576 | 1,024 | 879.76 [875.41, 883.59] | 881.52 [875.55, 887.58] | 4,194,304 | 4,096 | 12,570,624 |

## Decision

Use **1,024 elements per chunk** as the default. It had the lowest median composition time in the pilot and in three of four paired workloads. At 4,096 rows, 256 was slightly faster for composition. At 1,048,576 rows, the two optimized composition medians differed by only 1.17 ms (about 0.14%). The median paired whole-proof reduction at this size was actually slightly greater for 256 (9.13% versus 8.96%) against its own controls. The results support a broad plateau. They do not establish that 1,024 will always be fastest.

At the largest size, 1,024 reduces inversion calls by 99.902% with 12,570,624 extra product multiplications and less than 16 KiB of scratch payload. Composition fell from 1,369.198 to 812.139 ms, a 1.687× paired speedup. Total proving fell from 6,253.008 to 5,684.402 ms, with a median paired saving of 560.476 ms. Every measured pair at this size improved. Across both candidates and all sizes, composition improved in 80 of 80 pairs, and total proving improved in 78 of 80. Both losses occurred at the smallest size.

The 1,024-element choice reduces the remaining inversion count fourfold relative to 256 for about 12 KiB more scratch. Median peak RSS moved from 879.76 to 881.52 MiB at the largest size. The ranges overlap and RSS varies substantially across runs, especially in the 256 comparison. There is no clear evidence for a material change in whole-process memory.

The arithmetic explains why increasing the batch beyond 1,024 has limited room to help. Each additional doubling saves only half of the remaining inversions while leaving almost three extra multiplications per point. A full-domain batch also expands temporary storage. Cache behavior could contribute to the observed differences, but no hardware counters were collected. Only the pilot compared all seven choices, so full-domain speed at a million rows remains unmeasured.

## Correctness and reproduction

All 44 tests passed in both debug and release builds, including the original 40. Formatting and Clippy with warnings denied passed. The pre-change release CLI and the rebuilt default CLI each generated files for 4,096, 65,536, 262,144 and 1,048,576 rows. Direct comparison with `cmp` confirmed byte-for-byte identity at all four sizes, including the 580,008-byte largest proof. All 224 observations including warmups matched their pre-change digests.

[The differential tests](../../tests/batch_inversion.rs) compare every returned inverse with individual Fermat inversion and multiply back to one. They exercise empty input, singleton input, non-power-of-two lengths, reusable scratch, and zeros at each position of a small batch. A 16,384-point coset test checks each optimized evaluation against the original loop, including partial batches and batches larger than the domain. A subgroup input checks rejection of vanishing denominators.

The tests compare serialized proofs directly for three trace configurations and multiple chunk sizes, including partial chunks. The benchmark verifies each proof and compares its BLAKE3 digest with the original pre-optimization result at that row count. The [summary script](../../benches/summarize_batch.py) independently checks the pairing, order, operation counts, lengths and digests of the CSV observations.

Run these from the repository root on macOS with Rust and Python 3.10 or later. The driver requires macOS time to have access to its RSS counters. Reruns go to target/experiment-001 by default, keeping the recorded measurements intact. The baseline command reruns the retained scalar path. The archived pre-change baseline remains the reference for proof digests.

```sh
cargo fmt --check
cargo test
cargo test --release
cargo clippy --all-targets -- -D warnings
python3 benches/run_batch.py baseline
python3 benches/run_batch.py pilot
python3 benches/run_batch.py paired 1024 256
python3 benches/summarize_batch.py target/experiment-001
```

To regenerate just the tables from the original measurements run `python3 benches/summarize_batch.py`.

## Follow-up experiment

Both paths in this experiment compute `x.pow(n)` for the vanishing term and `x.pow(n - 1)` for the transition degree adjustment at every point. That is 8,388,608 power calls at the largest workload, excluding inversion. On the geometric coset with generator r, successive powers differ by fixed ratios r^n and r^(n−1). In particular, x^n repeats every four points at the current blowup. A separate experiment could compare power recurrences and a small periodic table against the existing functions. These changes were deliberately excluded here. See [Experiment 002](002-domain-exponentiation.md) for the subsequent measurements.
