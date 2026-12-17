# 061 · Projection Recovery

**Status:** in progress · **Started:** 2026-12-17 · **Branch:** research/062-deep-ali · **Agent:** Codex

Use the full title to distinguish this requested identifier from [061 · Security transcript](061-security-transcript.md). Follow the [research protocol](../../RESEARCH_PROTOCOL.md).

## Question

Can the existing Lean interface turn agreement of a low-degree mixture on a supplied accepting set S into joint recovery on that very S, given the error budget and the existing good-draw predicate? Success permits reuse after either FRI recovery theorem. Failure would require revisiting the interface.

## Prior art

Searched 2026-12-17 for “Reed Solomon correlated agreement FRI proximity gaps BCIKS” (IACR ePrint, arXiv and proceedings), “FRI batch opening verification”, “IsMCA”, “FRI_agreement_propagation”, “nearOfAgreementOn” and “recoverProjectionOn”.

| Source | What it already shows | How our question differs |
|---|---|---|
| [BCIKS, Theorem 1.7](https://www.math.toronto.edu/swastik/GS-FRI.pdf) | Joint agreement from frequent close mixtures | We assume recovery for the chosen draw. |
| [ArkLib deda469](https://github.com/Verified-zkEVM/ArkLib/blob/deda469/ArkLib/Data/CodingTheory/ProximityGenerator/Basic.lean#L128) | Outside the MCA event, all inputs extend on the specified large set | We need the local polynomial equality as well as inclusion, using an existing candidate W and Stark.recovers. |
| [Plonky3](https://github.com/Plonky3/Plonky3/blob/main/fri/src/prover.rs) and [simple-rbr-fri survey](../phase5/theorem-overlap.md) | FRI openings and backward agreement propagation respectively | This step consumes agreement after folding. |

**Verdict:** The same-set mathematics is known. No equivalent bridge found for this local interface. This is a learning exercise in composing existing results.

## Stop criteria

- Stop if the local library already supplies the requested implication or if it requires changing a definition, adding a premise beyond the specified budget, degree, inclusion, agreement and good draw, or replacing S.
- Stop if verification requires a toolchain change, a proof placeholder or an additional logical assumption.

## Plan

Allow 30 minutes. Add the two lemmas in Stark.Projection, import them from Stark and extend the compiled audit. Run Lean 4.19.0 with lake build and bash verify.sh in formal. Record the dependencies and residual assumptions, then request an independent review. Exclude subsequent decoding and AIR phases.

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

Draft only. Ask a formal methods reviewer whether the mixture equality and inclusion of the supplied set are sufficient for both FRI callers without choosing a new set. Nothing sent.
