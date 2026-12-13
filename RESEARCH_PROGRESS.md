# Phase 2 research log

Local branch research/stark-performance-phase-2 from 139d3d7, identical tree to merged origin/main b0376ad. Phase 1 reference 327.237 ms hybrid at 2²⁰. No remote writes. Chronological ledger below. Each result commit follows its recorded code revision. See docs/phase-2-reproduction.md for reruns.

- 6c97a67 015 confirmed f4 at 292.534 ms vs 312.481, 29/30 wins. Reject maximum fusion. Next 016 amortize setup and reuse buffers. Remaining through 025.

- 11b8a59 016 with 5a70a55, direct read + pool confirmed 279.876 ms first and 207.883 third. Avoid growing helper RSS. Next test 017 per-tree transfer/opening model vs fixed.

- 4973769 017 adaptive c0 accepted, 428.025 vs 459.712 ms within noisy low-battery session, 183.74 MiB. Cache inconclusive. Next 018 DIF/DIT bridge and Montgomery twiddles. Check power.

- fa98b77 018 bridge accepted, 233.816 ms vs 261.998, 29/30. P3 small remains faster in isolation. Battery charging again. Next 019 calibrate held-out selector.

- 02659e3 019 external cached selector matched three held-out median oracles. Next 020 stream row packets into helper and read digests in place. Baseline 018 adaptive hybrid.

- 74efa2d 020 1 MiB streaming accepted, 209.276 ms and 142.49 MiB. Next profile 021 FRI rounds, thresholds and triple packets.

- c4820f1 021 isolated timing rerun after mixed stderr. Retain 020, thresholds and triple packing inconclusive. Next 022 versioned AIR using pair segments, weighted quotient checks and FRI.

- 6a8bb80 022 pair framework and typed verifier validated including integer oracle, altered openings and endpoint tests. Fixed Clippy array chunk diagnostics. Next 023 width/representation sweep.

- c2b42af 023 confirmed b8 GPU width 16 and 32 gains across both rules. Next preregister 024, rebuild archived controls and measure competitive pairs.

- 458841a 024 preregister 50 paired competitive blocks, 30 controls. Run competitive.sh pilot then A, small, B and controls. Finish 025 primary-source review and final reporting after confirmation.

- 78b9abb 024 pilot at 78b9abb. Compact CPU won 10/10 against dense and sparse. Run A then small then B then controls sequentially. Follow progress in target/session24. No overlapping tests or rebuilds.

- 6c9414b 024 session A, small and wide complete at 6c9414b. Session B and controls are chained in target/session24 (session 90455). Do not start competing measurements. Next validate controls, run compare.py and combine with target/024-head, charts and audits.

- 97d8f5d 024 A+B complete 50/50 hybrid wins per-block minimum, CPU 0/50. 216.061 ms cold, 153.830 third. Historical 30 controls running (90455). Next run sustain.sh after process exits, compare.py then 025. Supplementary sustained run is exploratory.

- a422d43 024 complete. 30 controls at 97d8f5d gave 29.282× ratio, 27/30 wins over 013 with high P95. Sustained 169.690 ms median excluding first two. Next 025 literature review and technical report, finish check-final session 12977.

- 6919a34 025 pinned prior work identified leanVM CutTree and prior WHIR fusion. No novelty claim. Remaining final report, SHA and proof checks. All Rust commands passed, early link audit caught the pending 025 report and passed after it was added.

- 3c95df2 source review and validation scripts complete. Final report, charts and reproduction instructions in the closing documentation commit. Primary CPU and Metal files matched 94d245f with cmp. The full Rust suite passed 58 default and 62 all-feature tests per profile. Both audits passed after report links were resolved. No external writes.

## Local Phase 2 history before the closing report

- `6c97a67` 015: Reduce indexed BLAKE3 subtrees in Metal threadgroup memory and verify every checkpoint
- `d9509b7` 015: Record fusion screen and thirty-block confirmation
- `5a70a55` 016: Reuse Metal buffers across serial proof sessions with bounded logical writes
- `11b8a59` 016: Read exact request lengths into shared buffers and test session persistence
- `75042ec` 016: Separate fresh and sustained timings and record helper high-water growth
- `4973769` 017: Select per-tree retention by Pareto dynamic programming and cache sibling roots
- `8f810c8` 017: Validate fixed and adaptive checkpoint frontiers and held-out workload
- `fa98b77` 018: Bridge inverse DIF and forward DIT using canonical data and preconditioned twiddles
- `5370f4c` 018: Validate transform matrices against two pinned backends and confirm proof savings
- `02659e3` 019: Calibrate deterministic proof dispatch using measured time and memory profiles
- `a7c48d0` 019: Record calibrated crossover and replay choices on three excluded sizes
- `74efa2d` 020: Stream bounded canonical row packets and receive into final digest storage
- `5540ccf` 020: Document bounded packet trade-offs and measured payloads
- `71d2423` 021: Profile FRI rounds and isolate triple encoding and CPU fallback thresholds
- `c4820f1` 021: Isolate round timers from interleaved Swift diagnostics and preserve failed capture
- `5df1133` 021: Retain existing FRI cutoff after isolated round measurements
- `6a8bb80` 022: Isolate versioned pair AIR with linear and quadratic transitions and typed verification
- `2294fc0` 022: Validate typed verifier and derive quotient and folding bounds
- `c2b42af` 023: Compare full-row materialization with pair-column traversal under a width cap
- `458841a` 023: Confirm two width crossovers on independent linear and quadratic traces
- `78b9abb` 024: Preregister paired confirmation and match wide AIR statements in pinned Plonky3
- `6c9414b` 024: Freeze compact CPU selection and retain archived pilot controls
- `97d8f5d` 024: Save session A and separate size and AIR screens before pooled analysis
- `a422d43` 024: Preserve second session and define exploratory sustained check
- `6919a34` 024: Report confirmation, sustained proving, wide comparisons and historical tails
- `3c95df2` 025: Compare measured policies with upstream subtree cuts, WHIR fusion and streaming research

