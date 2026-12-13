# Reproducing the Apple Silicon series

**Phase 1 · Experiments 001–014** · [Phase 2 companion](phase-2-reproduction.md)

Use the research branch and its full history on ARM64 macOS. Run in a clean checkout from the root. Keep other heavy processes idle. The host is an M1 Pro (six performance and two efficiency cores, 16 GB), rustc 1.98.1. No CPU affinity or power mode is assumed. Each CSV records its source commit. Check out that revision in a separate working tree to reproduce the precise binary. Cargo.lock and comparisons/plonky3/Cargo.lock pin transitive versions. The latter's SHA-256 identifies the benchmark build graph including optional packages. All builds use release defaults. Portable has no extra flags. Native and other named binaries use -C target-cpu=native, multi enables P3 parallel. Run only one driver at a time.

## Experiment 004 example

Use the [historical build instructions](#rebuilding-prior-experiments) below to prepare a worktree at b9326d5 and copy benches/build-study.sh and benches/analyze.py into it from the research branch. Create docs/results before running the driver. Leave archived CSVs in the original checkout unchanged.

```sh
sh benches/build-study.sh
python3 benches/study.py 004-pilot 0 12,16,18,20 base:portable:1 p3close:portable:1 p3:portable:1 base p3close p3 p3:multi:8
python3 benches/study.py 004-paired 10 12,16,18,20 base p3close p3 p3:multi:8
python3 benches/study.py 004-micro 0 10,12,14,16,18,20,22 base:portable:1 base
python3 benches/analyze.py 004-paired 004-micro
```

Change the output stem for a repeat if a CSV already exists. The driver refuses to overwrite data. Use a stem containing pilot or scan for one-shot screens. Each case is variant:binary:threads, abbreviated to the variant for native serial. Thread counts describe requested workers. The harness uses /usr/bin/time -l for peak process RSS in bytes and elapsed, user and system seconds. Approximate CPU occupancy in core equivalents is (user + sys) / real, with coarse timer resolution. All Rust timers are elapsed nanoseconds. Proof generation includes local trace validation, plan construction and P3 configuration, excludes trace generation, serialization, digest checks and verification. Verification uses in-memory proofs. Process metrics include all checks and startup. P3's public prove API does not expose comparable internal stage boundaries. Empty cells are unavailable. Each local run verifies and checks its BLAKE3 proof digest against the archived 001 baseline. Different systems verify independently. No cross-system byte comparison.

Each block runs sequential fresh processes. Block zero warms file caches and exercises each case. Subsequent blocks reverse order each time. Small workloads are diagnostic screens, one timed observation after warmup unless indicated. The primary workload uses ten measured blocks for finalists. All observations including warmups are retained. A pilot or scan uses all rows. Pairing uses the same repetition within a workload and the first scheduled variant as reference. Report medians of within-block differences and percentage reductions, plus the ratio of marginal medians. The second and ninth ordered reductions for ten blocks give a distribution-free 97.85% median interval under an independent continuous paired model. Two-sided exact sign p-values are exploratory, unadjusted for selection and multiple testing. A reference comparing with itself has no inferential meaning. Thermal drift, OS scheduling, memory compression and background activity can break independence. RSS is resident high-water memory, not allocated payload. No outlier filtering or security normalization.

For primitives, iteration zero measures first use in a new process per operation and size. The next three reuse the DFT instance, alternating order inside the process. Divide ns by input count for ns/input or multiply inputs by 1e9/ns for inputs/s. LDE produces four outputs per input. Process memory is shared by both primitive implementations and the output comparator. It cannot rank individual primitive RSS. The domain column for end-to-end runs is the initial LDE size. For micro data use n for transforms, 4n for LDE and n items for field operations. Canonical equality checks are outside timers. First-use includes lazy setup. Only local plain forward and inverse transforms retain an explicit plan across calls.

## Backend selection and validation

Use a full clone for the historical controls. The rejected variants live at the source commits below to keep them out of the default implementation. The repo root is the working directory. Python 3.11 or newer suffices for the reporting scripts. Run the CPU checks with the GPU helper unset.

```sh
unset STARK_METAL_HELPER STUDY RUSTFLAGS OPS BUILD
sh benches/validate.sh
cargo test --all-features
cargo test --all-features --release
cargo clippy --all-features --all-targets -- -D warnings
cargo clippy --manifest-path comparisons/plonky3/Cargo.toml --all-features --all-targets -- -D warnings
cargo clippy --manifest-path comparisons/winterfell/Cargo.toml --all-targets -- -D warnings
sh benches/check-bytes.sh
python3 benches/audit.py
python3 benches/charts.py
python3 benches/final_tables.py
python3 benches/backend.py
```

The default is serial, full retention, canonical field storage, reciprocal reduction on AArch64, iterative 003 transforms and 005 commitments. The compact and low-memory features retain root groups of eight and 256 respectively. Parallel tasks activate in a caller-supplied Rayon pool. The research feature is only for the process selector, and is unnecessary for ordinary use. Metal runs only with the metal feature and STARK_METAL_HELPER set to a locally built, trusted executable. The helper uses source from the build checkout. It sees witness material. Do not move the compiled executable without the shader. In the following commands the first invocation is CPU only.

```sh
cargo run --release --features compact,parallel --example parallel -- 8
xcrun swiftc -O comparisons/metal/Study.swift -o target/metal-study
STARK_METAL_HELPER="$PWD/target/metal-study" cargo run --release --features compact,parallel,metal --example parallel -- 8
```

## Rebuilding prior experiments

Use a new detached worktree for each historical reproduction. This keeps all tracked results intact and leaves the review branch in place. For example, run the following for the final series. The executable builds and the several-minute measurement sequence run locally. The directory name must be unused. No network publication occurs. Cargo may need to populate its dependency cache.

```sh
mkdir -p target
git worktree add --detach target/replay-013 6f94a5d
(cd target/replay-013 && sh benches/final.sh)
```

For Experiments 001–003, use 94d245f with the commands in each [experiment report](../README.md#experiment-index). For the other rows, substitute the indicated revision and follow the commands in the corresponding report from the new directory. Create target and docs/results first. The release revision sometimes predates the reporting scripts. Run analyses from the finished branch against the recorded CSVs or use a copy of its reporting scripts with the new observations. Do not run historical field or SIMD scripts against a source tree with the experimental features removed.

| Study | Source commit | Entry point |
|---|---|---|
| [004](experiments/004-plonky3-comparison.md) | b9326d5 | Copy benches/build-study.sh and benches/analyze.py from the research branch, then use the commands above |
| [005](experiments/005-merkle-optimization.md) | 3f632e1 | research binary, indexed leaf and storage cases |
| [006](experiments/006-fri-optimization.md) | 3b65df5 | research binary, FRI profiles |
| [007](experiments/007-memory-efficient-proving.md) | 8c48fc2 | replay and checkpoint sweep |
| [008](experiments/008-field-arithmetic.md) | 32b97d0 | sh benches/field.sh and the paired command |
| [009](experiments/009-advanced-fft.md) | f6fb0ee | research binary, OPS selects primitives |
| [010](experiments/010-multicore.md) | 014a8a8 | sh benches/scale.sh and the paired command |
| [011](experiments/011-arm-simd.md) | 3daa3dc | sh benches/simd.sh and the paired command |
| [012](experiments/012-metal-gpu.md) | 1b6f012 and bebf584 | separate worktrees for kernel and hybrid runs |
| [013](experiments/013-final-comparison.md) | 6f94a5d | sh benches/final.sh |
| [014](experiments/014-research-opportunities.md) | b235b5d and 7c3a82a | pilot on first revision, remaining measurements on second |

The named native executables are built with the following features in the isolated comparison manifest. The control, auto, dft and old binaries use none, latest and research enable research, mont and barrett select their temporary field features, pool uses pool, multi and dftp use parallel, wide uses simd, vector uses pool,simd and gpu uses pool,metal. The scalar build adds -C no-vectorize-loops -C no-vectorize-slp. Winter-bin uses the separate Winterfell manifest. The pinned Plonky3 release is 0.9.0-rc.2. The driver logs rustc, build label, lock hash and revision. P3 dependencies never enter the root dependency graph. The 013 old control is rebuilt from b9326d5. In 014-confirm the GPU and CPU executables are reused from 013. The supplementary 007 capacity script reads 7c3a82a and adds temporary capacity probes in an isolated directory. It reports payloads, not elapsed performance.

All times in the main process CSVs are ns except real, user and sys seconds. Bytes fields distinguish serialized proofs, process RSS and requested GPU storage. The separate profile sidecars use the positional schemas in 005, 006 and 012. The GPU kernel table records execution in one client with one companion. It contains no proof. The kernel driver uses native release Rust, Swift -O, and the single CPU control. Warm processing in 014 reduces each process to a median before pairing. Profiles, screenings and diagnostics do not have ten timed blocks unless explicitly stated.

## Environment limits

The host had existing swap use. Spot samples during 004, after GPU development began and near the close were 4211, 4314 and 4274 MiB used respectively. The pmset thermal log reported no recorded warning at these checks. These samples cannot exclude throttling, compression or swapping within a run. Process RSS varied substantially in the largest trials. Heavy experiments ran one at a time. A lint invocation during 012 was followed by an entire clean repeat, with both series saved. No performance workload was added to CI.
