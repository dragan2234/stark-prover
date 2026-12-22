# Proof pipelines and the virtual machine

How the proof modes, the instruction set and the memory argument fit together. The [workspace guide](workspace.md) covers crate boundaries.

## Experimental quartic protocols

The legacy CLI and proof APIs still use v1. The separate `stark4` executable takes the full public statement and requires an explicit mode. `ext` uses quartic challenges and FRI. `extmp` authenticates the same values with shared Merkle paths. `deep` and `deepmp` add one out-of-domain claim before FRI. `ood` checks the AIR identity at an out-of-domain point (`stark4 prove ood FILE fib …` or `vm …`).

```sh
cargo build --release --bin stark4
target/release/stark4 prove extmp target/fib4.bin fib 8 1 1 21 34
target/release/stark4 verify extmp target/fib4.bin fib 8 1 1 21 34
```

The VM-only [`mem` mode](../experiments/060-vm-memory.md#results) supports 256 zero-initialized cells, independent Merkle paths and a separate memory product commitment. It has no DEEP step. Use `vm run` for execution and `stark4 prove mem` or `stark4 verify mem` for proofs.

See [VM and Fibonacci commands](../phase4/reproduction.md), [soundness assumptions](../phase4/soundness-analysis.md) and [performance tables](../phase-4-performance-summary.md).

## Cargo workspace

The root `stark-prover` package preserves the library imports, `vm` executable, examples and benchmarks. The [workspace guide](workspace.md) maps dependencies and shows how to use individual crates.

| Directory | Responsibility |
|---|---|
| `crates/field`, `crates/polynomial` | BabyBear, FFTs, polynomials and evaluation domains |
| `crates/commitments`, `crates/metal`, `crates/runtime` | Merkle trees, optional GPU bridge and CPU scheduling |
| `crates/core` | AIR, transcript, FRI, Fibonacci prover and verifier |
| `crates/vm`, `crates/cli` | Register machine, execution proofs and command handling |

Use `cargo build --workspace` to build all packages. Run `cargo test --workspace` for the full default suite. CPU builds need no GPU helper.

## Architecture

### Quartic pipeline for Fibonacci and the VM

The [BabyBear extension](../phase4/extension-fields.md) uses four coefficients modulo u⁴ − 11. The trace and evaluation domain remain in BabyBear. A [tagged transcript](../phase4/transcript.md) draws quartic weights for [composition](../phase4/composition.md), then mixes the committed composition with all trace columns. The verifier checks sampled constraints and [extension-field FRI](../phase4/fri.md) folds against the public statement.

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

The [single-point DEEP reduction](../phase4/deep-fri.md) changes the word entering FRI. [Merkle multiproofs](../phase4/multiproofs.md) change only how the verifier authenticates the requested leaves.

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

The [machine](../vm/architecture.md) has eight BabyBear registers and up to 256 instructions. Values wrap modulo 2,013,265,921. Arithmetic accepts a register or immediate as its second source.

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

For a program of length P, each legacy [trace](../../crates/vm/src/trace.rs) row contains P one-hot instruction selectors and 37 state and auxiliary values. The [CPU AIR](../vm/constraints.md) binds the selected instruction to public code. The proof adds an exact clock boundary for **P + 75 constraints** of degree at most two. Execution ends with a halted state padded to a power of two.

The [STARK backend](../vm/proving.md) interpolates columns by inverse FFT and evaluates them on a disjoint coset. Dividing residuals by [vanishing polynomials](../vm/polynomial-air.md) bounds quotient degrees by n − 1 for n rows. BLAKE3 commitments and a Fiat–Shamir transcript bind the program, register endpoints, length and configuration. FRI tests two random trace projections and the weighted composition. The [verifier](../vm/verification.md) authenticates samples and recomputes the local constraints.

### Read/write memory

[Experiment 060](../experiments/060-vm-memory.md) adds 256 zero-initialized BabyBear cells. Each LOAD reads the most recent write to its address, or zero if there was none. STORE takes its value from a register. The [swap example](../../examples/programs/swap.asm) exchanges R0 and R1 using the first and last cells.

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

The [memory AIR](../../crates/vm/src/memory.rs) records each access on its CPU row and in a second table sorted by address and clock. Bit columns range-check addresses and the increment minus one between consecutive active rows. Neighbor checks enforce the read rule. After committing both tables, the prover draws two quartic challenges and commits a running grand product that checks whether the tables contain the same multiset of accesses.

**Scope of the bound.** For two fixed unequal access lists and independent uniform challenges in the quartic field, the [permutation argument](../experiments/060-vm-memory.md#soundness-of-the-added-argument) has collision probability at most $3n/p^4$, below $2^{-100}$ for $n \le 2^{20}$ rows. This conditional estimate covers only the interactive product check. Overall STARK soundness, Fiat–Shamir security and a concrete security level remain unestablished. The VM has no zero-knowledge masking.

Dragan answered the [comprehension questions](../experiments/060-vm-memory.md#check-questions) with AI assistance. The recorded result does not demonstrate independent mastery.

See the [memory cost measurements](../performance.md#vm-memory-cost).
