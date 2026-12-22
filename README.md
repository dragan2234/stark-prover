# STARK Prover & Algebraic VM

[![CI](https://github.com/dragan2234/stark-prover/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/dragan2234/stark-prover/actions/workflows/ci.yml)
[![Lean verification](https://github.com/dragan2234/stark-prover/actions/workflows/lean.yml/badge.svg?branch=main)](https://github.com/dragan2234/stark-prover/actions/workflows/lean.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

An experimental STARK proving system and algebraic virtual machine, written from scratch in Rust, with a Lean 4 formalization of the underlying mathematics and a reproducible performance study. A proof certifies that a program ran to a claimed result, and a separate process checks it without re-running the program.

The work spans three threads: **verifiable computation** (a FRI-based STARK over the BabyBear field, a register VM and experimental protocol variants), **systems engineering** (FFTs, low-degree extension, BLAKE3 Merkle commitments, CPU parallelism and optional Apple Metal acceleration), and **machine-checked mathematics** (Lean 4 proofs of FRI and DEEP-ALI degree lemmas). Every experiment follows a written [research protocol](RESEARCH_PROTOCOL.md), and every public number has an entry in the [claims register](docs/claims.md) with its evidence and a falsifier.

> **Educational research, not a product.** The protocols reveal witness evaluations: there is no zero-knowledge and no masking. There is no complete soundness proof, no certified bit-security level, and no independent cryptographic audit. The Rust implementation is not formally verified. See [security and limitations](docs/security.md).

## Highlights

- **A STARK prover built from the field up** — BabyBear arithmetic and a quartic extension, iterative FFTs, coset low-degree extension, indexed BLAKE3 Merkle trees, and coordinate FRI, with no external proving library.
- **A register virtual machine** with its own assembly, a CPU AIR, and proofs a separate process verifies without executing the program. Experimental read/write memory adds a sorted-access permutation argument.
- **Apple Metal acceleration** for the specialized Fibonacci backend, offloading Merkle construction to the GPU while transforms and FRI stay on the CPU.
- **Experimental quartic protocols** (`ext`, `extmp`, `deep`, `ood`), including a DEEP-ALI out-of-domain AIR check and shared-path Merkle multiproofs.
- **Lean 4 formalization** (Lean 4.19.0, Mathlib v4.19.0) of FRI recovery and DEEP-ALI degree lemmas, with a compiled audit restricting the kernel axioms used.
- **Reproducible measurement** — paired, pre-registered benchmarks against pinned [Plonky3](https://github.com/Plonky3/Plonky3) and [Winterfell](https://github.com/facebook/winterfell) builds, with the raw data checked in.

## Architecture

```mermaid
flowchart TD
    A[Statement and base trace] --> B[Coset LDE and trace commitment]
    B --> C[Draw quartic weights and commit composition]
    C --> D[Draw column weights and mix]
    D -->|Protocol 2| F[Quartic FRI folds]
    D -->|Protocol 3 / ood| E[Out-of-domain claims and DEEP quotients]
    E --> F
    F --> G[Bind terminal coefficients and draw queries]
    G --> H[Independent paths or Merkle multiproofs]
    H --> I[Independent verifier: openings, AIR and folds]
    J[Public statement] --> I
```

The workspace is a set of focused crates: field and polynomial arithmetic, commitments and the optional Metal bridge, the core protocol (AIR, transcript, FRI, Fibonacci), and the VM and CLI. See the [workspace guide](docs/architecture/workspace.md) and [proof pipelines](docs/architecture/pipelines.md).

## Quick start

Install [stable Rust and Cargo](https://rustup.rs/). From the repository root, in a POSIX shell. No GPU is required.

```sh
cargo build --release --bin vm
VM=target/release/vm
PROGRAM=examples/programs/fibonacci.asm
$VM run "$PROGRAM"
$VM prove "$PROGRAM" --output target/fib.bin
$VM verify "$PROGRAM" target/fib.bin --expected-r0 89
```

The [assembly program](examples/programs/fibonacci.asm) advances the pair (1, 1) ten times to (89, 144). The verifier runs in a separate process and never executes the program; it only checks the proof against the public claim. Pin every output and the step count with `--expected 89,144,0,144,0,0,0,0 --steps 54`.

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

The experimental quartic protocols use a separate `stark4` binary. See [more VM examples](docs/vm/examples.md) and the [protocol overview](docs/architecture/pipelines.md).

```sh
cargo build --release --bin stark4
target/release/stark4 prove extmp target/fib4.bin fib 8 1 1 21 34
target/release/stark4 verify extmp target/fib4.bin fib 8 1 1 21 34
```

## Selected results

All figures are medians on one Apple M1 Pro with 16 GB. They span different workloads, protocols and sampling methods, so compare only within a row's context. Each is registered with its raw data and a falsifier in the [claims register](docs/claims.md); the full tables are in [measured performance](docs/performance.md).

| Measurement | Value | Context | Claim |
|---|---:|---|---|
| Fibonacci 2²⁰ proving, cold | 216.061 ms | Metal hybrid, first proof, 50 competitive blocks | [S4](docs/claims.md) |
| Fibonacci 2²⁰ proving, repeated | 153.830 ms | Metal hybrid, third proof in-process | [S4](docs/claims.md) |
| Historical cumulative speedup | 29.28× | Original serial → Phase 2 hybrid, specialized backend, 30 blocks | [S2](docs/claims.md) |
| VM verification | 2.958 ms | A proof of 163,836 instructions (262,144 rows), no re-execution | [V1](docs/claims.md) |
| Merkle multiproof size cut | 48.18% / 49.41% | Fibonacci / VM, versus independent quartic paths | [P3](docs/claims.md) |
| One-shot Merkle leaves (068) | −9.67% / −9.76% | Fibonacci 2²⁰ proving, `ext` / `extmp`, byte-identical proofs | [K2](docs/claims.md) |

The hybrid Fibonacci prover was faster than the per-block best of two pinned Plonky3 DFT backends in 50 of 50 fresh comparisons (median saving 53.84%); on wider AIRs and CPU-only runs Plonky3 was faster. These are end-to-end engineering comparisons on one machine, not equal-security claims ([L8](docs/claims.md)).

![Competitive first and third proof times at 2²⁰ rows](docs/results/phase2/charts/competitive.svg)

![VM verification time by executed instruction count](docs/vm/charts/verification.svg)

## STARK protocol and the algebraic VM

The base (v1) protocol proves the two-column Fibonacci recurrence over BabyBear: it interpolates the trace, extends it onto a disjoint coset, commits with an indexed BLAKE3 Merkle tree, and tests a random combination of trace projections and the constraint composition with FRI. A Fiat–Shamir transcript binds the statement, parameters and every commitment before the challenges that depend on them.

The register VM compiles an eight-register assembly to an execution trace and a CPU AIR, with one-hot instruction selection binding each row to the public program. Proving and verification are separate processes; the verifier authenticates sampled rows and recomputes only the local constraints. Experimental read/write memory (the `mem` mode) adds 256 cells and a sorted-access permutation argument.

The quartic protocols explore a BabyBear extension: `ext` (quartic challenges and FRI), `extmp` (the same values with shared Merkle paths), `deep` (one out-of-domain quotient with a mask), and `ood` (a DEEP-ALI check of the AIR identity at a single out-of-domain point). Full detail: [proof pipelines](docs/architecture/pipelines.md), [VM architecture](docs/vm/architecture.md), [the mathematics](docs/mathematics.md) and the [Fibonacci protocol](docs/protocol.md).

## Formal verification

A standalone Lean 4 project (Lean 4.19.0, Mathlib v4.19.0) formalizes the Phase 5 soundness argument and the honest-prover degree bounds for the `ood` construction. A [compiled audit](formal/Audit.lean) checks that every listed theorem depends only on `propext`, `Classical.choice` and `Quot.sound`, and the [Lean CI job](.github/workflows/lean.yml) runs it on every change.

The development is explicit about what each result is. It distinguishes:

- **Machine-checked results** — FRI backward recovery, single-point DEEP reconstruction, canonical trace decoding, base-field descent, scoped AIR satisfaction, and ([Experiment 069](docs/experiments/069-deep-ali-formalization.md)) the honest `ood` DEEP quotient degree bounds and out-of-domain identity.
- **Conditional theorems** — results that take the BCIKS correlated-agreement premise (`imageGap`) as an explicit hypothesis; Lean does not prove BCIKS here.
- **Experimental observations** — the measured attack and overhead data in Experiments 061 and 066.
- **Unproven assumptions and open obligations** — Fiat–Shamir soundness, commitment binding, and the correspondence between the Rust prover and the Lean model. The honest `ood` quotients have degree ≤ n − 2 while FRI tests degree < n; whether that one-degree slack is soundness-relevant is open ([L9](docs/claims.md)).

This is a learning formalization and makes no novelty claim; [ArkLib](https://github.com/Verified-zkEVM/ArkLib) proves equivalent or stronger FRI results. Theorem counts are not a measure of research quality. See [formal verification](docs/formal-verification.md) and the [Lean reproduction guide](formal/README.md).

## Research methodology

Experiments from 060 onward follow [RESEARCH_PROTOCOL.md](RESEARCH_PROTOCOL.md): a prior-art search, stop criteria committed before any result, a critic review from a fresh context, a claims-register entry with a falsifier for every public number, and a plain-language explanation. Benchmarks are paired and pre-registered, comparison systems are pinned by lockfile, and the raw data lives in [docs/results](docs/results). The [claims register](docs/claims.md) is the single source of truth: the README states no number that is missing from it.

## Security status and limitations

This is experimental research with material gaps, recorded in full in [security and limitations](docs/security.md) and the [register](docs/claims.md#stated-limitations):

- **No zero-knowledge.** The protocols reveal witness evaluations and use no masking ([L1](docs/claims.md)).
- **No complete soundness proof or certified security level.** The conditional analyses do not establish a bit-security level ([L2](docs/claims.md)). Experiment 061 found that six modes check the AIR only at query points, which caps their soundness; the `ood` mode checks it out of domain and resisted that attack but has no soundness bound ([T1](docs/claims.md), [T7](docs/claims.md)).
- **No Fiat–Shamir reduction and no commitment-binding analysis** ([L3](docs/claims.md)).
- **The Rust implementation is not formally verified**; the Lean model is abstract ([L4](docs/claims.md)).
- **No external audit or peer review**; critic reviews so far are AI agents in fresh contexts ([L6](docs/claims.md)).
- **The VM** is a custom field-native ISA with no RISC-V compatibility; memory is bounded to 256 cells; Metal support is experimental and platform-dependent ([L7](docs/claims.md)).
- **Benchmark comparisons** are on one machine and do not establish equal security ([L8](docs/claims.md)).

## Documentation

- [Experiment index](docs/experiments/README.md) — every numbered study, in order.
- [Claims register](docs/claims.md) — every public number with its status, evidence and falsifier.
- [Measured performance](docs/performance.md) — the full benchmark tables and charts.
- [Proof pipelines](docs/architecture/pipelines.md) and the [workspace guide](docs/architecture/workspace.md).
- [Formal verification](docs/formal-verification.md) and the [Lean reproduction guide](formal/README.md).
- [Security and limitations](docs/security.md).
- [The mathematics](docs/mathematics.md), the [Fibonacci protocol](docs/protocol.md) and [VM internals](docs/vm/architecture.md).
- [Research protocol](RESEARCH_PROTOCOL.md) and [research history](RESEARCH_PROGRESS.md).

## Roadmap

1. Seek external review, and discharge the premises of the conditional AIR recovery: `imageGap` for each composition word, the CPU all-row translation and degree bound, and the Rust-to-model refinement with commitment binding.
2. Settle the `ood` soundness question. [Experiment 069](docs/experiments/069-deep-ali-formalization.md) formalized the honest degree bounds and pinned the one-degree slack between the honest quotient degree (≤ n − 2) and the FRI bound (< n). Open: show that slack is harmless, or add a mask or a tighter bound ([L9](docs/claims.md)).
3. Analyze adaptive Fiat–Shamir queries and the conditions for a full DEEP-FRI construction.
4. Rerun the VM timings of Experiment 068 without memory pressure, and measure the one-shot leaf path under the `parallel` and Metal builds.
5. Evaluate alternative program-binding strategies, wider VM workloads and the requirements for witness masking.
6. [Experiment 070](docs/experiments/README.md): a 64-byte internal Merkle node that keeps leaf and node domains separate through BLAKE3 flags, so a node costs one compression instead of two. It changes the commitment format, so it is a separate experiment.

## References

- [Plonky3](https://github.com/Plonky3/Plonky3) and [Winterfell](https://github.com/facebook/winterfell) are the pinned comparison systems.
- [BLAKE3](https://github.com/BLAKE3-team/BLAKE3) and [Rayon](https://github.com/rayon-rs/rayon) provide hashing and optional CPU parallelism.
- [Miha Stopar's WHIR study](https://ethresear.ch/t/gpu-accelerated-whir-proving-on-apple-silicon/24762) informed the Metal investigation.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this work, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
</content>
