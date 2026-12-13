# Engineering a STARK Prover on Apple Silicon II: Adaptive Commitments, GPU Kernel Fusion and Hardware-Aware Proving

[Performance ledger](phase-2-performance-summary.md) · [Reproduction](phase-2-reproduction.md) · [Experiment logs](../RESEARCH_PROGRESS.md) · [Raw CSV](results/phase2/)

## Abstract

A local BabyBear prover produced a verified 580,008-byte Fibonacci proof at 2²⁰ rows in a median **216.061 ms** from a fresh process and **153.830 ms** for the third proof in a session. Across 50 balanced blocks, the first hybrid proof saved 53.84% [53.35,55.03] against the faster pinned Plonky3 result selected separately in each block. CPU-only local proving lost the same comparison in every block. A separate 30-block historical comparison measured **29.282×** cumulative speedup with a heavy latency tail. The result combines CPU algorithms, multicore execution and Metal. The protocols have different security assumptions. A second, wider AIR design exposed substantial limits to generalization.

## Questions and baseline

[Phase 1](research-findings.md) measured 327.237 ms hybrid, 591.009 ms compact CPU and 114.76 MiB low-memory serial in its original environment. Those historical figures motivated four questions. Can Metal avoid writing discarded digests? Can the prover select what it retains and where it executes? Can transforms close the small-batch performance gap? Which results survive a change of AIR or implementation?

The [v1 protocol](protocol.md) uses a Fibonacci trace over p = 15·2²⁷+1, a 4× coset LDE, indexed BLAKE3 trees, a tagged transcript and binary coordinate-wise FRI. The research selectors change storage and scheduling. None changes v1 bytes, parameters or verifier behavior. There is no formal soundness analysis, extension-field challenge space, zero-knowledge masking or independent security audit.

## Experiment design

Native release builds ran one case at a time on a 16 GB M1 Pro with six performance cores, two efficiency cores and 14 GPU cores. One or eight CPU workers were configured explicitly. The initial screens record warmups, including pilot-only runs, followed by alternating blocks for selected variants. The [competitive protocol](experiments/024-preregistration.md) was committed in 78b9abb before confirmation. It pairs H, the first hybrid proof, with P = min(standard, small) for the same block. The primary statistic is median 100(P−H)/P. Ratios use marginal medians. Exact sign-based order statistics bound median effects under independence. Session drift, multiple screens and a single physical machine limit generality. There was no outlier removal.

The proving interval includes local pool creation, validation, plans, helper startup when needed, IPC and synchronization. It excludes trace generation, subsequent verification and serialization. Subordinate timers can overlap. Each repeated call receives independent proof and transcript state. GPU command time includes driver scheduling effects and is not an occupancy measurement. Rust and helper peaks are separate. The [reproduction notebook](phase-2-reproduction.md) specifies compiler, lock graphs, power observations, revisions and raw schemas.

## Architecture and mathematical changes

### Commitments, storage and service lifetime

For N binary leaves, retaining levels starting at subtree size b=2ᵏ costs 32(2N/b−1) digest bytes. An opening reconstructs sibling subtrees of sizes 1,2,…,b/2 at a cost of 2b−2−k hashes. At a level with M possible siblings, q uniform independent requests would touch M(1−(1−1/M)^q) distinct siblings in expectation. Actual paired and shifted queries are correlated. [017](experiments/017-adaptive-checkpointing.md) uses this approximation with CPU/GPU cost priors and transfer costs, then prunes dominated cumulative memory/time states after every tree. A hard RSS bound would also require allocator and live-buffer accounting. The 128 MiB primary hybrid budget was infeasible under the reserve model. The five higher budgets selected the same plan.

The [Metal kernel](experiments/015-metal-merkle-fusion.md) hashes canonical rows with their global indices. Each aligned group reduces a tree in threadgroup memory, preserving ordered child hashes at each barrier. Fusion f determines GPU materialization, while b determines readback. At f=4 the device output for 2²² leaves fell by 192 MiB. The first command's GPU duration actually increased from 14.570 to 22.044 ms. Whole-proof time nevertheless improved in 29/30 pairs. This divergence is the reason to tune end-to-end latency.

![Command timing and wall time](results/phase2/charts/kernel.svg)

The [persistent service](experiments/016-persistent-metal.md) keeps its device, pipeline states, queue and bounded high-water buffers. Exact reads into shared memory avoided observed helper high-water growth across a 30-proof sequence. The [packet encoder](experiments/020-memory-movement.md) reuses 1 MiB of scratch and receives digests directly in their final vector. Median Rust peak fell from 183.38 to 142.49 MiB. A typical primary proof still crossed the pipe with 100,466,688 bytes of input and 12,189,376 bytes of returned digests. These are logical payload bytes. Actual DRAM traffic is unknown.

![Time and memory trade-off](results/phase2/charts/frontier.svg)

### Transforms and dispatch

The [small-plan bridge](experiments/018-small-batch-fft.md) applies inverse decimation in frequency, leaving unnormalized coefficients in reversed order. Multiplication by reversed sⁱ/n combines normalization and coset scaling. After zero extension by B, the first log₂ B forward stages simply replicate each coefficient B times. Expand backwards and continue decimation in time to natural-order output. Montgomery-form constants multiply canonical data. The two-column LDE fell from 60.966 to 31.234 ms in matched hybrid measurements. The single-column reused 2²⁰ LDE was still 42.551 ms vs 24.860 for P3 small. The fixed-order primitive sweep is exploratory.

