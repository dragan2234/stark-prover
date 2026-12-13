# 044 · Conditional error analysis

## Motivation

Separate cardinality and soundness.

## Research question

Which research targets are supported?

## Mathematical background

[Proofs, hypotheses and primary sources](../phase4/soundness-analysis.md).

## Implementation approach

Union-bound exact membership errors, then condition on the fraction of failing indices.

## Worked example

At m=16384, missing one bad index in 32 draws has probability 0.99805.

## Correctness validation

Recomputed log₂ Q and the 12/Q term independently.

## Benchmark methodology

Analytic grid, no timing or Monte Carlo.

## Raw results

[256 parameter rows](../results/phase4/044.csv) cover four degrees, blowups, query counts and targets.

## Interpretation

The rate-only proxy gives 64 bits for defaults.

## Limitations

No proximity composition theorem or concrete Fiat–Shamir reduction.

## Reproduction commands

`python3 scripts/phase4/parameters.py`

## Final decision

No 80, 96, 100 or 128-bit claim.
