# Reproducing Phase 2 on Apple Silicon

## Environment and sample definitions

Use the revision in each CSV and the prerequisites in [Phase 1](reproduction.md). Build with `sh benches/phase2/build.sh` on the M1 Pro (6P + 2E, 14 GPU cores, 16 GiB). Native release, Swift -O, locked Rust dependencies, runtime Metal compilation. Run from repository root with a **new** output name. Commands in individual reports use `python3 benches/phase2/run.py NAME BLOCKS LOGS CASE...`. Block zero warms the OS and is retained separately. Cases reverse every block. A case is label:study:binary:workers:proofs[:KEY=VALUE...], setting P2_KEY. Short fK cases use gpu:phase:8:1, fusion K, block max(8,K). full uses block and fusion 1. Baseline uses block 8 and fusion 1.

Times in ns except BSD time real/user/sys in seconds per process. Sizes in bytes. Proof index zero starts a fresh process, subsequent indices share it. RSS from time -l applies to the process, helper peak is separate. GPU times are command-buffer intervals, included in host waits. Setup repeats as metadata. Join tree rows by n,rep,pos,label in request order. Local v1 proofs are verified and BLAKE3 checked against 001 at shared sizes. Raw observations in [results](results/phase2/).

Generate paired tables with `python3 benches/phase2/stats.py NAME [NAME...]`. For each size, use the first warmup case as reference, proof zero and every positive block. Time columns in ms, nearest-rank P95, median per-pair baseline minus candidate and median percent of baseline saved, ratio of marginal medians, strict wins/losses (ties implicit), median peak RSS and median verification. Central sign-test order statistics give distribution-free intervals with at least 95% nominal coverage under independent continuous block effects. Drift, ties, exploratory selection and multiple comparisons limit inference. No trimming. Pilot-only rows are descriptive. Process startup outside the timed prover, trace creation, verification and proof encoding are excluded from prove. Script and comparison source revisions follow HEAD, archived binaries are identified separately.

## Hardware and isolation

macOS 26.2 (25C56), arm64-apple-macosx26.0, Rust 1.98.1 (48a229cea, LLVM 22.1.8), Swift 6.2.3, Python 3.14.2. Keep AC connected. The 017 session reported 2% battery despite AC, followed by recovery before 018 confirmation. There are gaps between sessions. No thermal or frequency lock. Compare cases within block, not across hours. No two timed jobs launched together.

Use a clean local worktree of the measurement revision. The committed CSVs are deliberately protected by exclusive creation. In that **disposable worktree only**, move the existing phase2 results directory aside before running scripts with the same names. Keep the 001 fixtures in place. Use final analysis scripts with the complete results directory. Some scripts were committed after the implementation being analyzed. More recent code retains the selectors but may change instrumentation overhead. No system-wide packages are required beyond the existing toolchains. Metal requires macOS, the runtime device and a helper built with the platform SDK. Do not share a helper executable built from another revision.

| Study | Code | Procedure |
|---|---|---|
| [015](experiments/015-metal-merkle-fusion.md) | 6c97a67 | build.sh, pilot, screen and final commands in report |
| [016](experiments/016-persistent-metal.md) | 5a70a55, 11b8a59 | rebuild after direct reads, session.sh then confirm.sh at respective revisions |
| [017](experiments/017-adaptive-checkpointing.md) | 4973769 | schedule.py plus primary confirmation |
| [018](experiments/018-small-batch-fft.md) | fa98b77 | build.sh, pserial research and fft.sh |
| [019](experiments/019-backend-autotuning.md) | 02659e3 | auto.py measure with 018 executables |
| [020](experiments/020-memory-movement.md) | 74efa2d | rebuild phase, copy.sh and final confirmation |
| [021](experiments/021-fri-commitments.md) | 71d2423, c4820f1 | rebuild phase and run fri.sh with isolated reporting |
| [022](experiments/022-generic-air.md) | 6a8bb80 | wide.sh, wide.py smoke comparison |
| [023](experiments/023-wide-air-scalability.md) | c2b42af | wide.sh then study23.sh from the result commit |
| [024](experiments/024-competitive-benchmarking.md) | 78b9abb, 6c9414b | archived control recipe below |
| [025](experiments/025-research-transfer.md) | source review | use the linked revisions and measured tables |

## Check the published data

Run these commands from a complete checkout with full Git history and Python 3.11 or newer. The audit checks the exact archived record counts and commit ancestry. A partial rerun or shallow clone will fail those checks. The chart script regenerates SVGs from the archived CSVs.

```sh
python3 benches/audit.py
python3 benches/phase2/audit2.py
python3 benches/phase2/compare.py
python3 benches/phase2/charts.py
sh benches/phase2/check.sh
```

## Competitive reproduction

Use a separate checkout and move its existing `docs/results/phase2` directory aside first. Only the 024 files are generated here. Keep the published data in the original checkout. Run from a local clone containing b9326d5 and 139d3d7. The archive script extracts controls into unique target directories. Leave them in place for the historical shader source path. Phase 2 flags live in case strings. For example, the v1 hybrid uses STUDY=gpu, eight Rayon workers, P2_FUSE=4, P2_DIRECT=1, P2_REUSE=1, P2_SMALL=1, P2_CHUNK=262144 and the layer list in competitive.sh. The default public API has no automatic selector. Unset STARK_METAL_HELPER for CPU-only tests.

```sh
sh benches/phase2/archive.sh
sh benches/phase2/competitive.sh pilot
sh benches/phase2/competitive.sh A
sh benches/phase2/competitive.sh small
sh benches/phase2/competitive.sh B
sh benches/phase2/competitive.sh controls
sh benches/phase2/sustain.sh
python3 benches/phase2/compare.py
```

Archived controls have their own revision and lock hash in the data. Clocked multiple-proof runs construct a fresh local Rayon pool per proof. Plonky3 uses its parallel feature and global workers, with a new PCS and DFT per proof. Winterfell remains serial. Per-process CPU percentage can exceed 100 and includes time outside proving. Helper resource counters cannot be added to Rust high-water marks to reconstruct simultaneous memory. The GPU duration is a scheduled interval and does not measure utilization or register occupancy.

## Reading the captures

V1 case labels are local except small, std and winter in 024. The primary workload has 2²² LDE points for v1, 2²¹ for Plonky3 high arity. Each P3 row records its own verified proof hash, potentially different because of parallel grinding. The wide files use pair-major cpucol or gpucol, an optional 64 suffix for b=64, and old for the 003 transform. AIR2 v1-inner layout has its own version field. For 024-wide, P3 stage columns are unavailable and the shared domain column denotes the local reference domain. Matrix metadata uses the pserial locked comparison graph, one CPU worker and no GPU. Its process RSS covers the entire cross-check. The 021-profile-rounds and 021-profile-trees diagnostics contain interleaved stderr records. Keep for provenance and exclude from analysis. No proof latency observations were deleted.

## Byte comparison and validation

After the build, run `sh benches/check-bytes.sh` for the inherited configurations and `sh benches/phase2/bytes.sh` for the selected hybrid and CPU against 94d245f. Both scripts use cmp on actual 2²⁰-row files under ignored target directories. The full local suite passed 58 tests in each default profile and 62 in each all-feature profile, counting doctests. The Phase 2 audit checks 2,196 v1 proof rows, 958 AIR2 rows, 509 external proof rows, 1,233 transform observations, 14,586 clean GPU request records and 1,672 isolated FRI timing records. Repeated measurements and warmups count as separate observations. The Phase 1 audit is independent.
