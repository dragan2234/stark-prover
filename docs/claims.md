# Claims register

Every public claim in README.md, PR descriptions and the docs has an entry here. README.md may not state a claim that is missing from this register. See [RESEARCH_PROTOCOL.md](../RESEARCH_PROTOCOL.md), rule 4.

The register was seeded on 2026-12-15 from README.md and Experiments 058–059. Each number was checked against its source that day, in one of two ways:
- **recomputed**: recalculated from the linked raw data, excluding warmups as the experiment specifies. The README value matched.
- **doc**: matches the linked experiment record, but the raw data was not recalculated.

| Status | Meaning |
|---|---|
| proven | Kernel-checked in Lean or a complete written proof; scope stated |
| conditional | Proven or derived under the listed premises |
| measured | Observed; the evidence links the raw data |
| speculative | A hypothesis or inference, not yet tested |
| limitation | A stated gap; update the entry when the gap closes |
| unverified | Not traced to a source; fix or remove the public text |

No entry is currently unverified.

## External confirmation

None so far: nobody outside this project has confirmed any claim below. Record each confirmation here with the claim ID, who confirmed it (expert, upstream maintainer or reviewer), the date and a link.

## Phase 5 · Lean formalization and comparative review

Source sections in README: *Phase 5 results* and *Lean verification coverage*. Experiments 048–059.

