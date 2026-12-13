# 046 · Canonical Merkle frontiers

## Motivation

Avoid repeating authentication paths.

## Research question

How many hashes survive deduplication?

## Mathematical background

[Frontier argument and wire order](../phase4/multiproofs.md).

## Implementation approach

Derive sorted indices per tree. Authenticate bottom-up, then restore all draws.

## Worked example

Two adjacent leaves in eight need two shared siblings.

## Correctness validation

Identical transcript prefix and roots, checkpoints 1/2/8/64, malformed paths, both AIRs and separate CLI processes passed. Compact CPU suite and Metal trace test passed.

## Benchmark methodology

Fresh single-process pilots. Before implementation measure the uncompressed baseline, then compare transports.

## Raw results

[Before](../results/phase4/046-before.csv) 580008 B legacy, 585128 B ext at 2²⁰. [After](../results/phase4/046-fib.csv) 17664 → 8892 auth hashes, 303220 B, 4566 → 4459 ms prove, 3.52 → 6.49 ms verify, 950 → 969 MiB peak. [VM](../results/phase4/046-vm.csv) 336487 → 149307 B at 16384 rows.

## Interpretation

48.18% fewer Fibonacci bytes. Verification can cost more.

## Limitations

Single trials cannot establish latency improvements. Wide trees stay on CPU. Before CSV zeros mean uninstrumented v1 hashes.

## Reproduction commands

`cargo test --release --test phase4` and `python3 scripts/phase4/run.py fib 20 ext,extmp 1 1` after building the release example.

## Final decision

Keep selectable codecs. No v1 wire change.
