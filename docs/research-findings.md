# Engineering a STARK Prover on Apple Silicon: A Reproducible Performance Study

**Phase 1 · Experiments 001–014** · [Phase 2 companion](phase-2-research-findings.md)

## Abstract

A two-column Fibonacci STARK over BabyBear proved 1,048,576 rows in a median **327.237 ms** with eight CPU workers and Metal commitments on a 16 GB Apple M1 Pro. The same [ten alternating blocks](results/013-paired.csv) measured **6.282 s** for the original serial implementation, **3.283 s** for the optimized serial implementation and **591.009 ms** for compact CPU proving with eight workers. The original-to-hybrid ratio of medians was **19.20×**, a 94.83% median paired reduction. This comparison includes both algorithm and hardware utilization changes. Local proof bytes and public parameters stayed fixed. The implementation remains educational and unaudited.

## Motivation and architecture

The practical question is whether consumer hardware can deliver sub-second proving while retaining a simple reference implementation. Two registers start at (1,1) and advance to (b,a+b) for n−1 transitions. The verifier receives the initial and final pairs. Over the prime field of order 2013265921, each column is interpolated on the trace subgroup and extended onto a fourfold coset. An indexed BLAKE3 tree binds the rows. Fiat–Shamir weights combine six AIR constraints. A second tree binds the resulting quotient evaluations. A radix-2 FRI proof folds all three coordinates on successively squared domains, authenticating sampled openings and binding final coefficients.

Each root determines later challenges. Parallelism can operate within an already determined layer. It cannot exchange trace commitment and composition evaluation. See the [protocol](protocol.md), [mathematics](mathematics.md) and [architecture](architecture.md).

## Experimental design

ARM64 macOS, rustc 1.98.1, six performance and two efficiency cores, 14 GPU cores. Release builds used native CPU targeting for the final comparison. Each block ran one process at a time. The initial block warmed caches. Ten further blocks alternated forward and reverse order at 2²⁰. Trace generation, serialization and verification were separate from proving. Proving included setup, query generation, local witness validation, worker pool construction where applicable and GPU helper startup and synchronization. We retained all observations. Smaller workloads screened startup costs. The paired interval uses the second and ninth ordered savings in ten pairs. It has 97.85% coverage under the continuous independent-pair model. It is descriptive under correlated machine load. See [reproduction](reproduction.md) for caveats and commands.

## Baseline and cumulative results

The [published 003 comparison](experiments/003-in-place-fft.md) reported 6.342 s original and 3.653 s optimized. The following [fresh comparison](experiments/013-final-comparison.md) recomputes both. Times are milliseconds, peak RSS is MiB, and proof sizes are bytes.

| System | Prove median [range] | Verify | Rows/s | RSS | Proof |
|---|---:|---:|---:|---:|---:|
| Original serial | 6281.893 [6232–6496] | 3.080 | 166,920 | 877.29 | 580,008 |
| 003 serial | 3676.415 [3618–3822] | 3.063 | 285,217 | 875.38 | 580,008 |
| Optimized serial | 3283.049 [3265–3945] | 3.034 | 319,391 | 879.86 | 580,008 |
| Low-memory serial | 3366.788 [3314–3526] | 3.025 | 311,447 | 114.76 | 580,008 |
| Compact CPU, eight | 591.009 [575–684] | 3.110 | 1,774,213 | 207.52 | 580,008 |
| Compact hybrid, eight | 327.237 [307–374] | 3.063 | 3,204,335 | 265.36¹ | 580,008 |
| Plonky3, 4× serial | 5999.715 [5899–6595] | 15.028 | 174,771 | 1209.42 | 444,268 |
| Plonky3, high arity serial | 2436.561 [2396–2703] | 7.686 | 430,351 | 527.14 | 241,044 |
| Plonky3, high arity eight | 512.484 [479–595] | 7.820 | 2,046,066 | 528.30 | 242,708 |
| Winterfell f64 serial | 3361.544 [3237–3512] | 1.206 | 311,933 | 1394.25 | 137,403 |

¹ Rust process only. The [helper](results/013-paired-profile.csv) reported a separate median peak of 159.37 MiB. Summing independent peaks does not give simultaneous unified-memory use. A full-width trace dispatch requests about 288 MiB of Metal buffers. Device-resident memory can escape process RSS accounting.

![Local proving times in seconds for the six retained and reference configurations](results/times.svg)

![Local speedup ratios against the original serial prover](results/speedup.svg)

## Which changes mattered?