| ID | Claim | Status | Evidence | Falsified by |
|---|---|---|---|---|
| F1 | 49 of our 68 Lean theorems overlap with upstream results: 38 with ArkLib, 8 with Mathlib and 3 with Plonky3-lean. By match type: 14 exact, 16 stronger, 19 similar with different assumptions. | measured: manual classification, counts recomputed | [theorem-overlap.csv](phase5/theorem-overlap.csv), [058](experiments/058-comparative-verification.md) | A cited upstream result that does not match or imply ours, or an upstream equivalent for one of the other 19 |
| F2 | ArkLib deda469 proves results equivalent to or stronger than ours without our external premise. These cover BCIKS unique-decoding correlated agreement, Reed–Solomon line MCA, backward FRI recovery and FRI soundness against adaptive provers. The seven ArkLib declarations cited in 058 depend only on `propext`, `Classical.choice` and `Quot.sound`. | measured: `#print axioms`, plus `axiomsweep` (157 declarations, none tainted); statements matched by reading | [059](experiments/059-arklib-axioms.md), [058](experiments/058-comparative-verification.md) | Rerunning the check at deda469 shows `sorryAx` or another axiom, or a cited statement does not imply ours |
| F3 | None of the eight Phase 5 topics is mathematically new. | measured: literature and code survey | [research-originality.md](phase5/research-originality.md) | A cited prior source that, on rereading, does not contain the result |
| F4 | Lean 4.19.0 and Mathlib v4.19.0 check 68 theorems. By experiment: 052 has 10, 053 has 6, 054 has 8, 055 has 14, 056 has 17 and 057 has 13. The compiled audit permits only `propext`, `Classical.choice` and `Quot.sound`. | proven (68 `theorem` declarations counted) | [formal/Stark](../formal/Stark/), [Audit.lean](../formal/Audit.lean), [verify.sh](../formal/verify.sh), Lean CI | `lake build` or `bash verify.sh` fails, or the audit reports another axiom |
| F5 | Outside the defined exceptional draws, backward induction recovers a polynomial on the same passing paths for any finite binary schedule, including one that ends in a nonconstant terminal polynomial. With one DEEP mask it also recovers the original mixed word on those sites and proves P(z) = v. | proven in the Lean model only; these theorems take no BCIKS premise | `backward` and `protocolTwo` in [Backward.lean](../formal/Stark/Backward.lean); `maskRecovery` and `protocolThree` in [Recovery.lean](../formal/Stark/Recovery.lean); [Deep.lean](../formal/Stark/Deep.lean) | `bash verify.sh` fails. Scope is the model only (L4) |
| F6 | 10 of the 68 theorems take the BCIKS premise as an explicit hypothesis, in one of four forms: `imageGap`, its coefficient form `BCIKS`, `foldGap` or `maskGap`. The theorems are `noCommonBound`, `actualCoordinate`, `imageToCoefficients`, `recoveryOutside`, `scalarCount`, `foldCount`, `adaptiveFolds`, `adaptiveRecovery`, `maskCount` and `adaptiveDeep`. Lean has not proved BCIKS here. | conditional. Premise: BCIKS20 Theorem 1.7, unique-decoding branch, in the form `imageGap` | Theorem signatures in [formal/Stark](../formal/Stark/), scanned 2026-12-15; [proof dependencies](phase5/proof-dependencies.md) | A unique-decoding parameter set where `imageGap` fails, which would make the premise stronger than BCIKS20 Theorem 1.7 |
| F7 | For uniform fold challenges and incoming words fixed by earlier draws, the exceptional fraction is at most (m − Mᵣ)/Q. One mask adds at most m/Q when the word, point and claim are fixed before the mask. This covers only this part of the interaction. | conditional. Premises: the F6 premise at every level, uniform challenges, and words fixed before each draw | `adaptiveFolds` and `adaptiveRecovery` in [Backward.lean](../formal/Stark/Backward.lean); `maskCount` and `adaptiveDeep` in [Recovery.lean](../formal/Stark/Recovery.lean) | `bash verify.sh` fails, or the protocol draws a challenge that is not uniform or lets a word depend on a later draw |
| F8 | In the unique-decoding regime, BCIKS Theorem 1.7 gives correlated agreement on a common set for the composition word and all trace columns. | conditional. Premise: our parameters and words meet the theorem's hypotheses, as mapped informally in the protocol model | [BCIKS20](https://www.math.toronto.edu/swastik/GS-FRI.pdf), [protocol model](phase5/protocol-model.md), [literature map](phase5/literature-map.md) | A hypothesis of Theorem 1.7 that our words or parameters do not meet |
| F9 | Conditional upper bounds on false acceptance for protocol 2, in one ideal interactive execution with 4,096 rows, blowup 4 and 32 queries. Phase 4 analysis: 0.88672040 (width 2) and 0.99185052 (width 43). Common agreement alone: 0.69625430. Common agreement plus backward paths: 0.00010045. These are calculated bounds, not failure rates or a security level. | conditional (values recomputed). Premises: F8; an ideal interactive execution without Fiat–Shamir; the informal derivation, which only an AI with the same context has reviewed | [joint-proximity.csv](results/phase5/joint-proximity.csv), [calculator](../scripts/phase5/joint_proximity.py), [derivation](phase5/joint-proximity.md), [050](experiments/050-joint-proximity.md) | An error in the derivation, or the exact calculator disagreeing with the CSV |

## Phase 4 · Quartic protocols

Source section in README: *Phase 4 measurements*. Setup: Apple M1 Pro with 16 GB, ten serial blocks after an excluded warmup, first proofs.

| ID | Claim | Status | Evidence | Falsified by |
|---|---|---|---|---|
| P1 | Median prove time, verify time, proof bytes and peak RSS for Fibonacci 2²⁰ and VM 2¹⁸ in modes v1, ext, extmp and deep (the 8-row README table). | measured (recomputed) | [047-fib-18,20.csv](results/phase4/047-fib-18,20.csv), [047-vm-18.csv](results/phase4/047-vm-18.csv), [047](experiments/047-benchmarks.md) | A cell differs when recomputed, or a rerun on the same machine falls outside 047's intervals |
| P2 | Quartic proving took 35.05% longer than v1 for Fibonacci and 35.23% longer for the VM, by median paired change. | measured (recomputed) | As P1 | As P1 |
| P3 | Compared with independent quartic paths, Merkle multiproofs cut serialized bytes by 48.18% for Fibonacci (585,128 → 303,220) and by 49.41% for the VM (504,551 → 255,243). | measured (recomputed) | As P1; [046](experiments/046-multiproofs.md) | Recomputed medians differ, or a rerun on the same statements shows a clearly smaller saving |
| P4 | The single-point DEEP step added 28.49% to quartic proving time for Fibonacci and 7.04% for the VM. | measured (recomputed) | As P1 | As P1 |

