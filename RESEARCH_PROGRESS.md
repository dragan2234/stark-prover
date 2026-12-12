# Apple Silicon performance study

## Current status

Experiments 004–014 are complete locally on research/apple-silicon-stark-performance. The published main branch remains at 94d245f. No remote write or external contact. The [report](docs/research-findings.md) and [reproduction guide](docs/reproduction.md) are the review entry points.

The reference 013 blocks measured 6.282 s original, 3.676 s for 003, 3.283 s optimized serial, 591.009 ms compact CPU and 327.237 ms hybrid. Accepted default changes are 005 indexed one-shot BLAKE3 with contiguous levels and 008 AArch64 Barrett reduction. Optional features are compact, low-memory, parallel and metal. Rejected or inconclusive paths include 006 alternative folds, 007 FRI replay, 008 Montgomery storage, 009 alternative FFT layouts, 011 explicit SIMD and 012 GPU transforms. Plonky3's small-batch transform changes the competitive picture. A reliable hybrid win over that backend remains unresolved.

No experiment is pending. The offline Metal compiler component was absent. Runtime compilation worked. GPU helper RSS is separate from Rust RSS, and there is no aggregate synchronized device peak. Winterfell uses a different field. Do not infer security equivalence. No formal soundness analysis or masking.

## Next action

Review the results locally. To resume validation, run the following from the root.

```sh
git status -sb
git log --oneline main..HEAD
python3 benches/audit.py
sh benches/validate.sh
sh benches/check-bytes.sh
```

Default and all-feature debug and release suites passed, respectively 58 and 59 tests per profile. Full-size byte comparisons passed against 94d245f. The 007 supplemental capacity check recorded 126 observations. All 676 local proof digests in the process measurements matched their historical controls. For an independent repetition use the source matrix in docs/reproduction.md. The proposed next experiment is fusion of low tree levels on the GPU, with independent tail-latency blocks. It has not been started.

## Chronological lab notes
The following records describe intermediate states. Commands and next actions in this section were superseded as work proceeded.

Local research only. Main 94d245f preserves 001–003, 3.653 s historical single core median. No new defaults. Active 004. Next build pinned comparison with cargo build --release --manifest-path comparisons/plonky3/Cargo.toml. Remaining 005–014.

004 is measuring on b9326d5. Pinned 0.9.0-rc.2. Both configurations verify including public input rejection checks at 4096. Next inspect target/004.log and run python3 benches/analyze.py 004-paired 004-micro after the sequential driver exits. See docs/reproduction.md. No change in production.
004 complete. Native median 3.658 s, P3 4× 6.007 s, P3 high arity 2.407 s and 0.498 s on eight workers. No security equivalence. Active 005. Next profile trees, then 006–014.

005 pilot finished. One-shot and flat plus one-shot selected for ten blocks on 3f632e1. See docs/experiments/005-merkle-optimization.md. Next analyze 005-paired and validate, retain only supported defaults. Baseline unchanged pending results.
005 accepted F. Full A–F harness at 3f632e1. Next profile FRI on simplified F with sh benches/build-study.sh research research and 006 scan. Remaining 007–014.
006 profile and pilot complete at 3b65df5. Timed blocks running, next python3 benches/finish.py 006 paired. Tree construction dominates. Current default 005 combined.
006 complete. Rejected lanes and inplace. Next 007 checkpointed digests. Remaining 008–014.
007 pilot selected m8 for time and m256 for memory. Ten reverse-order blocks on 8c48fc2. Next python3 benches/finish.py 007 paired and python3 benches/charts.py.
007 accepted optional compact and low-memory. Rejected replay. Active 008, next build scalar alternatives with sh benches/build-study.sh. Remaining 009–014.
008 release suites and product oracle passed after the temporary canonical test used bytes. Next python3 benches/finish.py 008 paired at 32b97d0. No decision until measured.
008 accepted Barrett on AArch64. Montgomery inconclusive. Current 3.342 s. Active 009 standalone transforms first, then pilot. Remaining 010–014.

009 micro finished. Only blocked improved median large LDE. Next python3 benches/finish.py 009 paired after serial driver. Retain 008 unless justified. Next 010 controlled Rayon.
009 declined all variants, paired difference unresolved. Active 010. Next build Rayon pool and measure 1–8 workers. Remaining 011–014.
010 pilot and scaling complete at 014a8a8. Next python3 benches/finish.py 010 paired. Sub-second screen, confirm and validate selected configuration. Remaining 011–014.
010 accepted optional parallel and compact features. 579.741 ms median at eight workers, 207.48 MiB. Next 011 safe SIMD screen. Remaining 012–014.
011 screen active at a3785de. Next inspect target/p11 and use python3 benches/primitives.py 011-micro. 010 compact is current parallel candidate. 012–014 remain.
011 complete. No packed default, harness at 3daa3dc. Active 012. Next inspect Metal toolchain and WHIR article. 013 and 014 remain.
012 verified all Metal outputs, selected GPU trees and CPU fold/FFT. Optional compact eight-worker median 327.881 ms. Next 013 repeat 004 plus Winterfell feasibility. Then 014 and synthesis.
013 running at 6f94a5d with 10 systems including Winterfell f64 analogue. Next inspect target/final.log, run python3 benches/finish.py 013 paired and python3 benches/final_tables.py. Then 014 literature review, charts, report, final validation.
013 complete at 6f94a5d. Original 6281.893 ms, hybrid 327.237 ms, CPU P3 eight 512.484 ms. Active 014. Next research existing work, record hypotheses and validation.
014 completed. Additional comparison at 7c3a82a. Faster small-batch P3 limits claims. Next audit raw observations, validate all retained features and finalize synthesis.

## Local experiment commits before the final report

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
