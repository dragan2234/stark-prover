# Theorem overlap with existing formalizations (058, stage 1)

Data: [theorem-overlap.csv](theorem-overlap.csv), one row for each of the 68 audited theorems in `formal/Stark/*.lean`.

**Upstream snapshot (2026-12-14).** All clones are `--depth 1`:

| repo | commit | Lean | license |
|---|---|---|---|
| Verified-zkEVM/ArkLib | deda469 | v4.36.0 | Apache-2.0 |
| Plonky3/Plonky3-lean | 9ca9e91 | v4.35.0 | MIT / Apache-2.0 |
| zksecurity/simple-rbr-fri | 5d99bc7 | v4.24.0 | Apache-2.0 |
| Verified-zkEVM/rust-lean | 49a83d2 | per subproject | not checked |
| openvm-org/openvm-fv | 7523c23 | v4.26.0 | MIT / Apache-2.0 |
| succinctlabs/sp1-lean | 512e944 | v4.28.0 | MIT / Apache-2.0 |
| mathlib4 (our pin) | v4.19.0 = c44e0c8 | v4.19.0 | Apache-2.0 |

`risc0/risc0-lean4` returns HTTP 404 from the GitHub API, so it is private, renamed or deleted. The only public repo with that name is `plurigrid/risc0-lean4`, last pushed 2023-02-14 and not marked as a fork. It was not examined.

## Method and limits

- Candidates were found by grep over declaration names, docstrings and module headers. For each match, the statement and its hypotheses were read, not just the name.
- Fewer than 15 files were opened per upstream repo. In ArkLib this covered the BCIKS20 tree, Errors, the ProximityGenerator layer, FRI FoldingSoundness/QuerySoundness/Soundness/Spec, and STIR Quotienting/Combine.
- No upstream code was built or run. "Sorry-free" means that `rg '\bsorry\b'` and `rg '^\s*axiom'` find nothing in the named directories. Axioms reported by `#print axioms` were **not** checked. ArkLib has an `AxiomSweep` CI script, and one of its docstrings mentions an "external admit" (`rs_epsCa_le_in_unique_decoding_range`, BCHKS25 Thm 1.3), whose mechanism was not traced. None of the ArkLib results cited below depend on that declaration as far as the files read show, but this is **unverified**.
- Four rows have confidence "low", where the upstream lemma was located by module but not read.

> **Update (059, 2026-12-14).** The axiom caveat above is resolved. A local from-source build of ArkLib deda469 was checked with `#print axioms` and with ArkLib's `axiomsweep --check`. The seven ArkLib declarations cited here, and `rs_epsCa_le_in_unique_decoding_range`, depend only on `propext`, `Classical.choice` and `Quot.sound`. The "external admit" docstring is stale. No classification in this file changes. See [059](../experiments/059-arklib-axioms.md).

## Counts

| classification | count | of which trivial or definitional |
|---|---|---|
| Exact existing equivalent | 14 | – |
| Existing stronger theorem | 16 | – |
| Similar result with different assumptions | 19 | – |
| No equivalent found | 19 | 17 |
| Existing weaker theorem | 0 | – |
| Unresolved | 0 | – |
| **total** | **68** | |

By file:

| file | n | exact | stronger | similar | none |
|---|---|---|---|---|---|
| Basic | 10 | 5 | 2 | 0 | 3 |
| Affine | 6 | 1 | 1 | 2 | 2 |
| Agreement | 8 | 2 | 0 | 4 | 2 |
| Folding | 14 | 3 | 6 | 4 | 1 |
| Schedule | 8 | 3 | 0 | 2 | 3 |
| Backward | 9 | 0 | 6 | 1 | 2 |
| Deep | 8 | 0 | 0 | 5 | 3 |
| Recovery | 5 | 0 | 1 | 1 | 3 |

**Overlap: 49 of 68.** These are the exact, stronger and similar rows. **30 of 68** are covered by an exact or stronger upstream theorem.

**No equivalent: 19.** Of these, 17 are definitional glue or one-line arithmetic, such as `siteZero`, `scalarGood`, `maskSize`, `foldingSum` and `shiftedAgreement`. Only two are substantive: `protocolThree` and `adaptiveDeep`. They compose standard DEEP-FRI mathematics (BGKS19, ethSTARK), but no formal statement of it was found upstream.

## Main results against upstream

| our result | closest upstream | verdict |
|---|---|---|
| `actualCoordinate`, `recoveryOutside` (premise `BCIKS`/`imageGap`) | ArkLib `rs_mcaError_le_of_le_relUDR` (line MCA ≤ n/\|F\| in UDR, **no premise**); `isMCAGenerator_affineSpaceGenerator_of_affineLineGenerator` (width-independent, n/(\|F\|−1)); `correlatedAgreement_affine_coefficients` (proves our premise for RS) | Subsumed in the line case, which is every protocol use here. For width m, ours has a constant sharper by \|F\|/(\|F\|−1) but only under a premise that ArkLib proves. |
| `imageToCoefficients`, `uniformFiber`/`uniformImage` | ArkLib `uniform_affine_combination` → `correlatedAgreement_affine_coefficients`; Mathlib `card_fiber_eq_of_mem_range` | Same bridge |
| `backward`, `protocolTwo` | ArkLib `FoldTrace.exists_codeword_agree_on` (arity 2^k, any θ, actual accepting positions kept); simple-rbr-fri `FRI_agreement_propagation` | Subsumed |
| `adaptiveCount`, `adaptiveFolds`, `adaptiveRecovery` | ArkLib `Fri/Spec/RoundSoundness`, `BadEvents`, `AdaptiveSoundness.terminalEvent_prob_le`, `Fri/Spec/Soundness.soundness_proximity` / `rbr_soundness` | Subsumed: ArkLib uses the real adaptive prover execution, with no premise and the query term included |
| Folding algebra (`foldEval`, `foldDegree`, …) | ArkLib SplitFold/FoldingSoundness; Plonky3-lean `Claims/Fri.lean`; rust-lean `hax-FRI` | Subsumed, at general arity |
| `recoverOriginal`, `maskRecovery` | ArkLib STIR `Quotienting` (set-valued quotient, `unquotient`), `Combine.degCor`, `combine_theorem` | Same algebra and the same degree-correction trick. Upstream is the CA form up to Johnson; ours is the MCA-style "actual agreement set" form in UDR only. |
| `protocolThree`, `adaptiveDeep` | none found | Formally unclaimed upstream; mathematically standard |

**Plain reading.** Our FRI and proximity layer is, almost line for line, a weaker special case of results already in ArkLib. Those results have no BCIKS premise, use binary or general arity, and cover adaptive provers. The only parts with no formal counterpart are the one-point DEEP composition and its joint mask-and-fold count. Their mathematics is standard.
