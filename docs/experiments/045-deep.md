# 045 · One DEEP preconditioner

## Motivation

Explore off-domain claims without changing the binary schedule.

## Research question

Can a claimed evaluation be linked algebraically?

## Mathematical background

[Design, source and two-mask argument](../phase4/deep-fri.md).

## Implementation approach

Interpolate n evenly spaced coset samples by limb, evaluate at z, absorb v and mask the quotient. Both signs checked.

## Worked example

(X²−4)/(X−2) = X+2.

## Correctness validation

Direct quadratic check, both CLI processes and both AIRs passed. Wrong modes rejected.

## Benchmark methodology

Three alternating pairs of two proofs each at 4096 rows. First-proof medians in ms.

## Raw results

[Fib](../results/phase4/045-fib.csv) ext/deep 17.694/22.293 prove, 1.558/1.570 verify. [VM](../results/phase4/045-vm.csv) 62.152/66.816 prove, 1.979/1.980 verify. Claim adds 16 bytes. VM process RSS medians 15.34/13.19 MiB.

## Interpretation

Adds interpolation and pointwise extension division.

## Limitations

Small samples. Memory peaks vary. No proven proximity benefit or full recursive DEEP-FRI implementation.

## Reproduction commands

`cargo build --release --example phase4` then `python3 scripts/phase4/run.py fib 12 ext,deep 3 2`

## Final decision

Keep separate as deep, a one-point reduction.
