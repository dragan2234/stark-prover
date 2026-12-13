# 018 · Can the LDE avoid both permutations?

Study [Plonky3's small batch DFT](https://github.com/Plonky3/Plonky3/blob/fe5e46d755b8a7d9069778361e21b33e5978b377/dft/src/radix_2_small_batch.rs) and pinned 0.9.0-rc.2. It packs across rows sharing twiddles, memoizes paired tables, groups up to three layers, uses chunk-local schedules, Monty31 arithmetic and special handling of zeros. Our independent code keeps column vectors and canonical data. No upstream code was copied.

With R=2³², store wR mod p. For z=x·(wR mod p) and q=−z/p modulo R, (z+qp)/R is congruent to xw and below 2p. The numerator fits u64. Inverse DIF leaves unnormalized coefficients in bit-reversed order. Multiply by the correspondingly reversed sⁱ/n. Zero extension by B in natural coefficient order becomes one value then B−1 zeros per group after reversal. The first log₂ B DIT layers replicate that value. Expand backwards, specializing B=4, then execute remaining DIT layers to natural order. Tables use (2+B)n words. Chunked early stages and partitioned final butterflies support independent concurrent column jobs. No cache-counter attribution.

Single-worker 2²⁰ × 1 cold / median ten reused ms

|operation|local|standard|P3 small|
|---|---|---|---|
|FFT|15.716 / 12.242|25.740 / 22.910|7.681 / 4.864|
|IFFT|15.126 / 12.879|23.112 / 22.761|6.891 / 4.960|
|coset LDE|50.060 / 42.551|144.384 / 143.465|37.428 / 24.860|

Widths 1…64, logs 10…22, cap 2²¹ inputs except single columns. Each other shape has one cold and one reuse, descriptive fixed order. Inputs already in native layouts. Output naturalization included. Local standalone plan also builds unused direction and scale tables. Compared every output element with both P3 implementations and tested ratios 1,2,4,8 through length 2048 against v1. Overall LDE median 60.966 → 31.234 ms with fresh plans. Accept bridge in research runs, reject parity with small batch. Digest checks pass.

Build phase and `sh benches/build-study.sh pserial research`. Run `cargo test -p stark-polynomial --release --features research --lib bridge` and `sh benches/phase2/fft.sh`.

See [methods and units](../phase-2-reproduction.md) and [raw observations](../results/phase2/).

| log | case | pairs | median | min | max | p95 | saved | % | 95% CI (%) | × | W/L | MiB | verify |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 | ref | 30 | 261.998 | 249.788 | 365.105 | 301.443 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 183.41 | 3.067 |
| 20 | bridge | 30 | 233.816 | 221.482 | 308.686 | 287.646 | 30.109 | 11.60 | 10.19…12.74 | 1.121 | 29/1 | 183.51 | 3.047 |
