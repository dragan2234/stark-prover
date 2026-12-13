# 043 · Extension-valued FRI

## Motivation

Test both AIRs with larger challenges.

## Research question

Can the same base coset support extension folds?

## Mathematical background

[Folding and wire protocol](../phase4/fri.md).

## Implementation approach

Commit to trace and composition separately, randomly combine, then fold one extension word.

## Worked example

In F₁₇ the example at ±2 folds to zero.

## Correctness validation

Coefficient fold and degree rejection passed. Separate process tests, all five VM programs, three blowups and malformed proof tests passed.

## Benchmark methodology

Two sequential proofs per fresh CPU process at 4096 rows. Report second proof including encoding.

## Raw results

[Fibonacci](../results/phase4/043-fib.csv) 18.224 ms and 249000 B. [VM](../results/phase4/043-vm.csv) 67.299 ms and 264743 B. Stage timings include layer hashing in both FRI and commitments.

## Interpretation

Batching permits one FRI stream.

## Limitations

Pilot only. No combined soundness theorem.

## Reproduction commands

`cargo test --release --test phase4` and `cargo run --release --example phase4 -- fib 4096 ext 2`

## Final decision

Keep ext opt-in and retain v1.
