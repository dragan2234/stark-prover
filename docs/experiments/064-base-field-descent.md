# 064 · Base-Field Descent

**Status:** in progress · **Started:** 2026-12-18 · **Branch:** research/062-deep-ali · **Agent:** Codex

Follow the [research protocol](../../RESEARCH_PROTOCOL.md).

## Question

Does a successful canonical decoding of a base-valued trace on embedded base points guarantee a base-field polynomial of the same degree budget? A proof permits later arguments to interpret decoded trace columns over the base field. A counterexample would require changing that interface.

## Prior art

Searched 2026-12-18 for “Reed Solomon subfield coefficients Lagrange interpolation”, “subfield subcodes evaluation codes”, “map_interpolate”, “descend”, “base field” and “eval_interpolate_at_node” across IACR ePrint, arXiv, proceedings, ArkLib, Plonky3, simple-rbr-fri, Mathlib and the local formalization.

| Source | What it already shows | How our question differs |
|---|---|---|
| [Evaluation codes and subfields](https://arxiv.org/abs/1108.5475), [R6](../phase5/mathematical-review.md) | Evaluation-code background and the local paper derivation | Our domain and values both come from the base field. We need a checked decoder implication. |
| [ArkLib LagrangeLine](https://github.com/Verified-zkEVM/ArkLib/blob/deda469/ArkLib/ToMathlib/LinearAlgebra/LagrangeLine.lean) | Setting y to zero in eq_map_interpolate_add_C_mul_of_eval_eq gives the interpolation identity for supplied values. | We need to derive enough sites from decodeWord and recover the entire canonical family on Lean 4.19.0. |
| [Mathlib Lagrange](https://github.com/leanprover-community/mathlib4/blob/v4.19.0/Mathlib/LinearAlgebra/Lagrange.lean), [simple-rbr-fri survey](../phase5/theorem-overlap.md), [Plonky3 PCS](https://github.com/Plonky3/Plonky3/blob/main/fri/src/two_adic_pcs.rs) | Interpolation, folding and polynomial commitment infrastructure | The local decoder and its near predicate are the inputs here. |

**Verdict:** The standalone interpolation fact is known and the overlap was reported. No equivalent found for the combined canonical trace result. This is a local integration exercise.

## Stop criteria

- Stop if the complete decoder implication is already available, or a counterexample meets its hypotheses.
- Stop if the result requires additional field restrictions, weaker degree guarantees, assuming the desired coefficient property, changing the pinned toolchain or adding logical assumptions.

## Plan

Allow 45 minutes. Use interpolation over the base field, map coefficients and invoke polynomialIdentity at distinct embedded points. Derive enough agreement sites from canonical decoding and lift the result to a family of columns. Use Lean 4.19.0, run lake build and bash verify.sh in formal, record assumptions and request independent criticism. Defer all AIR work.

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

Not due: last drafted in [063](063-projection-recovery.md).