## Phase 3 · VM

Source sections in README: introduction, *Phase 3 performance* and *Specialized AIR versus VM*. Setup: single-threaded release build, Apple M1 Pro with 16 GB, five measured pairs after one warmup pair.

| ID | Claim | Status | Evidence | Falsified by |
|---|---|---|---|---|
| V1 | The verifier checked a proof of 163,836 instructions (262,144 padded rows) in a median 2.958 ms, without executing the program. | measured (recomputed) | [038.csv](vm/038.csv), [benchmarks](vm/benchmarks.md), [verification](vm/verification.md) | The recomputed median differs, or the verifier is shown to re-execute the program |
| V2 | Median proving and verification times from 156 to 163,836 executed instructions (the 6-row README table). | measured (recomputed) | [038.csv](vm/038.csv) | A cell differs when recomputed |
| V3 | At 32,767 iterations the VM took 32.73× as long to prove as the specialized AIR, by median paired ratio. The ratio is specific to this loop and implementation. | measured (recomputed) | [038.csv](vm/038.csv) | The recomputed ratio differs |
| V4 | Specialized AIR versus VM, medians: 32,768 vs 262,144 rows; proving 99.478 vs 3,256.020 ms; verification 1.857 vs 2.958 ms; proof size 355,848 vs 562,268 bytes; peak RSS 29.53 vs 636.62 MiB. The VM sustained 50,318 proven instructions/s, and a padded row cost about 12.42 µs vs 3.04 µs. | measured (recomputed) | [038.csv](vm/038.csv) | A value differs when recomputed |
| V5 | Specialized constraints or precompiles for frequent operations would cut the VM's overhead. | speculative: README says the result "motivates testing" this | None yet | A precompile experiment that shows no reduction |

## Phase 1–2 · Specialized Fibonacci

Source sections in README: *Apple Silicon research*, *Performance at one million rows* and *Throughput, verification and memory*. Setup: 1,048,576 rows on an Apple M1 Pro with 16 GB.

| ID | Claim | Status | Evidence | Falsified by |
|---|---|---|---|---|
| S1 | Phase 1 measured 6.282 s for the original serial prover and 327.237 ms for the hybrid, as medians of ten fresh blocks. | measured (recomputed) | [013-paired.csv](results/013-paired.csv), [013](experiments/013-final-comparison.md) | Recomputed medians differ |
| S2 | 29.28× cumulative speedup: fresh-process medians of 6,520.975 ms for the original serial prover and 222.696 ms for the Phase 2 hybrid, over 30 historical blocks. It applies only to the specialized backend. | measured (recomputed) | [024-controls.csv](results/phase2/024-controls.csv), [024](experiments/024-competitive-benchmarking.md) | The recomputed ratio differs |
| S3 | Historical medians: 3,755.966 ms for Experiment 003, 3,310.155 ms for optimized serial and 3,374.388 ms for low-memory serial. Throughput was 316,776 and 310,746 rows/s, with verification at 3.083 and 3.082 ms. Peak RSS was 879.86 and 118.78 MiB, and 142.17 MiB for the fresh hybrid. Fresh hybrid P95 was 862.576 ms. | measured (recomputed) | [024-controls.csv](results/phase2/024-controls.csv) | A value differs when recomputed |
| S4 | Competitive sample of two sessions × 25 blocks. First-proof medians were 560.851 ms for the compact CPU and 216.061 ms for the hybrid; the hybrid's third proof took 153.830 ms. Fresh hybrid P95 was 249.864 ms. Derived throughput was 1,869,616, 4,853,152 and 6,816,467 rows/s. The table's verification (3.083, 3.102 and 3.091 ms) and RSS (213.73 and 144.05 MiB) cells are also covered. | measured (recomputed; verification and RSS cells: doc) | [024-A.csv](results/phase2/024-A.csv), [024-B.csv](results/phase2/024-B.csv) | A value differs when recomputed |
| S5 | In a separate 30-proof process, proofs 3–30 had a median of 169.690 ms. Total rows over summed proving time gave 5.96 million rows/s. This run is excluded from the cumulative speedup. | measured (recomputed) | [024-sustain.csv](results/phase2/024-sustain.csv) | Recomputed values differ |

