# stark-prover

A STARK prover and verifier built from scratch in Rust, with reproducible performance experiments on Apple Silicon.

The prover commits to a two-column Fibonacci execution over **BabyBear**. An independent verifier checks the claimed endpoints using Merkle openings, algebraic constraints and radix-2 FRI. The implementation includes field arithmetic, polynomial operations, FFTs, the transcript, proof serialization and the verification algorithm. The default library depends only on BLAKE3. The parallel backend adds Rayon.

> **Research use only.** There is no formal soundness analysis, independent security audit, extension-field challenge sampling or zero-knowledge masking. Proofs disclose witness evaluations. The project makes no security-bit claim.

## Local Apple Silicon research

See [Engineering a STARK Prover on Apple Silicon](docs/research-findings.md), the [experiment ledger](docs/performance-summary.md) and [reproduction instructions](docs/reproduction.md). At 2²⁰ rows the final ten-block comparison measured median proving times of 3.283 s serial, 591 ms with eight compact CPU workers and 327 ms with CPU workers and Metal commitments. The CPU path is portable. Metal requires a trusted, separately built macOS helper. The proof protocol is unchanged.

```sh
cargo run --release --features compact,parallel --example parallel -- 8
cargo run --release --features low-memory --example fibonacci -- --rows 1048576
```

## Historical performance through Experiment 003

**1,048,576 Fibonacci rows · Apple M1 Pro · 16 GB unified memory · single CPU thread · BabyBear · BLAKE3**

| Metric | Experiment 003 |
| --- | ---: |
| Original prover | 6.342 s |
| 003 prover | **3.653 s** |
| Cumulative paired time reduction | **42.78%** |
| 003 verification | 3.033 ms |
| Median peak resident memory | 875.21 MiB |
| Serialized proof | 580,008 bytes |
| Passing tests | 55 in each of debug and release |

