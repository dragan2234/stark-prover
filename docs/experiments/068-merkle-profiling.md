# 068 · Merkle commitment profiling and streaming multiproofs

**Status:** in progress · **Started:** 2026-12-22 · **Branch:** research/068-merkle-profiling (local, from research/067-vm-control-seed, not pushed) · **Agent:** Claude Code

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
2. **Phase 3, candidates** behind cargo features of `stark-commitments`, off by default, forwarded by `stark-core` and the root package: `merkle-oneshot` (C) and `merkle-stream` (B); D is both. The default build is the baseline and does not change.
3. **Phase 4, benchmark.** Separate release binaries for baseline, C, B and D, serial build as in 047. Fresh process per run, one excluded warmup per size, alternating order that rotates the variants, at least 15 pairs at 2²⁰ Fibonacci and fewer at smaller sizes, modes `ext` and `extmp`, Fibonacci 2¹⁶, 2¹⁸, 2²⁰ and VM 2¹⁴ to 2¹⁶ steps. Medians, P95, interquartile range and a bootstrap interval of the paired median. Raw CSV is kept.
4. **Phase 5, validation.** `cargo test --workspace` (release and debug), `cargo fmt --all --check`, clippy, the byte-equality test over the modes, with every feature combination.
5. **Phase 6, documents.** Results here, CSV in `docs/results/068-*`, scripts in `scripts/068_*`, a chart, the Serbian note [docs/learning/068-merkle-profiling-sr.md](../learning/068-merkle-profiling-sr.md), the claims register if a claim is made, the research progress log.
6. **Critic** in a fresh context, then Explained and Check questions, then stop for Dragan.

Nothing is pushed, published or merged. Memory pressure: one run at a time, 2²⁰ Fibonacci needs about 1 GiB.