1. [Batch inversion](experiments/001-batch-inversion.md), [periodic powers](experiments/002-domain-exponentiation.md) and [iterative transforms](experiments/003-in-place-fft.md) removed most original AIR and LDE cost. In the fresh comparison, 003 saved 41.86% paired against original.
2. [One-shot indexed leaves and contiguous storage](experiments/005-merkle-optimization.md) saved 8.32% in their own blocks. [FRI profiling](experiments/006-fri-optimization.md) attributed about 1009 ms to intermediate trees and 35 ms to folding. Changing fold arithmetic offered little headroom.
3. [Checkpointing](experiments/007-memory-efficient-proving.md) traded recomputation for storage. Eight-leaf groups reached 202.79 MiB at effectively unchanged serial latency. Groups of 256 reached **114.74 MiB** at 1.69% paired cost. Both options retained the exact opening paths.
4. [Barrett reduction](experiments/008-field-arithmetic.md) saved 1.96% paired. The new serial implementation saved 9.98% against 003 in the final blocks. Independent percentage savings should not be added.
5. [Rayon](experiments/010-multicore.md) plus compact retention saved 82.05% versus optimized serial in 013. The local scan showed diminishing returns above six workers. Eight compact workers gave the strongest repeated CPU result. Process CPU use was roughly 6.75 core equivalents in 013. Worker count does not establish scheduler placement.
6. [Metal](experiments/012-metal-gpu.md) accelerated indexed commitments. Returning just the checkpoint suffix avoided transferring every digest. In 013 the hybrid saved another 45.01% paired against compact CPU. The largest remaining hybrid timer was the first commitment, 111.568 ms including cold setup. On the 4096 and 65536 screens, CPU-only proving was quicker.

![Median LDE, AIR, commitment and FRI times by local configuration](results/stages.svg)

![One to eight CPU workers for the local prover and Plonky3](results/threads.svg)

![Peak Rust process RSS by configuration, excluding the Metal helper](results/rss.svg)

![Median proving time versus peak RSS for three tree retention strategies](results/pareto.svg)

## Competitive results and limits

[004](experiments/004-plonky3-comparison.md) and [013](experiments/013-final-comparison.md) used the same pinned Plonky3 release. Its high-arity configuration won the matched CPU thread comparisons. Local verification took less time and sent substantially more bytes. The hybrid beat that particular eight-worker CPU backend in ten out of ten 013 blocks. The [014 follow-up](experiments/014-research-opportunities.md) changed only Plonky3's DFT to its small-batch implementation. That backend beat our single-column FFT and also improved P3 proving. In direct [confirmation](results/014-confirm.csv) the hybrid took 345.031 ms versus 496.234 ms for P3 and 603.857 ms for compact CPU. Eight hybrid wins out of ten against P3 gave a sign p-value of 0.1094. Two slow hybrid runs make the evidence inconclusive for a repeatable advantage against that configuration.

Plonky3 uses extension challenges, a different PCS, Poseidon2, different folding and query counts and proof-of-work. Winterfell here uses another field and hence a different sequence of modular values. The local construction has no formal soundness analysis, no extension challenges and no zero-knowledge masking. It reveals witness evaluations. No ranking implies equivalent security or production readiness.

![Initial P3 comparison](results/p3.svg)

![004 forward transforms before backend sensitivity testing](results/fft.svg)

## Negative results and next experiment

[009](experiments/009-advanced-fft.md) found no reliable full-proof gain from blocking. Mixed and radix-4 variants lost the LDE screen. [011](experiments/011-arm-simd.md) showed explicit four-lane products losing to the native compiler. Montgomery storage, copied in-place folds, FRI replay and GPU FFTs all failed their respective selection criteria. These results concern specific implementations and workloads.

The next experiment should fuse the lowest BLAKE3 levels in GPU threadgroup memory, emit only checkpoint roots and measure both pipeline startup and the slowest proof times across independent sessions. Compare cold and reused helpers, include device allocation counters, and use the faster P3 small-batch control. [014](experiments/014-research-opportunities.md) discusses prior work, engineering costs and the limits of transferring results to Ethereum or leanVM.

## Reproduce

Follow [the build matrix](reproduction.md). Run `sh benches/check-bytes.sh` for a direct full-size comparison with main, `sh benches/validate.sh` for default checks, `python3 benches/audit.py` for recorded invariants and `python3 benches/charts.py` to regenerate figures. The [experiment ledger](performance-summary.md) links to raw data and individual decisions.
