# STARK Prover

A STARK prover and verifier built from scratch in Rust, exploring high-performance proving, adaptive Merkle commitments and GPU acceleration on Apple Silicon.

[25 experiments](#experiment-index) · [Phase 1 report](docs/research-findings.md) · [Phase 2 report](docs/phase-2-research-findings.md) · [Raw data](docs/results/phase2/) · [Reproduction](docs/phase-2-reproduction.md)

The project asks how much proving time and memory can be saved while keeping a small, inspectable protocol and byte-identical proofs. Phase 1 built the Fibonacci prover and compared serial, multicore and Metal implementations. Phase 2 studied which Merkle levels to keep, how to avoid unnecessary memory transfers and when GPU execution pays off. A separate research protocol tests wider computations.

> **Research software.** The local protocols use base-field challenges and reveal witness evaluations. They have no zero-knowledge masking, formal soundness analysis or independent cryptographic audit.

## Performance at one million rows

**29.28× cumulative speedup** in the [30-block historical comparison](docs/results/phase2/024-controls.csv). The ratio uses fresh-process medians of 6,520.975 ms for the original serial prover and 222.696 ms for the Phase 2 hybrid. It combines algorithmic changes, multicore execution and GPU acceleration.

The local timings in this section use 1,048,576 Fibonacci rows over BabyBear, indexed BLAKE3 commitments and an Apple M1 Pro with 16 GB unified memory and 14 GPU cores. [Experiment 024](docs/experiments/024-competitive-benchmarking.md) measured two distinct groups. The competitive group used two sessions of 25 paired blocks with three proofs per process. Cold means the first proof with a fresh helper. It does not imply a cleared OS or shader cache.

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

In a [separate 30-proof process](docs/results/phase2/024-sustain.csv), proofs 3–30 had a median of **169.690 ms**. Across all 30 proofs, total rows divided by summed proving times gave **5.96 million rows/s**. These warm results are excluded from the cumulative speedup.

![Historical medians from 6,521 ms original to 223 ms Phase 2 hybrid](docs/results/phase2/charts/time.svg)

<details>
<summary>Historical speedup and memory charts</summary>

![Ratios of original and variant medians, reaching 29.28 times for the hybrid](docs/results/phase2/charts/speedup.svg)

![Peak host RSS fell to 118.78 MiB for low-memory serial and 142.17 MiB for the fresh hybrid control](docs/results/phase2/charts/memory.svg)

</details>

### Throughput, verification and memory

| Sample | Rows/s¹ | Median verification | Proof bytes | Median peak RSS |
|---|---:|---:|---:|---:|
| Historical · optimized serial | 316,776 | 3.083 ms | 580,008 | 879.86 MiB |
| Historical · low-memory serial | 310,746 | 3.082 ms | 580,008 | **118.78 MiB** |
| Competitive · compact CPU, first | 1,869,616 | 3.083 ms | 580,008 | 213.73 MiB |
| Competitive · hybrid, first | 4,853,152 | 3.102 ms | 580,008 | 144.05 MiB |
| Competitive · hybrid, third | 6,816,467 | 3.091 ms | 580,008 | 144.05 MiB |

¹ Rows divided by median proving time. RSS is the Rust process high-water mark for the entire session. The separate Swift helper and shared Metal allocations have different lifetimes. Adding their peaks would not measure simultaneous unified-memory usage. Fresh hybrid P95 was 249.864 ms in the competitive sample and 862.576 ms in the historical sample. See the [latency distributions and stage breakdown](docs/phase-2-performance-summary.md).

## Competitive benchmarking

### Fibonacci · 1,048,576 rows, two columns

Across [session A](docs/results/phase2/024-A.csv) and [session B](docs/results/phase2/024-B.csv), the [predeclared comparator](docs/experiments/024-preregistration.md) took the faster of two pinned Plonky3 DFT backends **in each block**. This gives Plonky3 hindsight. Its median was 472.216 ms. The Metal hybrid won **50/50** fresh comparisons and saved a median **53.84%** per pair (95% sign interval **53.35%–55.03%**). **Plonky3 won the CPU-only comparison** with 50/50 wins against our compact CPU.

![First and third proof times for Plonky3 small, standard, local CPU and local hybrid](docs/results/phase2/charts/competitive.svg)

### Wider AIRs · 65,536 rows, 32 columns

**Plonky3 won both wider comparisons.** Each row is the median of [ten paired blocks](docs/results/phase2/024-wide.csv). AIR2 commits each independent pair separately and then commits a projection and quotient. The Plonky3 adapter uses one wider trace matrix with matching endpoint and transition constraints.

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

The two systems make different security assumptions. The timings do not establish equivalent security or a universal ranking. The [Winterfell comparison](https://github.com/facebook/winterfell/tree/2f78ee9bf667a561bdfcdfa68668d0f9b18b8315) uses Goldilocks, so even the modular statement differs. See [complete results](docs/experiments/024-competitive-benchmarking.md).

## Quick start

### Installation

Install [stable Rust and Cargo](https://rustup.rs/). The research branch includes both phases.

~~~sh
git clone https://github.com/dragan2234/stark-prover.git
cd stark-prover
git switch research/stark-performance-phase-2
cargo build --release --locked
cargo run --release --example fibonacci -- --rows 65536
~~~

### Running examples

The example generates, serializes, decodes and verifies a proof. For eight rows starting at (1,1), the expected final pair is (21,34).

~~~sh
cargo run --release --example fibonacci -- --rows 8 --save target/fibonacci.bin
cargo run --release --example fibonacci -- --rows 8 --verify target/fibonacci.bin --initial 1 1 --final 21 34
cargo run --release --features low-memory --example fibonacci -- --rows 1048576
cargo run --release --features parallel,compact --example parallel -- 8
cargo run --release --features research,parallel --example wide -- 4096 8 quad
~~~

See the [library example](src/lib.rs) and [CLI](examples/fibonacci.rs) for the Rust API and flags.

## Architecture

```mermaid
flowchart TD
    P[Public statement and configuration] --> T[Fiat-Shamir transcript]
    W[Fibonacci trace] --> L[Interpolate and extend both columns]
    L --> R[Commit to trace rows]
    R --> T
    T --> A[Weight the six AIR quotients]
    L --> A
    A --> C[Commit to composition evaluations]
    R --> F[Fold three coordinates with FRI]
    C --> F
    F --> Q[Bind final coefficients and sample queries]
    Q --> B[Encode proof and Merkle openings]
    B --> V[Independent verifier]
    P --> V
```

### Mathematical foundations

1. **Encode the trace.** Each step maps $(A,B)$ to $(B,A+B)$ modulo $p=2013265921$. Since $p-1=15\cdot 2^{27}$, the field supports large power-of-two subgroups. An inverse FFT interpolates each column to degree at most $n-1$. A coset FFT evaluates it on $4n$ points disjoint from the trace subgroup.
2. **Check the computation algebraically.** The algebraic intermediate representation (AIR) has two transition constraints and four boundary constraints. Divide each residual by its vanishing polynomial. Fiat–Shamir weights and degree shifts combine the six quotients into one polynomial of degree at most $n-1$.
3. **Test low degree.** Radix-2 FRI folds both trace columns and the composition polynomial. Each round uses a shared challenge and checks all three coordinates separately. The prover binds the final coefficients before drawing 32 query indices.
4. **Verify independently.** The verifier reconstructs the transcript, authenticates queried rows, checks fold consistency and recomputes the composition from the opened current and next rows. It never regenerates the complete trace.

With fixed protocol settings, proving takes $O(N\log N)$ field work and $O(N)$ memory for extended size $N$. Independent authentication paths give $O(q\log^2 N)$ verification work and proof growth for $q$ queries.

See the [mathematical derivations](docs/mathematics.md), [protocol and wire format](docs/protocol.md) and [architecture](docs/architecture.md).

### Supported AIRs

The public API proves the two-register Fibonacci recurrence. The optional [AIR2 framework](src/air2.rs) handles 1–64 independent pairs of one rule, either Fibonacci or the quadratic transition $(a,b) \mapsto (a^2+b,a)$. It uses a separate transcript and typed verifier. See [degree bounds and proof layout](docs/experiments/022-generic-air.md).

![At 65,536 rows the local hybrid beats the local CPU at widths 16 and 32 for both recurrences](docs/results/phase2/charts/air.svg)

[Experiment 023](docs/experiments/023-wide-air-scalability.md) compared our two backends in 30 fresh pairs per shape. At width two, CPU execution won the preliminary screen. The width-eight result was inconclusive.

## Implementation choices

- **Arithmetic and LDE.** Montgomery batch inversion and periodic domain powers reduce quotient cost. The iterative in-place FFT uses precomputed twiddles. AArch64 uses Barrett reduction. The research LDE connects inverse DIF and forward DIT through bit-reversed, coset-scaled coefficients to avoid two permutations.
- **CPU and storage.** Rayon parallelizes work within transcript stages. A tree with $N$ leaves and checkpoint stride $b$ retains $32(2N/b-1)$ digest bytes. Openings reconstruct omitted siblings. Compact and low-memory modes use fixed strides of 8 and 256. The [adaptive policy](docs/experiments/017-adaptive-checkpointing.md) chooses each tree's stride under an estimated host budget using transfer and recomputation costs.
- **Apple Metal.** An explicitly configured Swift helper receives canonical rows and builds indexed BLAKE3 trees. Four-leaf fusion keeps lower hashes in threadgroup memory. The research configuration reuses pipeline states and shared buffers, streams 1 MiB packets and reads retained digests directly into Rust. Transforms, composition, folding and openings remain on CPU.
- **Backend choice.** The [experimental selector](benches/phase2/auto.py) interpolates measured costs and caches choices. It runs separately from the default library. The crossover depends on matrix shape, startup state and machine.

![Cold CPU and hybrid proving times at three trace sizes, with CPU faster at 16,384 rows](docs/results/phase2/charts/crossover.svg)

[Experiment 019](docs/experiments/019-backend-autotuning.md) found little separation at 131,072 rows. Recalibrate on other hardware. Maximum fusion, sibling caching, explicit SIMD and specialized FRI packets did not earn a general recommendation. The [prior-work review](docs/experiments/025-research-transfer.md) covers existing subtree cuts, fusion and streaming approaches.

## Testing and reproduction

Stable Rust supports portable CPU builds. The full local validation counted **62 all-feature tests** per profile including doctests, and 58 with default features. A configured Metal helper is required for hardware checks.

~~~sh
sh benches/phase2/check.sh
python3 benches/phase2/audit2.py
python3 benches/phase2/compare.py
python3 benches/phase2/charts.py
~~~

The audit and tables use the committed CSVs. Chart generation updates derived SVGs. For local benchmarks use the [Phase 1 guide](docs/reproduction.md) or [Phase 2 guide](docs/phase-2-reproduction.md). To run the competitive study on Apple Silicon with Xcode, use a disposable checkout with full history. Move the archived Phase 2 results aside in that checkout first. Drivers refuse to overwrite existing raw captures.

~~~sh
sh benches/phase2/archive.sh
sh benches/phase2/competitive.sh pilot
sh benches/phase2/competitive.sh A
sh benches/phase2/competitive.sh small
sh benches/phase2/competitive.sh B
sh benches/phase2/competitive.sh controls
sh benches/phase2/sustain.sh
~~~

The [byte comparison](benches/phase2/bytes.sh) checks selected CPU and Metal outputs against the archived v1 reference. Use only a trusted helper because it receives witness data.

## Experiment index

### Phase 1 · Protocol and first optimization cycle

| Study | Question or outcome |
|---|---|
| [001 · Montgomery batch inversion](docs/experiments/001-batch-inversion.md) | One inversion per 1,024 denominators |
| [002 · Domain exponentiation](docs/experiments/002-domain-exponentiation.md) | Reuse periodic values and powers |
| [003 · Iterative in-place FFT](docs/experiments/003-in-place-fft.md) | Reuse plans and transform storage |
| [004 · Plonky3 comparison](docs/experiments/004-plonky3-comparison.md) | Match the public statement across proof systems |
| [005 · Merkle construction](docs/experiments/005-merkle-optimization.md) | Use one-shot hashing and contiguous levels |
| [006 · FRI profiling](docs/experiments/006-fri-optimization.md) | Retain geometric folding |
| [007 · Memory-efficient proving](docs/experiments/007-memory-efficient-proving.md) | Recompute omitted siblings |
| [008 · Field arithmetic](docs/experiments/008-field-arithmetic.md) | Use Barrett reduction on AArch64 |
| [009 · Advanced FFT](docs/experiments/009-advanced-fft.md) | Blocking showed no clear full-proof gain |
| [010 · Multicore scaling](docs/experiments/010-multicore.md) | Use bounded Rayon pools |
| [011 · ARM SIMD](docs/experiments/011-arm-simd.md) | Keep compiler vectorization |
| [012 · Apple Metal](docs/experiments/012-metal-gpu.md) | Offload commitments and keep FFTs on CPU |
| [013 · Final comparison](docs/experiments/013-final-comparison.md) | Compare ten configurations in fresh blocks |
| [014 · Research opportunities](docs/experiments/014-research-opportunities.md) | Measure sensitivity to Plonky3 backend selection |

### Phase 2 · Adaptive commitments and wider AIRs

| Study | Question or outcome |
|---|---|
| [015 · Metal Merkle fusion](docs/experiments/015-metal-merkle-fusion.md) | Fuse four leaves |
| [016 · Persistent Metal execution](docs/experiments/016-persistent-metal.md) | Direct reads and reusable buffers |
| [017 · Adaptive checkpointing](docs/experiments/017-adaptive-checkpointing.md) | Per-tree cut without cache |
| [018 · Small-batch FFT](docs/experiments/018-small-batch-fft.md) | Inverse DIF to forward DIT |
| [019 · Backend selection](docs/experiments/019-backend-autotuning.md) | Keep external selector experimental |
| [020 · Memory movement](docs/experiments/020-memory-movement.md) | Bounded encoding and direct replies |
| [021 · FRI commitments](docs/experiments/021-fri-commitments.md) | Keep original threshold |
| [022 · Generic AIR framework](docs/experiments/022-generic-air.md) | Separate typed AIR2 |
| [023 · Wide AIR scaling](docs/experiments/023-wide-air-scalability.md) | Shape-dependent hybrid use |
| [024 · Competitive benchmarking](docs/experiments/024-competitive-benchmarking.md) | Narrow hardware-specific claim |
| [025 · Research transfer](docs/experiments/025-research-transfer.md) | Test joint cost policy |

## Current limitations

This educational prover has no extension-field challenge implementation, independent audit, formal soundness bound or zero-knowledge masking. AIR2 only supports the two pair families above. Metal is experimental and platform-dependent. Long-session latency varies. Protocol and hardware differences limit comparisons across systems.

## Future research

Evaluate wider commitments, Merkle multiproofs, adaptive commitment scheduling and GPU tail latency. Extension-field arithmetic and DEEP-FRI would require separate protocol work. Test potential transfer to leanVM and Plonky3 against their native implementations.

## References

- [Plonky3](https://github.com/Plonky3/Plonky3) and [Winterfell](https://github.com/facebook/winterfell) provide the comparison systems.
- [BLAKE3](https://github.com/BLAKE3-team/BLAKE3) and [Rayon](https://github.com/rayon-rs/rayon) provide hashing and optional CPU parallelism.
- [Miha Stopar’s WHIR study](https://ethresear.ch/t/gpu-accelerated-whir-proving-on-apple-silicon/24762) informed the Metal investigation.
- [Performance summary](docs/performance-summary.md), [Phase 2 ledger](docs/phase-2-performance-summary.md) and [research history](RESEARCH_PROGRESS.md) link decisions to the underlying evidence.
