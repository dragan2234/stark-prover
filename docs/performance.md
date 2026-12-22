# Measured performance

All tables below were measured on one Apple M1 Pro with 16 GB of memory. They cover several protocols, workloads and sampling methods, so compare numbers only within a section. Each figure is registered with its raw data in the [claims register](claims.md), and [reproduction.md](reproduction.md), [phase-2-reproduction.md](phase-2-reproduction.md), [phase4/reproduction.md](phase4/reproduction.md) and [vm/benchmarks.md](vm/benchmarks.md) give the commands.

| Section | Protocol | Execution | Sample |
|---|---|---|---|
| [Specialized Fibonacci](#apple-silicon-research--specialized-fibonacci) | v1 | Serial, eight workers, or Metal hybrid | 30 historical or 50 competitive blocks |
| [Plonky3 comparison](#competitive-benchmarking) | v1 and AIR2 against Plonky3 | Eight workers, with or without Metal | 50 blocks, 10 for wide AIRs |
| [Virtual machine](#phase-3-performance) | v1 | Single thread | 5 measured pairs |
| [Quartic protocols](#phase-4-measurements) | ext, extmp, deep | Serial | 10 blocks |
| [Merkle leaf encoding](#merkle-leaf-encoding-experiment-068) | ext, extmp | Serial | 16 pairs |
| [VM memory](#vm-memory-cost) | ext, mem | Single thread | 4 measured runs |

## Apple Silicon research · specialized Fibonacci

At 1,048,576 rows, [Phase 1](results/013-paired.csv) measured 6.282 s original serial and 327.237 ms hybrid. The separate [Phase 2 controls](results/phase2/024-controls.csv) measured 6,520.975 ms and 222.696 ms respectively, a **29.28×** ratio of medians. These hybrid results apply only to the specialized backend. It combines iterative FFTs, periodic powers, batch inversion, CPU parallelism and Metal Merkle construction.

## Performance at one million rows

**29.28× cumulative speedup** in the [30-block historical comparison](results/phase2/024-controls.csv). The ratio uses fresh-process medians of 6,520.975 ms for the original serial prover and 222.696 ms for the Phase 2 hybrid. It combines algorithmic changes, multicore execution and GPU acceleration.

The local timings in this section use 1,048,576 Fibonacci rows over BabyBear, indexed BLAKE3 commitments and an Apple M1 Pro with 16 GB unified memory and 14 GPU cores. [Experiment 024](experiments/024-competitive-benchmarking.md) measured two distinct groups. The competitive group used two sessions of 25 paired blocks with three proofs per process. Cold means the first proof with a fresh helper. It does not imply a cleared OS or shader cache.

| Implementation | Median proving time | Experiment 024 sample |
|---|---:|---|
| Original serial | 6,520.975 ms | Historical · 30 blocks |
| Experiment 003 | 3,755.966 ms | Historical · 30 blocks |
| Phase 2 optimized serial | 3,310.155 ms | Historical · 30 blocks |
| Low-memory serial | 3,374.388 ms | Historical · 30 blocks |
| Metal hybrid, fresh control | 222.696 ms | Historical · 30 blocks |
| Compact CPU, eight workers | 560.851 ms | Competitive · first proof |
| Metal hybrid, cold | **216.061 ms** | Competitive · first proof |
| Metal hybrid, repeated | **153.830 ms** | Competitive · third proof |

In a [separate 30-proof process](results/phase2/024-sustain.csv), proofs 3–30 had a median of **169.690 ms**. Across all 30 proofs, total rows divided by summed proving times gave **5.96 million rows/s**. These warm results are excluded from the cumulative speedup.

![Historical medians from 6,521 ms original to 223 ms Phase 2 hybrid](results/phase2/charts/time.svg)

![Ratios of original and variant medians, reaching 29.28 times for the hybrid](results/phase2/charts/speedup.svg)

![Peak host RSS fell to 118.78 MiB for low-memory serial and 142.17 MiB for the fresh hybrid control](results/phase2/charts/memory.svg)

### Throughput, verification and memory

| Sample | Rows/s¹ | Median verification | Proof bytes | Median peak RSS |
|---|---:|---:|---:|---:|
| Historical · optimized serial | 316,776 | 3.083 ms | 580,008 | 879.86 MiB |
| Historical · low-memory serial | 310,746 | 3.082 ms | 580,008 | **118.78 MiB** |
| Competitive · compact CPU, first | 1,869,616 | 3.083 ms | 580,008 | 213.73 MiB |
| Competitive · hybrid, first | 4,853,152 | 3.102 ms | 580,008 | 144.05 MiB |
| Competitive · hybrid, third | 6,816,467 | 3.091 ms | 580,008 | 144.05 MiB |

¹ Rows divided by median proving time. RSS is the Rust process high-water mark for the entire session. The separate Swift helper and shared Metal allocations have different lifetimes. Adding their peaks would not measure simultaneous unified-memory usage. Fresh hybrid P95 was 249.864 ms in the competitive sample and 862.576 ms in the historical sample. See the [latency distributions and stage breakdown](phase-2-performance-summary.md).

## Competitive benchmarking

### Fibonacci · 1,048,576 rows, two columns

Across [session A](results/phase2/024-A.csv) and [session B](results/phase2/024-B.csv), the [predeclared comparator](experiments/024-preregistration.md) took the faster of two pinned Plonky3 DFT backends **in each block**. This gives Plonky3 hindsight. Its median was 472.216 ms. The Metal hybrid won **50/50** fresh comparisons and saved a median **53.84%** per pair (95% sign interval **53.35%–55.03%**). **Plonky3 won the CPU-only comparison** with 50/50 wins against our compact CPU.

![First and third proof times for Plonky3 small, standard, local CPU and local hybrid](results/phase2/charts/competitive.svg)

### Wider AIRs · 65,536 rows, 32 columns

**Plonky3 won both wider comparisons.** Each row is the median of [ten paired blocks](results/phase2/024-wide.csv). AIR2 commits each independent pair separately and then commits a projection and quotient. The Plonky3 adapter uses one wider trace matrix with matching endpoint and transition constraints.

| Computation | Local hybrid | Plonky3 small batch |
|---|---:|---:|
| Independent Fibonacci pairs | 232.720 ms | **53.725 ms** |
| Quadratic pairs | 242.697 ms | **55.118 ms** |

The hardware comparison differs from a comparison of proof systems at equal security. Local hybrid proving uses eight CPU workers and Metal commitments. Plonky3 uses eight CPU workers. The [pinned Plonky3 release](https://github.com/Plonky3/Plonky3/tree/fe5e46d755b8a7d9069778361e21b33e5978b377) keeps its high-arity preset unchanged.

| Parameter | Local Fibonacci v1 | Plonky3 |
|---|---|---|
| Challenges and transcript | BabyBear base field, tagged BLAKE3 | Quartic extension, Poseidon2 duplex |
| Commitments | Indexed binary BLAKE3, coordinate FRI | Binary Poseidon2 MMCS, two-adic FRI PCS |
| Blowup / maximum fold arity | 4 / 2 | 2 / 8 |
| Queries | 32 | 100 |
| Grinding bits, batch / commit / query | 0 / 0 / 0 | 10 / 0 / 16 |
| Median first-proof bytes at 2²⁰ | 580,008 | 242,708 |

The two systems make different security assumptions. The timings do not establish equivalent security or a universal ranking. The [Winterfell comparison](https://github.com/facebook/winterfell/tree/2f78ee9bf667a561bdfcdfa68668d0f9b18b8315) uses Goldilocks, so even the modular statement differs. See [complete results](experiments/024-competitive-benchmarking.md).

### Supported AIRs

The specialized API proves the two-register Fibonacci recurrence. The optional [AIR2 framework](../crates/core/src/air2.rs) handles 1–64 independent pairs of one rule, either Fibonacci or the quadratic transition $(a,b) \mapsto (a^2+b,a)$. It uses a separate transcript and typed verifier. See [degree bounds and proof layout](experiments/022-generic-air.md).

![At 65,536 rows the local hybrid beats the local CPU at widths 16 and 32 for both recurrences](results/phase2/charts/air.svg)

[Experiment 023](experiments/023-wide-air-scalability.md) compared our two backends in 30 fresh pairs per shape. At width two, CPU execution won the preliminary screen. The width-eight result was inconclusive.

## Implementation choices

- **Arithmetic and LDE.** Montgomery batch inversion and periodic domain powers reduce quotient cost. The iterative in-place FFT uses precomputed twiddles. AArch64 uses Barrett reduction. The research LDE connects inverse DIF and forward DIT through bit-reversed, coset-scaled coefficients to avoid two permutations.
- **CPU and storage.** Rayon parallelizes work within transcript stages. A tree with $N$ leaves and checkpoint stride $b$ retains $32(2N/b-1)$ digest bytes. Openings reconstruct omitted siblings. Compact and low-memory modes use fixed strides of 8 and 256. The [adaptive policy](experiments/017-adaptive-checkpointing.md) chooses each tree's stride under an estimated host budget using transfer and recomputation costs.
- **Apple Metal.** An explicitly configured Swift helper receives canonical rows and builds indexed BLAKE3 trees. Four-leaf fusion keeps lower hashes in threadgroup memory. The research configuration reuses pipeline states and shared buffers, streams 1 MiB packets and reads retained digests directly into Rust. Transforms, composition, folding and openings remain on CPU.
- **Backend choice.** The [experimental selector](../benches/phase2/auto.py) interpolates measured costs and caches choices. It runs separately from the default library. The crossover depends on matrix shape, startup state and machine.

![Cold CPU and hybrid proving times at three trace sizes, with CPU faster at 16,384 rows](results/phase2/charts/crossover.svg)

[Experiment 019](experiments/019-backend-autotuning.md) found little separation at 131,072 rows. Recalibrate on other hardware. Maximum fusion, sibling caching, explicit SIMD and specialized FRI packets did not earn a general recommendation. The [prior-work review](experiments/025-research-transfer.md) covers existing subtree cuts, fusion and streaming approaches.

## Phase 3 performance

Single-threaded release build, Apple M1 Pro with 16 GB unified memory. Each size has a warmup pair and five measured pairs in alternating order. Times are medians. Proving includes trace generation and validation. Verification and encoding are separate.

| Padded VM rows | Executed instructions | Prove (ms) | Verify (ms) |
|---:|---:|---:|---:|
| 256 | 156 | 2.880 | 1.030 |
| 1,024 | 636 | 10.869 | 1.334 |
| 4,096 | 2,556 | 44.206 | 1.645 |
| 16,384 | 10,236 | 178.704 | 2.038 |
| 65,536 | 40,956 | 786.214 | 2.497 |
| 262,144 | 163,836 | 3,256.020 | 2.958 |

![VM verification times by instruction count](vm/charts/verification.svg)

### Specialized AIR versus VM

Both runs advance the same Fibonacci pair **32,767 times**. The benchmark initializes registers externally. Its six-instruction loop program has 43 columns and 81 constraints. It sustained a median **50,318 proven instructions/s**.

| Median metric | Specialized AIR | VM |
|---|---:|---:|
| Trace rows | 32,768 | 262,144 |
| Proving | 99.478 ms | 3,256.020 ms |
| Verification | 1.857 ms | 2.958 ms |
| Proof bytes | 355,848 | 562,268 |
| Peak RSS | 29.53 MiB | 636.62 MiB |

![Paired Fibonacci workloads by iteration count](vm/charts/comparison.svg)

Five instructions per iteration plus HALT and power-of-two padding produce 8× as many rows. The VM also proves fetch, control flow and register preservation. Each padded row costs about 12.42 µs versus 3.04 µs. The measured **32.73×** median paired ratio is specific to this loop and implementation. It motivates testing specialized constraints or precompiles for frequent operations.

[Full findings and six charts](phase-3-research-findings.md) · [Raw measurements](vm/038.csv) · [Benchmark reproduction](vm/benchmarks.md)

## Phase 4 measurements

On an Apple M1 Pro with 16 GB, the [serial study](experiments/047-benchmarks.md) used one warmup block and ten measured blocks with alternating order. These are first-proof medians for the largest workloads. VM rows include padding.

| Workload | Mode | Prove ms | Verify ms | Proof bytes | Peak RSS MiB |
|---|---|---:|---:|---:|---:|
| Fibonacci 2²⁰ | v1 | 3283.981 | 3.372 | 580,008 | 880.64 |
| Fibonacci 2²⁰ | ext | 4439.385 | 3.415 | 585,128 | 967.15 |
| Fibonacci 2²⁰ | extmp | 4437.335 | 2.597 | 303,220 | 967.59 |
| Fibonacci 2²⁰ | deep | 5696.055 | 3.463 | 585,144 | 967.14 |
| VM 2¹⁸ | v1 | 3274.100 | 3.476 | 562,268 | 636.70 |
| VM 2¹⁸ | ext | 4419.605 | 3.400 | 504,551 | 579.92 |
| VM 2¹⁸ | extmp | 4405.447 | 2.713 | 255,243 | 581.20 |
| VM 2¹⁸ | deep | 4716.746 | 3.473 | 504,567 | 581.05 |

Quartic proving took 35.05% longer for Fibonacci and 35.23% longer for the VM than v1 by median paired change. Relative to independent quartic paths, **Merkle multiproofs reduced serialized bytes by 48.18% and 49.41%**, respectively. The single-point DEEP step added 28.49% and 7.04% to quartic proving time. See the [findings](phase-4-research-findings.md), [raw observations](results/phase4) and [charts](results/phase4/charts).

These Phase 4 times predate the one-shot leaf encoding of Experiment 068, which is now the default.

## Merkle leaf encoding (Experiment 068)

Profiling at 2²⁰ Fibonacci rows in `ext` attributed 76.6% of serial proving time to Merkle commitments. Hashing rows of up to 16 limbs in one call left every proof byte unchanged and shortened proving, by median paired change over 16 alternating pairs per mode:

| Mode | Previous leaf path | One-shot leaves | Median paired change [95% CI] |
|---|---:|---:|---:|
| ext | 4,321.16 ms | 3,899.82 ms | −9.67% [−10.09, −9.48] |
| extmp | 4,319.85 ms | 3,906.49 ms | −9.76% [−9.98, −9.42] |

VM proving fell by 2.9% to 5.2%. That figure is uncertain: it was measured under memory pressure, has an order effect and was not rerun. Streaming frontier generation gave no end-to-end benefit and is off by default. The original claim that peak memory would not change was falsified by its own criterion, although the observed differences are at most 0.05%. See [068](experiments/068-merkle-profiling.md) and claims K1–K4.

## VM memory cost

**Measured cost.** On an Apple M1 Pro with 16 GiB, the [release harness](../examples/memory_cost.rs) ran each case once to warm up and four times for measurement, alternating the order of the register-only pair. These single-threaded medians cover 4,002 steps padded to 4,096 rows.

| Program | Mode | Proving | Verification | Proof bytes |
|---|---|---:|---:|---:|
| Register copies | `ext` | 65.023 ms | 1.937 ms | 264,743 |
| Register copies | `mem` | 107.542 ms | 2.378 ms | 322,762 |
| 1,000 stores and 1,000 loads | `mem` | 107.290 ms | 2.371 ms | 322,762 |

On the same register program, `mem` used 1.654× the proving time and 1.219× the proof bytes. The small sample covers these workloads only. The legacy modes cannot prove the read/write program. See the [raw CSV](results/060-memory.csv) or run `cargo run --release --example memory_cost`.

## Testing and reproduction

Run the CPU test suite, exercise the original Fibonacci API and rebuild the VM charts from the archived data with Python 3.

```sh
cargo test --workspace
cargo test --workspace --release --all-features
cargo run --release --example fibonacci -- --rows 65536
python3 scripts/vm_charts.py
```

See the [backend mathematics](mathematics.md), [Fibonacci protocol](protocol.md), [Phase 1 reproduction](reproduction.md), [Phase 2 reproduction](phase-2-reproduction.md) and [Experiment 061 reproduction](experiments/061-security-transcript.md#reproduction).

## References

- [Plonky3](https://github.com/Plonky3/Plonky3) and [Winterfell](https://github.com/facebook/winterfell) provide the comparison systems.
- [BLAKE3](https://github.com/BLAKE3-team/BLAKE3) and [Rayon](https://github.com/rayon-rs/rayon) provide hashing and optional CPU parallelism.
- [Miha Stopar’s WHIR study](https://ethresear.ch/t/gpu-accelerated-whir-proving-on-apple-silicon/24762) informed the Metal investigation.
- [Performance summary](performance-summary.md), [Phase 2 ledger](phase-2-performance-summary.md) and [research history](../RESEARCH_PROGRESS.md) link decisions to the underlying evidence.