## Comparisons with Plonky3

Source section in README: *Competitive benchmarking*. Same hardware for both systems, but not at equal security (see L8).

| ID | Claim | Status | Evidence | Falsified by |
|---|---|---|---|---|
| C1 | Fibonacci 2²⁰: in each block, the Metal hybrid was compared with the faster of two pinned Plonky3 DFT backends. It won 50 of 50 fresh comparisons, saving a median 53.84% per pair (95% sign interval 53.35–55.03%). The Plonky3 per-block minimum had a median of 472.216 ms. | measured (recomputed); comparator preregistered | [024-A.csv](results/phase2/024-A.csv), [024-B.csv](results/phase2/024-B.csv), [preregistration](experiments/024-preregistration.md) | The recomputed wins or interval differ |
| C2 | Plonky3 won the CPU-only comparison against our compact CPU in 50 of 50 blocks. | measured (recomputed) | As C1 | As C1 |
| C3 | Wider AIRs at 65,536 rows and 32 columns, over ten blocks: Plonky3 small batch beat our hybrid on both. Times were 53.725 vs 232.720 ms for independent Fibonacci pairs and 55.118 vs 242.697 ms for quadratic pairs. | measured (recomputed) | [024-wide.csv](results/phase2/024-wide.csv) | Recomputed medians differ |
| C4 | Median first-proof size at 2²⁰: 580,008 bytes for ours (v1) vs 242,708 bytes for Plonky3. | measured (recomputed) | [024-A.csv](results/phase2/024-A.csv), [024-B.csv](results/phase2/024-B.csv) | Recomputed medians differ |

## Phase 2 · Backend experiments

Source sections in README: *Supported AIRs*, *Implementation choices*, chart captions and the experiment index.

| ID | Claim | Status | Evidence | Falsified by |
|---|---|---|---|---|
| B1 | At 65,536 rows the result depends on width. At width 2 the CPU beat the hybrid in all ten screen blocks. Width 8 was inconclusive, with intervals spanning zero. At widths 16 and 32 the hybrid won at least 29 of 30 blocks for both recurrences. | measured (doc). The width 2 and 8 results appear only in the summary CSV | [023-pairs-summary.csv](results/phase2/023-pairs-summary.csv), [023](experiments/023-wide-air-scalability.md) | The width-8 intervals exclude zero when recomputed, or the confirmation counts differ |
| B2 | Backend selection showed little separation between CPU and hybrid at 131,072 rows (76.286 vs 75.081 ms). The CPU was faster at 16,384 rows (13.915 vs 51.988 ms). | measured (doc) | [019](experiments/019-backend-autotuning.md) | The raw 019 data gives different medians |
| B3 | Negative results: blocked FFT showed no clear full-proof gain (009). Maximum Merkle fusion (015), sibling caching (017), explicit SIMD (011) and specialized FRI packets (021) earned no general recommendation. | measured (doc) | [009](experiments/009-advanced-fft.md), [011](experiments/011-arm-simd.md), [015](experiments/015-metal-merkle-fusion.md), [017](experiments/017-adaptive-checkpointing.md), [021](experiments/021-fri-commitments.md) | A rerun that shows a consistent paired gain for one of them |

## Stated limitations

