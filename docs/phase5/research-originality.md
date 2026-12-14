# Research originality (058, stage 2)

**Question.** Is any of the eight Phase 5 topics new? The table rates each on three separate axes:

- **Mathematical originality**: the result is not in the primary literature.
- **Original formalization**: no machine-checked statement of it exists upstream.
- **Engineering integration**: it is tied to this repository's Rust prover in a way no one else has done.

## Search coverage

What was searched (2026-12-14):

- **Formal sources.** ArkLib deda469, simple-rbr-fri 5d99bc7, Plonky3-lean 9ca9e91, rust-lean 49a83d2, openvm-fv 7523c23, sp1-lean 512e944 and Mathlib v4.19.0, using grep plus targeted reads of fewer than 15 files each. See [theorem-overlap.md](theorem-overlap.md).
- **Paper knowledge.** ArkLib's paper knowledge base, `docs/kb/papers/` (96 entries), was searched for: BCIKS20, GMW25, ACFY24 (WHIR), ACFY24stir, BCGM25, Hab25, BCHKS25, BKS18, EthStark21.
- **Primary papers.** For the papers named below, statements were checked against the citations made in ArkLib/Plonky3-lean docstrings, against our own [literature-map.md](literature-map.md) (written in 048 from the primary PDFs), and from memory.
- **Not re-read in this experiment.** BGKS19 DEEP-FRI (eprint 2019/336), Haböck's FRI summary (2022/1216), Block–Garreta–Katz–Thaler–Tiwari–Zając (2023/1071), STIR (2024/390) and WHIR (2024/1586). Their theorem numbers below are **unverified**.

What was not searched:

- Coq, Isabelle, EasyCrypt or other non-Lean formalizations. Known candidates that were not examined include FRI work in EasyCrypt and the Nethermind/zkSecurity Coq efforts, if any exist.
- Private repositories, such as risc0-lean4 (404).
- Papers after BCGM25/Hab25 outside ArkLib's knowledge base.
- Any forum or discussion threads.

Consequence: a "not found" below means "not found in this coverage". No novelty claim follows from it.

## Assessment

| topic | our artefact | mathematical originality | original formalization | engineering integration |
|---|---|---|---|---|
| Actual-coordinate recovery (agreement set of the combination lies inside the joint agreement set) | `recovers`, `actualCoordinate`, `recoveryOutside` | **No.** This is mutual correlated agreement (MCA): WHIR (ACFY24) defines it and gives the UDR case; BCGM25 (eprint 2025/2051) proves it for all polynomial generators and every linear code; Hab25 (2025/2110) is a note on it for RS; GMW25 (2025/1993, Mar-2026 rev.) uses it with actual accepting positions. | **No.** ArkLib `IsMCA`, `mcaError`, `rs_mcaError_le_of_le_relUDR` (no premise), `isMCAGenerator_affineSpaceGenerator_of_affineLineGenerator`. Ours is conditional. | Partial. Our parameters were matched to our Rust FRI in 049/050. The match itself is local work, but it is a numeric check, not a verified link. |
| Conditional affine cancellation (rank-deficient directions via equal fibers) | `Affine.lean`, `imageToCoefficients` | **No.** Folklore linear algebra; BCIKS Thm 1.6 needs no independence. | **No.** ArkLib `uniform_affine_combination` ("dependent directions allowed"); Mathlib `card_fiber_eq_of_mem_range`. | None |
| Backward FRI induction | `backward`, `protocolTwo`, `recoverStep` | **No.** BBHR18 / BKS18 / BGKS19 style. GMW25 is exactly this induction, on actual accepting sets. | **No.** ArkLib `FoldTrace.exists_codeword_agree_on` (arity 2^k, any θ); simple-rbr-fri `FRI_agreement_propagation`. | None |
| Truncated folding schedules (terminal polynomial of degree < K_r) | `Schedule`, `TranscriptFRI` | **No.** Standard in ethSTARK (2021/582), Plonky3 and every production FRI. | **No.** ArkLib FRI has final degree `d` and per-round arity `s j`. Our only extra generality is arbitrary negation-closed zero-free domains instead of smooth cosets. That is small and probably not useful. | Mirrors our Rust schedule, but this is not verified against the Rust code |
| Adaptive exceptional-event counting | `adaptiveCount`, `adaptiveFolds`, `adaptiveRecovery` | **No.** This is round-by-round soundness (Canetti et al. 2019; Block et al. 2023/1071). | **No.** ArkLib `Fri/Spec/RoundSoundness`, `BadEvents`, `AdaptiveSoundness`, `Soundness.rbr_soundness`. These are stronger: actual `Prover.run`, private state, oracle state. Our product-tape counting is a weaker model. | None |
| Single-point DEEP quotient recovery | `Deep.lean`, `maskRecovery`, `protocolThree`, `adaptiveDeep` | **No.** DEEP-FRI (BGKS19) and the ethSTARK DEEP-ALI analysis. Our mask (x+γ)·Q is STIR degree correction (ACFY24stir §4.5) with one extra degree. | **Possibly, and narrowly.** No formal DEEP-FRI/DEEP-ALI composition was found. ArkLib has set-valued quotienting (`Stir/Quotienting`) and degree correction (`Stir/Combine.combine_theorem`, CA form). Ours is a ~150-line MCA-style one-point instance, and it would be easy to re-derive from ArkLib pieces. | None yet. The Rust prover's DEEP step is not linked. |
| Shifted AIR agreement | `shiftedAgreement`, `permutationIntersection` | **No.** It is counting \|S ∩ σ⁻¹S\| ≥ 2\|S\| − n. ethSTARK's DEEP-ALI handles row shifts. | Trivially no. It is a 5-line corollary of `Finset.card_union_add_card_inter`. | Matched to our Rust AIR row shift in 049, numerically |
| Width-independent joint proximity | `actualCoordinate` (any ι), 050 derivation | **No.** BCIKS20 Thm 1.6 (affine spaces, ε independent of the number of directions); BCGM25; ethSTARK and Haböck use it for batching. | **No.** ArkLib proves it width-independently at n/(\|F\|−1) with no premise. Ours gives n/\|F\| under a premise that ArkLib's `correlatedAgreement_affine_coefficients` proves. The \|F\|/(\|F\|−1) improvement is negligible. | Phase 4/5A tables. This is an engineering artefact, not a result. |

## Conclusion

- **Mathematical originality: none** of the eight topics.
- **Original formalization: at most one narrow item**, the single-point DEEP composition (`protocolThree`, `adaptiveDeep`). It is standard mathematics, close to existing ArkLib STIR pieces, and its novelty is uncertain under the stated coverage.
- **Engineering integration: no formal link exists yet** between the Lean model and our Rust prover. Phase 5 only did numeric and structural matching. This is the one axis where work specific to this repository could be distinct, but it has not been done.

Earlier Phase 5 records made no originality claim; see the 050, 054 and [mathematical-review](mathematical-review.md) notes. This document confirms that position and goes further. Most of the formal work duplicates results that ArkLib already proves in stronger, unconditional form.
