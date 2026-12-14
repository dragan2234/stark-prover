# Reuse and contribution opportunities (058, stage 3)

This page records only read-only inspection, done 2026-12-14. Nothing was filed, pushed or commented. Upstream commits are the same as in [theorem-overlap.md](theorem-overlap.md).

## 1. Does ArkLib prove BCIKS correlated agreement in the unique-decoding regime?

**Yes, with no `sorry` in source.** The relevant declarations at deda469:

| statement | file | declaration |
|---|---|---|
| RS CA for affine **lines**, δ ≤ relative UDR, ε = `errorBound` (= n/\|F\| in UDR by `errorBound_eq_n_div_q_of_le_relUDR`) | `ArkLib/Data/CodingTheory/ProximityGap/BCIKS20/AffineLines/UniqueDecoding.lean` | `ProximityGap.RS_correlatedAgreement_affineLines_uniqueDecodingRegime` |
| RS CA for affine **spaces**, BCIKS20 Thm 1.6, δ < 1 − √ρ (covers UDR) | `…/BCIKS20/AffineSpaces.lean` | `ProximityGap.correlatedAgreement_affine_spaces` |
| Same, sampling uniform **coefficients** with dependent directions allowed. This is the exact shape of our `BCIKS` premise. | `…/BCIKS20/AffineCoefficients.lean` | `ProximityGap.correlatedAgreement_affine_coefficients` |
| RS affine-line **MCA** ≤ n/\|F\| in UDR. This is our `actualCoordinate` for one direction, with no premise. | `…/BCIKS20/EpsCa.lean` | `ProximityGap.rs_mcaError_le_of_le_relUDR` |
| Line MCA ⇒ affine-space MCA, width-independent, factor (1 − 1/\|F\|)⁻¹ | `ArkLib/Data/CodingTheory/ProximityGenerator/AffineGenerator.lean` | `isMCAGenerator_affineSpaceGenerator_of_affineLineGenerator` |

Evidence and its limits:

- `rg '\bsorry\b' ArkLib/` finds 9 hits, all inside comments or docstrings.
- `rg '^\s*axiom'` finds none.
- ArkLib has an `axiomsweep --check` zero-debt CI gate (`scripts/AxiomSweep.lean`). Closed issue #552 records an earlier period with 10 allowlisted "paper-import" axioms. The allowlist file it names, `scripts/residual_axioms.txt`, no longer exists.
- **Not verified by us:** `#print axioms`. We did not build anything.
- One docstring in `BCIKS20/EpsCa.lean` still calls `rs_epsCa_le_in_unique_decoding_range` (BCHKS25 Thm 1.3) "an external admit", although that theorem now has a proof body. This is **unresolved**: either the docstring is stale or the proof depends on something we did not trace. None of the five declarations above uses it, judging from the files read.

> **Update (059, 2026-12-14).** The two open points above are now settled.
>
> - `#print axioms` was run on a local from-source build. It agrees with ArkLib's `axiomsweep --check`: all five declarations in the table, plus `exists_codeword_agree_on`, `Fri.Spec.soundness_proximity` and `Fri.Spec.rbr_soundness`, depend only on the three standard axioms.
> - The "external admit" docstring **is stale**. BCHKS25 Thm 1.3 was a `sorry` until PR #756 (2026-08-18), and the theorem is now axiom-clean.
>
> See [059](../experiments/059-arklib-axioms.md).

**Consequence for us.** Every premise our Lean development carries (`BCIKS`, `imageGap`, `foldGap`, `maskGap`) is proved in ArkLib for RS codes in the unique-decoding regime. A bridge would only need to translate representations:

- `Finset F` domain ↔ `ι ↪ F`
- integer `e` ↔ real δ
- counting ↔ `Pr`

## 2. Compatibility of importing

| item | ours | ArkLib | note |
|---|---|---|---|
| Lean | v4.19.0 | v4.36.0 | ArkLib uses the module system (`module`, `public import`, `@[expose]`). Lean 4.19 cannot parse those files, so importing from our toolchain is impossible. |
| Mathlib | v4.19.0 (c44e0c8) | v4.36.0 (fc4f59e) | 17 minor releases of API churn |
| extra deps | none | CompPoly, VCVio, PolyFun, cslib, QuantumFoundations | Heavy. A full ArkLib build is a multi-hour job. |
| our size | 1,168 lines, 68 theorems | — | Porting **our** files up to 4.36 is moderate work (Finset/Polynomial renames). The reverse is not possible. |

Reusing ArkLib therefore means one of two things: move this development onto ArkLib's toolchain, or upstream pieces into ArkLib. Pinning ArkLib under 4.19 is not an option.

**What we could replace.** These rows of [theorem-overlap.csv](theorem-overlap.csv) are classified as exact or stronger: 30 of the 68 theorems. That includes all of `Backward.lean` except the definitional glue, and the folding algebra. Of the rest, the 19 "similar" rows are mostly special cases or a different packaging, and 17 are trivial. **Net: a port onto ArkLib would leave roughly `Deep.lean`, `Recovery.lean` and the width-m n/\|F\| constant as the only non-duplicated content.**

**Licenses:**