| ID | Limitation | Status | Evidence | Falsified by |
|---|---|---|---|---|
| L1 | There is no zero-knowledge: the protocols reveal witness evaluations and use no masking. | limitation | [protocol](protocol.md), [VM verification](vm/verification.md) | Witness masking is merged together with a zero-knowledge argument |
| L2 | There is no complete soundness proof and no concrete security level. The Phase 4 analysis establishes none. The experimental quartic protocols have no certified bit-security level. The Phase 5 bounds are conditional (F9). | limitation | [soundness analysis](phase4/soundness-analysis.md) | A complete soundness proof that gives a concrete bit-security level |
| L3 | There is no formal Fiat–Shamir soundness reduction, and computational commitment binding has not been analyzed. | limitation | README, *Remaining work* | A written reduction that covers both |
| L4 | The complete STARK protocol and its Rust implementation are not formally verified. The Lean model is not connected to the concrete domains or the verifier openings. | limitation | [formalization register](phase5/formalization-progress.md) | A checked refinement from the Rust verifier to the Lean model |
| L5 | The single-point construction covers one DEEP step. A full DEEP-FRI construction is incomplete. | limitation | [single-point DEEP](phase4/deep-fri.md) | A complete DEEP-FRI construction with its analysis |
| L6 | There has been no independent cryptographic audit and no external peer review. The Phase 5 second review was AI-assisted with the same project context, and the project makes no novelty claim. | limitation | [051](experiments/051-independent-review.md) | An external audit or review, recorded under External confirmation |
| L7 | The VM runs a custom field-native ISA with no RISC-V compatibility and only 256 experimental cells in mem mode. One-hot binding adds O(P) width. The historical VM measurements cover one loop on one machine. Metal support is experimental and platform-dependent. | limitation | README, *Current limitations*; [VM verification](vm/verification.md) | The missing support is added and measured |
| L8 | The Plonky3 and Winterfell comparisons do not establish equal security or a universal ranking. Fields, hashes, blowup, queries and grinding differ, and Winterfell uses Goldilocks. | limitation | [024](experiments/024-competitive-benchmarking.md) | A comparison at matched security parameters |

## VM memory (060)

