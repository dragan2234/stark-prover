# 047 · Phase 4 comparison

## Motivation

Quantify the cost of changing the challenge field and the benefit of sharing Merkle authentication nodes across queries for both AIRs.

## Research question

How much do quartic checks, a single out-of-domain claim and shared paths change time, bytes and memory? Which stages dominate on the available CPU and GPU?

## Mathematical background

For each measured pair compute 100 × (candidate / reference − 1) for proving time. Take the median of those percentages. Proof savings use 100 × (1 − shared bytes / independent bytes). Shared paths preserve the same committed polynomials and query distribution.

## Implementation approach

The release driver runs v1, quartic, quartic with shared frontiers and single-point DEEP with independent paths. Separate drivers measure compact CPU, eligible Metal trees and pinned comparison implementations. See the [protocol diagram](../phase-4-research-findings.md).

## Worked example

At 2²⁰ Fibonacci rows, sharing reduces 17,664 transmitted authentication hashes to 8,892. The 8,772 omitted 32-byte digests account for 280,704 bytes. Total savings are 585,128 − 303,220 = 281,908 bytes including framing changes.

## Correctness validation

Both AIRs verified in separate CLI processes in all four experimental modes. Six v1 proof files matched their references byte for byte. Workspace checks passed with 88 default and 94 all-feature tests in each build profile.

## Benchmark methodology

Apple M1 Pro with 16 GB, release builds. After a pilot, each of four Fibonacci and six VM sizes had an excluded warmup and ten alternating serial measurement blocks. Keep first proofs separate from second proofs, captured through 2¹⁶ rows. The secondary backend screen uses three measured blocks after warmup. Retain outliers. See [timing boundaries](../phase4/reproduction.md).

## Raw results

[CSV captures and charts](../results/phase4/) · [All workloads, stages, throughput and memory](../phase-4-performance-summary.md)

First-proof serial medians at the largest sizes follow.

| AIR | Protocol | Prove ms | Verify ms | Bytes | Peak MiB |
|---|---|---:|---:|---:|---:|
| Fibonacci 2²⁰ | v1 | 3283.981 | 3.372 | 580008 | 880.64 |
| Fibonacci 2²⁰ | quartic | 4439.385 | 3.415 | 585128 | 967.15 |
| Fibonacci 2²⁰ | shared | 4437.335 | 2.597 | 303220 | 967.59 |
| Fibonacci 2²⁰ | DEEP | 5696.055 | 3.463 | 585144 | 967.14 |
| VM 2¹⁸ | v1 | 3274.100 | 3.476 | 562268 | 636.70 |
| VM 2¹⁸ | quartic | 4419.605 | 3.400 | 504551 | 579.92 |
| VM 2¹⁸ | shared | 4405.447 | 2.713 | 255243 | 581.20 |
| VM 2¹⁸ | DEEP | 4716.746 | 3.473 | 504567 | 581.05 |

## Interpretation

Quartic proving cost rose 35.05% and 35.23% over v1. Shared proofs saved 48.18% and 49.41% of quartic bytes with paired time changes of +0.10% and −0.46%. DEEP added 28.49% and 7.04% to quartic time. Fibonacci quartic commitments occupied 3.419 s including trees inside FRI. Stage timers overlap.

## Limitations

First proofs can benefit from OS caches. RSS excludes the Metal helper. Only the two-column Fibonacci trace tree qualifies for Metal in the quartic pipeline. External timers exclude trace construction and encoding. Workloads and security assumptions differ. The [conditional analysis](../phase4/soundness-analysis.md) establishes no concrete Fiat–Shamir security level.

## Reproduction commands

```sh
sh scripts/phase4/serial.sh target/phase4
sh scripts/phase4/backends.sh target/phase4/047-backends.csv
python3 scripts/phase4/report.py
```

The last command rebuilds tables and figures from the checked-in captures. Follow the [reproduction guide](../phase4/reproduction.md) for prerequisites and fresh data.

## Final decision

Keep v1 as the compatibility baseline. Prefer shared frontiers when transporting experimental quartic proofs. Leave DEEP optional and prioritize reviewing the proximity argument and profiling four-limb commitments.
