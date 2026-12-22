# STARK research history

[Experiment index](README.md#experiment-index) · [Phase 1 findings](docs/research-findings.md) · [Phase 2 findings](docs/phase-2-research-findings.md) · [Reproduction](docs/phase-2-reproduction.md)

## Phase 2 · Experiments 015–025

The second cycle starts from `139d3d7`, whose tree matches the Phase 1 merge `b0376ad`. [Experiment 024](docs/experiments/024-competitive-benchmarking.md) separates historical controls, fresh competitive blocks and repeated proofs. The [performance ledger](docs/phase-2-performance-summary.md) records decisions and negative results. The initial 021 timing capture mixed diagnostics from two processes. The isolated rerun supplies the round data.

### Research commits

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
- `cafb3df` Phase 2 technical report, reproducibility ledger and capture validation

### Open questions

Simultaneous unified-memory peaks, occupancy counters, independent hardware replication and long-session latency remain unresolved. The 100 MiB serial memory and 450 ms multicore targets were missed. See the [transfer review](docs/experiments/025-research-transfer.md).

## Phase 1 · Experiments 001–014

The [experiment index](README.md#experiment-index) covers studies 001–014. Commit `94d245f` contains the published reference through 003. The subsequent 28 research commits preserve the comparison programs, interim variants and measurement data. See the [technical report](docs/research-findings.md), [performance ledger](docs/performance-summary.md) and [reproduction guide](docs/reproduction.md).

### Decisions

The reference 013 blocks measured 6.282 s original, 3.676 s for 003, 3.283 s optimized serial, 591.009 ms compact CPU and 327.237 ms hybrid. Accepted default changes are 005 indexed one-shot BLAKE3 with contiguous levels and 008 AArch64 Barrett reduction. Optional features are compact, low-memory, parallel and metal. Rejected or inconclusive paths include 006 alternative folds, 007 FRI replay, 008 Montgomery storage, 009 alternative FFT layouts, 011 explicit SIMD and 012 GPU transforms. Plonky3's small-batch transform changes the competitive picture. A reliable hybrid win over that backend remains unresolved.

The offline Metal compiler component was unavailable. Runtime compilation worked. The GPU helper and Rust process have distinct peak RSS measurements. No simultaneous unified-memory peak was measured. The Winterfell adapter uses a different field. There is no security-equivalence claim.

### Validation record

The default suite passed 58 tests per profile and the all-feature suite passed 59. Five configurations produced proofs byte-identical to the reference at 1,048,576 rows. The study recorded 912 process observations with proof digests, including 676 local matches against the archived baseline. The supplementary capacity check recorded 126 vector observations.

### Research commits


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

## [060 · VM memory](docs/experiments/060-vm-memory.md)

- Stage 1 at `3c613a3` recorded prior art, stops and design. The user approved continuing for engineering and learning.
- Stage 2 implemented execution and grid constraints. VM unit, VM integration and Phase 4 tests passed. Legacy fixtures matched.

- Stage 3 added the STK6 prover, verifier, CLI, proof tests and [cost check](docs/results/060-memory.csv). Neither cost threshold fired. All four workspace test configurations, Clippy, formatting and Lean audit passed. Two extra grid cases passed locally and in release with all features.

- Stage 4 independent critic review completed. Corrected the zero-factor argument, wrap estimate and LogUp comparison. A fully regenerated early-challenge proof failed standard verification. Pinned OpenVM comparison and unsent expert question are in the report. Dragan answered the §5 questions correctly in Serbian with AI assistance on 2026-12-15. Independent mastery was not tested. Experiment 060 is complete.

## [061 · Security estimate and transcript audit](docs/experiments/061-security-transcript.md)

- Stage 1 at `47fa159` recorded prior art, including the November 2025 proximity-gap papers, the stop criteria and the plan. Dragan approved it, asking for those papers to be cited and for H2 to come first.
- Stage 2 at `5dafbc9` audited every mode's Fiat–Shamir transcript and found no gap. Independent replays and fault runs support it (T3).
- Stage 3a at `0304f6d` confirmed H2 with a measured attack: every mode checks the AIR only at in-domain query points, which caps its soundness (T1). It also derived conditional lower bounds (T2).
- Work stopped for context at the handoff `3f31ee2` and resumed the same day. Dragan decided the five open questions:
  - DEEP-ALI is a separate experiment;
  - the elementary bound is the headline;
  - untested modes stay unverified;
  - the remaining gap is an open question;
  - pinned reference libraries may be used.
- Stage 3b at `ff62c2a` added the calculator and `stark4 security`. Stage 3c at `5db9ff9` compared it with soundcalc, `p3-security` and `winter-air`, and explained every difference above 1 bit (T4). Stage 3d at `ce8e8ad` swept parameters and measured costs (T5, T6). Learning notes for Dragan followed at `77fc450`.
- Stage 4: an independent critic review. The fixes:
  - grinding now counts only in the Fiat–Shamir figure;
  - the degree lemma states its per-scope premise, which the calculator measures from each AIR;
  - the sweep covers blowups 32 and 64, where BabyBear⁵ reaches 128 bits within the query limit;
  - T1, T2, T4, T5 and T6 are corrected.

  Recorded at `b6200cc`. The validation suite and the Lean gates passed after the fixes. Dragan answered the three check questions correctly with AI assistance on 2026-12-15. Independent mastery was not tested. Experiment 061 is complete.

## Experiment 068 · Merkle profiling and streaming multiproofs (2026-12-22)

- Preregistered on `research/068-merkle-profiling` before any measurement: hypotheses H1 to H3, an Amdahl gate for the streaming frontier, byte equality as a hard criterion, and the improvement thresholds.
- Baseline profile at 2²⁰ Fibonacci rows: Merkle commit is 77% of proving, proof encoding 0.03%. Four-limb leaves took the slow streaming-hasher path.
- One-shot leaf encoding up to 16 limbs (now the default; `merkle-legacy-leaf` restores the old path) keeps all proof bytes and cuts Fibonacci proving by 8.4% to 9.9% and VM proving by 3% to 5% (claim K2). `merkle-stream` saves 45 µs per tree and is rejected (K3). The original K4, that peak memory is unchanged, was falsified by the clean 2²⁰ rerun; the differences are practically negligible (at most 0.05%).
- The 2²⁰ runs were taken on a machine with about 9 GB of swap in use. Two blocks stopped at the preregistered swap guard. Rerun on a quiet machine before relying on the 2²⁰ numbers.
- Rerun (2026-12-22, commit 1ae7ae6, Chrome open, 9.7 GB swap in use): 2¹⁶ and 2¹⁸ confirmed the gain (−8.75% to −10.35%) and byte equality. 2²⁰ was skipped by the swap rule and is still first-run data. The one-shot path became the default after the rerun.
- 2²⁰ rerun (2026-12-22, commit dcc4c4b, no swap in use, 16 pairs per mode): −9.67% [−10.09, −9.48] in `ext` and −9.76% [−9.98, −9.42] in `extmp`, identical 2²⁰ proof bytes. It replaces the first-run 2²⁰ figures. It also corrected two statements: B's saving is about 0.43 ms per `extmp` proof, not 45 µs, and the memory differences exceed the baseline spread, which falsifies the original K4 although they are at most 0.05%. The 1% practical-significance reading is post hoc.
- Status: done (check questions passed 2026-12-22). The VM timings were not rerun. Nothing pushed.
- Next: 069 (degree slack in `ood`) and 070 (a 64-byte Merkle node, format change) are on the roadmap.

## Experiment 069 · Honest degree bounds and OOD identity for `ood` DEEP-ALI (2026-12-22)

- Preregistered on `research/069-deep-ali-formalization` before any Lean: Question, Prior art (BGKS19 DEEP-FRI/DEEP-ALI, CiC 2026 = ePrint 2024/1553 RPO signatures, ArkLib, in-tree lemmas), five stop criteria, and the proposed theorem statements. Serbian literature review at `b365bd7`, preregistration at `64689fd`.
- Read CiC Section 4 in the built-in browser (WebFetch is 403 on eprint/cic). Corrected the reading at `274f260`: `airNumeratorDegree` is the numerator (< 2n), not the composition; the CiC Theorems 2 and 3 are list- and unique-decoding round-by-round soundness, not HVZK; no displayed Eq (6) was located; segmentation is not claimed to remove the slack.
- New module `formal/Stark/Ood.lean` at `05cb94d`, six kernel-checked theorems (after the critic pass): `oodQuotientDegree` (one-point DEEP quotient ≤ n − 2 at any `w`, so `z` and `ωz`), `oodCombinationDegree` (generic mix), `oodCompositionDegree` (committed composition = numerator / Z_H, so < n from < 2n), `oodHonestCombinationDegree` (assembles the per-column bound from trace degrees), `oodIdentityAtZ` (honest rows satisfy `airCheck` at `z`, the converse of the pointwise `airClearCheck`), `oodHonestWithinFriBudget` (≤ n − 2 < n, the explicit slack).
- Independent critic (fresh Sonnet) confirmed the Lean is correct and non-vacuous. Fixes at `a50b8f5`: assembled the honest chain (`oodHonestCombinationDegree`), weakened `oodIdentityAtZ` to the pointwise identity and to `scope ⊆ H`, and corrected docs that over-attributed `oodQuotientDegree` ("any `w`", polynomial-model only; the defining identity is a hypothesis, not an existence proof).
- `lake build && bash verify.sh` passes (exit 0); the audit reports all six on only `propext`, `Quot.sound`, `Classical.choice`. No `sorry`/`admit`/new axioms. `Audit.lean` 121 → 127. No Rust changes. Claims F20 (proven, honest/degree scope) and L9 (slack is completeness only) registered.
- Status: done (check questions passed 2026-12-22; Dragan's answers were correct but AI-assisted, so independent mastery is not established — same limitation as 060/061). Nothing pushed or merged.
- Next: 070 (a 64-byte Merkle node, format change) is on the roadmap.
