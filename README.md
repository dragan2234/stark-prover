# STARK Prover

A STARK prover and verifier built from scratch in Rust, with a reproducible performance study on Apple Silicon.

[Research report](docs/research-findings.md) · [14 experiments](#experiment-index) · [Raw measurements](docs/results/) · [Reproduction guide](docs/reproduction.md)

## Phase 2 · Experiments 015–025

[Technical report](docs/phase-2-research-findings.md) · [Results and charts](docs/phase-2-performance-summary.md) · [Reproduction](docs/phase-2-reproduction.md) · [Raw measurements](docs/results/phase2/)

In 50 paired blocks at 1,048,576 rows, the research hybrid took **216.061 ms** for a first proof and **153.830 ms** for a third proof in the same process. It beat the faster pinned Plonky3 run in every block. The local CPU alone lost that comparison. Protocol parameters and hardware usage differ. See the [competitive report](docs/experiments/024-competitive-benchmarking.md) for uncertainty, latency tails and the separate wide workloads where Plonky3 was faster.

## Phase 1 key findings

**327.237 ms to prove 1,048,576 Fibonacci rows** on an Apple M1 Pro with eight CPU workers and Metal commitments. The hybrid verified in **3.063 ms** and processed **3.20 million rows/s**. Its **19.20×** speedup over the original serial prover combines algorithmic improvements, multicore execution and GPU acceleration.

The **low-memory serial** backend reached **114.76 MiB** peak RSS. All five retained configurations produced [byte-identical proofs](benches/check-bytes.sh) against the published reference.

> This educational implementation has no independent cryptographic audit, formal soundness analysis, extension-field challenges or zero-knowledge masking. Proofs reveal witness evaluations.

## Performance results

[Experiment 013](docs/experiments/013-final-comparison.md) used BabyBear, BLAKE3 and 1,048,576 rows on an M1 Pro with 16 GB unified memory and 14 GPU cores. The table gives medians from [ten measured blocks](docs/results/013-paired.csv) after warmup. Each proof ran in a new process. Execution order reversed between blocks.

| Implementation | Proving time | Peak RSS |
|---|---:|---:|
| Original serial | 6,281.893 ms | 877.29 MiB |
| Experiment 003 | 3,676.415 ms | 875.38 MiB |
| Optimized serial | 3,283.049 ms | 879.86 MiB |
| Low-memory serial | 3,366.788 ms | 114.76 MiB |
| Compact CPU, 8 workers | 591.009 ms | 207.52 MiB |
| Metal hybrid, 8 workers | 327.237 ms | 265.36 MiB |

Proving includes setup and synchronization. Trace generation, serialization and verification are separate. RSS covers the Rust process. The [Metal helper](docs/results/013-paired-profile.csv) had a separate median peak of **159.37 MiB**. Simultaneous unified-memory consumption was not measured.

![Median proof times from 6.282 seconds for the original serial implementation to 0.327 seconds for the hybrid](docs/results/times.svg)

<details>
<summary>Speedup and CPU thread scaling</summary>

![Median proving time ratios against the original serial implementation](docs/results/speedup.svg)

The thread scan measures speedup against each system’s own one-worker run. It uses full tree retention for the local prover. The compact CPU measurements above come from a separate paired comparison.

![Exploratory one-to-eight worker scaling for the local CPU prover and Plonky3](docs/results/threads.svg)

</details>

## Overview

This project proves a two-register Fibonacci recurrence. The verifier checks the claimed initial and final states without regenerating the trace. The default Rust library depends only on BLAKE3. Optional CPU parallelism uses Rayon.

### Research motivation

Fibonacci is easy to check independently by fast doubling. Its small constraint system makes it possible to isolate transform, commitment and opening costs while keeping the public statement fixed. These timings describe one workload on one machine.

### Implemented features

- BabyBear arithmetic, polynomial interpolation, coset FFTs and low-degree extension (LDE)
- A two-column algebraic intermediate representation (AIR), Fiat–Shamir transcript and coordinate-wise radix-2 FRI
- Indexed Merkle openings, deterministic proof encoding and an independent verifier
- Reference algorithms, optional memory and execution backends, and isolated Plonky3 and Winterfell comparisons

## Quick start

### Installation

Install [stable Rust and Cargo](https://rustup.rs/). To use the study before it reaches the default branch, check out the research branch.

~~~sh
git clone https://github.com/dragan2234/stark-prover.git
cd stark-prover
git switch research/apple-silicon-stark-performance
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

## Memory-efficient Merkle commitments

The compact backend keeps the root of each eight-leaf subtree and all levels above it. Low-memory mode uses 256 leaves per subtree. Both reconstruct omitted siblings from the committed rows at query time. [Experiment 007](docs/experiments/007-memory-efficient-proving.md) found little change in serial latency at eight leaves and a 1.69% paired time cost at 256.

![Median Rust process RSS in Experiment 013, excluding the GPU helper](docs/results/rss.svg)

<details>
<summary>Time–memory Pareto frontier</summary>

![Experiment 007 measured full retention and checkpoint groups of eight and 256 leaves](docs/results/pareto.svg)

</details>

## Apple Metal acceleration

The [experimental Metal backend](docs/experiments/012-metal-gpu.md) computes indexed BLAKE3 trees and returns checkpoint digests. The CPU handles transforms, composition, folding and openings. A separate Swift process receives witness data. Use only a trusted helper built from this checkout on macOS with Xcode.

~~~sh
mkdir -p target
xcrun swiftc -O comparisons/metal/Study.swift -o target/metal-study
STARK_METAL_HELPER="$PWD/target/metal-study" cargo run --release --features parallel,compact,metal --example parallel -- 8
~~~

## Competitive benchmarks

[Experiment 013](docs/experiments/013-final-comparison.md) measured the local compact CPU at 591.009 ms and hybrid at 327.237 ms. Plonky3’s high-arity CPU configuration took 512.484 ms with eight workers. Serial Plonky3 took 2,436.561 ms with that preset and 5,999.715 ms with fourfold expansion. Winterfell’s serial run took 3,361.544 ms on a different field.

[Experiment 014](docs/experiments/014-research-opportunities.md) then tested Plonky3’s faster small-batch transform. This [separate confirmation](docs/results/014-confirm.csv) used eight CPU workers in each configuration.

| Implementation | Median proving | Median proof bytes |
|---|---:|---:|
| Compact CPU | 603.857 ms | 580,008 |
| Metal hybrid | 345.031 ms | 580,008 |
| Plonky3 small-batch CPU | 496.234 ms | 242,708 |

The hybrid beat Plonky3 in **8 of 10** blocks. The two-sided sign test gave **p = 0.1094**, so a repeatable advantage remains statistically inconclusive. Plonky3 won all ten CPU-only comparisons.

Our prover uses base-field challenges, indexed BLAKE3 trees, 4× expansion, binary folds, 32 queries and no grinding. [Plonky3](docs/experiments/004-plonky3-comparison.md) uses quartic extension challenges and a Poseidon2 two-adic FRI polynomial commitment scheme with 100 queries. Its high-arity preset uses 2× expansion, folds up to eight and proof-of-work. Winterfell uses Goldilocks, quadratic extension challenges, BLAKE3, DEEP composition, 50 queries and no grinding. The field changes the Fibonacci values. These comparisons establish no equivalent security level.

## Running benchmarks

~~~sh
cargo test
cargo test --release
cargo bench --bench stark > target/results.csv
~~~

### Reproducing research results

Use a full clone with the historical commits and Python 3.11 or newer. The [build matrix](docs/reproduction.md) identifies the exact sources, compiler flags, warmups and measurement boundaries. The following commands audit the recorded results and regenerate all eight SVGs without timing new proofs.

~~~sh
python3 benches/audit.py
python3 benches/charts.py
python3 benches/final_tables.py
python3 benches/backend.py
~~~

## Experiment index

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

## Current limitations

The v1 library is specific to Fibonacci. Research-only [AIR2](docs/experiments/022-generic-air.md) supports independent pairs with two transition rules. Neither has an extension-field implementation. It offers no zero-knowledge masking or formal soundness bound. The experimental GPU helper, operating system scheduling and memory pressure affect the results. No Ethereum verifier is included.

## Future research

The [transfer study](docs/experiments/025-research-transfer.md) examines memory-aware checkpoint scheduling and shape-dependent execution against existing designs in leanVM, Plonky3 and other systems.

## References

- [Plonky3](https://github.com/Plonky3/Plonky3) and [Winterfell](https://github.com/facebook/winterfell) provide the comparison systems.
- [BLAKE3](https://github.com/BLAKE3-team/BLAKE3) and [Rayon](https://github.com/rayon-rs/rayon) provide hashing and optional CPU parallelism.
- [Miha Stopar’s WHIR study](https://ethresear.ch/t/gpu-accelerated-whir-proving-on-apple-silicon/24762) informed the Metal investigation.
- [Performance summary](docs/performance-summary.md) and [research history](RESEARCH_PROGRESS.md) link decisions to the underlying evidence.
