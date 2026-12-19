# 065 · AIR cancellation and shifted identity

**Status:** in progress · **Started:** 2026-12-20 · **Branch:** research/065-air-cancellation-shifted-identity · **Agent:** Codex

Follow the [research protocol](../../RESEARCH_PROTOCOL.md). The reviewed base and fetched main both resolve to `bb7e60ac24ded37704975f040403c818b94df6d1` from PR #14.

## Question

Can one fix an AIR exception set of relative size at most 1/|E| from the committed trace alone, before the AIR weights, so that every later qualifying recovery satisfies all scoped constraints? A positive answer connects [joint proximity §4](../phase5/joint-proximity.md) to the canonical decoder. A negative answer would require revisiting that order of choices.

## Prior art

Searched on 2026-12-20 for “STARK AIR constraint polynomial random linear combination”, “DEEP ALI soundness”, “quotienting”, “shiftedAirIdentity”, “canonicalTrace”, and “AIR cancellation” in IACR ePrint, arXiv, ITCS proceedings, the local ArkLib deda469, Plonky3-lean 9ca9e91 and simple-rbr-fri 5d99bc7 snapshots, Plonky3 and this repository.

| Source | Existing result | Local question |
|---|---|---|
| [ethSTARK](https://eprint.iacr.org/2021/582), [DEEP-FRI preprint](https://arxiv.org/abs/1903.12243), [ITCS 2020](https://doi.org/10.4230/LIPIcs.ITCS.2020.5) | Weighted constraint composition and algebraic linking | Explicit finite cancellation count for independent weight pairs with our shifted overlap threshold |
| [ArkLib batching](https://verified-zkevm.github.io/ArkLib/docs/ArkLib/ProofSystem/BatchedFri/Security.html), [quotienting](https://verified-zkevm.github.io/ArkLib/docs/ArkLib/ProofSystem/Stir/Quotienting.html), [simple-rbr-fri](https://github.com/zksecurity/simple-rbr-fri) | Joint agreement, finite-set polynomial division and FRI recovery | Apply our decoder before AIR randomness and derive the scope implication |
| [Plonky3 verifier](https://github.com/Plonky3/Plonky3/blob/main/uni-stark/src/verifier.rs), [overlap review](../phase5/theorem-overlap.md) | Next-row openings and quotient checks, including work on formal verification | Use a dense set of actual sites, with no independent successor sample |
| [Local derivation](../phase5/mathematical-review.md), [decoder](../../formal/Stark/Decoder.lean) | Paper argument and checked canonical trace choice | Check their composition in Lean 4.19.0 |

**Verdict.** The algebra is known. No equivalent of the combined local Lean implication was found in the material searched. This experiment makes no priority claim.

## Stop criteria

- Stop for an equivalent checked implication, a counterexample satisfying the premises or a substantial mathematical obstruction.
- Stop if the count needs the later composition, draw, candidate or accepting set to choose the failing site, if the strict degree bound needs validity, or if checking needs a new logical assumption or a weakened interface.
- Leave concrete refinement open if it needs a separate semantics development. Retain the abstract theorem as the priority.

## Plan

Budget up to 90 minutes of focused proof work. First use shiftedAgreement and polynomialIdentity. Next prove finite scope factorization and nonvanishing, shifted evaluation and unconditional degree arithmetic, then the cleared numerator bound. Express a fixed site's evaluation in affine coordinates and apply affineZeroCount. Use a single failing site if one exists and an empty exception set otherwise. Instantiate with canonical decoding, universal later recovery, projection and descent, retaining imageGap as a separate premise. Validate the built-in scope budgets against Rust source where justified.

Build each changed module incrementally using the pinned toolchain. Check boundary cases, extend the compiled audit and run `bash verify.sh` in formal. Run Rust regression tests for any changed implementation correspondence. Record limitations and seek a fresh critic before finalizing.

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

Not due. Last drafted in [063](063-projection-recovery.md).