## Remaining research

No pending Phase 2 benchmark jobs. Start a future study by reproducing leanVM's existing CutTree threshold before designing a budget-aware policy. Unresolved limitations include simultaneous unified-memory peaks, occupancy counters, independent hardware replication, the 100 MiB and 450 ms goals, long-session tails and the absence of a soundness analysis. See [report](docs/phase-2-research-findings.md) and [performance ledger](docs/phase-2-performance-summary.md).

# Apple Silicon research history

The [experiment index](README.md#experiment-index) covers studies 001–014. Commit `94d245f` contains the published reference through 003. The subsequent 28 research commits preserve the comparison programs, interim variants and measurement data. See the [technical report](docs/research-findings.md), [performance ledger](docs/performance-summary.md) and [reproduction guide](docs/reproduction.md).

## Decisions

The reference 013 blocks measured 6.282 s original, 3.676 s for 003, 3.283 s optimized serial, 591.009 ms compact CPU and 327.237 ms hybrid. Accepted default changes are 005 indexed one-shot BLAKE3 with contiguous levels and 008 AArch64 Barrett reduction. Optional features are compact, low-memory, parallel and metal. Rejected or inconclusive paths include 006 alternative folds, 007 FRI replay, 008 Montgomery storage, 009 alternative FFT layouts, 011 explicit SIMD and 012 GPU transforms. Plonky3's small-batch transform changes the competitive picture. A reliable hybrid win over that backend remains unresolved.

The offline Metal compiler component was unavailable. Runtime compilation worked. The GPU helper and Rust process have distinct peak RSS measurements. No simultaneous unified-memory peak was measured. The Winterfell adapter uses a different field. There is no security-equivalence claim.

## Validation record

The default suite passed 58 tests per profile and the all-feature suite passed 59. Five configurations produced proofs byte-identical to the reference at 1,048,576 rows. The study recorded 912 process observations with proof digests, including 676 local matches against the archived baseline. The supplementary capacity check recorded 126 vector observations.

## Research commits


- `b9326d5` 004: Pin Plonky3 and add equivalent six-constraint AIR and process driver
- `2617a7a` 004: Measure native and portable STARK systems and verify primitive equivalence
- `3f632e1` 005: Isolate indexed leaf encoding, contiguous levels and tree profiles
- `2c318a1` 005: Adopt compact one-shot indexed hashing and contiguous levels
- `3b65df5` 006: Profile FRI rounds and compare inverse schedules and folding storage
- `e950860` 006: Retain geometric FRI after paired tests and publish local round profiles
- `8c48fc2` 007: Stream indexed subtrees and screen FRI replay for reduced peak memory
- `0bfa7c8` 007: Offer compact and low-memory checkpoint backends with measured frontier
- `d688c6a` 008: Compare canonical, Montgomery and reciprocal field representations
- `32b97d0` 008: Check canonical encoding across internal representations
- `0dd759c` 008: Use measured AArch64 reciprocal reduction with canonical residues
- `f6fb0ee` 009: Fuse DIT butterfly stages and test blocking, layouts and normalization
- `365cee7` 009: Keep existing transform after blocked FFT fails to improve proof time
- `014a8a8` 010: Partition commitments, transforms, AIR and folds inside a bounded Rayon pool
- `492ad3e` 010: Retain compact eight-worker prover as opt-in and record thread scaling
- `a3785de` 011: Test safe four-lane arithmetic in FFT, FRI and bounded parallel execution
- `3daa3dc` 011: Ensure copied benchmark binaries are executable and retain partial control run
- `39fa549` 011: Retain compiler vectorization after packed arithmetic and proof screens
- `1b6f012` 012: Verify Metal BabyBear, FFT, fold and indexed BLAKE3 kernels against Rust
- `bebf584` 012: Integrate checkpointed Metal commitments and compare hybrid FFT transfer costs
- `27ea56c` 012: Keep optional Metal commitments with measured CPU crossover and safe Rust transport
- `6f94a5d` 013: Pin Winterfell and rebuild historical controls for alternating cross-system runs
- `cee203a` 013: Record ten-system paired results, primitive comparisons and cumulative charts
- `b235b5d` 014: Test upstream DFT selection for single-column workloads
- `7c3a82a` 014: Check whether Plonky3 small-batch transforms change system rankings
- `d6b5e4c` 014: Bound FFT claims with small-batch reproductions and document research opportunities
- `ec96c89` Validate full-size proof bytes, isolate the Metal CPU oracle and measure actual buffer capacities
- `d3e9f1e` Complete Apple Silicon research report, limitations, reproduction matrix and experiment log
