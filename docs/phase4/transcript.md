# Fiat–Shamir over four limbs

A transcript replaces a sequence of public random draws with deterministic
hashes of the conversation so far. In F₅ a uniform three-bit word reduced
modulo five would favor 0, 1 and 2. Discarding 5, 6 and 7 gives equal
probability to every accepted word. Four independent accepted words
specify one uniform element of the quartic field under ideal uniform draws.

## Exact schedule

Reuse the legacy update BLAKE3(state || tag byte || LE64(length) || payload),
starting with 32 zero bytes. Tag 0 binds stark-prover/phase4/quartic.
Tags 1 and 2 bind the AIR name and one-byte protocol. Each event binds its
ASCII purpose, LE64 ordinal and payload separately with tags 3, 4 and 5.
Draw events have empty payloads. For each of four limbs repeat tag 7 with
empty data, reading the first LE32 until below p. Rejections advance state.
Queries bind the LE64 domain size under query and its ordinal, then use
tag 8 and mask the low bits for a power of two. Sampling is with replacement.

Legacy Fibonacci binds settings, endpoints and trace before six scalar pairs.
VM v1 adds decoded program, clock and dimensions before projection weights.
Both bind derived roots, intermediate roots and terminal coefficients before
index sampling. The experimental schedule binds dimensions and statement,
trace, AIR weights, composition root, batching weights, then fold challenges
and layer roots, terminal coefficients and queries. The proof type and
version are supplied by the caller. Path compression changes transport only.

Test vector for fib, version 2, statement event 0 with ASCII abc, fold 0:
`54bce90137559f05a302992ebd1b8834`. Query 0 of 256 gives 104.

## Can you explain this yourself?

1. Why reject instead of reducing?
2. Why include the round?
3. Does deterministic replay prove randomness?

### Answers

1. The source range is not divisible by p.
2. Different rounds have distinct input frames even for identical payloads.
3. No. Uniformity in the analysis requires a hash model.

## Replay checklist

For the exact schedule see [start, prove and verify](../../crates/core/src/experimental.rs)
and [the challenge wrapper](../../crates/core/src/challenge.rs). The event labels
below are literal ASCII. Ordinals start at zero.

| Event | Ordinal | Payload or draw |
|---|---|---|
| parameters, statement, trace | 0 each | settings, statement, root |
| air, shift | constraint index | two draws per residual even for unused shifts |
| composition | 0 | root |
| column | packed column index | one draw per column |
| outside, claim, mask | 0 each, only protocol 3 | draw until non-base, absorb value, draw |
| fold | round | draw before folding |
| layer | round | next root unless terminal |
| terminal | 0 | low coefficients first, no padding beyond the degree budget |
| query | sample number | domain size then masked draw |

Fibonacci quotients are ordered as the two transitions, two initial then two
final conditions. VM follows [identities](../../crates/vm/src/polynomial.rs).
The program encoding is [shared with v1](../vm/proving.md). VM projections
use the packed scalar prefix, registers, opcodes, destinations and fetch bits.