The original and 003 figures come from the same [Experiment 003 runs](docs/experiments/003-paired.csv). The original control uses scalar inversions, direct domain powers and recursive FFTs. The 003 prover uses all three optimizations. The reduction is the median percentage saved within each of ten measurement blocks. Computing a percentage from the two independent time medians gives a different statistic. [Full methodology and ranges](docs/experiments/003-in-place-fft.md#measurement-design).

## Quick start

Install [stable Rust and Cargo](https://rustup.rs/) with Rust 2024 edition support. Clone the repository and run the example.

```sh
git clone https://github.com/dragan2234/stark-prover.git
cd stark-prover
cargo build --release --locked
cargo run --release --example fibonacci -- --rows 65536
```

The example generates the trace, proves the statement, serializes and decodes the proof, then verifies it. It prints the endpoints, domain size, FRI rounds, timings, proof size and verification result. Default settings accept power-of-two lengths from 2 through 1,048,576.

### Verify a saved proof

Eight rows starting at $(1,1)$ end at $(21,34)$. The verifier requires the row count and both endpoints independently of the proof file. The save command replaces the selected file if it exists.

```sh
cargo run --release --example fibonacci -- --rows 8 --save target/fibonacci.bin
cargo run --release --example fibonacci -- --rows 8 --verify target/fibonacci.bin --initial 1 1 --final 21 34
```

Use `--initial 2 3` in proving mode to select another starting pair. All input field elements must be canonical residues.

### Rust API

```rust
use stark_prover::{
    BabyBear as F, FibonacciTrace, PublicInputs, StarkConfig, StarkProof, prove, verify,
};

fn main() -> stark_prover::Result<()> {
    let config = StarkConfig::default();
    let trace = FibonacciTrace::generate(F::ONE, F::ONE, 8)?;
    let statement = PublicInputs {
        length: 8,
        initial: [F::ONE; 2],
        final_state: [21, 34].map(F::new),
    };

    let bytes = prove(&trace, &statement, &config)?.to_bytes();
    let proof = StarkProof::from_bytes(&bytes)?;
    verify(&statement, &proof, &config)
}
```

## Research objectives

Fibonacci has a small constraint system whose arithmetic can be checked by hand. Its endpoints can also be computed efficiently by fast doubling. This makes it a useful controlled workload for studying the cost of proof construction. The benchmarks measure this specific AIR and do not predict general zkVM throughput or Ethereum verification costs.

The project investigates which parts of a prover dominate latency and memory, how much individual optimizations contribute, and whether different implementations preserve identical proof bytes. Recursive transforms and scalar composition evaluation remain available as reference implementations.

## Proving and verification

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

1. **Encode the trace.** Each step maps $(A,B)$ to $(B,A+B)$ modulo $p=2013265921$. Since $p-1=15\cdot 2^{27}$, the field supports large power-of-two subgroups. An inverse FFT interpolates each column to degree at most $n-1$. A coset FFT evaluates it on $4n$ points disjoint from the trace subgroup.
2. **Check the computation algebraically.** The algebraic intermediate representation (AIR) has two transition constraints and four boundary constraints. Divide each residual by its vanishing polynomial. Fiat–Shamir weights and degree shifts combine the six quotients into one polynomial of degree at most $n-1$.
3. **Test low degree.** Radix-2 FRI folds both trace columns and the composition polynomial. Each round uses a shared challenge and checks all three coordinates separately. The prover binds the final coefficients before drawing 32 query indices.
4. **Verify independently.** The verifier reconstructs the transcript, authenticates queried rows, checks fold consistency and recomputes the composition from the opened current and next rows. It never regenerates the complete trace.

With fixed protocol settings, proving takes $O(N\log N)$ field work and $O(N)$ memory for extended size $N$. Independent authentication paths give $O(q\log^2 N)$ verification work and proof growth for $q$ queries.

See the [mathematical derivations](docs/mathematics.md), [protocol and wire format](docs/protocol.md) and [architecture](docs/architecture.md).

## Code map

| Area | Source |
| --- | --- |
| Arithmetic and transforms | [Field](src/field.rs), [polynomials](src/polynomial.rs), [FFT](src/fft.rs), [domains and LDE](src/domain.rs) |
| Witness and AIR | [Trace](src/trace.rs), [Fibonacci](src/fibonacci.rs), [composition](src/composition.rs) |
| Commitments and challenges | [Merkle trees](src/merkle.rs), [transcript](src/transcript.rs), [FRI](src/fri.rs) |
| Public API | [Configuration](src/config.rs), [proof format](src/proof.rs), [prover](src/prover.rs), [verifier](src/verifier.rs) |
| Examples and validation | [CLI](examples/fibonacci.rs), [tests](tests), [benchmarks](benches) |

## Optimization history

Each report uses its own fresh controls and records the raw observations. The rows below are historical results at 1,048,576 trace rows. Percentages describe the incremental change from each experiment's own baseline. Do not add them to estimate the cumulative gain.

| Experiment | Selected implementation | Median proving | Paired reduction |
| --- | --- | ---: | ---: |
| [001 — Montgomery batch inversion](docs/experiments/001-batch-inversion.md) | 1,024 denominator products per batch | 5.684 s | 8.96% |
| [002 — Domain exponentiation elimination](docs/experiments/002-domain-exponentiation.md) | Periodic vanishing values and a geometric recurrence | 5.034 s | 11.82% |
| [003 — Iterative in-place FFT](docs/experiments/003-in-place-fft.md) | Precomputed twiddles and reusable LDE storage | 3.653 s | 28.12% |

The [earlier seven-size baseline](docs/benchmarks.md) used one process per size, with a warmup and three repetitions. Its 6.361 s result belongs to that earlier run. The 6.342 s original control above was measured again during Experiment 003.

## Reproduce the measurements

The published experiments used optimized Cargo builds on ARM64 macOS 26.2 with rustc 1.98.1. Each paired run used a fresh process per proof, a discarded warmup block and ten measured blocks per workload, alternating execution order. Proving includes setup and cleanup but excludes trace generation, serialization and verification. Verification starts with a decoded proof. RSS covers the whole process. System-wide swap activity occurred during the largest FFT experiment, so the small differences in RSS do not establish a memory saving.

Run the current prover across seven sizes after building the project. RSS is recorded where supported.

```sh
mkdir -p target
cargo bench --bench stark > target/results.csv
```

Regenerate tables from the archived CSV files with Python 3.10 or newer. No new measurements are needed.

```sh
python3 -B benches/summarize_batch.py
python3 -B benches/summarize_powers.py
python3 -B benches/summarize_fft.py
```

To repeat the latest experiment on macOS, allow access to the RSS counters used by `/usr/bin/time -l`. The scripts write fresh results under `target/`. The experiment reports include the corresponding commands for earlier variants.

```sh
python3 benches/run_fft.py micro
python3 benches/run_fft.py pilot
python3 benches/run_fft.py paired C E
python3 -B benches/summarize_fft.py target/experiment-003
```

## Tests and contributions

Install the formatting and lint components, then run the same checks as [CI](.github/workflows/ci.yml).

```sh
rustup component add rustfmt clippy
cargo fmt --check
cargo check --all-targets
cargo test
cargo test --release
cargo clippy --all-targets -- -D warnings
```

For changes to arithmetic or proof construction, include differential tests against the reference paths. For performance claims, record hardware, compiler, timing boundaries, raw measurements and paired controls. CI checks the benchmark targets without running performance experiments.

## Limitations and roadmap

The prover currently supports a fixed two-column Fibonacci AIR. All challenges use the small BabyBear base field. Challenge cancellation, repeated queries and transcript grinding require analysis. By default the prover retains full Merkle trees and transmits independent authentication paths. No Ethereum verifier is included.

Research priorities include reducing commitment transfer costs and proof size, evaluating extension-field challenges with explicit soundness bounds, and generalizing the AIR. Ethereum-oriented work would also need a verifier cost model and independent review.
