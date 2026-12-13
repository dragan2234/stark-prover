# Proving time ledger

**Phase 1 · Experiments 001–014** · [Phase 2 companion](phase-2-performance-summary.md)

The [experiment index](../README.md#experiment-index) includes the 14 Phase 1 studies. The reference revision is `94d245f`. At 1,048,576 rows, [003](experiments/003-in-place-fft.md) measured 6.342 s original and 3.653 s combined, with a 42.78% median paired reduction. All subsequent comparisons use their own contemporaneous controls. See [reproduction](reproduction.md) for interval definitions.

- [004](experiments/004-plonky3-comparison.md) measured 3.658 s local, 2.407 s P3 high arity serial and 0.498 s parallel. Different protocols.
- [005](experiments/005-merkle-optimization.md) selected combined storage and one-shot hashing, 3.684 → 3.366 s.
- [006](experiments/006-fri-optimization.md) kept the geometric fold, 3.358 s control.
- [007](experiments/007-memory-efficient-proving.md) enabled optional 202.79 and 114.74 MiB paths at 3.354 and 3.424 s.
- [008](experiments/008-field-arithmetic.md) accepted AArch64 Barrett reduction, 3.429 → 3.342 s.
- [009](experiments/009-advanced-fft.md) retained 008, 3.281 s for both finalists.
- [010](experiments/010-multicore.md) selected eight compact workers, 0.580 s and 207.48 MiB.
- [011](experiments/011-arm-simd.md) kept LLVM defaults. Explicit packed arithmetic lost in this implementation.
- [012](experiments/012-metal-gpu.md) accepted opt-in hybrid BLAKE3 trees at 327.881 ms, versus 580.302 ms CPU.
- [013](experiments/013-final-comparison.md) measured 6.282 s original, 3.676 s 003, 3.283 s serial, 0.591 s compact eight-worker and 0.327 s hybrid in fresh blocks.
- [014](experiments/014-research-opportunities.md) identified faster small-batch P3 transforms. Hybrid vs that CPU baseline was inconclusive across ten blocks.