![FFT matrix width comparison](results/phase2/charts/fft.svg)

[019](experiments/019-backend-autotuning.md) interpolates calibrated whole-proof time and memory at fixed worker counts. It matched three held-out median winners. This external selector is deliberately optional. Process state, available memory and width can invalidate the calibration. The [FRI screen](experiments/021-fri-commitments.md) did not resolve an advantage for specialized triple serialization or different GPU cutoffs. Retain CPU execution for layers below 16,384 leaves. Each committed root precedes the challenge for the next fold. Independent levels within a tree share a submission, while dependent rounds remain ordered.

![Held-out sizes](results/phase2/charts/crossover.svg)

## Beyond one recurrence

[Protocol AIR2](experiments/022-generic-air.md) supports up to 64 independent two-column instances of either (a,b) → (b,a+b) or (a,b) → (a²+b,a). With column degrees below n and transition degree d, removing the n−1 transition roots leaves degree at most (d−1)(n−1). Linear boundary divisors leave degree at most n−2. The bound is strictly below n in both cases. AIR2 commits each pair, then binds a random projection and a weighted quotient. A typed verifier checks sampled segment openings and the three FRI coordinates. Versioning isolates this experiment. It has neither an arbitrary AIR compiler nor an untrusted-byte parser.

At 65,536 rows the [width study](experiments/023-wide-air-scalability.md) found cold GPU overhead dominated at width two. At widths 16 and 32, the b8 hybrid won at least 29 of 30 blocks for each recurrence. Width-32 Fibonacci fell from 334.619 to 236.057 ms and quadratic from 381.138 to 251.476. A full-row copy showed no consistent advantage. At 128 columns and the same height, pilot results were limited to single observations. Larger shapes were capped at 2²³ input cells. The design measures repeated pair trees, so the result cannot predict a single wide hash kernel.

![Wide AIR results](results/phase2/charts/air.svg)

## Competitive results and negative findings

The [confirmation tables](experiments/024-competitive-benchmarking.md) distinguish both sessions, all latency tails, bytes, verification and CPU consumption. Against the per-block P3 minimum, fresh reductions were 53.65% in A and 54.73% in B. Pooled first-proof medians were 472.216 ms for that minimum, 216.061 ms for the local hybrid and 560.851 ms for the local compact CPU. The hybrid won all 50 pairs. The CPU lost all 50. P3 small had the strongest aggregate P3 result. The local 580,008-byte encoding was larger than its median 242,708-byte encoding. Verification medians were 3.102 and 7.770 ms respectively. The local system uses base-field challenges and no grinding. P3 uses extension challenges, Poseidon2 commitments and grinding. Winterfell uses a different base field. No inference about relative cryptographic strength follows.

![Competitive distributions](results/phase2/charts/latency.svg)

The ranking reverses at 65,536×32 under the separate pair AIR. P3 small took 53.725 ms for Fibonacci and 55.118 ms for quadratic, versus 232.720 and 242.697 ms locally. Repeated local pair commitments and a serial aggregation pass deserve profiling. They have not been isolated as causes of the entire gap.

| Research target | Observed outcome |
|---|---|
| Hybrid below 200 ms | First proof missed at 216.061 ms. Third met at 153.830 ms. Sustained proofs 3–30 had median 169.690 and P95 204.405 ms. |
| More than five million rows/s | First proof missed at 4.85 million. A single 30-proof process reached 5.96 million using summed prove times, about 5.77 million including the whole process. |
| CPU below 450 ms | Missed at 560.851 ms fresh. |
| Low-memory CPU below 100 MiB | Missed at 118.78 MiB in 30 controls. |
| Match P3 small-batch transforms | Missed on the narrow reused primitives. |
| Repeatable wide acceleration | Supported on the two measured medium widths relative to our own CPU. |
| Repeatable competitive advantage | Supported for hybrid v1 at 2²⁰ on this M1 Pro under the stated parameters. |

In the independent historical control run, the median original-to-hybrid comparison was 6520.975 → 222.696 ms. The incremental reduction from the archived 013 hybrid was 33.06% [31.62,35.92]. The hybrid's 862.576 ms P95 in this longer run substantially exceeded the 249.864 ms competitive P95. It would be unsafe to provision a service from the best median alone.

## Related work and next experiments

The [source review](experiments/025-research-transfer.md) found existing cut trees in leanVM, configurable retained layers in ICICLE, pruned P3 openings, fused WHIR Metal hashing and storage-backed proving. The candidate contribution is a measured policy for **jointly choosing retained depth, GPU fusion depth and execution backend** while pricing the real opening frontier. This has not established novelty or an upstream improvement.

1. Compare the dynamic policy with leanVM's current four-level cut and existing codeword policy, using its own Keccak and opening order. Require an independent holdout and unchanged transcript.
2. Prototype P3 prover-side suffix storage respecting mixed heights and pruned openings. Evaluate hash occupancy and transfer cost independently. Preserve the upstream verifier.
3. Measure long-session P95, service startup and simultaneous memory with hardware counters. In the third-proof profile FRI remains largest at 51.035 ms. Separate early commitment transfers from arithmetic and test full-width AIR2 commitments before widening the application claims.

To reproduce, follow the [archived-control build and run order](phase-2-reproduction.md#competitive-reproduction) and regenerate the [performance ledger charts](phase-2-performance-summary.md). The study is local and the optimizations remain selectable research paths.
