# 042 · Quartic composition

## Motivation

Link both base AIRs to larger challenges.

## Research question

Can batch inversion and periodicity survive?

## Mathematical background

[Degree budgets](../phase4/composition.md).

## Implementation approach

Reuse the two residual systems, including all VM endpoints. Compare direct powers with 1024-point batches.

## Worked example

At n=4096, blowup four repeats the vanishing value every four points.

## Correctness validation

Both coefficient oracles agree with direct and batched values. Eleven core/VM unit tests passed.

## Benchmark methodology

Release, 4096 rows, discard one warmup and take three medians. VM countdown. Separate instrumented process counts base operations. RSS is process peak on macOS.

## Raw results

[CSV](../results/phase4/042.csv). Base/direct/batch ms 1.030/12.341/2.481 Fibonacci and 8.785/34.401/23.871 VM. Quartic batching reduces 65,536 inversions to 16 and uses 256 KiB output versus 64 KiB.

## Interpretation

Batching helps both. Quartic remains slower.

## Limitations

Small sample. Base VM includes weight derivation, other weights prepared outside the timer.

## Reproduction commands

`sh scripts/phase4/composition.sh`

## Final decision

Use batched proving and direct verification.