| repo | license |
|---|---|
| ArkLib | Apache-2.0 |
| simple-rbr-fri | Apache-2.0 |
| Plonky3-lean, openvm-fv, sp1-lean | MIT or Apache-2.0 |
| rust-lean | **no license** (GitHub API: none), so its code cannot be reused |
| this repository | **no LICENSE file**. One would have to be chosen before upstreaming anything. |

## 3. Contribution process observed

ArkLib `CONTRIBUTING.md` requires the following:

- Search open issues and PRs for the same target before starting.
- Open an issue or discussion and agree on a blueprint before large formalizations.
- Compare each headline declaration with its source.
- Report axiom output.
- Credit AI tools in docstrings, but never list them as authors. Authors remain responsible for AI-produced content.
- An overlap rule for inactive PRs.

There are 22 open `good first issue` items; none of them is in FRI or proximity.

> **Correction (059, 2026-12-14).** The previous sentence is wrong. ArkLib has **22 open issues in total**, and **none** is labelled `good first issue`, `help wanted`, `documentation` or `proof wanted`. The 058 command counted all open issues; the label filter returned nothing. See [arklib-first-contributions.md](arklib-first-contributions.md). Activity is very high: on 2026-12-14 there were 6 open WHIR PRs (#1824–#1833).

Other repos:

- **Plonky3-lean.** One open issue (#11, the hax/charon/aeneas toolchain) and active PRs on BabyBear/KoalaBear arithmetic.
- **simple-rbr-fri.** No issues or PRs. Its content has already been adapted into ArkLib, which credits it.
- **rust-lean.** No issues or PRs.

## 4. Opportunities

| # | repo | issue / source | existing implementation | missing piece | proposed contribution | difficulty | required math | duplication risk |
|---|---|---|---|---|---|---|---|---|
| O1 | ArkLib | No issue found. Searches for STARK, AIR, ethSTARK and DEEP return nothing relevant. ROADMAP lists FRI, BatchedFri, STIR components, WHIR, Plonk, Spartan, Binius, but no STARK/AIR protocol. | `Fri.Spec.soundness`, `BatchedFri.Spec.batchedFRI_soundness`, `Stir/OutOfDomSmpl`, `Stir/Quotienting`, `Stir/Combine` | A DEEP-ALI / ethSTARK-style reduction: AIR constraints → composition quotient → out-of-domain sample → DEEP quotients → batched FRI, with soundness composed with the existing FRI theorems | Propose a blueprint issue first, as the rules require. Our `Deep.lean` one-point algebra is a small seed; most of the work is in ArkLib's interaction layer. | High: months, plus learning the oracle-reduction framework | ethSTARK §5 (2021/582), BGKS19 DEEP-ALI, UDR or list-decoding OOD bound (ACFY24stir Lemma 4.5-style) | **Medium.** leanVM `formal/` proves its own WHIR-based end-to-end knowledge soundness on ArkLib (#1753). Someone may already be planning a STARK layer. Ask first. |
| O2 | ArkLib | #1292, open, unassigned, 5 comments, updated 2026-11-28; ROADMAP: "STIR protocol and its RBR soundness theorem are not yet formalized" | `StirIOP.stir_rbr_soundness` stated as an existence result; no Construction 5.2; `VectorIOP` has no query count | Define Construction 5.2 and prove Lemma 5.4 for it, or add a verifier query-count notion | Take one sub-part after discussing on #1292 | High | STIR (2024/390) §5, Lemmas 4.4/4.5/4.13 | **Medium-high.** The thread is active with maintainers, and the WHIR work (#1753) shares infrastructure. |
| O3 | ArkLib | No issue | `isMCAGenerator_affineSpaceGenerator_of_affineLineGenerator` (n/(\|F\|−1)); `correlatedAgreement_affine_coefficients` | A width-independent affine-space MCA bound of n/\|F\| in UDR from coefficient CA, which is our `actualCoordinate` argument | Small PR: port `Agreement.lean`'s common/no-common split onto ArkLib's `IsMCA` | Low-medium: weeks, mostly API translation | Ours (050 / [mathematical-review](mathematical-review.md)) | Low, but the **value is also low**: the gain is a factor \|F\|/(\|F\|−1). Maintainers may not want it. |
| O4 | ArkLib | `BCIKS20/EpsCa.lean` docstring | `rs_epsCa_le_in_unique_decoding_range` has a proof body | Possibly stale "external admit" wording | After building and running `axiomsweep` locally, a one-line doc fix, or an issue if an admit remains | Low | none | Low. **Unresolved** whether this is a bug at all. |
| O5 | Plonky3-lean | `Claims/Fri.lean` (fold algebra only); `Claims/Security.lean` (security formulas) | Folding row correctness and parameter-formula claims | No link from Plonky3's FRI verifier code to a soundness theorem such as ArkLib `Fri.Spec.soundness` | A refinement claim for one verifier step | Very high: hax/aeneas extraction (#11 blocks the scalar path) | Little new math; mostly engineering | Low, but this is not our expertise and the toolchain is blocked |
| O6 | openvm-fv / sp1-lean | 62 / 27 `sorry` occurrences (not inspected individually) | RV32IM chip-level soundness | Remaining chip/precompile proofs | Close individual `sorry`s | Medium each | None beyond bit-vector reasoning | Unknown. Not inspected. This is unrelated to FRI work and only has learning value. |

**Dead ends:**

- simple-rbr-fri: absorbed into ArkLib.
- rust-lean: no license and no issues.
- risc0-lean4: 404.
