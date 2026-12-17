# 063 · Projection Recovery

**Status:** done (check questions passed 2026-12-18) · **Started:** 2026-12-17 · **Branch:** research/062-deep-ali · **Agent:** Codex

Originally planned as 061 in commit 863c1d0. Renumbered to 063 to keep 061 assigned to [061 · Security transcript](061-security-transcript.md). Follow the [research protocol](../../RESEARCH_PROTOCOL.md).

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

[Projection.lean](../../formal/Stark/Projection.lean) works over a field with decidable equality, finite sets S ⊆ D and natural numbers k and e with |D| − |S| ≤ e.

- `nearOfAgreementOn` takes a polynomial P of degree below k agreeing with word u on S. Every mismatch in D lies in D ∖ S. Finset.card_le_card and Finset.card_sdiff_add_card_eq_card bound the mismatch count by e, giving `near D k e u P`.
- `recoverProjectionOn` takes a finite family of directions v, offset u, coefficients a and polynomial W of degree below k agreeing with `mixture u v a` on S. It also requires `recovers D k e u v a`. Applying that predicate to the first lemma gives P and a family R of degrees below k with W = polynomialMix P R a. Since S lies in the agreement set of W, the predicate yields S ⊆ joint D u v P R. All witnesses therefore agree simultaneously on S.

The module imports [Agreement](../../formal/Stark/Agreement.lean) and inherits [Basic](../../formal/Stark/Basic.lean) via Affine. The deterministic proof needs no new uniqueness argument. For the initial projection take u = C and v = the trace columns. A caller must still supply agreement from protocolTwo or protocolThree and verify the budget. For protocolTwo, identify `t.U 0` with the mixture on S. For protocolThree, identify `f` with the mixture there and exclude the mask event as required by that theorem. Neither supplies the good projection draw.

**Good draw.** To obtain recovers via recoveryOutside over a finite field, one needs 1 ≤ k ≤ |D|, 2e < |D| − k + 1, the external imageGap premise for this tuple and a draw outside the resulting exceptional set. These conditions belong to that particular way of supplying recovers. Neither lemma proves a probability bound, fixes a canonical trace before AIR weights, descends coefficients to the base field or establishes AIR soundness.

**Verification.** In formal, Lean 4.19.0 passed `lake build` and `bash verify.sh`. Both new declarations depend only on propext, Classical.choice and Quot.sound. The first build used an unavailable lemma name, corrected with the cardinality identity above. No changes to the toolchain or assumptions.

## Critic review

**Reviewer:** separate Codex agent with fresh context · **Date:** 2026-12-18 · **Brief:** test correctness and prior overlap by inspecting the proofs and compiled trace.

| # | Finding | Response | Status |
|---|---|---|---|
| 1 | [maskRecovery](../../formal/Stark/Recovery.lean) and [recoverStep](../../formal/Stark/Folding.lean) already use the same scalar counting and restriction argument. The equality comes directly from recovers. | The mathematics is known. Neither scalar application exposes an arbitrary finite family with the polynomial equality retained. This result packages that implication for reuse. | Rebutted as an exact duplicate |
| 2 | FRI agreement alone leaves the input word and good draw unspecified. | Results now specify the word identification on S for both callers and the separate draw and mask conditions. | Fixed |

## Claims added/changed

| ID | Claim | Status | Evidence | Falsified by |
|---|---|---|---|---|
| F10 | Agreement implies proximity and a good draw preserves S | Conditional on the results section hypotheses | [Proof](../../formal/Stark/Projection.lean) | Counterexample satisfying the premises |
| F4 | Compiled audit covers both lemmas | Proven | [Audit](../../formal/Audit.lean) | Audit failure |

[Register](../claims.md) entries F1 and F6 retain the historical survey scope.

## Explained for Dragan

Suppose FRI recovers a polynomial matching the mixture at 12 specific points out of 16. At most four points can disagree. That is the first lemma with an error budget of four.

A good choice of mixing coefficients gives a stronger guarantee. Every point where the mixture matches its polynomial is also a point where the composition and every trace column match their respective polynomials. The second lemma applies that guarantee to the original 12 points. Keeping those points matters because the verifier checked constraints there. A different dozen would be useless for those checks.

The proof assumes this guarantee for the chosen coefficients. It leaves the probability of choosing them and the validity of the trace to other arguments.

## Check questions

1. If the mixture matches on 12 of 16 specified domain points, how many mismatches are possible at most?
   - A. Zero
   - B. Four
   - C. Twelve
   - D. Sixteen
2. Which points must all recovered polynomials match?
   - A. Any set of the same size
   - B. A separate set for each column
   - C. Every point of the original S
   - D. The whole domain
3. What supplies the good-draw guarantee in recoverProjectionOn?
   - A. An explicit recovers hypothesis
   - B. The degree bound alone
   - C. The size of S alone
   - D. A new probability theorem in Projection.lean

<details><summary>Answers</summary>

1. B. Only the four points outside the set can disagree.
2. C. The inclusion uses the original S.
3. A. The caller supplies recovers for the chosen coefficients.

</details>

**Understanding check:** Dragan answered B, C, A correctly and approved the final commit on 2026-12-18.

## External validation step

Draft only. Ask a formal methods reviewer whether the mixture equality and inclusion of the supplied set are sufficient for both FRI callers without choosing a new set. Nothing sent.
