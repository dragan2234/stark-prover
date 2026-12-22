# 068 · Merkle commitment profiling and streaming multiproofs

**Status:** done (check questions passed 2026-12-22, 2²⁰ rerun completed 2026-12-22) · **Started:** 2026-12-22 · **Branch:** research/068-merkle-profiling (local, from research/067-vm-control-seed, not pushed) · **Agent:** Claude Code

Follow [RESEARCH_PROTOCOL.md](../../RESEARCH_PROTOCOL.md). The Question, Prior art, Stop criteria and Plan sections are committed before any measurement. This takes roadmap item 4 of the README. Hardware: Apple M1 Pro, 8 cores (6 performance, 2 efficiency), 16 GB, macOS.

## Question

1. **Profile.** For the quartic modes `ext` (independent paths) and `extmp` (shared frontiers), what share of end-to-end proving time and of peak memory goes to each Merkle step: leaf encoding, leaf hashing, internal-node hashing, tree construction, path collection, multiproof construction and serialization, kept apart from FRI folding?
2. **Candidates, all keeping the proof bytes exactly.**
   - **B**, streaming multiproof: build the frontier from the sorted keys level by level straight from the stored digests, without a per-key path and a map per level.
   - **C**, leaf encoding without a streaming hasher for rows of up to 16 limbs (today only rows of up to 3 limbs take the one-shot path, so the four-limb trees of the composition and the FRI layers do not).
   - **D**, B and C together.
3. **Does any of them lower proving latency or peak memory** on Fibonacci and the VM, end to end and not only for the component?

A yes for C or B would justify keeping it. A no is a result: it gives the ceiling that Merkle work can gain, and closes the roadmap item.

## Prior art

Searched on 2026-12-22: web search (standard mode) and this repository.
- Winterfell `winter-crypto` `MerkleTree::prove_batch` and `BatchMerkleProof` (docs.rs 0.13.1), which use an Octopus-style batch proof; the index map and sibling-list sizes were not retrievable.
- "Compact Merkle Multiproofs" (arXiv 2002.07648) and Octopus (ePrint 2017/933): the batch-proof construction we already use in shape.
- Plonky3 `p3-commit` `Mmcs` and `p3-merkle-tree`, ePrint 2026/089 (security of the Plonky3 Merkle design): nothing about one-shot against incremental leaf hashing was found.
- This repository: [005 · Merkle construction](005-merkle-optimization.md), [015 · Metal Merkle fusion](015-metal-merkle-fusion.md), [046 · Canonical frontiers](046-multiproofs.md), [047 · Benchmarks](047-benchmarks.md), and the phase 4 driver [examples/phase4.rs](../../examples/phase4.rs) with [scripts/phase4/run.py](../../scripts/phase4/run.py).

Search terms: "Winterfell BatchMerkleProof multiproof generation memory", "Plonky3 merkle-tree MerkleTreeMmcs open_batch leaf hashing BLAKE3 one-shot vs incremental".

| Source | What it shows | How we differ |
|---|---|---|
| Winterfell, Octopus, compact multiproofs | Shared frontiers shrink proofs. | We already ship them (046). The question here is the generation cost and memory, not the proof size. |
| 005, 015 | One-shot hashing and contiguous levels; Metal fusion of four leaves. | They measured tree construction before the four-limb trees existed in the quartic modes. |
| 046, 047 | Frontier sizes and a +0.10% and −0.46% paired time change for shared proofs. | They did not separate the frontier's own cost from the rest. |

**Verdict.** No equivalent work: nobody in the searched material, and no experiment here, separates the Merkle steps of the quartic modes or tests a leaf path for four limbs. This is engineering measurement, and no priority claim is made.

## Hypotheses

The preregistered predictions, with the reasoning, so they can be wrong.

- **H1 (leaf path).** `leaf()` in [merkle.rs](../../crates/commitments/src/merkle.rs) calls `reference_leaf`, a streaming `blake3::Hasher` with one `update` per limb, for every row of more than 3 limbs. Those are the composition tree and every FRI layer (four limbs), about twice as many leaves as the trace tree has. A one-shot hash of the same bytes is cheaper per leaf. Prediction: C makes Tree⁴ construction at least 10% faster in the component benchmark, and end-to-end proving at least 1% faster at 2²⁰ Fibonacci rows.
- **H2 (streaming multiproof).** The frontier costs O(q·log n) hash lookups for 32 queries, so a few microseconds against seconds of proving. Prediction: B changes end-to-end time by less than the noise, and changes peak memory by less than 0.1%, since a path structure is about 30 KB against hundreds of MiB for trees.
- **H3 (memory).** Peak memory is dominated by the stored digests, 64 bytes per leaf for a tree that keeps every level, plus the rows and the LDE. Streaming proof generation cannot touch it. The `low-memory` feature (checkpoint blocks of 256 leaves) is the existing lever and is outside this experiment.