| ID | Claim | Status | Evidence | Falsifier |
|---|---|---|---|---|
| M1 | On the documented Fibonacci fixture the four pre-existing quartic modes reproduce the pre-memory proof bytes. | measured | [060 hashes](experiments/060-vm-memory.md#results) | Any SHA-256 changes on that statement |
| M2 | The cyclic boundary implementation fits degree below n given trace columns of degree below n and vanishing grid residuals. | conditional | [060 degree argument](experiments/060-vm-memory.md#results) | A shifted quotient exceeds n−1 under those conditions |
| M3 | At 4,096 rows on one register loop the ratios of median proving time and bytes for mem over ext were 1.654× and 1.219×. The read/write case ran in mem alone. | measured | [raw runs](results/060-memory.csv) and [method](experiments/060-vm-memory.md#results) | Recomputed medians or lengths disagree |
| M4 | The listed VM grid, proof and encoding fixtures pass, including rejection of the tested alterations. | measured | [grid](../crates/vm/src/memory.rs) and [wire tests](../tests/memory.rs) | A fixture produces the opposite result |
| M5 | For fixed unequal active multisets and independent uniform quartic coins, the product collision probability is at most 3n/p⁴. | conditional | [polynomial and recurrence](experiments/060-vm-memory.md#soundness-of-the-added-argument) | A distinct pair has identical formal products or the recurrence does not imply equality |
| M6 | With multiset equality, valid CPU clocks, bit checks and an active prefix, sorted active records enforce integer order and latest-write reads. | conditional | [constraints](experiments/060-vm-memory.md#constraints) and [wrap bound](experiments/060-vm-memory.md#why-the-ordering-cannot-wrap-around-the-field) | A satisfying active sequence inverts an access or returns a stale value |
| M7 | OpenVM uses timestamped bus interactions and range-checked limbs where this VM explicitly sorts scalar access records. | proven (source comparison only) | [pinned files](experiments/060-vm-memory.md#openvm-comparison) | The cited code uses different read, write or ordering semantics |
| M8 | Memory mode is bounded to 256 cells and independent openings, with no DEEP, hiding, whole-protocol bound or cross-system timing comparison. | limitation | [060 scope](experiments/060-vm-memory.md#results) | The missing construction, analysis or measurement is supplied |
| M9 | The isolated early-challenge control verified under its own ordering and failed under the standard verifier. The listed local validation commands succeeded. | measured | [060 control and commands](experiments/060-vm-memory.md#critic-review) | Reproducing the experiment at the documented revisions gives a contrary result |
| M10 | Dragan reported AI assistance on the comprehension questions. The recorded answers do not establish independent mastery. | limitation | [060 learning record](experiments/060-vm-memory.md#check-questions) | The participant corrects the account of how the answers were obtained |

## Security analysis (061)

| ID | Claim | Status | Evidence | Falsified by |
|---|---|---|---|---|
| T1 | **Finding: the AIR is checked only at query points.**<br>**Cause.** Every mode checks the AIR identity only at FRI query points in the domain. It reads the next row at ωx through its Merkle path alone.<br>**Attack.** By substituting next rows, a cheating prover passes each query of a false statement with probability 1/2 at any blowup. For Fibonacci, reserving one orbit raises this to (n − 3 + (b − 1)·n/2)/(b·n), which tends to (1+ρ)/2.<br>**Measured** per-query acceptance, against a prediction of 1/2: 0.490 (v1), 0.503 (ext) and 0.511 (deep) on Fibonacci, and 0.482 (ext) on the VM. With a reserved orbit at n = 32: 0.610, 0.604 and 0.591, against a prediction of 0.602. False statements were accepted with 8 queries (Fibonacci) and 6 queries (VM).<br>**Affected modes: all six.** v1, ext and deep were measured. extmp and deepmp run the same IOP as ext and deep. v1 VM and mem use the same check but were not run.<br>**Consequence.** No analysis can give Fibonacci more than about q·log₂(2/(1+ρ)) bits, which is 21.7 at q = 32 and b = 4. The legacy q·log₂ b, 64 bits at those parameters, holds for no measured mode. | measured | [061 H2](experiments/061-security-transcript.md#h2-air-checked-only-at-query-points), [tests/query_point_attack.rs](../tests/query_point_attack.rs) | A rerun that does not reproduce the rates or the accepted forgeries |
| T2 | **Lower bounds under the in-domain check.** They cover one ideal interaction, a false statement and unique decoding. They exclude the field-size terms, and κ = (2n − 1)/(b·n).<br>**061 elementary bound:** per-query acceptance is at most (2+κ)/3 in the quartic modes and (5+κ)/6 in v1, about 8.4 and 4.0 bits at q = 32 and b = 4.<br>**050 path bound** (F9), for ext and deep: 1/2 + ρ per query, 13.3 bits at those parameters.<br>T1's attack respects all three bounds. | conditional.<br>**Premises:** BCIKS20 unique-decoding correlated agreement and FRI query soundness (as in F8); 050 §3 for deep; no Fiat–Shamir.<br>**Review:** derived by the agent; the Stage 4 critic has not yet checked it | [061 bounds](experiments/061-security-transcript.md#h2-air-checked-only-at-query-points) | An error in the derivation, or an attack that beats a bound |

## Not in the register

How-to text, commands and design descriptions are documentation, not claims. Examples are the instruction set, the AIR shape (P + 37 columns and P + 75 constraints), parameter choices and the quick-start example. Tests and review cover them.

The experiment index lists the decisions recorded in each experiment file. Its result claims are registered above: 009 and 023 under B1–B3, 024 under C1–C4 and 052 under F4. Experiment files 001–059 are the evidence records. Their own claims enter this register when a public text repeats them.
