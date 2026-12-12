# Apple Silicon study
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
