# Phase 5A · Mathematical soundness

PR #5 merged at 7d02130. Local branch research/phase-5a-proximity-soundness starts there. No protocol or benchmark changes.

- [048](docs/experiments/048-proximity-literature.md) Reviewed primary versions. BCIKS Theorem 1.7 includes the offset. The two Gao–Kan–Li versions differ. Use the unique-decoding regime and verify path preservation separately. No Fiat–Shamir transfer.

- [049](docs/experiments/049-theorem-transfer.md) Matched commitments, folding and terminal queries to Rust. Verified equal fibers and the shifted-row identity on the grid. Selected BCIKS unique branch. The hash transform and AIR semantics remain assumptions.

- [050](docs/experiments/050-joint-proximity.md) Derived width-independent actual-coordinate recovery and backward path propagation in the ideal model. For b=4, q=32, n=4096 both widths give about 0.00010045243. All 84 overlapping Phase 4 upper bounds agree to relative tolerance 2×10⁻¹⁴. Verified exact regeneration of 6,720 rows, exhaustive tiny-field and index checks, and local links. No protocol changes or security-level claim. [Full derivation](docs/phase5/joint-proximity.md) · [Learning guide](docs/phase5/learning-guide.md).

## Phase 5B · Local review and formalization

- [051](docs/experiments/051-independent-review.md) Reconstructed R1–R8 from fa66ac7. Conditional result retained. Clarified the version 3 mask exception and odd characteristic. AI-assisted, no external review.

- [052](docs/experiments/052-lean-formalization.md) Lean 4.19.0 and Mathlib v4.19.0. All nine pilot items checked in ten theorems, including the rational fraction. Lake build and separate Lean source check passed. Standard axioms only. Eight main interactive work packages remain outside the pilot. [Guide](docs/phase5/lean-learning-guide.md) · [Reproduction](formal/README.md).

- [053](docs/experiments/053-affine-cancellation.md) Six affine counting results checked, 16 total. Equal fibers handle rank deficiency. Extended the source and compiled audits.

- [054](docs/experiments/054-actual-coordinate.md) Eight new declarations checked, 24 total. Recovery is conditional on the explicit affine gap. No external premise in the common-witness branch.

- [055](docs/experiments/055-fri-folding.md) Fourteen binary FRI declarations checked including a deterministic one-step recovery. Total 38. All audits passed. Adaptive induction remains open.

## Phase 5D · Local deterministic recovery and adaptive counts

- [056](docs/experiments/056-backward-fri-induction.md) Backward reconstruction on every projected set plus a prefix-dependent fold count under explicit image gaps. 17 new checked proofs, 55 total. No whole-protocol bound.

- [057](docs/experiments/057-deep-recovery.md) One-point quotient recovery and the joint count over mask and fold tapes verified. 13 new checked proofs, 68 total. The external gap and outer AIR/interactive composition remain open.

## Phase 5E · Comparative review

- [058](docs/experiments/058-comparative-verification.md) Compared all 68 theorems with ArkLib, simple-rbr-fri, Plonky3-lean and Mathlib. 49 overlap, 30 with an equal or stronger upstream theorem. ArkLib proves our BCIKS premise and unconditional FRI soundness. No mathematical originality. Only the one-point DEEP composition is formally unclaimed. Recommends contributing upstream over extending formal/Stark.

- [059](docs/experiments/059-arklib-axioms.md) Built the needed ArkLib deda469 modules from source. `#print axioms` and `axiomsweep --check` agree that all seven cited results depend only on the standard axioms. The "external admit" docstring is stale. formal/Stark is labelled a learning formalization. [First contributions](docs/phase5/arklib-first-contributions.md) are ranked, and the 058 issue count is corrected.
