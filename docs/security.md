# Security analysis and limitations

No mode has a complete soundness proof, a certified security level or zero-knowledge. This page collects what has been estimated, what has been attacked and what is missing. The [claims register](claims.md#stated-limitations) lists each limitation with the event that would remove it.

## Security estimate

[Experiment 061](experiments/061-security-transcript.md) audits each mode's Fiat–Shamir transcript and estimates its soundness. Every estimate is conditional, and none is a certified security level.

- **Transcripts.** Every mode binds its statement, parameters and commitments before the challenges that depend on them. Independent replays and 115 fault runs found no gap.
- **The AIR is checked only at query points.** Six modes check the AIR identity only inside the evaluation domain. A measured attack passes each query of a false statement with probability about 1/2. It ran at blowup 4, and its construction predicts the same rate at any blowup. A refinement raises the rate toward (1 + ρ)/2 for Fibonacci. At the defaults of blowup 4 and 32 queries, no analysis can give Fibonacci more than 21.7 bits. The legacy figure of 64 bits holds for no measured mode. The experimental `ood` mode checks the AIR at a random point outside the domain. The attack was accepted in none of the runs against it, with proofs 5% to 13% smaller and proving about 1.0× to 1.5× the time of `deep`. It has no soundness analysis and no bit-security estimate (claim T7).
- **Conditional estimates.** At the defaults the derived headline is 8.4 bits in the quartic modes and 4.0 bits in v1. In the quartic modes it reaches 100 bits with about 180 to 200 queries at blowups 16 to 64, where proofs are about 8 times larger. No estimate reaches 128 bits with quartic BabyBear challenges. Within today's limits v1 stays below 17 bits from 4,096 rows up.
- **Calculator.** `stark4 security` prints every term with its source, and prints no estimate when a premise fails. For the standard DEEP-ALI protocol, which it models and the `ood` mode only resembles, it reproduces soundcalc's results on all 480 rows tested. Every difference of more than 1 bit from `p3-security` and `winter-air` has an identified cause.

```sh
cargo run --release --bin stark4 -- security ext fib 4096
```

[Learning notes on soundness](learning/061-soundness.md) · [Claims T1–T7](claims.md#security-analysis-061)

## Conditional interactive bounds

**Conditional upper bounds on false acceptance** for protocol 2 in a single ideal interactive execution with 4,096 rows, blowup 4 and 32 independent starting indices follow. These are calculated bounds. They do not measure failure rates or establish a security level for executable proofs.

| Analysis | Fibonacci, width 2 | VM example, width 43 |
|---|---:|---:|
| Phase 4 | 0.88672040 | 0.99185052 |
| Common agreement alone | 0.69625430 | 0.69625430 |
| Common agreement and backward paths | 0.00010045 | 0.00010045 |

[Full numerical grid](results/phase5/joint-proximity.csv) · [Exact rational calculator](../scripts/phase5/joint_proximity.py) · [Parameter limits and reproduction](experiments/050-joint-proximity.md)

## Current limitations

This custom field-native ISA has no RISC-V compatibility. Only experimental `mem` proofs support the bounded 256-cell memory. One-hot binding adds O(P) width. The historical VM comparison covers one loop on one machine. Metal is experimental and platform-dependent. See [verification assumptions](vm/verification.md).

The [Phase 4 soundness analysis](phase4/soundness-analysis.md) establishes **no concrete security level**. Phase 5 tightens the conditional analysis within the unique-decoding regime. Experiment 061 found that six modes check the AIR only at query points, which caps their soundness, and its estimates are conditional ([security estimate](#security-estimate)). There is no formal Fiat–Shamir soundness reduction, zero-knowledge masking or independent cryptographic audit. The single-point construction covers only one DEEP step. A full DEEP-FRI construction remains incomplete.

The [069 degree results](formal-verification.md) describe honest provers only. Honest DEEP quotients in `ood` have degree at most n − 2, while FRI tests for degree below n. Whether a cheating prover can use that gap is open (claim L9).