## Stop criteria

Fixed before any measurement. They are not moved afterwards.

1. **Byte equality (hard).** Every candidate must produce proofs byte for byte equal to the baseline for the same deterministic inputs, for the modes `ext`, `extmp`, `deep`, `deepmp` and `mem` on Fibonacci and the VM, and the existing 060 fixtures must still match. One difference rejects the candidate and I stop and report.
2. **Amdahl gate for B.** If, in the baseline profile at 2²⁰ Fibonacci rows in `extmp`, path collection plus multiproof construction plus frontier serialization is below 0.5% of proving time in every run, B has an end-to-end ceiling below the noise. B is then built and tested for byte equality and measured at component level only, and no end-to-end claim is made for it.
3. **Merkle ceiling.** If all Merkle steps together are below 5% of proving time at 2²⁰, no Merkle change can exceed 5% end to end, and the report states this as the ceiling.
4. **What counts as an improvement.**
   - **Component:** a median paired change of at least 5% in the component benchmark, with the 95% bootstrap confidence interval of the median excluding 0.
   - **End to end:** a median paired change of at most −1% in proving time over at least 15 alternating pairs at 2²⁰ Fibonacci rows, with the 95% bootstrap interval excluding 0, and no size where the candidate is more than 1% slower with its interval excluding 0.
   - Anything else is reported as "no measurable effect", which is not the same as "no effect".
5. **Memory.** A memory claim needs the paired difference in peak resident size to exceed the run-to-run spread (the interquartile range of the baseline), and to be reproduced by the pairs.
6. **Measurement validity.** A run is excluded only if the process fails, or if more than 4,096 pages were swapped out during a block (the existing guard), and every exclusion is listed. Thermal state (`pmset -g therm`) is recorded before and after each size. If the median of the baseline-first pairs and the candidate-first pairs differ by more than 1%, the order effect is reported and the conclusion is stated as uncertain.
7. **Scope.** No change to protocol parameters, the transcript, the hash function, commitment semantics, the proof format, query selection, verification rules or assumptions. A candidate that needs one of these is out of scope and dropped.

## Plan

1. **Phase 2, baseline.** A component benchmark example, `examples/merkle_profile.rs`, replicates the leaf bytes and node input with `blake3` and times, in separate passes, leaf encoding, leaf hashing, node hashing, the real `Tree::new` (checked against the sum of the passes), path collection with `open`, `frontier`, and frontier serialization, for trees of the shapes the prover builds (2 limbs for the Fibonacci trace, 4 limbs for composition and layers). The end-to-end profile uses the existing `phase4` driver, whose `Stats` fields (`trace_lde`, `composition`, `commit`, `fold`, `encode`) do not overlap, and the peak resident size from `wait4`. `fri` overlaps `fold` and `commit` and is not summed. The Merkle share of `encode` is split with the component benchmark.
2. **Phase 3, candidates** behind cargo features of `stark-commitments`, off by default at the time (C later became the default, see Rerun), forwarded by `stark-core` and the root package: `merkle-oneshot` (C) and `merkle-stream` (B); D is both. The default build is the baseline and does not change.
3. **Phase 4, benchmark.** Separate release binaries for baseline, C, B and D, serial build as in 047. Fresh process per run, one excluded warmup per size, alternating order that rotates the variants, at least 15 pairs at 2²⁰ Fibonacci and fewer at smaller sizes, modes `ext` and `extmp`, Fibonacci 2¹⁶, 2¹⁸, 2²⁰ and VM 2¹⁴ to 2¹⁶ steps. Medians, P95, interquartile range and a bootstrap interval of the paired median. Raw CSV is kept.
4. **Phase 5, validation.** `cargo test --workspace` (release and debug), `cargo fmt --all --check`, clippy, the byte-equality test over the modes, with every feature combination.
5. **Phase 6, documents.** Results here, CSV in `docs/results/068-*`, scripts in `scripts/068_*`, a chart, the Serbian note [docs/learning/068-merkle-profiling-sr.md](../learning/068-merkle-profiling-sr.md), the claims register if a claim is made, the research progress log.
6. **Critic** in a fresh context, then Explained and Check questions, then stop for Dragan.

Nothing is pushed, published or merged. Memory pressure: one run at a time, 2²⁰ Fibonacci needs about 1 GiB.

## Results

Serial release builds, Apple M1 Pro, one machine, fresh process per measurement, alternating variant order. Raw data and the analysis outputs are in [docs/results/068/](../results/068/). Reproduction is at the end of this section.

