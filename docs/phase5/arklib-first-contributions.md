# ArkLib first contributions for a learner (059, stage 3)

**Goal.** Find five tasks that someone with basic STARK/FRI knowledge could realistically finish. The ranking is by "doable and understandable", not by impact. Everything here was gathered read-only on 2026-12-14 at ArkLib [deda469](https://github.com/Verified-zkEVM/ArkLib/tree/deda46959a269473aa40b40a587028b86041a274). Nothing was filed or commented.

## What the issue tracker offers

- **No beginner issues today.** ArkLib has 22 open issues, and none carries `good first issue`, `help wanted`, `documentation`, `proof wanted` or `question`. The only issue ever labelled `good first issue` is #7, which is closed.
- **The open issues are large or core-team work.** They cover WHIR #1753, STIR #1292, the interaction layer (#1645–#1769), Binius, lattice work, and leanerVM coordination (#900, #901).
- **No `sorry` and no TODO to fill.** In `ProofSystem/Fri`, `BatchedFri`, `Stir`, `CodingTheory/ReedSolomon*` and `CodingTheory/ProximityGap`, every `sorry` sits in a comment. Most are leftovers such as `-- sorry` in `DG25/MainResults.lean`. The only TODO is one `-- todo` in that same file. The [059 axiom check](../experiments/059-arklib-axioms.md) confirms at kernel level that the cited results are clean.
- **No overlap with open PRs.** The 28 open PRs were checked file by file, including the 208 files of #1341. None touches any file below.

Realistic first contributions are therefore documentation, tests, and moving existing code to Mathlib. They are not new proofs.

**Process.** These are the requirements from `CONTRIBUTING.md` and `docs/kb/README.md`:

- Search open PRs and issues first.
- Agree on a blueprint before large work.
- Pass `./scripts/validate.sh`, which needs `uv`. Proof changes also need `--axioms`.
- Keep prose in the style that `scripts/check-writing.py` enforces.
- Use PR titles in conventional-commit style, enforced by `scripts/check-pr-title.py`.
- Name any AI tools in the PR description, without listing them as authors.
- Replace stub text in a KB paper page with an ArkLib-specific summary, and lint it with `scripts/kb/lint.py`.

## Ranked candidates

| # | candidate | link | what exists | what is missing | required math | estimated size | overlap risk | related background here |
|---|---|---|---|---|---|---|---|---|
| 1 | **Fix the stale "external admit" docstring** | [`BCIKS20/EpsCa.lean` L27–40](https://github.com/Verified-zkEVM/ArkLib/blob/deda46959a269473aa40b40a587028b86041a274/ArkLib/Data/CodingTheory/ProximityGap/BCIKS20/EpsCa.lean#L27-L40) | A module docstring comparing the in-tree BCIKS bound with BCHKS25 Thm 1.3, which it calls "an external admit … still admitted" | Updated wording. Thm 1.3 has been proved since PR #756, and [059](../experiments/059-arklib-axioms.md) shows it is axiom-clean. The factor-n comparison stays. | Read the two bounds: n/\|F\| against BCHKS25 Table 1 | ~5 lines; under 1 day plus a validation run | Low. No open PR touches the file. A maintainer may fix it in passing. | [literature-map.md](literature-map.md), [Agreement.lean](../../formal/Stark/Agreement.lean) |
| 2 | **Fill the DEEP-FRI KB page** | [`docs/kb/papers/BenSassonGKS20.md`](https://github.com/Verified-zkEVM/ArkLib/blob/deda46959a269473aa40b40a587028b86041a274/docs/kb/papers/BenSassonGKS20.md) (stub, 40 lines of TODOs) | Three Lean files cite the paper: Lemma 3.2 as `linear_epsCa_le_one_point_five_johnson` (`CapacityBounds/JohnsonCa.lean`), and Lemma 3.3 flagged "as printed it is false" (`Connections/ListDecodingAndCA.lean` L31–35) | An ArkLib-specific summary covering touchpoints, versions (ePrint 2019/336 vs ITCS 2020), the Lemma 3.3 erratum, and an open-gaps section. That section should note that the DEEP quotient and DEEP-ALI are not formalized, and that `Stir/OutOfDomSmpl` and `Stir/Quotienting` are the nearest code. | DEEP-FRI §3 (Lemmas 3.2/3.3) and quotienting. No new proofs. | 60–120 lines of Markdown; 2–4 days, mostly reading | Low–medium. Automation proposes stubs only, but maintainers' agents may fill seeded pages. | [deep-formalization.md](deep-formalization.md), [Deep.lean](../../formal/Stark/Deep.lean), [057](../experiments/057-deep-recovery.md) |
| 3 | **Acceptance test for the unique-decoding BCIKS results** | New file `ArkLibTest/Data/CodingTheory/ProximityGap/BCIKS20/UniqueDecoding.lean`; targets [`rs_mcaError_le_of_le_relUDR`](https://github.com/Verified-zkEVM/ArkLib/blob/deda46959a269473aa40b40a587028b86041a274/ArkLib/Data/CodingTheory/ProximityGap/BCIKS20/EpsCa.lean#L179) and [`RS_correlatedAgreement_affineLines_uniqueDecodingRegime`](https://github.com/Verified-zkEVM/ArkLib/blob/deda46959a269473aa40b40a587028b86041a274/ArkLib/Data/CodingTheory/ProximityGap/BCIKS20/AffineLines/UniqueDecoding.lean#L33) | The theorems, `relativeUniqueDecodingRadius_RS_eq`, and a 91-line template test (`ArkLibTest/Data/CodingTheory/ProximityGap/Basic.lean`). No test in `ArkLibTest` mentions `relUDR` or `epsCa`. | An `example` on a concrete small RS code, for instance over `ZMod 17`. It should show that the hypotheses `0 < δ ≤ relUDR` can hold together and that the bound n/\|F\| is below 1. These are CONTRIBUTING's statement-correctness items 2–3. | Rate, the unique-decoding radius (1−ρ)/2, n/\|F\| | 40–100 lines of Lean; 3–7 days for a learner. The 059 build setup rebuilds the relevant cone in about 10 min. | Low | [Basic.lean](../../formal/Stark/Basic.lean) (`uniqueDecoding`, `rsDistance`), [Agreement.lean](../../formal/Stark/Agreement.lean) |
| 4 | **Fill the BKS18 and Hab25 KB pages** | [`BKS18.md`](https://github.com/Verified-zkEVM/ArkLib/blob/deda46959a269473aa40b40a587028b86041a274/docs/kb/papers/BKS18.md), [`Hab25.md`](https://github.com/Verified-zkEVM/ArkLib/blob/deda46959a269473aa40b40a587028b86041a274/docs/kb/papers/Hab25.md) (stubs) | Both are cited in [`ProximityGap/LineDecoding.lean` L34](https://github.com/Verified-zkEVM/ArkLib/blob/deda46959a269473aa40b40a587028b86041a274/ArkLib/Data/CodingTheory/ProximityGap/LineDecoding.lean#L34) for the root-set and collinearity count (BKS18) and Lemma 1 (Hab25) | Summaries that map those arguments to the `LineDecoding` declarations, plus version notes | Line decoding, root counting, MCA for RS codes | 2 pages × 50–80 lines; 3–5 days (BKS18 is dense) | Low–medium, as for #2 | [Affine.lean](../../formal/Stark/Affine.lean), [mathematical-review.md](mathematical-review.md), `commonBound` in [Agreement.lean](../../formal/Stark/Agreement.lean) |
| 5 | **Upstream `LineAgreement` to Mathlib** | [`ToMathlib/Finset/LineAgreement.lean`](https://github.com/Verified-zkEVM/ArkLib/blob/deda46959a269473aa40b40a587028b86041a274/ArkLib/ToMathlib/Finset/LineAgreement.lean) (48 lines, one theorem) | `Finset.exists_card_le_forall_add_mul_eq_add_mul_iff`: two lines agree at index i only on a small exceptional set of parameters. It is used by `ReedSolomon/MutualCorrelatedAgreement/GraphLine.lean`. | A Mathlib PR with Mathlib naming and placement, then an ArkLib follow-up that deletes the local copy after a Mathlib bump. ArkLib's repo map says `ToMathlib/` holds "local additions not upstreamed to Mathlib". | Elementary field algebra | 50–80 lines; 3–5 days of work, plus weeks of Mathlib review | Low by name-grep of Mathlib fc4f59e. Open Mathlib PRs were not reliably searched. ArkLib has no issue for this, so ask first. | `commonBound` in [Agreement.lean](../../formal/Stark/Agreement.lean); `affineZeroCount` in [Affine.lean](../../formal/Stark/Affine.lean) |

**Why this order:**

- #1 is fully understood already and verified by 059.
- #2 and #4 are reading and writing, with no Lean API work. #2 comes first because DEEP is the area where our own work went furthest.
- #3 is the first real Lean task. It is small, it has a template, and it exercises understanding of the unique-decoding regime.
- #5 adds Mathlib's review culture and timeline, which is valuable but slow.

**Considered and not ranked:**

| candidate | reason |
|---|---|
| STIR #1292, WHIR #1753, DEEP-ALI layer (058 O1) | Large; a blueprint and maintainer agreement come first |
| #1602, Hensel's lemma to Mathlib | Adic completeness is outside STARK/FRI background, and open PR #1723 partly overlaps |
| #900 / #901 | Tied to leanerVM coordination and attribution constraints |
| Removing the leftover `-- sorry` comments in `DG25/MainResults.lean` | Cosmetic; could be bundled with #1 if maintainers want it |
| 058 O3, the n/\|F\| width-independent MCA constant | Medium work for a negligible gain over n/(\|F\|−1) |

**Caveats:**

- ArkLib moves fast, and much of its code is produced with AI tools; module docstrings credit Aristotle and Aleph. Small documentation gaps may be closed by maintainers' own runs before a PR lands.
- The size estimates are guesses for a learner, not measurements.
- Contacting maintainers, opening issues and opening PRs are your decision. None of it was done here.
