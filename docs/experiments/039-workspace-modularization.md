# 039 · Cargo workspace modularization

## Question and scope

Can the prover and programmable AIR become independently consumable Rust
packages without changing proof bytes or materially slowing normal CPU builds?
The baseline was the Phase 3 merge `79c2575`. The [workspace map](../architecture/workspace.md)
records the intended boundaries, dependency graph and contributor commands.

Eight internal packages sit behind the original root library and binary.
The shared runtime keeps one study selector across crates. The optional Metal
bridge sends packets to the same Swift helper. The CPU comparison lives in
commitments so the bridge does not import its caller. All Rust crate roots
forbid unsafe code. No mathematical or serialization rule changed.

The root still owns examples, benches and integration tests. The external
comparison projects remain separate. Plonky3's lockfile now lists the local
path dependencies without changing third-party versions. Excluding target/
also lets historical scripts unpack independent Cargo projects there.

## Correctness

Saved release binaries and reference outputs before moving code. Compared
each serialized proof with cmp and ran each verifier on the other build's
output. All six pairs were identical and all twelve cross-checks succeeded.
The Fibonacci proof used 65,536 rows starting at (1,1). VM examples used
zero initial registers. The digests below are SHA-256 of the full files.

| Proof | SHA-256 |
|---|---|
| fibonacci | `dec2f57285c47d3d1db0842867c261a95fe9a9739006b64c3f46053910e77d2b` |
| vm-addition | `17799d7a837875d952e6f1aaf87373a80ef91f71f69e34a63bed830608322029` |
| vm-conditional | `b7ba240b32edb95e28e5b01e79d10d99f4c517735c24cd8bf61ce31594fa406a` |
| vm-exponentiation | `78cb59c79651e19bcb58af19328c8dc0a402b92761eaa88de5e1eed64c49742c` |
| vm-fibonacci | `2776caf57c60f3ef108725a0c996ce3e98e65fe1e3c33d72f002b347f41d2384` |
| vm-polynomial | `de6a8806691251f73e27c0bcb703ae1fc4d8a1a0887e036ef72c686db98ec6b2` |

The [probe](../../examples/workspace_probe.rs) compared a BLAKE3 digest over
all 2²⁰ canonical FFT outputs, the root of 4,096 rows (x, x²+x, x¹⁷), and
the resulting transcript field challenge and index. Both builds yielded
`ae5215695ab3b931047fcb1348e37d7774bf643ec3ca8faa672c9f6d5b9f2609`,
the same root, 856245208 and 158531. Existing arithmetic and transform
tests also passed. A locally compiled Swift helper passed the retained-tree
oracle on the Apple GPU.

| Test scope including doctests | Debug | Release |
|---|---:|---:|
| Workspace defaults | 77 | 77 |
| Workspace all features | 82 | 82 |
| Root defaults | 38 | 38 |
| Root all features | 39 | 39 |

The workspace inventory matches all 82 original all-feature tests after
accounting for the VM module becoming a crate. The root subset excludes
member unit tests. CI and validation scripts now use workspace selection.
Formatting, all-target checks, Clippy with warnings denied and documentation
builds passed. All four benchmark targets compiled. The Plonky3 and
Winterfell manifests passed locked checks.

## Timing check

Apple M1 Pro, Rust 1.98.1, single-threaded default release builds. Each
workload used one discarded warmup pair (row 0) and ten alternating measured
pairs in fresh processes. Times exclude startup. Fibonacci measures prove
after trace generation. The 16,384-row VM workload includes trace generation
and validation for 10,236 instructions. The FFT timer covers the forward
transform including plan construction and excludes input creation and hashing.

The [pilot](../results/039-pilot.csv) showed a +2.53% paired change for
Fibonacci. A five-run diagnostic at that size placed the largest absolute
difference in trace and composition commitments (122.23 to 125.77 ms).
We added inline hints to the existing leaf encoding, leaf, node and batch
inversion helpers. This preserves formulas and allows compiler inlining.
These measurements cannot establish a particular code generation cause.

[Final pairs](../results/039-paired.csv) and a separate [clean rebuild](../results/039-rebuild.csv)
use the same implementation. Times below are medians from the final pairs.
Changes are the median of 100 × (after / before − 1) within pairs.
Positive means slower.

| Workload | Before ms | After ms | Paired change | Rebuild change |
|---|---:|---:|---:|---:|
| Fibonacci, 2¹⁶ rows | 201.145 | 204.042 | +1.10% | −0.16% |
| VM, 2¹⁴ padded rows | 181.204 | 181.596 | +0.31% | +0.49% |
| FFT, 2²⁰ elements | 12.106 | 12.175 | +0.19% | −0.24% |

There is no consistent large regression in this screen. Small changes remain
possible. The sample does not establish performance equivalence, multicore
scaling or GPU throughput. No historical performance suite was rerun.

## Reproduce

With stable Rust, Python 3, a POSIX shell and the baseline Git object available,
run from the repository root.

```sh
sh scripts/workspace_check.sh
```

The [driver](../../scripts/workspace_check.sh) creates a fresh directory
under target/, extracts the baseline and builds the same probe against
both versions. It checks fingerprints, proof bytes and cross-verification
before [timing pairs](../../scripts/workspace_pairs.py). The initial baseline
was captured in place. The rebuild column uses this archive procedure.
Use the default root release configuration for timings. Workspace test
targets can enable field operation counters via Cargo feature unification.
