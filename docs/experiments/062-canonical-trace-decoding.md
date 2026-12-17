# 062 · Canonical Trace Decoding

**Status:** in progress · **Started:** 2026-12-18 · **Branch:** research/062-deep-ali · **Agent:** Codex

This follows [Projection Recovery](063-projection-recovery.md), renumbered after the original 061 collision. The unnumbered [DEEP-ALI prototype](prototype-deep-ali.md) retains its original branch and content. See the [research protocol](../../RESEARCH_PROTOCOL.md).

## Question

For fixed committed columns, domain and decoding parameters, must all successful projection recoveries return the same trace polynomials even if later challenges and accepting sites vary? A positive result fixes trace witnesses before AIR weights. A negative result would block that order of reasoning.

## Prior art

Searched on 2026-12-18 for “Reed Solomon unique decoding Berlekamp Welch”, “STARK proximity”, “trace verifier commitments challenges”, “canonical”, “decoder_eq_some” and “uniqueDecoding” across IACR ePrint, arXiv, proceedings, ArkLib, Plonky3, simple-rbr-fri and the local theory.

| Source | What it already shows | How our question differs |
|---|---|---|
| [BCIKS](https://www.math.toronto.edu/swastik/GS-FRI.pdf), [local review R6](../phase5/mathematical-review.md) | Correlated agreement and the paper argument identifying decoded columns | Connect actual recovered witnesses to a decoder fixed before later choices in Lean. |
| [ArkLib Berlekamp–Welch](https://github.com/Verified-zkEVM/ArkLib/blob/deda469/ArkLib/Data/CodingTheory/BerlekampWelch/BerlekampWelch.lean#L98) | An algorithmic decoder returns the nearby polynomial under the unique radius | We need a specification for the local near predicate and simultaneous trace recovery across different projections. |
| [Plonky3](https://github.com/Plonky3/Plonky3/blob/main/fri/src/two_adic_pcs.rs) and [simple-rbr-fri survey](../phase5/theorem-overlap.md) | PCS operations and FRI agreement propagation | We compare individual trace polynomials after recovering a mixture. |

**Verdict:** Standard uniqueness and decoding results exist. No equivalent found for the combined local statement preserving projection equality, S and invariance of all recovered columns. This is an integration exercise.

## Stop criteria

- Stop if an existing theorem already supplies the combined statement or a counterexample satisfies all its hypotheses.
- Stop if proving it requires assuming every word decodes, fixing later challenges or sites in advance, losing the projection guarantees, changing Lean or adding logical assumptions.

## Plan

Allow 30 minutes. Define an optional specification decoder depending only on the word and public parameters. Characterize absence separately from unique recovery. Use uniqueDecoding, nearOfAgreementOn and recoverProjectionOn to identify arbitrary recovered columns and compare two recoveries. Preserve the original polynomial identity and joint agreement. Run lake build and bash verify.sh in formal on Lean 4.19.0. Record results and obtain independent criticism. Defer base-field descent and AIR arguments.

## Results

Pending.

## Critic review

Pending.

## Claims added/changed

Pending.

## Explained for Dragan

Pending.

## Check questions

Pending.

## External validation step

Not due: last drafted in [Projection Recovery](063-projection-recovery.md), the immediately preceding experiment.