**Environment caveat.** During the runs the machine was under memory pressure from other applications (about 9.2 of 10 GB of swap in use, `pmset` reported no thermal or performance warning). The preregistered swap guard stopped two blocks, listed under Exclusions. The swap figure was observed once after the first guard stop ([swap-observed.txt](../results/068/swap-observed.txt)) and was not logged per run. The pairs alternate in adjacent processes, and the headline effect (−8.9%) is about 25 times the baseline spread (interquartile range 16 ms of 4,364 ms) in the same block, so the pressure is unlikely to explain it, but it can inflate the absolute times and the spread. **The 2²⁰ Fibonacci figures in the sections below are these first-run values. They are superseded by the [2²⁰ rerun without swap](#rerun-without-swap-at-220-2026-12-22).**

### Phase 2 · Baseline profile

At 2²⁰ Fibonacci rows in `ext` (median of 6 fresh processes, first proof; [analysis-profile.txt](../results/068/analysis-profile.txt)); the stages do not overlap, and "other" is what no timer covers.

| Stage | ms | Share of proving |
|---|---:|---:|
| Merkle commit (`Tree::new` for trace, composition, every FRI layer) | 3,357 | 76.8% |
| Composition | 624 | 14.3% |
| FRI fold | 188 | 4.3% |
| Trace LDE | 142 | 3.3% |
| Proof encoding (rows, paths or frontier, bytes) | 1.4 | 0.03% |
| Other | 61 | 1.4% |
| **Proving** | **4,370** | |

`extmp` is the same within 1%. Verification is 3.5 ms (`ext`) and 2.6 ms (`extmp`), proofs are 585,128 and 303,220 bytes, and peak resident size is 971 MiB. The VM (n = 65,536) has the same shape: commit 336 ms of 1,189 ms (28%), composition 531 ms, trace LDE 235 ms.

**Component split** at 2²² leaves, the size of the trees at 2²⁰ rows (15 runs, [component-baseline-w2.csv](../results/068/component-baseline-w2.csv), [component-baseline-w4.csv](../results/068/component-baseline-w4.csv)). Each pass runs alone, so none overlaps:

| Pass | 2 limbs | 4 limbs |
|---|---:|---:|
| Leaf encoding (bytes only) | 2.7 ms | 4.7 ms |
| Leaf hashing, one call per leaf | 315 ms | 317 ms |
| Leaf encoding and hashing as the code does it | 315 ms (one call) | 489 ms (streaming hasher) |
| Internal nodes (65-byte inputs, two BLAKE3 blocks) | 635 ms | 626 ms |
| `Tree::new`, real | 951 ms | 1,178 ms |
| 64 authentication paths (`open`) | 0.03 ms | 0.02 ms |
| Frontier (includes its paths) | 0.06 ms | 0.06 ms |
| Frontier serialization | < 0.01 ms | < 0.01 ms |

The 2-limb "streaming" replica pass in the CSV (420 ms) is not what the code does for 2 limbs and is not used; the table shows the one-call figure. The unpaired baseline here (`Tree::new` 1,178 ms at 4 limbs) and the paired baseline in the next section (1,232 ms) come from different runs of the same binary, 4.5% apart. The replicas agree with the real tree (the root is asserted equal) and the sum of the passes matches `Tree::new` to within 6% (1,115 against 1,178 ms for 4 limbs, 950 against 951 ms for 2). The three trees of a Fibonacci proof (trace with 2 limbs; composition and all FRI layers with 4 limbs, together about the size of the trace tree again) account for 0.95 + 1.18 + 1.18 ≈ 3.3 s, the measured 3.36 s of commit.

### Stop criteria

- **1 Byte equality: met.** The proofs of `ext`, `extmp`, `deep`, `deepmp` (Fibonacci n = 4,096 and the Fibonacci VM program), `mem` (array_sum) and the v1 VM proof have identical hashes and sizes in baseline, C, B and D ([bytes-*.txt](../results/068/), [scripts/068_bytes.sh](../../scripts/068_bytes.sh)). Unit tests also compare the one-shot leaf with the reference leaf for 1 to 16 limbs, and the streaming frontier with the path frontier for blocks 1, 2, 8 and 256.
- **2 Amdahl gate for B: met.** Path collection, the frontier and serialization take 0.06 ms in the component benchmark and `encode` is 1.4 ms of 4,344 ms (0.03%) end to end, below the 0.5% line. B therefore has no end-to-end gain to claim, whatever its component result.
- **3 Merkle ceiling: not triggered.** Commit is 77% of proving.
- **4 Improvement thresholds**, in the next two sections.
- **5 Memory**, below.
- **6 Validity and exclusions:**
  - The first attempt at 2²⁰ `ext` stopped at the swap guard after 2 pairs (8 rows in [e2e-fib.csv](../results/068/e2e-fib.csv), excluded; log in `e2e-fib.err.1`).
  - The second attempt ([e2e-fib20.csv](../results/068/e2e-fib20.csv)) finished `ext` with 16 pairs inside the guard, then stopped `extmp` after 14 pairs. Those 14 pairs are reported but are outside the preregistered end-to-end criterion (fewer than 15 pairs, and the guard tripped).
  - [e2e-fib-merged.csv](../results/068/e2e-fib-merged.csv) is the Fibonacci data used for the tables: sizes 2¹⁶ and 2¹⁸ from the first run, 2²⁰ from the second.
  - Order effects (the median change of pairs where the baseline ran first, minus where it ran second) are below 1 percentage point in all 2¹⁸ and 2²⁰ `ext` cells for C. They reach 3 points in some small and VM cells and in 2²⁰ `extmp` (−2.8), which have 7 to 8 pairs on each side.

### C: one-shot leaf encoding for up to 16 limbs

Component (12 paired runs at 2²² leaves, [analysis-component.txt](../results/068/analysis-component.txt)): `Tree::new` with 4 limbs drops from 1,232 to 996 ms, **−19.0% [−20.4, −17.9]**. With 2 limbs it is unchanged, −0.2% [−0.7, +2.0], as it should be (they already took the one-shot path). The streaming hasher cost about 41 ns more per leaf than the one-shot call (172 ms over 4.2 million leaves).

End to end, median paired change in proving time with the 95% bootstrap interval of the median ([analysis-e2e-fib.txt](../results/068/analysis-e2e-fib.txt), [analysis-e2e-vm.txt](../results/068/analysis-e2e-vm.txt)):

| Statement | Mode | Baseline | C | Change | Pairs |
|---|---|---:|---:|---:|---:|
| Fibonacci 2¹⁶ | ext | 279.2 ms | 249.2 ms | −9.90% [−11.41, −8.49] | 16 |
| Fibonacci 2¹⁸ | ext | 1,114.7 ms | 1,019.3 ms | −8.70% [−8.97, −8.25] | 16 |
| **Fibonacci 2²⁰** | **ext** | **4,364.2 ms** | **3,974.6 ms** | **−8.89% [−9.24, −8.80]** | **16** |
| Fibonacci 2²⁰ | extmp (flagged: 14 pairs, order effect −2.8) | 4,414.6 ms | 4,040.6 ms | −8.42% [−9.70, −7.29] | 14 |
| VM n = 16,384 | ext (uncertain: order effect +1.7) | 278.0 ms | 265.4 ms | −4.85% [−6.62, −3.01] | 16 |
| VM n = 65,536 | ext (uncertain: order effect +3.0) | 1,158.0 ms | 1,112.8 ms | −2.86% [−7.00, −2.55] | 16 |

`extmp` rows for the other sizes are within 1 point of `ext` (see the analysis files). The commit stage alone drops 11.45% [−11.65, −11.30] at 2²⁰. The saving matches what the component pass predicts: 2 × 235 ms ≈ 470 ms predicted, 390 ms measured. P95 of C at 2²⁰ is 4,091 ms against 4,364 ms median baseline, so even its tail is below the baseline median. **Criterion 4 is met for C** on Fibonacci: a component change above 5% and an end-to-end change below −1% with an interval excluding 0 at 2²⁰, and no size where C is slower. For the VM the gain is smaller, −2.9% to −5.2% in the four `ext` and `extmp` cells, and **uncertain under criterion 6**: three of the four cells have an order effect above 1 point (+1.7, +3.0 and −1.3), and the 2²⁰ `extmp` Fibonacci cell (−2.8) is flagged for the same reason. The size of the VM gain is not established. Its trace tree has 16 limbs per leaf and a smaller share of commit.

C is a small extension, not a new technique: [005](005-merkle-optimization.md) already moved short leaves to one-shot hashing, and the fallback to the streaming hasher above 3 limbs is a leftover that this removes. No priority claim is made.

### B: streaming frontier

Component: the frontier takes 0.07 ms in the baseline and 0.025 ms with B, **−65% [−69, −63]** at 2 limbs, −68% at 4 limbs. That is a saving of 45 microseconds per tree in a proof that takes seconds. End to end, B shows **+1.4% [+1.2, +1.7] (2²⁰), +1.2% [+1.0, +1.6] (2¹⁸)**, slower, and the commit stage of the B binary is +1.8% [+1.5, +2.2] slower, although commit does not call the frontier. The same build with C added (D) shows no such slowdown, and an A/A control, two copies of the baseline binary, gives +0.2% [−0.2, +1.2] at 2¹⁸. The streaming frontier does not run in the commit stage, so the algorithm cannot account for the commit slowdown, but I do not know what does. Code placement or inlining in the hash loop is a guess. The A/A control is one cell (2¹⁸ `ext`, 16 pairs) and its interval [−0.2, +1.2] includes B's +1.2%, so it rules out neither process noise nor layout effects. The slowdown is also not uniform: in the VM cells B's interval spans 0 (+0.4%, +0.0%, +0.4%, +2.1% in the `ext` and `extmp` cells, all spanning 0) and so does Fibonacci 2¹⁶. **B is rejected under criterion 2**: the whole encoding stage is at most 0.03% of proving time, and no end-to-end claim is made for it. (Corrected 2026-12-22: this said "its ceiling is 45 µs, 0.001% of proving time". The 45 µs is per tree, and a proof opens several trees. The 2²⁰ rerun measures about 0.43 ms per `extmp` proof, 0.01%.) The 1% to 2% slowdown is an unexplained observation about that binary, and it is not evidence about the algorithm. I did not isolate the cause and attribute it to nothing.

### D: both

D is statistically indistinguishable from C in every cell (for example −8.85% [−8.97, −8.45] against −8.89% at 2²⁰ `ext`), so there is no case for D over C.

### Peak memory

**Superseded in part:** the clean 2²⁰ rerun found differences above the baseline interquartile range, which falsifies the original K4. They are at most 0.05% ([details](#rerun-without-swap-at-220-2026-12-22)). The first-run text follows.

No variant changes it. At 2²⁰ `ext` the paired change in peak resident size is +0.03% [−0.05, +0.11] for C and −0.00% [−0.07, +0.05] for B, against a baseline interquartile range of 0.23 MiB of 967 MiB. A stored tree keeps 64 bytes of digests per leaf (every level) and 16 bytes per four-limb row. For the three trees at 2²² leaves that is 768 MiB of digests of 967 MiB, 79%, which neither candidate touches (the `low-memory` feature below does). Informational, outside the preregistered criteria: the existing `low-memory` feature (checkpoint blocks of 256 leaves) measured 908 MiB against 328 MiB, −64%, at +1.4% [+0.2, +3.4] proving time, in 4 pairs ([analysis-lowmemory.txt](../results/068/analysis-lowmemory.txt)). Four pairs establish the size of the memory effect, not the time cost.

### Successful and unsuccessful

| Candidate | Outcome |
|---|---|
| C, one-shot leaves up to 16 limbs | Succeeds for Fibonacci: −8.7% to −9.9% in `ext` (−8.4% in the flagged `extmp` cell), same bytes, memory change at most 0.05% at 2²⁰ (clean rerun). VM: −2.9% to −5.2%, uncertain. |
| B, streaming frontier | Fails. Saves 45 µs per tree, about 0.43 ms per `extmp` proof (0.01%); the binary is about 1% slower for an unknown reason. |
| D, both | No better than C. |
| Buffer reuse beyond leaf encoding | Not built. The only reusable buffers are the row copies per FRI layer, which the layer needs to keep. No measured allocation cost justified more. |

### Deviations from the plan

- The VM was run at n = 16,384 and 65,536 only (the plan said 2¹⁴ to 2¹⁶ steps, so 2¹⁵ is missing).
- The 2²⁰ `extmp` block has 14 pairs, below the 15 required, and the swap guard stopped it.
- The first 2²⁰ `ext` attempt was excluded (2 pairs) and the block rerun.
- The A/A control and the `low-memory` comparison were added after the data showed B's slowdown and the memory split. They are not preregistered.

### What this does not show

- No parallel (`parallel`) or Metal build was measured, and a parallel build changes the balance between hashing and the rest.
- One machine. The first runs were under memory pressure and their 2²⁰ `extmp` block is incomplete; the 2²⁰ rerun fixes both for Fibonacci, not for the VM. Verification time was not a target: it is 2.6 to 3.5 ms and the leaf change affects it only through the same leaf function.
- Candidate benchmark binaries were built before a clippy-only rewrite of two loops (`as_chunks_mut`); the final source was rebuilt and re-checked for byte equality and tests, but not re-timed.
- At the time of the first run C was a feature, off by default. It became the default after the rerun (see Rerun).
- The cause of B's binary-level slowdown is unknown.

### Reproduction

```sh
scripts/068_build.sh /tmp/bin068                      # base (legacy leaves), c (default), b, d binaries; see Rerun
for v in base c b d; do scripts/068_bytes.sh /tmp/bin068/$v; done | sort | uniq -c   # same hashes
python3 scripts/068_pairs.py comp /tmp/bin068 22 2,4 base,c,b,d 12 > comp.csv
python3 scripts/068_pairs.py e2e /tmp/bin068 fib 16,18,20 ext,extmp base,c,b,d 16 1 > fib.csv
python3 scripts/068_pairs.py e2e /tmp/bin068 vm 14,16 ext,extmp base,c,b,d 16 1 > vm.csv
python3 scripts/068_analyze.py comp comp.csv; python3 scripts/068_analyze.py e2e fib.csv
python3 scripts/068_summarize.py profile.csv; python3 scripts/068_chart.py > stages.svg
cargo test --workspace --release; cargo test --release --features merkle-legacy-leaf,merkle-stream
```

The chart is [stages.svg](../results/068/stages.svg). It shows first-run data.

### Rerun on the final code (2026-12-22)

Other applications were open during the rerun (Google Chrome with several renderer processes, and Visual Studio Code), and the machine had **9.7 to 9.8 GB of 11.3 GB of swap in use** in every block, with 4,000 to 66,000 free 16 KiB pages ([e2e-fib.err](../results/068/rerun/e2e-fib.err) records free pages and swap before and after each block). The rerun is therefore still a measurement under memory pressure.

- **Code and commit.** Binaries were built from commit 1ae7ae6 (final code; that commit only adds the memory logging to the pair script). Proof hashes of base, C, B and D are identical to each other and to the first run in all seven proofs ([rerun/bytes-*.txt](../results/068/rerun/)).
- **Rule for 2²⁰** (set by Dragan before the run): run it only if swap use is low at the start of the block (limit 4,096 MB). Swap was 9,697 MB, so **both 2²⁰ blocks were skipped** ([e2e-fib.err](../results/068/rerun/e2e-fib.err), `SKIPPED`). They were run later the same day, see the next section.
- **2¹⁶ and 2¹⁸, 16 pairs each, medians with 95% intervals** ([analysis](../results/068/rerun/analysis-e2e-fib.txt)):

| Statement | Mode | Baseline | C | Change C | Change B |
|---|---|---:|---:|---:|---:|
| Fibonacci 2¹⁶ | ext | 276.4 ms | 245.4 ms | −10.35% [−11.99, −9.78] | +1.01% [+0.22, +2.23] |
| Fibonacci 2¹⁶ | extmp | 276.9 ms | 248.9 ms | −9.30% [−9.84, −8.24] | +1.38% [+0.52, +2.23] |
| Fibonacci 2¹⁸ | ext | 1,127.0 ms | 1,024.5 ms | −8.75% [−10.43, −7.62] | +1.20% [−1.26, +2.96] |
| Fibonacci 2¹⁸ | extmp | 1,101.9 ms | 998.2 ms | −9.23% [−10.80, −8.79] | +1.40% [+0.71, +3.17] |

  D equals C again (−9.13% and −9.47% at 2¹⁸). The rerun confirms the first run: C is 8.75% to 10.35% faster, every interval excludes 0 and the order effects are below 1 point except D at 2¹⁸ `ext` (−2.1), which is not C. Peak memory differs by at most 0.3% (within the baseline spread). The commit share of proving is 76.8% to 77.3% at these sizes, the same as the 76.8% at 2²⁰ (K1). B is again 1% to 1.4% slower, with intervals that exclude 0 in three of the four cells. Its cause is still unknown.
- **Default.** The rerun confirmed the gain and byte equality, so one-shot leaves are now the default. The switch is reversed: the feature `merkle-legacy-leaf` (off by default) restores the streaming path for rows of more than 3 limbs and reproduces the baseline of this experiment; `merkle-oneshot` no longer exists. A paired check of the default build against `merkle-legacy-leaf` gives −10.04% [−10.45, −9.58] at 2¹⁶ and −9.28% [−10.05, −7.23] at 2¹⁸ ([analysis](../results/068/rerun/analysis-default-check.txt)), and the proof hashes are unchanged. Workspace tests pass in release and debug, with and without `merkle-legacy-leaf`, and fmt and clippy are clean.
- **Not rerun:** the VM, the component benchmark and the `low-memory` comparison. They keep their first-run values and their caveats.
- **Open notes, no further work in this experiment:** the 1% to 2% slowdown of the B binary has no known cause, and the size of the VM gain is not established.

### Rerun without swap at 2^20 (2026-12-22)

This completes the block skipped above, with the preregistered thresholds unchanged. It ran after a reboot, with **0 MB of swap in use** before and after both blocks and about 66,000 to 72,000 free 16 KiB pages ([e2e-fib20.err](../results/068/rerun20/e2e-fib20.err)). Neither swap guard tripped, no run was excluded, and `pmset` reported no thermal or performance warning.

- **Code and commit.** Binaries were built from commit dcc4c4b with [068_build.sh](../../scripts/068_build.sh). C is the default build and the baseline is `merkle-legacy-leaf`.
- **Byte equality.** All four variants give the same 2²⁰ proof in `ext` (585,128 bytes) and in `extmp` (303,220 bytes), and the baseline binary verifies each one ([bytes-fib20.txt](../results/068/rerun20/bytes-fib20.txt)). The small-proof set also matches the first run ([rerun20/bytes-*.txt](../results/068/rerun20/)).
- **Timing, 16 pairs per mode, medians with 95% intervals** ([analysis](../results/068/rerun20/analysis-e2e-fib20.txt)):

| Mode | Baseline | C | P95 of C | Change C | Order effect C | Change B | Change D |
|---|---:|---:|---:|---:|---:|---:|---:|
| ext | 4,321.2 ms | 3,899.8 ms | 4,007.3 ms | **−9.67% [−10.09, −9.48]** | +0.78 | +0.70% [−0.00, +0.99] | −9.64% [−9.87, −9.44] |
| extmp | 4,319.9 ms | 3,906.5 ms | 4,012.6 ms | **−9.76% [−9.98, −9.42]** | +0.01 | +0.86% [+0.11, +0.95] | −9.62% [−9.94, −9.47] |

- **C: criterion 4 is met in both modes.** Each has 16 pairs, an interval below −1% and an order effect below 1 point. The first-run `extmp` cell, flagged for 14 pairs and an order effect of −2.8, is replaced by a valid one. The commit stage drops 12.6% in both modes.
- **Stage shares of the baseline** (`ext`, median of 16): commit 76.6% (3,307 ms), composition 14.4%, FRI fold 4.2%, trace LDE 3.2%, encoding 0.01%. This agrees with the first profile.
- **B: still rejected, with a corrected figure.** It shortens the encoding stage of `extmp` from 1.00 to 0.59 ms (median paired saving 0.43 ms), 0.01% of proving time. In every baseline run the whole stage is below 0.04% of proving, against the 0.5% gate. The B binary is again slightly slower overall, cause unknown.
- **Memory: the original K4 is falsified.** K4 said that neither candidate changes peak memory, and named as its falsifier a paired rerun where a candidate moves the peak by more than the baseline interquartile range. This rerun does that in all six comparisons:

| Mode | Baseline interquartile range | C | B | D |
|---|---:|---:|---:|---:|
| ext | 0.020 MiB | +0.03 MiB (+0.003%) | −0.09 MiB (−0.010%) | −0.13 MiB (−0.013%) |
| extmp | 0.035 MiB | +0.09 MiB (+0.009%) | −0.43 MiB (−0.044%) | −0.43 MiB (−0.044%) |

  These are median paired differences, and in every cell at least 12 of 16 pairs have the sign of the median. The first run could not resolve them because its spread was larger. They remain practically negligible, at most 0.05% of 967 MiB, and within the 0.1% that H2 predicted for B. No useful memory improvement is claimed.

  *Post-hoc interpretation, not a preregistered acceptance criterion:* we read a change below 1% as having no practical significance. This threshold was chosen after seeing these data. An earlier commit (1a84f91) wrongly put it in K4 as the falsifier; the original criterion is restored.
- **Conditions.** Chrome, Xcode and the Claude app were open but mostly idle. The machine had booted minutes earlier; the timing started once the Spotlight indexing load had dropped. The `ext` block ran on battery and the charger was connected around its end, before the first `extmp` pair was recorded ([environment.txt](../results/068/rerun20/environment.txt)). Pairs are compared only within a block, so this does not bias the changes, but absolute times should not be compared between the two modes.

## Critic review

**Reviewer:** a fresh Sonnet subagent with the repository and this file only · **Date:** 2026-12-22. It confirmed that the preregistration was committed before any data, that the one-shot leaf is byte-identical to the reference leaf for 1 to 16 limbs, that the streaming frontier has no off-by-one against `open()`, and that its own recomputation of the paired medians and intervals matches within 0.05 points.

| # | Finding | Response | Status |
|---|---|---|---|
| 1 | Criterion 6 (order effect above 1 point means "uncertain") not applied; the VM range was unqualified | Cells marked uncertain, the VM range qualified here, in K2, the Serbian note and the success table | fixed |
| 2 | B was rejected on end-to-end data that criterion 2 forbids using | B is now rejected on the 45 µs ceiling alone (later corrected: 45 µs is per tree, see the 2²⁰ rerun); the slowdown is an unexplained observation | fixed |
| 3 | The layout explanation and the A/A control were overstated | "Cause unknown, not attributed"; the A/A control is stated to be one cell that does not exclude B's effect; K3 and the Serbian note corrected | fixed |
| 4 | Plan deviations not listed | A "Deviations from the plan" section added | fixed |
| 5 | Memory-pressure caveat miscalibrated and the swap figure had no logged source | Calibrated against the baseline spread, and the figure is in swap-observed.txt as a single observation | fixed |
| 6 | The 2-limb streaming replica pass is mislabelled; two baselines differ by 4.5% | Explained in the component section | fixed |
| 7 | K2 rounding (5.3 against 5.2) and missing signs | Corrected | fixed |
| 8 | C is a leftover fix, not a new technique | One sentence added | fixed |
| 9 | Serbian wording | Corrected | fixed |
| 10 | "No change touches digest storage" is too strong | Reworded | fixed |
| (mine) | After the review I found one sentence I could not support, that the VM sign holds in every pair-order subset | Removed | fixed |

## Claims added/changed

New entries K1 to K4 in [docs/claims.md](../claims.md#merkle-commitment-profiling-068): the profile, the one-shot leaf result, the rejected streaming frontier and the memory result.

## Explained for Dragan

**What we asked.** A proof contains several Merkle trees. We asked how much of proving time they take, separately from FRI, and whether two ideas could make that cheaper without changing a single byte of the proof.

**What a Merkle step costs.** Each tree hashes its leaves, then hashes pairs of hashes up to the root. A leaf here is a row of 2 elements (trace) or 4 elements (composition and every FRI layer: the four coordinates of an extension-field value, "four limbs"). A node hashes two 32-byte digests plus a tag, 65 bytes, which is just over one 64-byte BLAKE3 block, so every node costs two compressions. At 2²⁰ rows each tree has about 4 million leaves, and three trees' worth is built per proof.

**What we found.** Merkle commitment is 77% of proving time, and the part that makes the authentication paths for the verifier is about 0.1 ms, so nothing there can matter. The one real waste was small and dull: rows of more than 3 elements were hashed with BLAKE3's incremental interface, which has a fixed overhead per call, and rows of up to 3 elements with a single call. Hashing the same bytes with a single call for up to 16 elements makes the 4-element trees 19% faster and Fibonacci proving about 9% faster, with identical proofs. The VM gains less, and by an amount we cannot pin down. The streaming idea (compute the shared hashes directly instead of collecting a path per query) is correct but saves 45 microseconds out of seconds, so it is rejected. Neither idea changes peak memory, because 79% of it is the stored digests, 64 bytes per leaf.

**Why it matters.** It tells us where the time is (hashing, mostly node hashing) and that the multiproof machinery is not a target. Further gains need fewer or cheaper hash compressions, or `low-memory` for memory, and the first of these changes the commitment, which this experiment excluded.

**What it does not show.** The first runs were short of memory; the 2²⁰ Fibonacci numbers were repeated without swap and confirmed the gain, but the VM numbers were not repeated. We did not test the `parallel` or Metal builds. The cause of one binary's 1% to 2% slowdown is unknown. The one-shot path is now the default, as you decided.

## Check questions

1. Which part of a proof's Merkle work did the profile show to be negligible, and why?
   - A. Hashing the leaves, because BLAKE3 is fast.
   - B. Collecting and writing the authentication paths or shared frontier, about 0.1 ms against several seconds of proving.
   - C. Hashing the internal nodes, because there are fewer of them than leaves.
   - D. The commitment of the FRI layers, because they are small.
2. Why does the one-shot leaf change keep every proof byte the same?
   - A. It uses a different, equivalent hash function.
   - B. It hashes exactly the same byte string, `[0, index, limbs]`, with one call instead of several incremental updates, so the digest is the same.
   - C. It only runs for rows the verifier never checks.
   - D. It skips leaves that are zero.
3. A candidate shows a component speedup of 65% but the experiment rejects it. What is the correct reason?
   - A. Its component time was only 65%, which is below the 5% threshold.
   - B. The component it speeds up, the frontier, takes about 45 µs saved in a proof of several seconds, so no end-to-end gain is possible; the preregistered gate said so before the measurements.
   - C. It changes the proof format.
   - D. It increases peak memory.

<details><summary>Answers</summary>

1. B. Path collection, the frontier and its serialization take about 0.1 ms. Hashing, leaves and nodes together, is 77% of proving time.
2. B. The change only moves from several incremental hasher updates to one call over the same bytes. A test compares it with the reference leaf for 1 to 16 limbs, and every proof hash is unchanged.
3. B. The 65% applies to a step that costs 0.07 ms. The Amdahl gate (criterion 2) said that a share below 0.5% means no end-to-end claim, and the measured share is 0.03%.

</details>

**Understanding check:** passed 2026-12-22 (answers B, B, B, all correct, asked in Serbian). The 2²⁰ rerun was completed the same day. Note added after the check: the 45 µs in question 3 is the saving per tree; per `extmp` proof it is about 0.43 ms. The correct answers do not change.

## External validation step

Not due: last drafted in [066](066-ood-air-check.md).
