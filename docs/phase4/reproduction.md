# Reproducing Phase 4

Use stable Rust, Cargo and Python 3. Build from the repository root.
The baseline is 26f4956. Keep the default release CPU build separate from
workspace test builds with operation counters. All generated files below
stay under target/. Use a clean shell without STUDY, P2_*, RUSTFLAGS,
STARK_METAL_HELPER, PHASE4_THREADS or P4_BINARY overrides.

## Prove and verify in separate processes

```sh
cargo build --locked --release --bin stark4
tool=target/release/stark4
for mode in ext extmp deep deepmp; do
  "$tool" prove "$mode" target/f.bin fib 8 1 1 21 34
  "$tool" verify "$mode" target/f.bin fib 8 1 1 21 34
  "$tool" prove "$mode" target/v.bin vm examples/programs/fibonacci.asm 54 0,0,0,0,0,0,0,0 89,144,0,144,0,0,0,0
  "$tool" verify "$mode" target/v.bin vm examples/programs/fibonacci.asm 54 0,0,0,0,0,0,0,0 89,144,0,144,0,0,0,0
done
```

Supply the AIR, complete public inputs, exact VM step count and mode
independently. The proof does not carry the program. The VM uses 54 ticks
because it executes three initialization instructions, ten iterations of
five instructions and HALT. The default legacy [VM CLI](../vm/examples.md)
and [Fibonacci example](../../examples/fibonacci.rs) still use v1.
A legacy StarkConfig selects domain parameters with version=1. Experimental
protocol versions are a separate argument to the [experimental API](../../crates/core/src/experimental.rs).

## Validation and small studies

```sh
cargo fmt --all --check
cargo check --workspace --all-targets
cargo test --workspace
cargo test --workspace --release
cargo test --workspace --all-features
cargo test --workspace --release --all-features
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --no-deps
sh scripts/workspace_check.sh
cargo run --release --example ext_arithmetic > target/040.csv
sh scripts/phase4/composition.sh > target/042.csv
python3 scripts/phase4/parameters.py > target/044.csv
python3 scripts/phase4/distance.py > target/047-distance.csv
cargo build --release --example phase4
python3 scripts/phase4/run.py fib 12 ext 1 2 > target/043-fib.csv
python3 scripts/phase4/run.py vm 12 ext,deep 3 2 > target/045-vm.csv
python3 scripts/phase4/run.py fib 20 ext,extmp 1 1 > target/046-fib.csv
```

The proof runner arguments are AIR, comma-separated log₂ row counts,
comma-separated modes, number of fresh blocks and proofs per process.
Swap fib and vm for the companion runs. Experiment 046 used log 14 and
ext,extmp,deep,deepmp for VM. Earlier pilots preceded the separate lde_ns
column. Their trace_lde_ns includes trace generation and validation.
An uninstrumented legacy hash count or fold time appears as zero in pilots.

## Main study

MacOS capture uses wait4 for child RSS in bytes and vm_stat for a swap
guard. Use disjoint idle runs. The comparison drivers stop if system swapouts
rise by over 4096 pages within a size, keeping already written observations.
This detects system-wide changes, including those unrelated to the prover.
The second script requires Xcode, an Apple GPU, and the pinned comparison
dependencies. The Swift helper receives witness data. Only use trusted code.

```sh
sh scripts/phase4/serial.sh target/phase4
sh scripts/phase4/backends.sh target/phase4/047-backends.csv
python3 scripts/phase4/table.py target/phase4/047-fib-*.csv
python3 scripts/phase4/report.py
```

The last command rebuilds the summary and charts from [archived CSVs](../results/phase4/).
The capture commands use separate destinations. The main campaigns used
Apple M1 Pro with 16 GB unified memory, rustc 1.98.1, standard release settings,
blowup 4, 32 queries and terminal size 16. Use the workspace lockfile for
the local prover and each comparison's lockfile for the adapters.

- **Sampling.** Pair 0 warms the machine and is retained but excluded.
  Rotate by reversing order on alternate blocks. Ten measured blocks for
  serial, three for the secondary screen. Each variant starts a fresh
  process. Rep 0 is its first proof after input preparation. Rep 1 is a
  second proof in the same process, where captured. OS caches can persist.
  In the serial screen the second proof is recorded through 2¹⁶ rows.
- **Units.** Local prove_ns includes trace construction, checks, opening
  generation and serialization. Verification includes decoding. Times are
  integer nanoseconds. The timer excludes setup of the public claim.
  The VM workload uses the [Phase 3 loop](../vm/benchmarks.md), with
  N/8−1 iterations and 5(N/8−1)+1 instructions for N padded rows.
  Throughput is rows/s for Fibonacci and instructions/s for VM.
- **Stages.** lde_ns measures domain extension including transforms and
  associated layout work. trace_lde_ns includes trace and validation too.
  For extensions, commit_ns includes layer trees also counted by fri_ns,
  fold_ns covers only the binary arithmetic loop, and encode_ns includes
  query opening and proof assembly after the terminal coefficients are
  known. Roots and optional claims are written during proving. Legacy
  commit_ns covers the first two commitments, FRI includes its own trees,
  fold_ns is unavailable and encode_ns measures the legacy codec alone.
  Compare totals across protocols. The authentication hash count excludes
  commitment roots. Each child RSS peak covers all its repetitions.
- **Backends.** CPU uses an eight-worker Rayon pool, stride 8 and the
  research small transform path where supported. Hybrid adds the existing
  Metal helper for eligible trees. The quartic Fibonacci trace tree qualifies,
  but four-limb composition and layer trees and the VM digest tree exceed
  its width limit. No GPU result is attributed to the VM. Host RSS excludes
  the Swift child. The external drivers use their original timer boundaries,
  reporting trace separately and excluding proof encoding and decoding.
  The Plonky3 small-batch adapter uses eight workers and its high-arity preset.
  Winterfell uses the pinned Goldilocks implementation with quadratic extension.
  The statements, hashes and soundness assumptions differ.
