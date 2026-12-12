# Apple Silicon study
Local research only. Main 94d245f preserves 001–003, 3.653 s historical single core median. No new defaults. Active 004. Next build pinned comparison with cargo build --release --manifest-path comparisons/plonky3/Cargo.toml. Remaining 005–014.

004 is measuring on b9326d5. Pinned 0.9.0-rc.2. Both configurations verify including public input rejection checks at 4096. Next inspect target/004.log and run python3 benches/analyze.py 004-paired 004-micro after the sequential driver exits. See docs/reproduction.md. No change in production.
004 complete. Native median 3.658 s, P3 4× 6.007 s, P3 high arity 2.407 s and 0.498 s on eight workers. No security equivalence. Active 005. Next profile trees, then 006–014.
