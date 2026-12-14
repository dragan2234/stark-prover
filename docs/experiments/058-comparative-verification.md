# 058 · Comparative formal verification

**Result.** Our 68 theorems were compared with ArkLib deda469, simple-rbr-fri, Plonky3-lean, rust-lean, openvm-fv, sp1-lean and Mathlib v4.19. Details are in the [overlap table](../phase5/theorem-overlap.md):

- 49 of the 68 overlap with an upstream result. Of these, 30 are exact or weaker special cases of an upstream theorem.
- 19 have no equivalent. 17 of those are trivial glue.
- ArkLib proves, with no `sorry` in source, the BCIKS unique-decoding correlated agreement that we only assume. It also proves RS line MCA ≤ n/|F| and a width-independent affine-space MCA.
- It proves backward recovery on actual accepting positions (`FoldTrace.exists_codeword_agree_on`) and end-to-end FRI soundness and round-by-round soundness against adaptive provers (`Fri.Spec.soundness_proximity`, `rbr_soundness`).

Our `actualCoordinate`, `backward`, `protocolTwo` and the `adaptive*` family are therefore duplicates in weaker, conditional form. None of the eight Phase 5 topics is mathematically new, as [originality](../phase5/research-originality.md) shows. The only formally unclaimed piece found is the one-point DEEP composition (`protocolThree`, `adaptiveDeep`). Its mathematics is standard and it sits close to ArkLib's STIR quotienting and degree correction. [Opportunities](../phase5/upstream-opportunities.md) lists reuse limits and options. Import from our toolchain is impossible: Lean 4.19 cannot parse ArkLib's module system.

**Directions.** Each direction is scored 1–5 on the criteria below; 5 is favourable, so for competition 5 means little and for effort 5 means little.

| direction | orig. | useful | feasible | learning | adoption | Ethereum | competition | effort |
|---|---|---|---|---|---|---|---|---|
| A complete conditional soundness proof here | 1 | 1 | 4 | 2 | 1 | 1 | 1 | 3 |
| B contribute to ArkLib (DEEP-ALI/STARK layer O1 or STIR #1292) | 2 | 4 | 2 | 5 | 3 | 4 | 2 | 1 |
| C contribute to Plonky3-lean | 2 | 3 | 1 | 3 | 3 | 3 | 3 | 1 |
| D verify our Rust implementation | 2 | 1 | 2 | 4 | 1 | 1 | 5 | 1 |
| E adaptive low-memory zkVM | 3 | 3 | 2 | 4 | 1 | 3 | 1 | 1 |
| F pause and join existing ecosystems | 1 | 4 | 5 | 4 | 4 | 4 | 3 | 4 |

**Reasons for the low scores:**

- **A.** ArkLib already has the unconditional theorem, so finishing ours adds nothing outside this repository.
- **D.** It verifies a prover with no users.
- **E.** It competes with SP1, RISC Zero, OpenVM and leanVM. Our checkpointing results (007, 017) are engineering, not a moat.
- **B.** Its value depends on maintainers accepting a blueprint. The current WHIR work by an AI-assisted team moves fast and may overlap.

**Mapping to your three paths:**

| path | directions | verdict |
|---|---|---|
| (1) continue soundness formalization | A, plus D as its only variant specific to this repo | Not worthwhile in its current form |
| (2) adaptive low-memory zkVM | E, plus D | Feasible as learning; weak as research |
| (3) contribute to an existing project | B, C, F | Strongest. Best as B, with F as the low-risk version. |

**Checks.** Each upstream repo was cloned `--depth 1` into ../upstream, and commits matched the pins. Statements and hypotheses were read for every candidate, with fewer than 15 files per repo. Nothing was built and no axioms were printed. Issues and PRs were read with `gh`, read-only. `risc0/risc0-lean4` returns 404. No production code or Lean proofs were changed.

**Unresolved:**

- `#print axioms` for the ArkLib declarations cited.
- A stale-looking "external admit" docstring in `BCIKS20/EpsCa.lean`.
- Four low-confidence overlap rows.
- Non-Lean formalizations, which were not searched.
