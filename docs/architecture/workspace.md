# Cargo workspace

## Design decision

Keep the root package as the stable Rust facade and owner of the vm binary,
integration tests, examples and benchmark targets. Move command handling into
a library so the existing binary name and CARGO_BIN_EXE_vm remain unique.
Keep the separate Plonky3 and Winterfell manifests and lockfiles outside
the workspace.

BabyBear underlies transforms, Merkle leaves and GPU encoding. Keep dense
polynomials, domains and transforms together because their plans and tests
share implementation details. Protocol code consumes transforms and trees.
The VM consumes the protocol, with no dependency in the opposite direction.

The Metal bridge cannot depend on the CPU Merkle tree that dispatches to it.
Keep the CPU comparison and retained-tree oracle in commitments, above the
optional device bridge. Keep Swift and shader paths stable for existing drivers.
A small shared runtime owns the process-wide study selector and Rayon stage
policy so that independent CPU backends use one selection without depending
on each other. No field traits, dynamic dispatch or protocol changes are needed.

## Package map

All packages use stable Rust 2024, forbid unsafe code and inherit workspace
metadata. The root manifest pins shared dependencies. Arrows point from
consumer to dependency. Dashed edges require the Metal feature.

```mermaid
flowchart TD
    R[stark-prover] --> C[stark-cli]
    R --> V[stark-vm]
    R --> S[stark-core]
    C --> V
    C --> S
    V --> S
    S --> P[stark-polynomial]
    S --> M[stark-commitments]
    S --> F[stark-field]
    S --> T[stark-runtime]
    M -.-> G[stark-metal]
    M -.-> P
    M --> F
    M --> T
    G --> F
    G --> T
    P --> F
    P --> T
```

| Package | Responsibility |
|---|---|
| [stark-field](../../crates/field/src/) | BabyBear reduction, operators, inversion, roots and canonical bytes |
| [stark-polynomial](../../crates/polynomial/src/) | Dense arithmetic, domains, FFT plans, transforms and LDE |
| [stark-runtime](../../crates/runtime/src/) | Study selection and scheduling inside an existing Rayon pool |
| [stark-commitments](../../crates/commitments/src/) | Indexed BLAKE3 trees, openings, checkpoint policy and CPU oracles |
| [stark-metal](../../crates/metal/src/) | Optional Swift process and packet transport. The [helper and kernels](../../comparisons/metal/) own GPU resources |
| [stark-core](../../crates/core/src/) | Transcript, FRI, AIRs, Fibonacci proofs, verifier and codec |
| [stark-vm](../../crates/vm/src/) | Parser, interpreter, CPU trace, constraints and VM proofs |
| [stark-cli](../../crates/cli/src/) | VM run, trace, prove and verify command handlers |
| [stark-prover](../../src/) | Compatibility exports, binary entry point, integration tests, examples and benches |

## Build and test

```sh
cargo build --locked --workspace
cargo fmt --all --check
cargo check --workspace --all-targets
cargo test --workspace
cargo test --workspace --release
cargo test --workspace --all-features
cargo test --workspace --release --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --no-deps
```

The root is the default package. Plain `cargo test` exercises the facade and
integration tests. Use `--workspace` for all unit tests or select a package
with `cargo test -p stark-vm --lib polynomial_identities`. The [VM commands](../vm/examples.md)
and [Fibonacci protocol](../protocol.md) remain available through the root.

### Features

CPU-only builds require neither Rayon nor Metal. Enable `parallel` for
Rayon stages, `compact` or `low-memory` for checkpoint strides 8 or 256,
`research` for study selectors, small transforms and AIR2, and `metal` for
compatible commitment dispatch. Metal requires macOS and an explicitly
configured trusted helper. Building all packages compiles the portable
bridge even when dispatch is disabled.

The core tests use a dev-dependency on the field's `operation-counts`
feature. Cargo unifies features across selected targets. Use root release
builds for measurements, avoiding workspace-wide all-feature or dev-target
builds for timed binaries. The isolated comparison manifests keep their own
lockfiles and target directories.

## Using packages directly

Inside the workspace, declare only the dependencies needed by a new member.

```toml
[dependencies]
stark-field.workspace = true
stark-polynomial.workspace = true
```

```rust
use stark_field::BabyBear as F;
use stark_polynomial::{fft, ifft};

let values = [F::ONE, F::new(5), F::ZERO, F::ONE];
assert_eq!(ifft(&fft(&values)), values);
```

For protocol code, use the same concrete field type through `stark_core`.
Existing consumers can continue using `stark_prover::vm` or depend directly
on `stark-vm` and `stark-core`.

```rust
use stark_core::{BabyBear as F, StarkConfig};
use stark_vm::{Program, VmInputs, vm_prove, vm_verify};

let program: Program = "HALT".parse().unwrap();
let inputs = VmInputs {
    initial: [F::ZERO; 8],
    final_registers: [F::ZERO; 8],
    steps: 1,
};
let config = StarkConfig::default();
let proof = vm_prove(&program, &inputs, &config).unwrap();
vm_verify(&program, &inputs, &proof, &config).unwrap();
```

## Contributor guidance

Keep arithmetic and encoding together. Add new field representations in
the field crate only when needed. Keep protocol-specific checks out of the
transform and tree layers. Forward any new optional backend flags through
the consumer manifests. Keep package-local tests beside algorithms and
cross-package compatibility cases under [tests](../../tests/).
Use the [039 regression check](../experiments/039-workspace-modularization.md)
before changing crate boundaries. Historical CSVs remain tied to their
original commits and lockfiles.
