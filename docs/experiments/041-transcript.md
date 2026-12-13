# 041 · Versioned Fiat–Shamir challenges

## Motivation

Keep experimental draws separate from v1.

## Research question

Can both parties reproduce an unbiased ideal draw?

## Mathematical background

[Rejection sampling and framing](../phase4/transcript.md).

## Implementation approach

Frame protocol, AIR, purpose, ordinal and payload with the old hash primitive.

## Worked example

A three-bit sample in F₅ accepts five words.

## Correctness validation

Pinned 16 bytes and index. Tested version, label, round and kind changes plus legacy replay.

## Benchmark methodology

Deterministic known-answer check. No timing hypothesis.

## Raw results

`54bce90137559f05a302992ebd1b8834`, index 104.

## Interpretation

Frames replay identically.

## Limitations

The distribution argument assumes independent ideal hash outputs.

## Reproduction commands

`cargo test -p stark-core --lib`

## Final decision

Use only for explicit experimental modes.
