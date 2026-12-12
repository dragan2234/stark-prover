# 011 — Safe packed arithmetic on ARM64

## Question

Does explicitly packing four canonical residues help beyond ordinary release compilation? At a3785de run `sh benches/simd.sh`. The script disables LLVM loop and SLP vectorizers for scalar, leaves native defaults for auto, uses wide 1.7.1 for explicit four-lane kernels and adds the 010 pool for vector. Disabling two passes does not guarantee scalar execution of library calls, BLAKE3 assembly or all compiler idioms. See [method](../reproduction.md), [primitive observations](../results/011-micro.csv) and [pilot](../results/011-pilot.csv).

## Arithmetic and correctness

Let R=2³². Compute low and high words of x=ab. With q=low(x)p⁻¹ mod R, x−qp has zero low word. Compute high(x)+p−high(qp), reduce once, then apply the same operation using R² mod p to restore canonical form. Each step stays below 2p. A wrapping subtract followed by unsigned minimum reduces sums below 2p. Half an odd residue after adding p is its modular half. Thus no internal representation change is needed.

The FFT groups four adjacent butterflies. FRI packs the three coordinates of a row with a dummy zero lane, leaving 25% of the lanes unused. The simdfft control retains ordinary FRI. The eight-worker vector case includes both. Independent arithmetic operates on a vector and its reverse. Comparisons use canonical P3 outputs, release tests and the archived digest. No project unsafe code or unstable intrinsics are required.
