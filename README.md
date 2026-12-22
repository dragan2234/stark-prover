# STARK Prover & Algebraic VM

[![Lean verification](https://github.com/dragan2234/stark-prover/actions/workflows/lean.yml/badge.svg?branch=main)](https://github.com/dragan2234/stark-prover/actions/workflows/lean.yml)

An experimental STARK proving system and algebraic virtual machine built from scratch in Rust. It supports independent verification of program execution, Apple Silicon acceleration for specialized workloads and reproducible performance research.

[Experiment index](#experiment-index) · [Phase 1](docs/research-findings.md) · [Phase 2](docs/phase-2-research-findings.md) · [Phase 3](docs/phase-3-research-findings.md) · [VM examples](docs/vm/examples.md) · [Phase 4](docs/phase-4-research-findings.md) · [Phase 5](#phase-5-results)

The first two studies ask how fast a two-column Fibonacci prover can run on an Apple M1 Pro while preserving proof bytes. Phase 3 asks what it costs to prove the same computation on a programmable machine. At 32,767 iterations, the single-threaded VM took **32.73×** as long to prove in the median pair. Its verifier checked a proof of **163,836 instructions in 2.958 ms** without executing the program. Phase 4 measures the cost of quartic challenges and the proof size savings from shared authentication paths on both workloads.

> **Educational research.** The protocols reveal witness evaluations. There is no zero-knowledge masking, complete soundness proof or independent cryptographic audit. The experimental quartic protocols have no certified bit-security level.

**Research process.** From Experiment 060 on, experiments follow the [research protocol](RESEARCH_PROTOCOL.md). The [claims register](docs/claims.md) gives the status, evidence and falsifier of every claim in this README.

## Quick start

Install [stable Rust and Cargo](https://rustup.rs/). From the repository root run the following commands in a POSIX shell. No GPU is required.

```sh
cargo build --release --bin vm
VM=target/release/vm
PROGRAM=examples/programs/fibonacci.asm
$VM run "$PROGRAM"
$VM trace "$PROGRAM"
$VM prove "$PROGRAM" --output target/fib.bin
$VM verify "$PROGRAM" target/fib.bin --expected-r0 89
```

The [assembly file](examples/programs/fibonacci.asm) advances (1, 1) ten times to (89, 144). Its three setup instructions, five instructions per iteration and HALT take 54 steps. The CLI verifies a versioned binary in a new process. Pin the entire output and length with `--expected 89,144,0,144,0,0,0,0 --steps 54`. See [custom inputs and four more examples](docs/vm/examples.md).

```asm
SET R0, 1
SET R1, 1
SET R2, 10
loop:
    ADD R3, R0, R1
    MOV R0, R1
    MOV R1, R3
    SUB R2, R2, 1
    JNZ R2, loop
HALT
```

## Experimental quartic protocols

The legacy CLI and proof APIs still use v1. The separate `stark4` executable takes the full public statement and requires an explicit mode. `ext` uses quartic challenges and FRI. `extmp` authenticates the same values with shared Merkle paths. `deep` and `deepmp` add one out-of-domain claim before FRI. `ood` checks the AIR identity at an out-of-domain point (`stark4 prove ood FILE fib …` or `vm …`).

```sh
cargo build --release --bin stark4
target/release/stark4 prove extmp target/fib4.bin fib 8 1 1 21 34
target/release/stark4 verify extmp target/fib4.bin fib 8 1 1 21 34
```

The VM-only [`mem` mode](docs/experiments/060-vm-memory.md#results) supports 256 zero-initialized cells, independent Merkle paths and a separate memory product commitment. It has no DEEP step. Use `vm run` for execution and `stark4 prove mem` or `stark4 verify mem` for proofs.

See [VM and Fibonacci commands](docs/phase4/reproduction.md), [soundness assumptions](docs/phase4/soundness-analysis.md) and [performance tables](docs/phase-4-performance-summary.md).

### Phase 4 measurements

On an Apple M1 Pro with 16 GB, the [serial study](docs/experiments/047-benchmarks.md) used one warmup block and ten measured blocks with alternating order. These are first-proof medians for the largest workloads. VM rows include padding.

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

Quartic proving took 35.05% longer for Fibonacci and 35.23% longer for the VM than v1 by median paired change. Relative to independent quartic paths, **Merkle multiproofs reduced serialized bytes by 48.18% and 49.41%**, respectively. The single-point DEEP step added 28.49% and 7.04% to quartic proving time. See the [findings](docs/phase-4-research-findings.md), [raw observations](docs/results/phase4/) and [charts](docs/results/phase4/charts/).

## Phase 5 results

The [literature review](docs/phase5/literature-map.md) examines Reed–Solomon proximity gaps. In the unique-decoding regime, [BCIKS Theorem 1.7](https://www.math.toronto.edu/swastik/GS-FRI.pdf) gives correlated agreement on a common set for the composition word and all trace columns. The [protocol model](docs/phase5/protocol-model.md) maps the hypotheses to the Rust prover and verifier.

The [informal derivation](docs/phase5/joint-proximity.md) follows passing FRI paths backward from the terminal polynomial. It uses equal-size fibers and controls accidental agreement at individual positions. The [mathematical review](docs/phase5/mathematical-review.md) clarifies the additional mask exception in protocol 3. See the [proof dependencies](docs/phase5/proof-dependencies.md).

**Conditional upper bounds on false acceptance** for protocol 2 in a single ideal interactive execution with 4,096 rows, blowup 4 and 32 independent starting indices follow. These are calculated bounds. They do not measure failure rates or establish a security level for executable proofs.

| Analysis | Fibonacci, width 2 | VM example, width 43 |
|---|---:|---:|
| Phase 4 | 0.88672040 | 0.99185052 |
| Common agreement alone | 0.69625430 | 0.69625430 |
| Common agreement and backward paths | 0.00010045 | 0.00010045 |

[Full numerical grid](docs/results/phase5/joint-proximity.csv) · [Exact rational calculator](scripts/phase5/joint_proximity.py) · [Parameter limits and reproduction](docs/experiments/050-joint-proximity.md)

### Lean verification coverage

**What Lean establishes.** Given a good projection draw and enough matching sites, the recovered trace columns agree with the committed words on the original accepting set. Within the unique-decoding radius, every successful recovery of the same fixed columns yields the same trace polynomials, even when later challenges and accepting sets differ. If the domain and trace values come from the base field, those polynomials have base-field coefficients. With the scoped local checks and sufficient shifted overlap, every such recovery outside the fixed AIR exception set satisfies the abstract AIR.

The [Lean project](formal/Stark.lean) uses Lean 4.19.0 and Mathlib v4.19.0. The [compiled declaration audit](formal/Audit.lean) permits only `propext`, `Classical.choice` and `Quot.sound`. The [formalization register](docs/phase5/formalization-progress.md) lists the checked statements and their hypotheses.

| Proof step | What Lean checks |
|---|---|
| [052 · Foundations](formal/Stark/Basic.lean) | Finite sets, polynomial identity, RS distance lower bound, unique decoding and query counts |
| [053 · Affine cancellation](formal/Stark/Affine.lean) | Uniform fibers, exact zero counts and a union bound over coordinates |
| [054 · Actual-coordinate recovery](formal/Stark/Agreement.lean) | Outside one exceptional set, every close polynomial recovers joint agreement at every matching site |
| [055 · Binary FRI](formal/Stark/Folding.lean) | Opposite signs, squaring fibers, degree bounds and one-step recovery |
| [056 · Backward induction](docs/phase5/backward-induction.md) | Recovery on the original passing positions through any finite binary schedule, plus adaptive fold counts |
| [057 · Single-point DEEP](docs/phase5/deep-formalization.md) | Quotient reconstruction, the claimed value at the off-domain point and combined mask and fold counts |
| [063 · Projection recovery](formal/Stark/Projection.lean) | Given `recovers`, a degree-below-k mixture witness on S with at most e sites outside S yields joint witnesses on S and a polynomial identity for the mixture |
| [062 · Canonical trace decoding](formal/Stark/Decoder.lean) | The decoder returns `none` exactly when no nearby polynomial exists. For 1 ≤ k ≤ m and 2e < m − k + 1, at most one polynomial fits each word on the m-point domain |
| [064 · Base-field descent](formal/Stark/BaseField.lean) | Interpolation at k distinct base points with base values identifies the decoded polynomial as the image of a base polynomial of degree below k |
| [065 · Scoped AIR recovery](formal/Stark/AirRecovery.lean) | For a fixed trace, the exceptional fraction of full independent weight draws is at most 1/Q under uniform sampling. The later projection bound still needs `imageGap` for each composition word. |

**Prior work.** This is a learning formalization. The [original comparison](docs/experiments/058-comparative-verification.md) found overlap for 49 of the 68 declarations it surveyed. [ArkLib](https://github.com/Verified-zkEVM/ArkLib) at deda469 already proves unique-decoding correlated agreement, Reed–Solomon line MCA, backward FRI recovery and adaptive FRI soundness. See the [upstream axiom check](docs/experiments/059-arklib-axioms.md).

**External premise.** In the unique-decoding regime, let M be the domain size and Q the field size. The BCIKS hypothesis `imageGap` says that if more than M/Q of the distinct words in a fixed affine family are close to the code, the offset and all directions agree with low-degree polynomials on a common set at the same radius. The conditional proofs take this implication explicitly. Lean has not proved BCIKS here.

**Deterministic recovery.** Outside the defined exceptional draws, the backward induction recovers a polynomial on the same passing paths, including schedules that stop with a nonconstant terminal polynomial. With one DEEP mask it also recovers the original mixed word on those sites and proves P(z) = v.

**Conditional counting.** For uniform fold challenges and incoming words fixed by earlier draws, the exceptional fraction is at most (m − Mᵣ)/Q. A single mask adds at most m/Q when the word, point and claim are fixed before the mask. Here m and Mᵣ are the initial and terminal domain sizes. These counts cover only this part of the interaction.

```mermaid
flowchart TD
    A[Checked affine cancellation and RS lemmas] --> B[Conditional actual-coordinate bound]
    G[External BCIKS premise] --> B
    F[Checked binary FRI and path density] --> R[Deterministic backward recovery outside exceptions]
    R --> D[Single-point DEEP recovery outside exceptions]
    B --> C[Conditional adaptive exception counts]
    R --> T[Projection recovery given a good draw]
    D --> T
    B --> T
    T --> U[Canonical trace under unique decoding]
    U --> V[Base-field descent given embedded nodes and values]
    U --> X[Scoped AIR satisfaction given joint witnesses and local checks]
    A --> X
    X --> Y[Conditional projection and AIR recovery]
    V --> Y
    B --> Y
    Y --> I
    Z[Open Rust refinement and binding] --> I[Open full interactive soundness bound]
    C --> I
    classDef checked fill:#e0f6e4,color:#142d19
    classDef conditional fill:#fff0c2,color:#443400
    classDef openTask fill:#eee,color:#222
    class A,F,R,D,U,V,X checked
    class B,C,T,Y conditional
    class G,Z,I openTask
```

**Remaining obligations**

- Connect verifier openings, the BabyBear embedding and the concrete domain to the model. Show that the committed trace is fixed before the AIR weights and that the recovered FRI word matches the projection on the accepting set.
- Supply `imageGap` or retain it as an explicit assumption. Relate the actual emitted constraints to the scoped Lean model. The CPU all-row expressions still require a concrete translation and degree check.
- Combine the conditional bounds across adaptive histories and final queries. The full interactive theorem remains open. Computational commitment binding, Fiat–Shamir security and verification of the Rust implementation require separate arguments. The single-point construction covers one DEEP step.

[Lean learning guide](docs/phase5/lean-learning-guide.md) · [Detailed proof dependencies](docs/phase5/proof-dependencies.md) · [Reproduction instructions](formal/README.md)

Phase 5 used AI assistance for the literature search, mathematical derivations, second review, Lean proofs and documentation. The original second review used the same project context. The critics of Experiments 060–065 were AI agents in fresh contexts. None of these reviews is external peer review, and the project makes no novelty claim.

## Security estimate

[Experiment 061](docs/experiments/061-security-transcript.md) audits each mode's Fiat–Shamir transcript and estimates its soundness. Every estimate is conditional, and none is a certified security level.

- **Transcripts.** Every mode binds its statement, parameters and commitments before the challenges that depend on them. Independent replays and 115 fault runs found no gap.
- **The AIR is checked only at query points.** Six modes check the AIR identity only inside the evaluation domain. A measured attack passes each query of a false statement with probability about 1/2. It ran at blowup 4, and its construction predicts the same rate at any blowup. A refinement raises the rate toward (1 + ρ)/2 for Fibonacci. At the defaults of blowup 4 and 32 queries, no analysis can give Fibonacci more than 21.7 bits. The legacy figure of 64 bits holds for no measured mode. The experimental `ood` mode checks the AIR at a random point outside the domain. The attack was accepted in none of the runs against it, with proofs 5% to 13% smaller and proving about 1.0× to 1.5× the time of `deep`. It has no soundness analysis and no bit-security estimate (claim T7).
- **Conditional estimates.** At the defaults the derived headline is 8.4 bits in the quartic modes and 4.0 bits in v1. In the quartic modes it reaches 100 bits with about 180 to 200 queries at blowups 16 to 64, where proofs are about 8 times larger. No estimate reaches 128 bits with quartic BabyBear challenges. Within today's limits v1 stays below 17 bits from 4,096 rows up.
- **Calculator.** `stark4 security` prints every term with its source, and prints no estimate when a premise fails. For the standard DEEP-ALI protocol, which it models and the `ood` mode only resembles, it reproduces soundcalc's results on all 480 rows tested. Every difference of more than 1 bit from `p3-security` and `winter-air` has an identified cause.

```sh
cargo run --release --bin stark4 -- security ext fib 4096
```

[Learning notes on soundness](docs/learning/061-soundness.md) · [Claims T1–T7](docs/claims.md#security-analysis-061)

## Cargo workspace

The root `stark-prover` package preserves the library imports, `vm` executable, examples and benchmarks. The [workspace guide](docs/architecture/workspace.md) maps dependencies and shows how to use individual crates.

| Directory | Responsibility |
|---|---|
| `crates/field`, `crates/polynomial` | BabyBear, FFTs, polynomials and evaluation domains |
| `crates/commitments`, `crates/metal`, `crates/runtime` | Merkle trees, optional GPU bridge and CPU scheduling |
| `crates/core` | AIR, transcript, FRI, Fibonacci prover and verifier |
| `crates/vm`, `crates/cli` | Register machine, execution proofs and command handling |

Use `cargo build --workspace` to build all packages. Run `cargo test --workspace` for the full default suite. CPU builds need no GPU helper.

## Architecture

### Quartic pipeline for Fibonacci and the VM

The [BabyBear extension](docs/phase4/extension-fields.md) uses four coefficients modulo u⁴ − 11. The trace and evaluation domain remain in BabyBear. A [tagged transcript](docs/phase4/transcript.md) draws quartic weights for [composition](docs/phase4/composition.md), then mixes the committed composition with all trace columns. The verifier checks sampled constraints and [extension-field FRI](docs/phase4/fri.md) folds against the public statement.

```mermaid
flowchart TD
    A[Statement and base trace] --> B[Coset LDE and trace commitment]
    B --> C[Draw quartic weights and commit composition]
    C --> D[Draw column weights and mix]
    D -->|Protocol 2| F[Quartic FRI folds]
    D -->|Protocol 3| E[Bind one out-of-domain claim and mask quotient]
    E --> F
    F --> G[Bind terminal coefficients and draw queries]
    G --> H[Independent paths or Merkle multiproofs]
    H --> I[Verify openings, AIR and folds]
    J[Public statement] --> I
```

The [single-point DEEP reduction](docs/phase4/deep-fri.md) changes the word entering FRI. [Merkle multiproofs](docs/phase4/multiproofs.md) change only how the verifier authenticates the requested leaves.

### Legacy VM pipeline

```mermaid
flowchart TD
    A[Public assembly program] --> B[Parser]
    B --> C[Interpreter]
    C --> D[Execution trace]
    D --> E[CPU AIR checks]
    E --> F[Polynomial interpolation]
    F --> G[Coset low-degree extension]
    G --> H[Wide Merkle commitment]
    H --> I[Fiat-Shamir challenges]
    S[Public statement and configuration] --> I
    B --> I
    I --> J[Composition polynomial and trace projections]
    G --> J
    J --> K[Derived Merkle commitments]
    K --> L[Coordinate FRI]
    L --> M[Serialized STARK proof with openings]
    M --> V[Independent verifier]
    B --> V
    S --> V
```

The [machine](docs/vm/architecture.md) has eight BabyBear registers and up to 256 instructions. Values wrap modulo 2,013,265,921. Arithmetic accepts a register or immediate as its second source.

| Instruction | Example | Effect |
|---|---|---|
| NOP | `NOP` | Advance without a write |
| SET | `SET R0, 1` | Load a constant |
| MOV | `MOV R0, R1` | Copy a register |
| ADD | `ADD R3, R0, R1` | Write the sum |
| SUB | `SUB R2, R2, 1` | Write the difference |
| MUL | `MUL R0, R0, 3` | Write the product |
| JMP | `JMP loop` | Jump unconditionally |
| JZ | `JZ R2, done` | Jump if zero |
| JNZ | `JNZ R2, loop` | Jump if nonzero |
| HALT | `HALT` | Stop and freeze the state |
| LOAD | `LOAD R0, [R1]` | Read a cell into a register |
| STORE | `STORE [255], R0` | Write a register to a cell |

Addresses are registers or integers from 0 to 255. STORE accepts only a register as its value. The legacy trace and proof modes reject programs containing either memory instruction.

For a program of length P, each legacy [trace](crates/vm/src/trace.rs) row contains P one-hot instruction selectors and 37 state and auxiliary values. The [CPU AIR](docs/vm/constraints.md) binds the selected instruction to public code. The proof adds an exact clock boundary for **P + 75 constraints** of degree at most two. Execution ends with a halted state padded to a power of two.

The [STARK backend](docs/vm/proving.md) interpolates columns by inverse FFT and evaluates them on a disjoint coset. Dividing residuals by [vanishing polynomials](docs/vm/polynomial-air.md) bounds quotient degrees by n − 1 for n rows. BLAKE3 commitments and a Fiat–Shamir transcript bind the program, register endpoints, length and configuration. FRI tests two random trace projections and the weighted composition. The [verifier](docs/vm/verification.md) authenticates samples and recomputes the local constraints.

### Read/write memory

[Experiment 060](docs/experiments/060-vm-memory.md) adds 256 zero-initialized BabyBear cells. Each LOAD reads the most recent write to its address, or zero if there was none. STORE takes its value from a register. The [swap example](examples/programs/swap.asm) exchanges R0 and R1 using the first and last cells.

```asm
STORE [0], R0
STORE [255], R1
LOAD R0, [255]
LOAD R1, [0]
HALT
```

The public statement includes the program, five steps including HALT, and both register vectors. The new `mem` mode encodes proofs as `STK6` version 4. It uses independent Merkle paths without multiproofs or DEEP.

```sh
cargo build --release --bin vm --bin stark4
target/release/vm run examples/programs/swap.asm --initial 1,2,0,0,0,0,0,0
for op in prove verify; do
  target/release/stark4 "$op" mem target/swap-060.bin vm examples/programs/swap.asm 5 \
    1,2,0,0,0,0,0,0 2,1,0,0,0,0,0,0
done
```

The [memory AIR](crates/vm/src/memory.rs) records each access on its CPU row and in a second table sorted by address and clock. Bit columns range-check addresses and the increment minus one between consecutive active rows. Neighbor checks enforce the read rule. After committing both tables, the prover draws two quartic challenges and commits a running grand product that checks whether the tables contain the same multiset of accesses.

**Scope of the bound.** For two fixed unequal access lists and independent uniform challenges in the quartic field, the [permutation argument](docs/experiments/060-vm-memory.md#soundness-of-the-added-argument) has collision probability at most $3n/p^4$, below $2^{-100}$ for $n \le 2^{20}$ rows. This conditional estimate covers only the interactive product check. Overall STARK soundness, Fiat–Shamir security and a concrete security level remain unestablished. The VM has no zero-knowledge masking.

**Measured cost.** On an Apple M1 Pro with 16 GiB, the [release harness](examples/memory_cost.rs) ran each case once to warm up and four times for measurement, alternating the order of the register-only pair. These single-threaded medians cover 4,002 steps padded to 4,096 rows.

| Program | Mode | Proving | Verification | Proof bytes |
|---|---|---:|---:|---:|
| Register copies | `ext` | 65.023 ms | 1.937 ms | 264,743 |
| Register copies | `mem` | 107.542 ms | 2.378 ms | 322,762 |
| 1,000 stores and 1,000 loads | `mem` | 107.290 ms | 2.371 ms | 322,762 |

On the same register program, `mem` used 1.654× the proving time and 1.219× the proof bytes. The small sample covers these workloads only. The legacy modes cannot prove the read/write program. See the [raw CSV](docs/results/060-memory.csv) or run `cargo run --release --example memory_cost`.

Dragan answered the [comprehension questions](docs/experiments/060-vm-memory.md#check-questions) with AI assistance. The recorded result does not demonstrate independent mastery.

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

![VM verification times by instruction count](docs/vm/charts/verification.svg)

### Specialized AIR versus VM

Both runs advance the same Fibonacci pair **32,767 times**. The benchmark initializes registers externally. Its six-instruction loop program has 43 columns and 81 constraints. It sustained a median **50,318 proven instructions/s**.

| Median metric | Specialized AIR | VM |
|---|---:|---:|
| Trace rows | 32,768 | 262,144 |
| Proving | 99.478 ms | 3,256.020 ms |
| Verification | 1.857 ms | 2.958 ms |
| Proof bytes | 355,848 | 562,268 |
| Peak RSS | 29.53 MiB | 636.62 MiB |

![Paired Fibonacci workloads by iteration count](docs/vm/charts/comparison.svg)

Five instructions per iteration plus HALT and power-of-two padding produce 8× as many rows. The VM also proves fetch, control flow and register preservation. Each padded row costs about 12.42 µs versus 3.04 µs. The measured **32.73×** median paired ratio is specific to this loop and implementation. It motivates testing specialized constraints or precompiles for frequent operations.

[Full findings and six charts](docs/phase-3-research-findings.md) · [Raw measurements](docs/vm/038.csv) · [Benchmark reproduction](docs/vm/benchmarks.md)

## Apple Silicon research · specialized Fibonacci

At 1,048,576 rows, [Phase 1](docs/results/013-paired.csv) measured 6.282 s original serial and 327.237 ms hybrid. The separate [Phase 2 controls](docs/results/phase2/024-controls.csv) measured 6,520.975 ms and 222.696 ms respectively, a **29.28×** ratio of medians. These hybrid results apply only to the specialized backend. It combines iterative FFTs, periodic powers, batch inversion, CPU parallelism and Metal Merkle construction.

<details>
<summary>Phase 2 results, competitive comparisons and implementation choices</summary>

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

### Supported AIRs

The specialized API proves the two-register Fibonacci recurrence. The optional [AIR2 framework](crates/core/src/air2.rs) handles 1–64 independent pairs of one rule, either Fibonacci or the quadratic transition $(a,b) \mapsto (a^2+b,a)$. It uses a separate transcript and typed verifier. See [degree bounds and proof layout](docs/experiments/022-generic-air.md).

![At 65,536 rows the local hybrid beats the local CPU at widths 16 and 32 for both recurrences](docs/results/phase2/charts/air.svg)

[Experiment 023](docs/experiments/023-wide-air-scalability.md) compared our two backends in 30 fresh pairs per shape. At width two, CPU execution won the preliminary screen. The width-eight result was inconclusive.

## Implementation choices

- **Arithmetic and LDE.** Montgomery batch inversion and periodic domain powers reduce quotient cost. The iterative in-place FFT uses precomputed twiddles. AArch64 uses Barrett reduction. The research LDE connects inverse DIF and forward DIT through bit-reversed, coset-scaled coefficients to avoid two permutations.
- **CPU and storage.** Rayon parallelizes work within transcript stages. A tree with $N$ leaves and checkpoint stride $b$ retains $32(2N/b-1)$ digest bytes. Openings reconstruct omitted siblings. Compact and low-memory modes use fixed strides of 8 and 256. The [adaptive policy](docs/experiments/017-adaptive-checkpointing.md) chooses each tree's stride under an estimated host budget using transfer and recomputation costs.
- **Apple Metal.** An explicitly configured Swift helper receives canonical rows and builds indexed BLAKE3 trees. Four-leaf fusion keeps lower hashes in threadgroup memory. The research configuration reuses pipeline states and shared buffers, streams 1 MiB packets and reads retained digests directly into Rust. Transforms, composition, folding and openings remain on CPU.
- **Backend choice.** The [experimental selector](benches/phase2/auto.py) interpolates measured costs and caches choices. It runs separately from the default library. The crossover depends on matrix shape, startup state and machine.

![Cold CPU and hybrid proving times at three trace sizes, with CPU faster at 16,384 rows](docs/results/phase2/charts/crossover.svg)

[Experiment 019](docs/experiments/019-backend-autotuning.md) found little separation at 131,072 rows. Recalibrate on other hardware. Maximum fusion, sibling caching, explicit SIMD and specialized FRI packets did not earn a general recommendation. The [prior-work review](docs/experiments/025-research-transfer.md) covers existing subtree cuts, fusion and streaming approaches.

</details>

## Testing and reproduction

Run the CPU test suite, exercise the original Fibonacci API and rebuild the VM charts from the archived data with Python 3.

```sh
cargo test --workspace
cargo test --workspace --release --all-features
cargo run --release --example fibonacci -- --rows 65536
python3 scripts/vm_charts.py
```

See the [backend mathematics](docs/mathematics.md), [Fibonacci protocol](docs/protocol.md), [Phase 1 reproduction](docs/reproduction.md), [Phase 2 reproduction](docs/phase-2-reproduction.md) and [Experiment 061 reproduction](docs/experiments/061-security-transcript.md#reproduction).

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

### Phase 3 · Provable register machine

| Study | Implementation or evidence |
|---|---|
| [026 · Architecture](docs/vm/architecture.md) | Bounded field machine |
| [027 · Interpreter](crates/vm/src/interpreter.rs) | [Assembly parser](crates/vm/src/program.rs) and deterministic steps |
| [028 · Trace](crates/vm/src/trace.rs) | Pre-states and halted padding |
| [029 · CPU AIR](crates/vm/src/air.rs) | Direct constraint checks |
| [030 · Program binding](docs/vm/constraints.md#public-program-binding) | One-hot fetch |
| [031 · Control flow](docs/vm/constraints.md#control-flow) | Branch decisions and loops |
| [032 · Polynomial AIR](docs/vm/polynomial-air.md) | [Coefficient oracle](crates/vm/src/reference.rs) |
| [033 · Quotients](crates/vm/src/polynomial.rs) | Scope-specific division |
| [034 · Composition](crates/vm/src/composition.rs) | Random weights and projections |
| [035 · Prover](docs/vm/proving.md) | Wide commitments and FRI |
| [036 · Verifier](docs/vm/verification.md) | Authenticated samples |
| [037 · Proof codec and CLI](docs/vm/examples.md) | Separate processes |
| [038 · Performance](docs/vm/benchmarks.md) | Matched Fibonacci workloads |

### Phase 4A · Engineering

| Study | Scope |
|---|---|
| [039 · Cargo workspace modularization](docs/experiments/039-workspace-modularization.md) | Crate boundaries, proof compatibility and paired regression checks |

### Phase 4 · Experimental protocol research

| Study | Scope |
|---|---|
| [040 · Quartic field](docs/experiments/040-extension-fields.md) | Frobenius and norm inversion |
| [041 · Transcript](docs/experiments/041-transcript.md) | Framing and canonical sampling |
| [042 · Composition](docs/experiments/042-composition.md) | Degree-adjusted extension weights |
| [043 · Extension FRI](docs/experiments/043-extension-fri.md) | Mixed trace and composition test |
| [044 · Soundness](docs/experiments/044-soundness.md) | Conditional bounds and unresolved assumptions |
| [045 · DEEP preconditioning](docs/experiments/045-deep.md) | One off-domain quotient |
| [046 · Multiproofs](docs/experiments/046-multiproofs.md) | Canonical authentication frontiers |
| [047 · Final comparison](docs/experiments/047-benchmarks.md) | Serial and accelerated measurements |

### Phase 5 · Soundness research and Lean

| Experiment | Focus |
|---|---|
| [048 · Literature](docs/experiments/048-proximity-literature.md) | Affine agreement and proximity gaps |
| [049 · Theorem transfer](docs/experiments/049-theorem-transfer.md) | Hypotheses and implementation correspondence |
| [050 · Joint proximity](docs/experiments/050-joint-proximity.md) | Conditional bounds along correlated paths |
| [051 · Mathematical review](docs/experiments/051-independent-review.md) | AI-assisted second derivation |
| [052 · Lean pilot](docs/experiments/052-lean-formalization.md) | Ten kernel-checked lemmas |
| [053 · Affine cancellation](docs/experiments/053-affine-cancellation.md) | Uniform fibers and exceptional-coordinate counts |
| [054 · Actual-coordinate recovery](docs/experiments/054-actual-coordinate.md) | Conditional recovery under affine agreement |
| [055 · Binary FRI](docs/experiments/055-fri-folding.md) | Paired domains and single-step recovery |
| [056 · Backward FRI](docs/experiments/056-backward-fri-induction.md) | All levels and adaptive tape counts |
| [057 · Single-point recovery](docs/experiments/057-deep-recovery.md) | Claim recovery and mask exceptions |
| [058 · Comparative verification](docs/experiments/058-comparative-verification.md) | Overlap with ArkLib and other Lean work |
| [059 · ArkLib axiom check](docs/experiments/059-arklib-axioms.md) | Kernel axioms of the cited ArkLib results |
| [060 · VM memory](docs/experiments/060-vm-memory.md) | Sorted read/write records and a quartic permutation argument |
| [061 · Security estimate](docs/experiments/061-security-transcript.md) | Transcript audit, an attack on the in-domain AIR check and a conditional calculator |
| [062 · Canonical trace decoding](docs/experiments/062-canonical-trace-decoding.md) | Uniqueness across successful recoveries of fixed trace columns |
| [063 · Projection recovery](docs/experiments/063-projection-recovery.md) | Simultaneous agreement on the original accepting set given a good draw |
| [064 · Base-field descent](docs/experiments/064-base-field-descent.md) | Interpolation of successfully decoded trace columns over the base field |
| [065 · AIR cancellation and shifted identity](docs/experiments/065-air-cancellation-shifted-identity.md) | A fixed AIR exception set for all later qualifying recoveries and a conditional projection theorem |
| [066 · Out-of-domain AIR check](docs/experiments/066-ood-air-check.md) | An `ood` mode that checks the AIR at a random point outside the domain, and the 061 attack run against it |
| [067 · Seed the 061 VM control](docs/experiments/067-vm-control-seed.md) | A control that was one proof repeated, now 100 distinct transcripts |
| [068 · Merkle profiling](docs/experiments/068-merkle-profiling.md) | Merkle steps timed apart from FRI, a one-shot four-limb leaf path and a streaming frontier (claims K1–K4) |

## Current limitations

This custom field-native ISA has no RISC-V compatibility. Only experimental `mem` proofs support the bounded 256-cell memory. One-hot binding adds O(P) width. The historical VM comparison covers one loop on one machine. Metal is experimental and platform-dependent. See [verification assumptions](docs/vm/verification.md).

The [Phase 4 soundness analysis](docs/phase4/soundness-analysis.md) establishes **no concrete security level**. Phase 5 tightens the conditional analysis within the unique-decoding regime. Experiment 061 found that six modes check the AIR only at query points, which caps their soundness, and its estimates are conditional ([security estimate](#security-estimate)). There is no formal Fiat–Shamir soundness reduction, zero-knowledge masking or independent cryptographic audit. The single-point construction covers only one DEEP step. A full DEEP-FRI construction remains incomplete.

## Research roadmap

1. Seek external review and discharge the premises of the conditional AIR recovery: `imageGap` for each composition word, the translation and order bound for CPU all-row expressions, Rust refinement and commitment binding.
2. Write the soundness argument for the `ood` mode ([066](docs/experiments/066-ood-air-check.md)), which checks the AIR out of domain but has no bound yet.
3. Analyze adaptive Fiat–Shamir queries and the conditions needed for a full DEEP-FRI construction.
4. Rerun the 2²⁰ and VM timings of 068 (claims K1 and K2) on a machine without memory pressure, and measure the one-shot leaf path, now the default, with the `parallel` and Metal builds. The cause of the 1% to 2% slowdown of the streaming-frontier binary and the size of the VM gain are open notes.
5. Evaluate alternative program binding strategies, wider VM workloads and the requirements for witness masking.
6. Open item for the `ood` soundness argument: the DEEP quotients have degree below n − 1 while FRI bounds the combination by degree below n. Show that the slack is harmless, or add a mask or a tighter bound.
7. Experiment 069: settle the DEEP quotient degree slack in `ood` (item 6), the soundness blocker.
8. Experiment 070: a 64-byte internal Merkle node that keeps leaf and node domain separation through BLAKE3 flags or keyed mode, not an extra input byte, so a node takes one compression instead of two. It changes the commitment format, so it is a separate experiment.

## References

- [Plonky3](https://github.com/Plonky3/Plonky3) and [Winterfell](https://github.com/facebook/winterfell) provide the comparison systems.
- [BLAKE3](https://github.com/BLAKE3-team/BLAKE3) and [Rayon](https://github.com/rayon-rs/rayon) provide hashing and optional CPU parallelism.
- [Miha Stopar’s WHIR study](https://ethresear.ch/t/gpu-accelerated-whir-proving-on-apple-silicon/24762) informed the Metal investigation.
- [Performance summary](docs/performance-summary.md), [Phase 2 ledger](docs/phase-2-performance-summary.md) and [research history](RESEARCH_PROGRESS.md) link decisions to the underlying evidence.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this work, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
