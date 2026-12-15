# 061 · Security level estimate and Fiat–Shamir transcript audit

**Status:** done (check questions passed with AI assistance 2026-12-15) · **Started:** 2026-12-15 · **Branch:** research/061-security-transcript · **Agent:** Claude Code

## Progress log

Work stopped after Stage 3a for lack of context and resumed the same day from the handoff commit 3f31ee2. Recovery found no later commits, no uncommitted work and no other worktree. The other agent's last work, Experiment 060, is merged into main (e265cf7, PR #11).

| Stage | Commit | What |
|---|---|---|
| 1 | 47fa159 | Prior art, plan, stop criteria. Dragan approved and added two requests: cite the November 2025 papers, and treat H2 first. |
| 2 | 5dafbc9 | Transcript audit: no gap in any mode ([evidence](../../tests/transcript_replay.rs)). |
| 3a | 0304f6d | H2 confirmed by a measured attack ([evidence](../../tests/query_point_attack.rs)); claims T1 and T2. |
| Handoff | 3f31ee2 | State, formulas and design for Stage 3b, and five open questions. The handoff text is in that commit. |
| 3b | ff62c2a | The calculator `stark_core::security` and `stark4 security`. |
| 3c | 5db9ff9 | Comparison with soundcalc, `p3-security` and `winter-air`. |
| 3d | ce8e8ad | Parameter sweep, costs, chart, and the H1, H3 and H4 verdicts. |
| Notes | 77fc450 | [Learning notes](../learning/061-soundness.md) on the 13 topics Dragan asked for. |
| 4 | b6200cc | Critic review and its fixes, claims, README, progress log, validation and check questions. |
| Done | 837c9f4 | Dragan passed the understanding check on 2026-12-15, with AI assistance. |

**Dragan's decisions on the five open questions (2026-12-15).**
1. **DEEP-ALI** is a separate follow-up experiment. 061 changes no proof format, protocol, transcript, prover or verifier.
2. **Headline.** The conservative elementary bound is the headline, subject to review and applicability. The 050 path bound is shown separately, with its premises and review status. No conditional estimate is presented as an established end-to-end guarantee.
3. **Untested modes** stay marked unverified. No attack is extended and no new one is written.
4. **The remaining gap** between the attack and the path bound is an open question for a future mathematical experiment.
5. **Reference libraries.** Pinned external libraries may be used in isolated environments, with exact revisions, versions, provenance and commands recorded. Their checkouts stay outside the repository.

Follow [RESEARCH_PROTOCOL.md](../../RESEARCH_PROTOCOL.md). Commit the first four sections before collecting any results.

## Question

At the default parameters (blowup 4, 32 queries, terminal size 16, no grinding), how many bits of soundness does each proof mode have? The modes are v1 (Fibonacci and VM), ext, extmp, deep, deepmp and mem. We want the answer under the proven unique-decoding and Johnson regimes, and separately under named conjectures. We also ask whether each mode's Fiat–Shamir transcript binds everything the soundness argument needs, before the challenges that depend on it:
- the statement
- the parameters
- every commitment

What a yes or a no would change:
- **Yes.** The transcripts are complete, and our numbers match independent calculators for the terms those calculators model. Limitation L2 ("no concrete security level") can then be replaced by per-mode estimates with their assumptions stated.
- **A transcript gap.** This is a soundness bug. It gets reported and fixed first, and any fix that changes proof bytes needs Dragan's approval.
- **Low numbers.** They say which parameters to change, and what the change costs.

## Prior art

Searched on 2026-12-15:
- **Papers.** IACR ePrint, through search indexes. eprint.iacr.org returned HTTP 403 to automated fetches, so no ePrint page or PDF was opened. Where a paper is cited below, its version and theorem numbers come from the tools that cite it.
- **ArkLib.** The local clone at deda469: `ArkLib/Interactive/FiatShamir/` and `ArkLib/ProofSystem/BatchedFri/`.
- **Plonky3 0.9.0-rc.2.** The version pinned in [comparisons/plonky3](../../comparisons/plonky3/Cargo.toml): `p3-fri` and `p3-security`, read from the cargo registry.
- **Other repositories.**
  - Winterfell 0.13.1, pinned in [comparisons/winterfell](../../comparisons/winterfell/Cargo.toml): `winter-air/src/proof/security.rs`.
  - [ethereum/soundcalc](https://github.com/ethereum/soundcalc) at `aa654545cf8c` (2026-11-16), cloned read-only into a scratch directory.
  - Our own docs: [Phase 4 transcript](../phase4/transcript.md), [Phase 4 soundness analysis](../phase4/soundness-analysis.md), [joint proximity](../phase5/joint-proximity.md) and [060](060-vm-memory.md).
- **Blogs.** [zkSecurity, 2025-11-14](https://blog.zksecurity.xyz/posts/proximity-conjecture/), [Ethereum Foundation, 2025-12-18](https://blog.ethereum.org/2025/12/18/zkevm-security-foundations) and [Trail of Bits, 2022-04-13](https://blog.trailofbits.com/2022/04/13/part-1-coordinated-disclosure-of-vulnerabilities-affecting-girault-bulletproofs-and-plonk/).

Search terms:
- "soundcalc Ethereum Foundation zkVM soundness calculator FRI"
- "eprint 2024/1553 STARK soundness unique decoding list decoding"
- "Reed-Solomon proximity gaps conjecture counterexample 2025 up to capacity"
- "Weak Fiat-Shamir Attacks on Modern Proof Systems"
- "Trail of Bits Frozen Heart"
- "On the Concrete Security of Non-interactive FRI"

| Source | What it already shows | How our question differs |
|---|---|---|
| **ethSTARK documentation**, ePrint 2021/582; soundcalc cites the 2025-06-08 version | Soundness of DEEP-ALI with FRI: a proven bound, and Conjecture 1. Its heuristic λ ≈ min(field terms, q·log₂(1/ρ) + grinding) is Winterfell's `ConjecturedSecurity` (Eq. 19) and Plonky3's `conjectured_soundness_bits`. | It analyzes ethSTARK's protocol, which checks constraints at an out-of-domain point. Our ext mode does not. Its capacity-style assumption is no longer safe (DG25/CS25 row). |
| **Haböck, "A summary on the FRI low degree test"**, ePrint 2022/1216; soundcalc cites the 2024-12-17 version | Theorem 8 gives the DEEP-ALI error terms (ALI, DEEP, batched FRI) in both proven regimes. Eq. (7) gives the commit-phase term. Winterfell and soundcalc both implement these. | The formulas assume DEEP-ALI. Each of our modes must be mapped onto them, or the missing terms derived. |
| **BCIKS20, "Proximity Gaps for Reed–Solomon Codes"**, ePrint 2020/654 | Correlated agreement up to the Johnson radius. Gives the batching errors for affine spaces and for curves. Our claims F6–F8 already use its unique-decoding branch. | It supplies only the folding and batching terms. |
| **BCHKS25**, Ben-Sasson, Carmon, Haböck, Kopparty and Saraf, ePrint 2025/2055 | A sharper unique-decoding error, (γ·\|D\|+1)/\|F\|. A Johnson-regime error of O(\|D\|/η⁵) (Theorem 4.2). Negative results beyond the Johnson radius. soundcalc and `p3-security` implement both bounds. | As for BCIKS20. |
| **DG25**, Diamond and Gruen, ePrint 2025/2010. **CS25**, Crites and Stewart, ePrint 2025/2046 | They disprove the up-to-capacity proximity-gap and correlated-agreement conjectures in their stated form. DG25 §1.5 states a replacement "random words" conjecture, which `p3-security::fri::conjectured_error` implements. soundcalc removed its capacity regime after these papers. | Any "conjectured" number we print must name its conjecture and carry this warning. A capacity-regime number is not security. |
| **Weak Fiat–Shamir.** Trail of Bits "Frozen Heart" (2022). Dao, Miller, Wright and Grubbs, "Weak Fiat–Shamir Attacks on Modern Proof Systems" ([IACR news, 2023-05-16](https://iacr.org/news/item/20703)). Nguyen, Ho and Biryukov, ePrint 2024/1565 | Forgeries arise when public inputs or other prover messages are left out of the challenge hash. Dao et al. found 36 weak implementations across 12 proof systems, and ePrint 2024/1565 catalogs further mistakes. | These supply the audit checklist. Nobody has audited our transcripts. |
| **Block, Garreta, Katz, Thaler, Tiwari and Zając**, ASIACRYPT 2023, ePrint 2023/1071. **Block and Tiwari**, SCN 2024, ePrint 2024/1161 | Round-by-round soundness of FRI carries over to Fiat–Shamir in the random oracle model. According to its abstract, seen only through a search index, ePrint 2024/1161 finds deployed parameters within about 1 bit of their targets under the conjecture, but 21–63 bits lower provably. It gives guidelines for 100 provable bits. | They supply the reading of "bits" as hash work in the non-interactive setting. Their parameters are not ours. |
| **Winterfell 0.13.1 estimator**, `winter-air/src/proof/security.rs` (read in source) | `ConjecturedSecurity` is min(field bits, q·log₂ b + grinding if ≥ 80) − 1, capped by hash collision resistance. `ProvenSecurity` returns unique-decoding and list-decoding bits from ALI, DEEP, FRI commit and FRI query terms, citing ePrint 2024/1553 Theorems 2 and 3. | It models Winterfell's DEEP-ALI with linear or algebraic batching. It is a cross-check for our DEEP-like terms only. |
| **ePrint 2024/1553**: Atapoor, Delpech de Saint Guilhem and Al Kindi, *STARK-based Signatures from the RPO Permutation* (title from the search index; not opened) | Round-by-round knowledge-soundness analysis of DEEP-ALI in both regimes, as Winterfell cites it. `p3-security` labels the same number "On the Security of STARKs with FRI". | As for Winterfell. |
| **Plonky3 0.9.0-rc.2**, `p3-fri/src/config.rs` and `p3-security` (8,076 lines, read in source) | `FriParameters::new_benchmark` uses log_blowup 1, 100 queries and 16 query proof-of-work bits. `p3-security` computes a proven unique-decoding term, a proven Johnson term (BCHKS25, plus DKT26 = ePrint 2026/2056), the random-words conjecture and the legacy ethSTARK heuristic. It has an `extras` hook for protocol-specific terms and caps by collision resistance. | It is a complete Rust calculator for DEEP-ALI STARKs. It does not model three things in our modes: ext's in-domain composition check, v1's base-field challenges and mem's grand product. |
| **soundcalc** (Ethereum Foundation), at `aa654545cf8c` | A Python calculator of round-by-round IOP soundness for DEEP-ALI over FRI, STIR or WHIR, in the unique-decoding and Johnson regimes only, with LogUp lookups, grinding sites and proof-size estimates. Its RISC Zero report (BabyBear⁴, ρ = 1/4, 50 queries) gives 33 bits unique-decoding and 48 bits Johnson, both limited by the query phase. The Ethereum Foundation uses it as the yardstick for its targets: 100 provable bits by May 2026, 128 by the end of 2026 ([blog](https://blog.ethereum.org/2025/12/18/zkevm-security-foundations)). | This is the closest "tool that already computes this". It has the same gaps as `p3-security`. It handles LogUp but not grand products, and assumes DEEP-ALI. |
| **ArkLib deda469**: `Verifier.fiatShamir_soundness_of_rbrSoundness` in `Interactive/FiatShamir/Soundness.lean`; duplex-sponge codecs and grinding in `Interactive/FiatShamir/Grind.lean`; `batching_error`, `round_soundness` and `soundness` in `ProofSystem/BatchedFri/Security.lean` | Lean theorems, in ArkLib's model, for the step from round-by-round soundness to Fiat–Shamir soundness and for batched FRI soundness. No `sorry` appears in either file; their axioms were not checked in 061. | These are model theorems, not a calculator, and they do not cover our transcript. They support the explanation of why the round minimum is the headline number. |
| **This repository**: [transcript.md](../phase4/transcript.md), [soundness-analysis.md](../phase4/soundness-analysis.md), [joint-proximity.md](../phase5/joint-proximity.md), 060's product bound M5 | The exact quartic schedule with a test vector. A deliberately weak bound that "cannot certify even 80 bits". Conditional bounds for protocol 2 (F9). The mem product collision bound 3n/p⁴ (interactive only). | 061 adds two things: a per-term calculator in the standard proven regimes, and an audit that covers all modes, including v1 and mem. |

**Verdict: partly equivalent.** soundcalc and `p3-security` already compute the standard DEEP-ALI and FRI terms: query phase, commit rounds, batching and ALI. We use their formulas with citations and check our numbers against them; we do not invent new ones. No tool models these four things in our modes:
1. **ext/extmp:** the composition check at in-domain query points, without DEEP.
2. **deep/deepmp:** our single-point DEEP over the batched word.
3. **v1:** base-field challenges.
4. **mem:** the grand product.

No tool audits our transcripts either. These items are the new part of 061. Per rule 1, this partial overlap is reported to Dragan at the Stage 1 stop.

## Stop criteria

Committed before any result.

- **Use the tool, don't rebuild.** If soundcalc or `p3-security` computes every term of a mode exactly, the calculator prints that tool's numbers for the mode and only cites and formats them.
- **No invented bounds.** A mode may have no published theorem whose hypotheses match its protocol, and our derivation may not survive the critic. In that case the calculator prints "no proven estimate" for that term and mode, not a number. Candidates are ext's in-domain composition check and our single-point DEEP.
- **Transcript gap.** Stage 2 stops at the first gap that any test or control demonstrates. Nothing that changes proof bytes is fixed without Dragan's approval.
- **Cross-check disagreement.** If our value for a DEEP-ALI-shaped term differs from soundcalc or `p3-security` by more than 1 bit on identical inputs, and the difference is not traced to a documented formula choice, stop and report. No number goes into README.md or claims.md until it is explained.
- **128 bits.** If no parameter set within `max_domain` reaches 128 proven bits with BabyBear⁴, say so. Then estimate the cost of the smallest format change that could reach it, such as a degree-5 extension. Do not tune the analysis until it does.

## Plan

### Stage 2 · transcript audit

**Modes and code:**
- **v1 Fibonacci:** `crates/core/src/{prover,verifier,fri,transcript}.rs`.
- **v1 VM:** `crates/vm/src/{composition,proving,verification}.rs`.
- **ext, extmp, deep, deepmp and mem:** `crates/core/src/{experimental,challenge,deep,quartic}.rs`, plus `crates/vm/src/memory.rs` for mem.

**Event lists.** For each mode, write the ordered list of absorbed events and drawn challenges, with a file:line reference for each. These include the composition weights, projection weights, fold challenges β, the DEEP point z and mask, the memory challenges α and γ, and the query indices. Grinding is 0 bits: no proof-of-work code exists (`grep -i "grind|proof.of.work|nonce"` finds none).

**Checklist,** applied to every mode:
1. **Statement before the first challenge.**
   - VM: program encoding, steps or limit, initial and final registers. Memory starts at zero, a constant that is never sent.
   - Fibonacci: length and both end states.
   - Check that the verifier takes the statement from the caller, not from the proof.
2. **Parameters.** Blowup, queries, terminal size, `max_domain`, version, trace height, width and constraint count.
   - Field, extension polynomial and FRI arity are fixed in code. Their binding must come from the domain-separation label and version, so check that it does.
3. **Order.** Every commitment is bound before every challenge that depends on it:
   - trace root before AIR weights, and the memory challenges α and γ
   - Z root before AIR weights in mem
   - composition root before projection weights
   - projection before z, and the claim before the mask
   - each layer root before the next β
   - terminal coefficients before the queries
4. **Domain separation.**
   - Between v1 and quartic transcripts, and between Fibonacci and VM.
   - Between versions 2, 3 and 4, and kinds `fib`, `vm` and `vmmem`.
   - Between compact and independent-path encodings. These share a transcript by design; record why that is safe or show that it is not.
5. **Encoding.** Every absorb is framed by a tag and a LE64 length. Statement encodings are injective: fixed-width instructions, with registers at a fixed offset. Look for ambiguity between optional and variable-length fields.
6. **Sampling.**
   - Rejection sampling for field elements.
   - Masking for power-of-two query indices.
   - Four independent limbs per quartic element.
   - "Draw until non-base" for z.
7. **Known weak-FS patterns.** Unhashed public inputs, challenges reused across rounds, verifier-side use of prover-supplied values before they are bound, and proof-carried statements.

**Evidence:**
- One table per mode.
- A replay test where practical. It recomputes challenges from the documented event list and checks them against what the verifier uses, e.g. by authenticating openings at replayed query indices.
- For each gap, a failing test or control. Then stop.

### Stage 3 · calculator

**Module.** A small Rust module, `crates/core/src/security.rs` with no new dependencies, and a CLI command `stark4 security MODE (fib N | vm SOURCE STEPS)`.
- **Each term:** printed with its formula source (paper and theorem, plus the soundcalc or `p3-security` function it mirrors) and its assumption label.
- **Reported cases:** the given statement, and the worst case n = max_domain/blowup.
- **Inputs:**
  - p = 2013265921 and challenge-field degree: 1 for v1, 4 otherwise.
  - ρ = 1/blowup, trace height n, width (+4 for Z in mem) and constraint count.
  - Maximum constraint degree: 1 for Fibonacci transitions, 2 for the VM.
  - Opening points x and ωx, binary folding, rounds r = log₂(b·n/16), and a terminal polynomial with 16/b coefficients.
  - q, grinding 0, BLAKE3-256 commitments.

**Terms by regime:**

| Term | Source | Modes |
|---|---|---|
| FRI query phase (1−δ)^q·2^−g | soundcalc `fri.py`, BCHKS25 | all |
| FRI commit rounds | BCHKS25 unique-decoding (γ·\|D\|+1)/\|F_ch\|; Johnson Thm 4.2 | all; F_ch is the base field for v1 |
| Batching of columns and composition | independent weights → linear batching (BCIKS20 Thm 1.6, BCHKS25) | all |
| ALI (combining constraints) | L⁺·C/\|F_ch\| (Haböck Thm 8) | all |
| Composition check at query points, no out-of-domain point | to derive; prior work BBHR18 (ePrint 2018/046) and DEEP-FRI (BGKS, ITCS 2020) | v1, ext, extmp, mem; also deep, which keeps this check |
| Single-point DEEP over the batch | to derive from the [single-point DEEP note](../phase4/deep-fri.md) and Haböck Thm 8 | deep, deepmp |
| Memory product | 3n/p⁴ (060 M5), plus the vanishing-factor term if needed | mem |
| Grinding | 0 bits today | all |
| Hash collision | 128 bits for BLAKE3-256 Merkle trees and transcript | all |

**Regimes:**
- **Proven unique decoding.**
- **Proven Johnson.** soundcalc's default gap η = max(ρ/20, √ρ/100), and `p3-security`'s η = √ρ/20, both shown.
- **Conjectured, random words** (DG25 §1.5, via `p3-security`).
- **Legacy ethSTARK heuristic** q·log₂ b + g, labeled as historical. Its capacity form is disproved.

**Hypotheses** to confirm or refute; these are predictions, not results:
- **H1.** At ρ = 1/4 and q = 32, the FRI query phase gives about 21.7 bits under unique decoding, about 30.9 bits under Johnson (soundcalc gap) and 64 bits under the legacy heuristic.
- **H2.** Without an out-of-domain point, a false constraint identity can agree with the committed composition on about d·n of the b·n domain points. Each query would then add at most about log₂(b/d) bits through this check: 1 bit for the VM at b = 4. This could cap ext and deep below H1's conjectured figure. It needs a real derivation.
- **H3.** v1's base-field challenges limit it to about (30.9 − log₂ \|D\| + 1.4) bits, roughly 18 bits at 4,096 rows and 10 bits at 2²⁰, whatever the query count.
- **H4.** With BabyBear⁴, the field-size terms cap proven security at about 100–110 bits for our domain sizes. So 128 proven bits would need a larger extension field, which is a format change.

**Cross-check.**
- Run soundcalc at `aa654545cf8c` on TOML configs that describe our parameters, as a DEEP-ALI shape.
- Run `p3-security` 0.9.0-rc.2 and `winter-air` 0.13.1 from a new harness under `comparisons/security/`, outside the workspace and pinned like the existing comparisons.
- Explain each difference term by term. Downloaded code is only read or run from its own directory, never from inside the workspace.

**Paths to 100 and 128 bits:**
- Sweep q (32–200), blowup (4, 8, 16), grinding (0, 16, 20) and extension degree (4, and 5 as a format change).
- Report the cheapest settings per regime.
- Proof size: generate one proof per candidate setting and read its length.
- Prover time: single runs scaled from the [047 measurements](047-benchmarks.md). These are estimates, not a benchmark suite.

### Stage 4 · critic and record

- **Critic.** A fresh-context reviewer gets this file and the repository, and tries to show that the transcript audit missed an event or that a term's formula is misapplied.
- **Claims.** Update L2, L3 and M8 in [claims.md](../claims.md) with exactly what was computed and under which assumptions. Update README.md to match.
- **Check questions.** Three questions. Dragan answers them without AI help this time, and the record states honestly whether Dragan passed.

**Time budget:** Stage 2 about half a day, Stage 3 about one day, Stage 4 about half a day.

## Results

### The November 2025 papers on proximity gaps

Dragan asked for exact citations before Stage 3 relies on them. eprint.iacr.org refuses automated fetches (HTTP 403), so two of the three papers could not be opened. Their theorem numbers come from secondary sources and are marked **unverified**.

| Paper | Read? | Theorems | What it shows |
|---|---|---|---|
| **BCHKS25.** Eli Ben-Sasson, Dan Carmon, Ulrich Haböck, Swastik Kopparty and Shubhangi Saraf, "On Proximity Gaps for Reed–Solomon Codes". ECCC TR25-169 (2025-11-07), also IACR ePrint 2025/2055 | **Yes:** the ECCC PDF, pages 1–16 (all of §1) | Positive: Thm 1.3 and Cor. 1.4 (unique decoding, a > γ·n + 1); Thm 1.5 (Johnson radius, a = O(n/η⁵)). Negative: Thm 1.6, Cor. 1.7, Thm 1.9, Thm 1.13, Thm 1.17 | **Thm 1.9:** for every Reed–Solomon code, proximity gaps fail just beyond the list-decoding radius for list size \|F\|. The error there is at least 1/(2n), which no field size can reduce. **Thm 1.6:** the n^τ-bounded conjecture is false for every τ over characteristic-2 fields. **Cor. 1.7:** there it already fails at the Johnson radius. **Thm 1.13:** prime-field cases, conditional on their Conjecture 1.12. **Thm 1.17:** an attack on DEEP-ALI near the list-decoding radius. |
| **DG25.** Benjamin E. Diamond and Angus Gruen, "On the Distribution of the Distances of Random Words". IACR ePrint 2025/2010 | **No: unverified** | From a secondary summary only: an unnumbered "Theorem (Informal Statement)" in §1, whose §1.1 is titled "The Capacity Conjecture (Now Disproven)". §1.5 states the random-words conjecture that `p3-security` implements. | Refutes the up-to-capacity conjecture in its stated form. |
| **CS25.** Elizabeth Crites and Alistair Stewart, "On Reed–Solomon Proximity Gaps Conjectures". IACR ePrint 2025/2046 | **No: unverified** | From a secondary summary only: "Theorem 1: Proximity Gap Failure Beyond List-Decoding Capacity", and a "Corollary 1" that contradicts BCIKS20 Conjecture 8.4 | Refutes BCIKS20's up-to-capacity conjecture (its Conjecture 8.4). The same summary says it also refutes WHIR's Conjecture 4.12. |

Sources for the unverified rows:
- soundcalc commit `ffaeb81`, "Remove CBR (due to DG25 and CS25)", which links ePrint 2025/2010 and 2025/2046.
- The [zkSecurity post of 2025-11-14](https://blog.zksecurity.xyz/posts/proximity-conjecture/).
- Two HackMD summaries by one author at `hackmd.io/@zkpunk`, one of them [hackmd.io/@zkpunk/CS25](https://hackmd.io/@zkpunk/CS25).

What this means for 061:
- **Not shown for our code.** No paper shows that the conjecture fails for our exact code: BabyBear⁴ challenges, multiplicative-subgroup domains and ρ = 1/4.
  - BCHKS25's characteristic-2 theorems do not apply to BabyBear, and its prime-field theorem is conditional.
  - A later paper, Antonio Kambiré, ["Proximity Gaps Conjecture Fails Near Capacity over Prime Fields"](https://arxiv.org/abs/2604.09724) (arXiv 2604.09724, April 2026, Theorem 1; abstract and HTML read), proves failures O(1/log n) below capacity. They hold for a family of prime-field codes, not for BabyBear's parameters.
- **What Stage 3 prints.** A number computed under the capacity conjecture is not evidence of security. Stage 3 prints it only as the labelled legacy heuristic.

### Stage 2 · Transcript audit

**Result: no transcript gap in any mode.** Every mode binds its statement and all protocol parameters before its first challenge. Every prover message is bound before the challenges that depend on it. The modes are domain-separated, every absorb is length-framed, and the statement encodings are injective. Nothing was fixed, and no proof bytes changed.

Absorbs are `state ← BLAKE3(state ‖ tag ‖ LE64 len ‖ data)` ([transcript.rs:9-16](../../crates/core/src/transcript.rs#L9-L16)). A base-field draw absorbs tag 7 and keeps the first four bytes if they are below p. An index draw absorbs tag 8 and masks to the power-of-two size.

**v1 Fibonacci.** Prover [prover.rs:103-118](../../crates/core/src/prover.rs#L103-L118), verifier [verifier.rs:13-16](../../crates/core/src/verifier.rs#L13-L16).

| # | Event | Data | Code |
|---|---|---|---|
| 1 | absorb 0 | label `fibonacci-stark` | [proof.rs:19](../../crates/core/src/proof.rs#L19) |
| 2 | absorb 1 | version, blowup, queries, final_size, max_domain, length, each u32 LE | [proof.rs:20-28](../../crates/core/src/proof.rs#L20-L28) |
| 3 | absorb 2 | initial ‖ final state, 4 elements | [proof.rs:29-36](../../crates/core/src/proof.rs#L29-L36) |
| 4 | absorb 3 | trace root | [proof.rs:37](../../crates/core/src/proof.rs#L37) |
| 5 | 12 draws | 6 constraint weight pairs, base field | [composition.rs:54](../../crates/core/src/composition.rs#L54) |
| 6 | absorb 4 | composition root | [prover.rs:115](../../crates/core/src/prover.rs#L115), [verifier.rs:15](../../crates/core/src/verifier.rs#L15) |
| 7 | draw | β₀, base field | [fri.rs:126](../../crates/core/src/fri.rs#L126), [:210](../../crates/core/src/fri.rs#L210) |
| 8 | per layer: absorb 5, draw | layer root, then the next β | [fri.rs:136-137](../../crates/core/src/fri.rs#L136-L137), [:211-213](../../crates/core/src/fri.rs#L211-L213) |
| 9 | absorb 6 | terminal coefficients | [fri.rs:82-85](../../crates/core/src/fri.rs#L82-L85), [:154](../../crates/core/src/fri.rs#L154), [:215](../../crates/core/src/fri.rs#L215) |
| 10 | q index draws | query positions in [0, \|D\|) | [fri.rs:157-159](../../crates/core/src/fri.rs#L157-L159), [:222](../../crates/core/src/fri.rs#L222) |

**v1 VM.** Prover [proving.rs:107-124](../../crates/vm/src/proving.rs#L107-L124), verifier [verification.rs:15-24](../../crates/vm/src/verification.rs#L15-L24).

| # | Event | Data | Code |
|---|---|---|---|
| 1 | absorb 0 | label `stark-prover/vm/v1` | [composition.rs:20](../../crates/vm/src/composition.rs#L20) |
| 2 | absorb 1 | version, blowup, queries, final_size, max_domain, step limit, height n, width | [composition.rs:21-32](../../crates/vm/src/composition.rs#L21-L32) |
| 3 | absorb 2 | program, 13 bytes per instruction | [composition.rs:33-34](../../crates/vm/src/composition.rs#L33-L34), [:79-94](../../crates/vm/src/composition.rs#L79-L94) |
| 4 | absorb 3 | initial ‖ final registers, 16 elements | [composition.rs:35-42](../../crates/vm/src/composition.rs#L35-L42) |
| 5 | absorb 4 | wide-trace root | [composition.rs:43](../../crates/vm/src/composition.rs#L43) |
| 6 | draws | (constraints + 1) weight pairs, then one projection pair per column, base field | [composition.rs:44-46](../../crates/vm/src/composition.rs#L44-L46) |
| 7 | absorb 9 | projected-trace root | [proving.rs:122](../../crates/vm/src/proving.rs#L122), [verification.rs:16](../../crates/vm/src/verification.rs#L16) |
| 8 | absorb 10 | composition root | [proving.rs:123](../../crates/vm/src/proving.rs#L123), [verification.rs:17](../../crates/vm/src/verification.rs#L17) |
| 9–12 | FRI | as v1 Fibonacci events 7–10 | [fri.rs](../../crates/core/src/fri.rs) |

**Quartic modes: ext, extmp, deep, deepmp and mem.** Prover [experimental.rs:254-357](../../crates/core/src/experimental.rs#L254-L357), verifier [experimental.rs:359-469](../../crates/core/src/experimental.rs#L359-L469). A bind is three absorbs (3: label, 4: LE64 round, 5: data), and a quartic draw is a bind with empty data followed by four base-field draws ([challenge.rs:12-24](../../crates/core/src/challenge.rs#L12-L24)).

| # | Event | Modes | Code |
|---|---|---|---|
| 1 | absorb 0 `stark-prover/phase4/quartic`; absorb 1 kind (`fib`, `vm` or `vmmem`); absorb 2 version (2 ext/extmp, 3 deep/deepmp, 4 mem) | all | [challenge.rs:6-11](../../crates/core/src/challenge.rs#L6-L11), [experimental.rs:62](../../crates/core/src/experimental.rs#L62) |
| 2 | bind `parameters`: version, blowup, queries, final_size, max_domain, n, width, constraint count | all | [experimental.rs:75-85](../../crates/core/src/experimental.rs#L75-L85) |
| 3 | bind `statement`. Fibonacci: initial ‖ final. VM: limit ‖ program ‖ initial ‖ final registers | all | [experimental.rs:86](../../crates/core/src/experimental.rs#L86), [quartic.rs:70-76](../../crates/core/src/quartic.rs#L70-L76), [polynomial.rs:169-179](../../crates/vm/src/polynomial.rs#L169-L179) |
| 4 | bind `trace` root | all | [experimental.rs:244](../../crates/core/src/experimental.rs#L244) |
| 5 | draw `memory-alpha`, `memory-gamma` | mem | [experimental.rs:246-247](../../crates/core/src/experimental.rs#L246-L247) |
| 6 | bind `memory`: the grand-product root | mem | [experimental.rs:281](../../crates/core/src/experimental.rs#L281), [:378](../../crates/core/src/experimental.rs#L378) |
| 7 | draw `air` i and `shift` i, for each constraint i | all | [quartic.rs:102-107](../../crates/core/src/quartic.rs#L102-L107), [experimental.rs:288](../../crates/core/src/experimental.rs#L288), [:383](../../crates/core/src/experimental.rs#L383) |
| 8 | bind `composition` root | all | [experimental.rs:295](../../crates/core/src/experimental.rs#L295), [:385](../../crates/core/src/experimental.rs#L385) |
| 9 | draw `column` i, for each committed column i | all | [experimental.rs:89-91](../../crates/core/src/experimental.rs#L89-L91), [:296](../../crates/core/src/experimental.rs#L296), [:386](../../crates/core/src/experimental.rs#L386) |
| 10 | draw `outside` until z is not in BabyBear; bind `claim` v; draw `mask` | deep, deepmp | [deep.rs:8-24](../../crates/core/src/deep.rs#L8-L24), [experimental.rs:304](../../crates/core/src/experimental.rs#L304), [:388-391](../../crates/core/src/experimental.rs#L388-L391) |
| 11 | draw `fold` i; bind `layer` i root, unless the next domain is the terminal one | all | [experimental.rs:310](../../crates/core/src/experimental.rs#L310), [:321](../../crates/core/src/experimental.rs#L321), [:398](../../crates/core/src/experimental.rs#L398), [:404](../../crates/core/src/experimental.rs#L404) |
| 12 | bind `terminal` coefficients | all | [experimental.rs:125-130](../../crates/core/src/experimental.rs#L125-L130) |
| 13 | for each query i: bind `query` i with LE64 \|D\|, then an index draw | all | [experimental.rs:131](../../crates/core/src/experimental.rs#L131), [challenge.rs:21-24](../../crates/core/src/challenge.rs#L21-L24) |

After the last challenge the proof carries only openings, which nothing depends on ([experimental.rs:329-354](../../crates/core/src/experimental.rs#L329-L354)):
- trace rows at x, −x and ωx;
- in mem, the product rows at the same positions;
- composition and layer pairs.

**Checklist.**

| # | Check | Result |
|---|---|---|
| 1 | Statement before the first challenge, taken from the caller | **Pass in every mode.** The v1 verifiers take the statement as an argument ([verifier.rs:6](../../crates/core/src/verifier.rs#L6)). `vm_verify` also rejects a proof whose embedded inputs differ from the caller's ([verification.rs:8](../../crates/vm/src/verification.rs#L8)). The quartic verifier builds every challenge from the caller's AIR ([experimental.rs:365](../../crates/core/src/experimental.rs#L365)), and its proofs contain no statement bytes. Memory starts at zero, a constant of kind `vmmem`. |
| 2 | Parameters | **Pass.** Each mode binds blowup, queries, terminal size, `max_domain`, version and trace height. The VM and quartic modes also bind width; the quartic modes also bind the constraint count. Not hashed, but fixed by label and version: the field, extension polynomial (u⁴ = 11), coset offset, folding arity 2, hash function and leaf encodings. Changing any of them requires a new label or version. |
| 3 | Order | **Pass.** The tables show every root, the claim and the terminal bound before the next draw. Each verifier reads a prover value, binds it, and only then draws. |
| 4 | Domain separation | **Pass.** There are three labels, three kinds and three quartic versions. ext/extmp and deep/deepmp share one transcript by design; see design note 1. |
| 5 | Encoding | **Pass.** Every absorb carries its length. The VM program uses a fixed 13 bytes per instruction: jump targets fit a byte because programs have at most 256 instructions ([program.rs:4](../../crates/vm/src/program.rs#L4), [:15-16](../../crates/vm/src/program.rs#L15-L16)), and `decode` keeps every field of every instruction ([instruction.rs:88-112](../../crates/vm/src/instruction.rs#L88-L112)). The register block has a fixed 64 bytes. The quartic VM statement is limit ‖ program ‖ registers in one framed absorb, so its length fixes the instruction count. |
| 6 | Sampling | **Pass.** Field elements use rejection sampling. Indices use masking to a power-of-two size. A quartic element takes four independent draws, and z is redrawn while it lies in BabyBear. |
| 7 | Known weak Fiat–Shamir patterns | **None found.** There are no unhashed public inputs. No challenge is reused: each quartic draw follows a distinct (label, round) bind, and each v1 draw advances the state. No prover value is used before it is bound. The one proof-carried statement, VM v1's, is compared with the caller's. |

**Evidence: [tests/transcript_replay.rs](../../tests/transcript_replay.rs).**
- **How it works.** The test replays each schedule with its own BLAKE3 framing, not the library's `Transcript` or `Challenges`. It parses the proof bytes itself and authenticates every opening at the replayed query positions. A replay that differed by one byte or one event would derive other indices, and the openings would fail to authenticate. The parser must also consume the whole proof, so no prover message is missing from the tables.
- **Coverage.**
  - `quartic_fibonacci_replay`: ext, deep, extmp and deepmp, on Fibonacci with n = 256.
  - `quartic_vm_replay`: the same four modes on `fibonacci.asm`. It also checks an independent encoding of the VM statement against the AIR's.
  - `quartic_memory_replay`: mem on `swap.asm`.
  - `v1_fibonacci_replay` and `v1_vm_replay`.
  - `domain_separation`: 11 distinct starting states.
- **Negative controls: 115 fault runs.** Each run drops, shortens or moves one event:
  - parameters, statement, trace root or memory root;
  - one weight pair, the composition root or one projection weight;
  - the DEEP claim, the first β, the first layer root or the terminal;
  - the memory challenges drawn before the trace root;
  - queries drawn over half the domain.

  Every fault that applies to a mode makes authentication fail.

**Design notes.** None of these is a gap.
1. **Shared transcripts.** ext/extmp and deep/deepmp share one transcript, and the STK4/STK5 header is not hashed. They are the same IOP; only the encoding of openings differs, and openings come after the last challenge. Re-encoding a proof from one to the other changes no challenge and proves the same statement. The replay runs one schedule for both encodings, and `same_queries_and_roots` ([tests/phase4.rs:110](../../tests/phase4.rs#L110)) checks the shared prefix.
2. **`vm verify` CLI.** It takes the final registers and step count from the proof unless the caller passes `--expected` and `--steps` ([cli/src/lib.rs:51-81](../../crates/cli/src/lib.rs#L51-L81)). With only `--expected-r0`, it accepts and prints whatever R1–R7 and step count the proof claims. Those values are still the bound statement the proof is checked against. The quartic CLI always takes the whole statement from the caller ([cli/src/lib.rs:99](../../crates/cli/src/lib.rs#L99)).
3. **Repeated queries.** Query indices are drawn with replacement, so repeats are possible. Stage 3 counts them that way.

**Passed to Stage 3.** These are soundness questions, not transcript gaps:
- **H3.** v1 draws every challenge from BabyBear itself ([composition.rs:54](../../crates/core/src/composition.rs#L54), [vm composition.rs:44-46](../../crates/vm/src/composition.rs#L44-L46), [fri.rs:126](../../crates/core/src/fri.rs#L126)).
- **H2.** Every mode checks the AIR only at in-domain query points, and the next row ωx is only Merkle-authenticated:
  - v1: [verifier.rs:30-34](../../crates/core/src/verifier.rs#L30-L34)
  - v1 VM: [verification.rs:35](../../crates/vm/src/verification.rs#L35), [:56-59](../../crates/vm/src/verification.rs#L56-L59)
  - quartic modes: [experimental.rs:439-442](../../crates/core/src/experimental.rs#L439-L442)

### H2: AIR checked only at query points

**Result: confirmed by a measured attack.** No mode checks the AIR identity outside the evaluation domain D.
- **The attack.** A cheating prover makes a false statement pass each query with probability 1/2, at any blowup. A refinement raises this toward (1+ρ)/2. Both were measured at b = 4. The construction does not depend on b, so the rates at other blowups are predictions.
- **What it limits.**
  - For the Fibonacci AIR, no analysis can give more than about q·log₂(2/(1+ρ)) bits at q queries: 21.7 bits at q = 32 and b = 4, not the legacy 64.
  - For the VM, only the basic attack was run, which caps it at q bits.
- **The fix.** The standard fix, an out-of-domain AIR check (DEEP-ALI), changes the proof format, so it waits for Dragan's approval. Nothing was changed.

**What the verifiers check.** At a query x ∈ D every mode opens the trace rows at x and −x for FRI, and the row at ωx for the AIR. It then checks one equation at x:

    C(x) = Σᵢ (aᵢ + bᵢ·sᵢ(x)) · vᵢ(T(x), T(ωx)) · fᵢ(x)

Here vᵢ is constraint i's residual, fᵢ its scope factor (for example (x − ω^{n−1})/(xⁿ − 1) for a transition) and sᵢ its degree shift. The modes differ only in how FRI reads the trace:
- **Quartic modes.** The check is at [experimental.rs:439-442](../../crates/core/src/experimental.rs#L439-L442). The FRI input is C + Σⱼ γⱼTⱼ at x and −x ([:443-448](../../crates/core/src/experimental.rs#L443-L448)), with γ drawn after both roots.
- **v1 Fibonacci.** The check is at [verifier.rs:23-35](../../crates/core/src/verifier.rs#L23-L35). FRI folds T₀, T₁ and C coordinate-wise with shared β ([fri.rs:231](../../crates/core/src/fri.rs#L231)).
- **v1 VM.** The check is at [verification.rs:35-59](../../crates/vm/src/verification.rs#L35-L59). FRI tests two committed projections of the wide trace. The projection check at ωx is against an opening that FRI never folds.

In every mode the row at ωx is authenticated by its Merkle path, but no low-degree test reads it.

**The attack: next-row substitution** ([tests/query_point_attack.rs](../../tests/query_point_attack.rs)).
1. **Choose P.** Take columns through the false statement's first and last rows, random in between, and let P be their low-degree extension. P meets every boundary constraint and almost no transition.
2. **Substitute.** D splits into b orbits of x ↦ ωx, because index i maps to i + b. In each orbit, store P at even positions. At odd positions store step(P(x/ω)), the successor of the row before. Odd positions are closed under x ↦ −x when n ≥ 4, so each FRI pair is either untouched or wholly substituted.
3. **Commit.** Commit G, the composition computed as if every transition held. Only boundary terms remain, so G is a polynomial of degree < n. Run FRI on the low-degree words built from P and G, and open the stored rows.

**Why it works.**
- **At an even x,** the stored next row satisfies every transition. The AIR check reduces to G(x) and passes, and so does FRI.
- **At an odd x,** FRI sees substituted rows and rejects.

So each query passes with probability 1/2, up to accidental equalities.

**Refinement: a reserved orbit.**
- **Construction.**
  - Keep one orbit s·H unsubstituted, and choose P so that the transitions hold at n − 3 of its points.
  - Write Q(y) = P(s·y). The recurrence from an unknown start fixes Q's first n − 2 values on H. Of the last two, one is solved for and one is random.
  - Four linear equations then make P meet the boundary constraints ([`reserved_trace`](../../tests/query_point_attack.rs)).
- **Pass rate.** The reserved orbit passes at n − 3 of its n points, and every other orbit at half its points. Per query this is (n − 3 + (b − 1)·n/2)/(b·n), which tends to (1+ρ)/2 = 0.625 at b = 4.
- **Why not a whole orbit.** A transition residual has degree ≤ n − 1. If it vanished on all n points of a coset it would vanish identically, and P would then be a valid trace for the false statement, which is impossible.

**Measured.** Release build, `cargo test --release --test query_point_attack -- --nocapture`. Each run is one query, with the seed equal to the run index. The false Fibonacci statement raises the last claimed element by one. The false VM statement claims R0 one higher than the true value. Its P is the honest trace with that register raised in the last row only, where HALT reads no register.

| Mode | AIR, rows | Cheat | Runs | Accepted | Predicted |
|---|---|---|---:|---:|---:|
| v1 | Fibonacci, 16 | substitution | 2,000 | 0.490 | 0.5 |
| ext | Fibonacci, 16 | substitution | 2,000 | 0.503 | 0.5 |
| deep | Fibonacci, 16 | substitution | 2,000 | 0.511 | 0.5 |
| ext | VM, `fibonacci.asm` | substitution | 400 | 0.482 | 0.5 |
| v1 | Fibonacci, 32 | reserved orbit | 1,000 | 0.610 | 0.602 |
| ext | Fibonacci, 32 | reserved orbit | 1,000 | 0.604 | 0.602 |
| deep | Fibonacci, 32 | reserved orbit | 1,000 | 0.591 | 0.602 |

- **Controls.** The same provers with P stored unchanged were accepted 0 times in 500 runs (each Fibonacci mode) and 0 times in 100 runs (VM).
- **Complete forgeries.**
  - The false Fibonacci statement was accepted with 8 queries, at seeds 871 (v1), 260 (ext) and 102 (deep).
  - The false VM statement was accepted with 6 queries at seed 22.
- **Assertions.** The test asserts each rate within four standard errors of its prediction. The debug build takes about 21 s.

**Affected modes: all six.**

| Mode | Evidence |
|---|---|
| v1 Fibonacci | Attack and refinement measured |
| ext, deep | Attack and refinement measured on Fibonacci; ext attack also measured on the VM |
| extmp, deepmp | Same IOP as ext and deep. Only the opening encoding differs ([Stage 2](#stage-2--transcript-audit), design note 1) |
| v1 VM | Same check. The cheater commits the projections of the stored rows, and FRI reads those only at x and −x. Not run |
| mem | Same check. Substituting only the CPU part of the next row leaves every memory relation and the product column honest. Not run |

**Bounds from below (derived; reviewed by one AI critic).** The attack bounds security from above. Three conditional analyses bound it from below. All are for one ideal interaction without Fiat–Shamir, a false statement and unique decoding. Let κ = (2n − 1)/|D|.

*Degree lemma.* Take any polynomial G of degree < n and any decoded trace P. Write R(x) for the right-hand side of the check, evaluated on P(x) and P(ωx).
- **Degree.** Every scope denominator divides Z_H = Xⁿ − 1. The bound needs a degree inventory per scope:
  - **Step and All** constraints have degree ≤ 2. Their factors are (X − ω^{n−1})/Z_H, and 1/Z_H with a shift of degree 1.
  - **First, Last, Deadline and LinearStep** constraints have degree ≤ 1. Their factors add degree n − 1, through Z_H/(X − c) with a shift of degree 1, or through the shift X^{n−1}. A quadratic constraint here would give degree 3n − 2.

  Under this inventory every term of Z_H·R has degree ≤ 2n − 1, as [050 §4](../phase5/joint-proximity.md) also counts, and so does Z_H·(G − R). Every implemented AIR meets it, and the calculator measures it from the AIR.
- **ALI.** If the statement is false, fix P before the AIR weights. In mem this also needs P to lie outside M5's product-collision event. Except with probability 1/|F_ch| over those weights, R is not a polynomial: some unmet relation contributes an independent weight. Then Z_H·(G − R) is nonzero.
- **Agreement set.** Z_H has no root on D. So G(x) = R(x) on a set I with |I| ≤ 2n − 1 = κ|D|.

1. **061 elementary bound, from published theorems and the local steps above.** Fix δ < (1−ρ)/2. There are two cases.
   - **The FRI input is δ-far from the code.** Unique-decoding FRI soundness then accepts each query with probability ≤ 1 − δ, up to the fold exceptions. In deep, [050 §3](../phase5/joint-proximity.md) carries this from the masked word back to C + Σγⱼ Tⱼ, at a cost of |D|/|E|. That step needs only |S| > n, and |S| ≥ (1 − δ)|D| > n whenever δ ≤ (1 − ρ)/2.
   - **The input is δ-close.**
     - **Common set.** In the quartic modes, correlated agreement (BCIKS20 unique branch, as in F8) gives one set S with |S| ≥ (1−δ)|D|, except with the batching probability. On S, C = G and every Tⱼ = Pⱼ. Pⱼ is Tⱼ's unique decoding, so it is fixed by the trace root, before the AIR weights.
     - **Per query.** A query at x passes only if x ∉ S, ωx ∉ S or x ∈ I. That has probability at most 2δ + κ.
   - **Quartic modes.** The per-query bound is max(1 − δ, 2δ + κ), which is smallest at δ = (1−κ)/3. That gives **(2+κ)/3**.
   - **v1 Fibonacci.** FRI tests T₀, T₁ and C separately, so there is no common set. Each of C(x), T₀(x), T₁(x), T₀(ωx) and T₁(ωx) can miss its own set, which gives 5δ + κ and **(5+κ)/6**.
   - **v1 VM, also (5+κ)/6.** There are two cases.
     - **The wide trace has no common 2δ-agreement.** Then the projection Σaⱼ Tⱼ is 2δ-far, except with the batching probability over the base field. The projection check at x then passes with probability ≤ δ + (1 − 2δ).
     - **Otherwise,** the AIR check passes with probability ≤ δ + 2·2δ + κ.
   - **Johnson does not help.** The optimal δ, about 1/6, lies well inside unique decoding.
2. **050 path bound (F9), ext and deep.**
   - **The argument.** [Experiment 050](050-joint-proximity.md) shows that the set of query indices that would pass is itself a common agreement set. Its intersection with its shift by b has at least 2|S| − |D| elements.
   - **The bound.** Per query this gives **1/2 + ρ**, that is (1+κ)/2 up to 1/(2|D|).
   - **Status.** The argument is conditional and has only had AI review (F9). The attack does not contradict it, because (1+ρ)/2 < 1/2 + ρ. It covers neither v1 nor mem.
3. **The remaining gap** is ρ/2 per query, between the reserved-orbit attack and the path bound.

At q = 32 and n = 2¹², ignoring the field-size terms that the calculator adds:

| b | Attack: at most | 050 path: at least | 061 quartic: at least | 061 v1: at least | Legacy q·log₂ b |
|---:|---:|---:|---:|---:|---:|
| 4 | 21.7 | 13.3 | 8.4 | 4.0 | 64 |
| 8 | 26.6 | 21.7 | 13.3 | 6.2 | 96 |
| 16 | 29.2 | 26.6 | 15.9 | 7.3 | 128 |

At any blowup the attack keeps each query at or below 1 bit: exactly 1 bit for the VM's basic attack, and log₂(2/(1+ρ)) < 1 for Fibonacci. Reaching 128 bits therefore needs at least 128 queries even under the best analysis: 128 for the VM, and for Fibonacci 141 at b = 16 or 131 at b = 64.

**What fixes it.** An out-of-domain AIR check, as in ethSTARK, Plonky3 and Winterfell (DEEP-ALI):
1. After the composition root, draw z ∈ E outside D.
2. The prover sends T(z), T(ωz) and C(z), and the verifier checks the AIR there.
3. FRI then tests the quotients (T − T(z))/(X − z), (T − T(ωz))/(X − ωz) and (C − C(z))/(X − z).

A false identity then survives only for O(n) of the |E| possible z; this is soundcalc's DEEP term. The per-query term returns to FRI's own 1 − δ, up to unique decoding or Johnson.

Our deep mode does not do this: its one point is on the FRI input, and "no AIR evaluation at z occurs" ([protocol model](../phase5/protocol-model.md)). The fix changes the proof format and waits for approval.

**H2 verdict.** Confirmed in its conclusion and wrong in its mechanism.
- **Predicted:** a false identity agreeing on about d·n points, costing log₂(b/d) bits per query.
- **Found:** the attack substitutes the next row, which no low-degree test reads. Per-query security stays at or below 1 bit at every blowup and constraint degree.

### Stage 3b · Calculator

**Result: implemented.** The module is [crates/core/src/security.rs](../../crates/core/src/security.rs), and the command is `stark4 security`. No proof format, prover, verifier or transcript changed.

    cargo run --release --bin stark4 -- security MODE (fib N | vm SOURCE STEPS) \
        [--blowup B] [--queries Q] [--final-size F] [--grinding G] [--extension K]

MODE is v1, ext, extmp, deep, deepmp or mem. The command prints every term for the given statement, then one summary line for the largest statement the configuration accepts, where |D| = max_domain.

**What it prints.**

| Estimate | Terms | Status |
|---|---|---|
| **Headline:** the implemented protocol under unique decoding, with the 061 elementary query bound | Query (derived). Batching (published), or the v1 VM projection (derived). Each fold (published; derived in v1). ALI (derived). The memory product in mem and the DEEP mask in deep (derived). The hash term (assumption, Fiat–Shamir only) | Conditional |
| 050 path bound | The same terms with q·log₂(1/2 + ρ) as the query term. ext, extmp, deep and deepmp only | Conditional, AI review only |
| T1 ceiling | Fibonacci: the reserved-orbit rate. VM: 1/2 per query | A predicted rate. The attack was measured at b = 4 and n ≤ 64 on v1, ext and deep; other modes share an IOP with these or are unverified |
| Legacy | q·log₂ b + g | Does not hold here (T1) |
| DEEP-ALI projection | soundcalc's terms under unique decoding and Johnson | Published formulas for a protocol that is not implemented |

**Two soundness notions.**
- **Interactive:** −log₂ of the sum of every term except the hash term. It bounds one run of the interactive protocol with ideal commitments. Grinding does not enter it, because proof-of-work changes no acceptance probability.
- **Fiat–Shamir:** the minimum over all terms, each with its grinding added, including 128 bits for BLAKE3-256 collisions.
  - Taking the minimum over rounds is soundcalc's round-by-round convention.
  - The collision cap plays the role of `p3-security`'s commitment-collision term. soundcalc has none.
  - It assumes round-by-round soundness with these per-round errors, which nobody has proven for these protocols. An adversary that makes 2^t hash calls then succeeds with probability about 2^(t − bits).

**Premises checked.** An estimate whose premise fails prints "no applicable proven estimate" and the premise. No other bound is substituted.
- The degree lemma needs Step and All constraints of degree ≤ 2, and First, Last, Deadline and LinearStep constraints of degree ≤ 1. The calculator measures both degrees from the AIR itself, by restricting each residual to a random line.
- The elementary bound needs 0 < δ ≤ (1 − ρ)/2, and 2δ ≤ (1 − ρ)/2 for the v1 VM.
- In deep, 050 §3 needs only a common set larger than n. |S| ≥ (1 − δ)|D| > n already follows from δ ≤ (1 − ρ)/2.
- The path bound needs ρ < 1/2 and one of its four modes.
- The DEEP-ALI projection needs soundcalc's multi-point condition n + 2 < (1 − θ)|D|.

**Modelling choices,** for the critic:
- **Field terms at δ_U.** The batching and fold terms are evaluated at δ_U = (1 − ρ)/2, as soundcalc does. The derivations use a smaller δ, and these errors grow with δ, so this overstates them.
- **v1 folds.** v1 folds three columns with one shared β, so each fold term is multiplied by 3 (a union bound). That application is 061's own, so these terms and the v1 VM projection are labelled derived.
- **ALI is 1/|F_ch|, not L·C/|F_ch|.** Each constraint has its own independent weights, so the weights that cancel a failing constraint form a proper subspace.
- **The 050 path bound at any n and b.** F9 records values only at n = 4096, b = 4 and q = 32. The 050 derivation is symbolic in n and ρ, and the calculator applies its per-query form 1/2 + ρ everywhere.
- **A different batching charge.** 050 charges |D|/|E| for each correlated-agreement step (BCIKS20), in all (1 + (2+I)|D| − M_r)/|E| with I = 1 in deep. The calculator uses BCHKS25's (δ_U|D| + 1)/|E| per step. The two differ by up to log₂(1/δ_U), at most 2 bits, in terms above 100 bits.
  - **At n = 2¹².** No count changes.
  - **At the largest statements.** The field terms come within about one bit of 100, so the 100-bit counts depend on this choice. At n = 2¹⁸ and b = 16, 050's charge would raise the headline from 203 to 205 queries in ext and from 204 to 212 in deep, and the path bound from 122 to 123 and from 123 to 127.

**Evidence.**
- **Unit tests,** `cargo test -p stark-core --lib security`, 9 tests:
  - the H2 table;
  - the hand values for the field terms;
  - every one of the 480 soundcalc rows (next item), exact in floor bits. The 382 rows that carry a raw error also match it within a relative 10⁻¹²; the ALI, DEEP, total and m rows carry none;
  - the Johnson multiplicity rounding;
  - the premise checks, the labels and the flags for hypothetical parameters;
  - grinding, which changes only the Fiat–Shamir figures;
  - the residual-degree measurement.
- **The CLI** is covered by a test in [crates/cli/src/lib.rs](../../crates/cli/src/lib.rs).
- **soundcalc output.** [docs/results/061-soundcalc.csv](../results/061-soundcalc.csv) holds soundcalc's output for 14 configurations: Fibonacci and VM shapes, b from 2 to 32, n = 2¹² and 2²⁰, BabyBear^k with k = 1, 4 and 5, and one run with q = 100 and g = 16. It was produced by [scripts/security/soundcalc_check.py](../../scripts/security/soundcalc_check.py):
  - **Version:** soundcalc commit aa654545cf8ce168d08a585a0e05876580e8bb21 (2026-11-16, merge of PR #97), cloned outside the repository; Python 3.10.10.
  - **Command:** `python3 -I scripts/security/soundcalc_check.py /path/to/soundcalc > docs/results/061-soundcalc.csv`, run from outside the checkout. The script refuses any other soundcalc commit.

**Example,** `stark4 security ext fib 4096`, with the defaults b = 4 and q = 32:

| Term | Bits | Basis |
|---|---:|---|
| Query, 061 elementary | 8.42 | derived |
| Batching | 111.04 | published |
| Fold 1 of 10 (the weakest) | 112.04 | published |
| ALI | 123.63 | derived |
| Hash collision | 128 | assumption |
| **Interactive** and **Fiat–Shamir** | **8.42** | conditional |
| 050 path bound instead | 13.28 | conditional, AI review only |
| T1 ceiling | 21.71 | predicted; the attack was measured at b = 4, n ≤ 64 |
| Legacy | 64 | does not hold |
| DEEP-ALI, not implemented: unique decoding, Johnson | 21.70, 30.86 | published formulas |

**Deviations from the plan.**
- **Johnson.** The plan had a proven Johnson regime for the implemented protocols, with both soundcalc's and `p3-security`'s gaps. Johnson cannot help H2, because the optimal δ lies inside unique decoding. So the calculator applies Johnson only to the DEEP-ALI projection, through soundcalc's formulas.
- **p3-security.** Its Johnson and random-words numbers come from running `p3-security` itself in Stage 3c, not from a re-implementation.

### Stage 3c · Reference comparisons

**Result: the totals agree where the inputs match.** Every difference above 1 bit has an identified cause, so no stop criterion fired. No formula was adjusted to match a tool.

**What was compared.** No reference tool models the implemented protocols: they all assume an out-of-domain AIR check, which T1 shows our modes lack. So the comparison covers the DEEP-ALI projection: soundcalc's formulas, which the calculator reproduces row for row (Stage 3b), run against `p3-security` and `winter-air` on the same 14 configurations. These are estimates of one parameter set under different models. They say nothing about the security of Plonky3 or Winterfell proofs, and no equivalence between proof systems is claimed.

**Provenance.**

| Tool | Version | From | Run |
|---|---|---|---|
| soundcalc | commit aa654545cf8ce168d08a585a0e05876580e8bb21 | github.com/ethereum/soundcalc, cloned outside the repository | `python3 -I scripts/security/soundcalc_check.py CHECKOUT > docs/results/061-soundcalc.csv` |
| `p3-security` | =0.9.0-rc.2 | crates.io, through the cargo registry | `cd comparisons/security && cargo run --release > ../../docs/results/061-references.csv` |
| `winter-air`, with `winter-crypto` and `winter-math` | =0.13.1 | crates.io | the same harness |

[comparisons/security](../../comparisons/security/src/main.rs) is outside the workspace (root `exclude`) and was built offline from the cached crates. [scripts/security/compare.py](../../scripts/security/compare.py) prints the tables below from the two CSVs.

**How the parameters were mapped.**
- **`p3-security`:**
  - The FRI regime has log_blowup, q, log_final_poly_len = log₂(16/b), binary folds and the query grinding g.
  - The AIR has C constraints of degree d, one quotient chunk and `max_combo` 2.
  - Field bits are ⌊k·log₂ p⌋: 30, 123 or 154.
  - 2 batched functions, so that the (N − 1) factor of its power batching equals 1, the cost of our independent weights.
  - This is the assembly that `p3-uni-stark`'s `StarkSecurityParams` performs privately, written out.
- **`winter-air`** has no 31-bit field and no quartic extension.
  - BabyBear⁴ is modelled as f62 with a quadratic extension, 124 bits.
  - Batching of constraints and DEEP is linear, the folding factor is 2, and the remainder degree is 16/b − 1.
  - k = 1 and k = 5 have no model and are reported as unsupported.

**Totals,** in bits. soundcalc and Winterfell print floors; `p3-security` prints reals.

| Config | soundcalc unique | p3 unique | winterfell unique | soundcalc Johnson | p3 Johnson | winterfell Johnson | p3 random words | winterfell conjectured | p3 legacy |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| fib, n = 2¹², b = 4 | 21 | 21.69 | 21 | 30 | 31.98 | 31 | 62.73 | 63 | 64.00 |
| fib, n = 2¹², b = 8 | 26 | 26.56 | 26 | 47 | 47.98 | 47 | 94.36 | 95 | 96.00 |
| fib, n = 2¹², b = 16 | 29 | 29.20 | 29 | 63 | 63.98 | 62 | 107.00 | 123 | 107.00 |
| fib, n = 2¹², b = 2 | 13 | 13.27 | 13 | 14 | 15.98 | 15 | 31.09 | 31 | 32.00 |
| fib, n = 2²⁰, b = 4 | 21 | 21.70 | 21 | 30 | 31.98 | 31 | 62.73 | 63 | 64.00 |
| VM shape, n = 2¹², b = 4 | 21 | 21.69 | 21 | 30 | 31.98 | 31 | 62.73 | 63 | 64.00 |
| VM shape, n = 2²⁰, b = 4 | 21 | 21.70 | 21 | 30 | 31.98 | 31 | 62.73 | 63 | 64.00 |
| fib, b = 4, q = 100, g = 16 | 83 | 83.79 | 83 | 85 | 99.01 | 81 | 109.00 | 123 | 109.00 |
| fib, b = 4, k = 1 | 17 | 16.00 | n/a | −8 | 7.16 | n/a | 16.00 | n/a | 16.00 |
| fib, b = 4, k = 5 | 21 | 21.69 | n/a | 31 | 31.98 | n/a | 62.98 | n/a | 64.00 |
| fib, b = 16, k = 5 | 29 | 29.20 | n/a | 63 | 63.98 | n/a | 126.40 | n/a | 128.00 |

Also in the CSVs: k = 5 at b = 2, 8 and 32.

**Every difference above 1 bit, and its cause.**

| Difference | Size | Cause |
|---|---:|---|
| Every field term | p3 −0.63 bits at k = 4 (−0.91 at k = 1, −0.53 at k = 5); Winterfell +0.37 bits | Integer field bits. `p3-security` takes ⌊k·log₂ p⌋, which is 123 at k = 4, and Winterfell's model has 124, against log₂ p⁴ = 123.63. |
| Unique-decoding batching: soundcalc 111.04, p3 109.00 | 2.04 | The 0.63 above, plus log₂(1/δ_U) = 1.42. p3 and Winterfell charge \|D\|/\|F\|, as BCIKS20 does. soundcalc charges (δ_U·\|D\| + 1)/\|F\| (BCHKS25 Cor. 1.4). |
| Unique-decoding query: soundcalc 21.70, p3 21.69 | < 0.02 | The query rate (1 + ρ)/2 against (1 + (n + 2)/\|D\|)/2. |
| Johnson totals: soundcalc 30, p3 31.98, Winterfell 31 at b = 4 | 1 to 2 | Each tool chooses the Johnson multiplicity m differently. soundcalc fixes the gap η = max(ρ/20, √ρ/100), which gives m = 20 at b = 4. p3 searches m up to 1000 for the best total, which here is m = 1000, so its query rate approaches √ρ. Winterfell searches its own range. The three also use different theorems for the batching term: BCHKS25 Thm 4.2 (soundcalc), the DKT26 line count (p3) and ePrint 2024/1553 Thm 2 (Winterfell). |
| Johnson ALI and DEEP: soundcalc 114.72 and 104.30; p3 109.45 and 99.03 | 5.27 | The list size L: soundcalc's 1/(2η√ρ) = 80, against p3's (m + ½)/√ρ ≈ 2001 at m = 1000. That is log₂(2001/80) = 4.64 bits, plus the 0.63 field bits. |
| Johnson batching: soundcalc 85.42, p3 75.69 | 9.74 | The theorem and the multiplicity m. L does not enter. soundcalc uses BCHKS25 Thm 4.2, 2(m+½)⁵\|D\|/(3ρ^1.5)/\|F\|, at m = 20. p3 uses the DKT26 Thm 5.12 line count, 8\|D\|(m+½)³/(3ρ⁻)/2¹²³ with ρ⁻ = (n − 1)/\|D\|, at m = 1000. At equal m the line count is smaller by (m+½)²/(4√ρ), 7.72 bits at m = 20. p3's larger m costs it 3·log₂(1000.5/20.5) = 16.83 bits. With the field bits: 16.83 + 0.63 − 7.72 = 9.74. |
| q = 100 with g = 16, Johnson: soundcalc 85, p3 99.01, Winterfell 81 | 14 to 18 | With a strong query term p3 lowers m until batching and query balance at 99 bits. soundcalc's fixed gap leaves its batching term at 85. Winterfell's list-decoding term has a \|D\|² factor. |
| k = 1, Johnson: soundcalc −8, p3 7.16 | none | Over the 31-bit base field, soundcalc's fixed gap gives a batching error above 1, a vacuous bound. p3's search finds 7 bits. |
| Conjectured and legacy at b = 16: p3 107.00; Winterfell 123 and the q·log₂ b figure of 128 | 16 to 21 | p3 keeps its field terms (about 107 to 109 bits at 123 field bits) in these reports. Winterfell's conjectured formula is min(field bits, q·log₂ b) − 1. |

**What the tools would say about the implemented protocols.** Applied to ext at b = 4 and q = 32, all three report 21 bits (unique decoding), 30 to 32 bits (Johnson) and 63 to 64 bits (conjectured and legacy). T1's attack is predicted to succeed with probability 2^−21.71 against that protocol. So the Johnson and conjectured figures are false for it, and the unique-decoding figure is exactly the attack's ceiling, with no margin. The derived headline is 8.42 bits. Using a DEEP-ALI estimator on a protocol without an out-of-domain AIR check misapplies its theorems. This is why the calculator prints "no applicable proven estimate" rather than borrow one.

### Stage 3d · Parameters and costs

**Result.** The implemented protocols can reach 100 bits under the headline bound today. That takes 202 queries at b = 16, 186 at b = 32 or 178 at b = 64. Proofs are then about 2 MB at each of these blowups, and b = 16 proves fastest. 128 bits needs a larger challenge field: no setting reaches it with BabyBear⁴. With BabyBear⁵, a format change, the headline reaches 128 bits with 237 queries at b = 32 or 228 at b = 64, within today's limit of 256.

**Labels.** Every number below is one of:
- **measured:** one run on this machine;
- **analytical:** computed by the calculator;
- **extrapolated:** scaled from a measurement;
- **unsupported:** no implementation exists.

No historical benchmark was rerun.

**Sweep (analytical),** [docs/results/061-parameters.csv](../results/061-parameters.csv), with `cargo run --release --example security_sweep -- parameters`.
- **Coverage.** 4,000 rows:
  - estimates: the 5 named in the tables below;
  - modes and AIRs: v1, ext, deep and mem on Fibonacci and the VM;
  - n: 2¹² and the largest statement each blowup accepts (max_domain/b);
  - b = 4, 8, 16, 32 and 64. Above 16, final_size rises to b, because StarkConfig requires blowup ≤ final_size. Both are parameters, not format changes;
  - k = 4 and 5 (1 for v1);
  - targets of 100 and 128 bits.
- **Two notions.** At g = 0 each row is computed under both the interactive notion and the Fiat–Shamir figure. Grinding changes only the Fiat–Shamir figure, so the rows with g = 16 and g = 20 use that figure alone.
- **Method.** Each row gives the fewest queries, up to 1024, that reach the target under its notion. extmp and deepmp have the same terms as ext and deep.

**Fewest queries for 100 bits** with BabyBear⁴ challenges, interactive, at n = 2¹². The largest accepted statements are in parentheses where they differ. More than 256 queries is not valid today.

| Estimate | b = 4 | b = 8 | b = 16 | b = 32 | b = 64 |
|---|---:|---:|---:|---:|---:|
| **Headline**, ext or mem | 381 (382–384) | 241 (243) | **202 (203)** | 186 (186–187) | 178 (179) |
| Headline, deep | 381 (385) | 241 (245) | 202 (204) | 186 (188) | 178 (181) |
| 050 path bound, ext | 241 (242) | 148 (149) | 121 (122) | 110 (111) | 105 (106) |
| 050 path bound, deep | 241 (244) | 148 (150) | 121 (123) | 110 (112) | 105 (107) |
| T1 ceiling, Fibonacci: at least | 148 | 121 | 110 | 105 | 103 |
| T1 ceiling, VM, basic attack: at least | 100 | 100 | 100 | 100 | 100 |
| DEEP-ALI, unique decoding (not implemented) | 148 (149) | 121 (122) | 110 (111) | 105 (106) | 103 |
| DEEP-ALI, Johnson with soundcalc's gap | cap 84.4 (76.4) | cap 79.3 (72.3) | cap 74.5 (68.5) | cap 70.3 (65.3) | cap 67.8 (63.8) |

The headline's per-query acceptance tends to 2/3 as b grows, so at least 171 queries are needed at any blowup. The counts at the largest statements depend on the batching charge (Stage 3b, modelling choices).

**Fewest queries for 128 bits** with BabyBear⁵ challenges (a format change), interactive.

| Estimate | b = 4 | b = 8 | b = 16 | b = 32 | b = 64 |
|---|---:|---:|---:|---:|---:|
| **Headline**, ext, deep or mem | 487 (487–488) | 309 | 258 | **237 (237–238)** | 228 |
| 050 path bound, ext or deep | 309 | 189 | 155 | 141 | 134 (135) |
| T1 ceiling, Fibonacci: at least | 189 | 155 | 141 | 134 | 131 |
| DEEP-ALI, unique decoding | 189 | 155 | 141 | 134 (135) | 131 |
| DEEP-ALI, Johnson | cap 108.8 (100.8) | cap 106.3 (99.3) | cap 103.7 (97.7) | cap 101.2 (96.2) | cap 98.7 (94.7) |

**What no setting reaches.**
- **128 bits with BabyBear⁴.** The field terms cap the headline and the path bound at 110.0 bits (b = 4) down to 105.7 (b = 64) at n = 2¹², and at about 101.7 to 102.0 at the largest statements. The ALI term alone is 2^−123.6.
- **v1.** Its base-field terms cap it at 16.7 bits at n = 2¹² and b = 4, 8.7 at the largest statements, and lower at larger blowups. Within today's limits it never exceeds 27.8 bits, which it reaches at n = 2.
- **DEEP-ALI with Johnson** reaches 100 bits only with BabyBear⁵: q = 102 at b = 4, 68 at b = 8, 51 at b = 16 or 41 at b = 32, and at the largest statements only at b = 4 (q = 103).

**Grinding** changes only the Fiat–Shamir figure. It changes no acceptance probability of one interactive run. Under that figure the headline's 100-bit count at b = 16 falls from 202 to 169 with g = 16 and to 161 with g = 20. With BabyBear⁵ the 128-bit count falls from 258 to 226 and 218. No proof-of-work exists here, so grinding is a format change, and the Fiat–Shamir figure assumes round-by-round soundness.

![Bits against queries](../results/061-bits.svg)

The chart is drawn by `python3 -I scripts/security/chart.py docs/results/061-bits.csv docs/results/061-bits.svg` from `cargo run --release --example security_sweep -- series`. Two features stand out:
- **The DEEP-ALI unique-decoding line lies on the T1 ceiling** until its field terms bind. Its per-query rate (1 + ρ)/2 equals the rate the reserved-orbit attack approaches. The coincidence affects the implemented protocol only as an upper bound.
- **The headline climbs at half the slope of the ceiling**, 0.50 against 0.91 bits per query. That gap is the price of the conservative elementary bound, which no external expert has reviewed.

**Costs, measured:** [docs/results/061-costs.csv](../results/061-costs.csv), from `cargo run --release --example security_sweep -- costs`.
- **Setup.** Apple M1 Pro with 16 GB, release build, no Metal, mode ext, n = 2¹², final_size = max(16, b). Each proof was verified. Each time is one wall-clock run after a warm-up, not a benchmark. The rerun in Stage 4 reproduced every earlier proof size exactly, and its times replace the earlier ones.
- **The VM statement** is the [phase4 example](../../examples/phase4.rs) loop: 43 columns and 81 constraints.

| b | q | Reaches, interactive | Fibonacci bytes | VM bytes | Fibonacci ms | VM ms |
|---:|---:|---|---:|---:|---:|---:|
| 4 | 32 | Today's default: 8.42 bits headline | 249,000 | 264,743 | 16.7 | 66.6 |
| 4 | 241 | 100 bits, path bound | 1,872,512 | 1,991,083 | 17.1 | 67.0 |
| 8 | 148 | 100 bits, path bound | 1,311,112 | 1,383,927 | 33.9 | 139.1 |
| 8 | 241 | 100 bits, headline | 2,134,720 | 2,253,291 | 34.1 | 136.1 |
| 16 | 121 | 100 bits, path bound | 1,211,408 | 1,270,939 | 66.8 | 275.2 |
| 16 | 202 | 100 bits, headline | 2,022,056 | 2,121,439 | 67.3 | 279.2 |
| 32 | 110 | 100 bits, path bound | 1,196,360 | 1,250,479 | 136.1 | 557.6 |
| 32 | 186 | 100 bits, headline | 2,022,632 | 2,114,143 | 132.2 | 551.0 |
| 64 | 105 | 100 bits, path bound | 1,232,720 | 1,284,379 | 269.3 | 1,130.4 |
| 64 | 178 | 100 bits, headline | 2,089,448 | 2,177,023 | 264.7 | 1,147.7 |
| 16 | 256 | The largest q allowed | 2,562,488 | 2,688,439 | 66.8 | 274.8 |

The CSV also has q = 32 and q = 256 at every blowup.
- **Size.** Proofs grow by 7.8 KB per query at b = 4 and by 11.7 to 12.2 KB at b = 64, because Merkle paths get longer.
- **Time.** Prover time roughly doubles with each doubling of b, and barely depends on q at this size.
- **Cheapest 100-bit setting, headline.** b = 16 with q = 202 and b = 32 with q = 186 give the same size, about 2.0 MB for Fibonacci and 2.1 MB for the VM. b = 32 takes twice as long, so b = 16 is the cheapest measured choice. That is 8 times today's default proof, for a bound that is still conditional.
- **Cheapest 100-bit setting, path bound.** b = 32 with q = 110 gives about 1.2 MB, 4.8 times today's default proof.

**Estimates, not measured.**
- **Grinding (analytical).** 2¹⁶ BLAKE3 calls take about 5.6 ms and 2²⁰ about 90 ms, at the measured 85 ns per call on one thread. No proof-of-work code exists.
- **BabyBear⁵ (analytical).** Each extension element grows from 16 to 20 bytes and the digests do not grow, so proofs grow by less than 25%. This is an upper bound, not a measurement.
- **Larger statements (extrapolated).** Prover time scales with |D|·log|D|. From the b = 16 runs, the largest accepted statement (n = 2¹⁸) would take about 6 s for Fibonacci and 25 s for the VM. Not measured.
- **DEEP-ALI: unsupported.** No implementation exists, so there are no proof sizes or times.

**Hypotheses.**
- **H1. Confirmed as formulas, superseded for the implemented protocols.**
  - At ρ = 1/4 and q = 32, FRI's query term gives 21.70 bits under unique decoding, 30.86 under Johnson (soundcalc's gap) and 64 under the legacy heuristic, as predicted.
  - But those are the query terms of a DEEP-ALI protocol. For the implemented protocols, T1 shows that no analysis gives more than 21.71 bits, and the derived headline is 8.42.
- **H3. Confirmed.**
  - **v1 Fibonacci.** Its weakest base-field term, the first fold, is 17.7 bits at n = 2¹² and 9.7 bits at 2²⁰, at b = 4. Together the fold terms cap the interactive estimate at 16.7 and 8.7 bits.
  - **v1 VM.** Its projection term alone is 18.3 and 10.3 bits. With the folds the cap is 16.3 and 8.3 bits.
  - These caps do not depend on q, and larger blowups lower them. In practice the query term binds first: 4.0 bits at q = 32.
- **H4. Confirmed.** With BabyBear⁴ the unique-decoding field terms cap any estimate at about 110 bits (b = 4, n = 2¹²) down to about 102 bits (the largest statements), and Johnson batching caps the DEEP-ALI projection at 64 to 84 bits. 128 bits therefore needs a larger field. With BabyBear⁵ the unique-decoding field terms reach about 140 bits, and the headline reaches 128 bits within today's query limit at b = 32 or 64. Johnson with soundcalc's gap still caps at 95 to 109 bits.

### Stage 4 · Validation

Run on 2026-12-15 on an Apple M1 Pro with 16 GB, once before the [critic's fixes](#critic-review) and again on the final tree. The table gives the final run. The fixes changed the calculator, the CLI and the sweep, and no prover, verifier, transcript or proof format.

No test was weakened or removed. Two tests were added: `grinding_counts_only_in_fiat_shamir` and `measures_residual_degrees`. Two assertions about deep at b = 2 changed with finding 14, because they encoded the stricter premise. They now check the source's premise, and the path bound's refusal at b = 2 is still tested. The first run had 113 and 119 tests, all passing.

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Pass |
| `cargo check --workspace --all-targets` | Pass, no warnings |
| `cargo test --workspace` | 115 passed, 0 failed, 0 ignored |
| `cargo test --workspace --release` | 115 passed |
| `cargo test --workspace --all-features` | 121 passed |
| `cargo test --workspace --release --all-features` | 121 passed |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Pass |
| Calculator and CLI tests | 9 and 1 passed, in each of the four test runs |
| `cd formal && lake build && bash verify.sh` | Pass. All 68 declarations use only `propext`, `Classical.choice` and `Quot.sound`. `lake` was not on PATH, so the Lean 4.19.0 release binaries (commit 6caaee842e94) already in `target/lean5b` were put on PATH, as [formal/README.md](../../formal/README.md) allows. 061 changed nothing in `formal/` |
| Data | The parameter, series, soundcalc (at aa65454) and reference CSVs and the chart regenerate byte for byte. The cost CSV reproduces every proof size. Prove times moved by a median of 3.3% and at most 11.0%, and the BLAKE3 rate is 86 ns instead of 85 |
| Proof compatibility | With the final binary, ext, extmp, deep and deepmp reproduce the [060 fixture](060-vm-memory.md) SHA-256 hashes exactly, and every proof verifies. 061 changed no prover, verifier, transcript or proof format |
| Links | Every relative link and anchor in the changed Markdown files resolves |

### Reproduction

From the repository root. With the binaries already built, the four tests took 5 s and the data commands 14 s on the M1 Pro. The data commands overwrite the files in `docs/results`, so `git diff --stat docs/results` then shows what changed. Only the cost file should change, in its times and its BLAKE3 rate.

```sh
# Calculator, CLI and the Stage 2 and 3a evidence
cargo test -p stark-core --lib security
cargo test -p stark-cli security_reports
cargo test --release --test transcript_replay
cargo test --release --test query_point_attack -- --nocapture
cargo run --release --bin stark4 -- security ext fib 4096
cargo run --release --bin stark4 -- security ext vm examples/programs/fibonacci.asm 54

# Sweep, chart and costs (Stage 3d)
cargo run --release --example security_sweep -- parameters > docs/results/061-parameters.csv
cargo run --release --example security_sweep -- series > docs/results/061-bits.csv
python3 -I scripts/security/chart.py docs/results/061-bits.csv docs/results/061-bits.svg
cargo run --release --example security_sweep -- costs > docs/results/061-costs.csv

# References (Stage 3c), with soundcalc cloned outside the repository
git clone https://github.com/ethereum/soundcalc /path/to/soundcalc
git -C /path/to/soundcalc checkout aa654545cf8ce168d08a585a0e05876580e8bb21
python3 -I scripts/security/soundcalc_check.py /path/to/soundcalc > docs/results/061-soundcalc.csv
(cd comparisons/security && cargo run --release > ../../docs/results/061-references.csv)
python3 -I scripts/security/compare.py docs/results/061-soundcalc.csv docs/results/061-references.csv
```

## Critic review

**Reviewer:** a fresh-context Claude subagent with read access to the repository and no shared conversation. It edited no files · **Date:** 2026-12-15 · **Brief:** show that the transcript audit missed an event, that a term's formula is misapplied, or that a bound, comparison or claim is wrong.

The agent rechecked each finding against the code, the sources or the data before responding. Line references are to this file before the fixes.

| # | Finding | Response | Status |
|---|---|---|---|
| 1 | **Error.** Stage 3c attributed the Johnson batching gap to the list size L. L enters only ALI and DEEP. | Confirmed from the `p3-security` source: its batching term is the DKT26 line count 8\|D\|(m+½)³/(3ρ⁻), with no L. The row is split. ALI and DEEP differ by 5.27 bits through L and the field bits. Batching differs by 9.74 bits: 16.83 from m = 1000 against 20 and 0.63 from field bits, less 7.72 from the stronger theorem. | fixed |
| 2 | **Error.** Grinding was subtracted inside the interactive sum, which claims to bound one interactive run. | Confirmed: proof-of-work changes no acceptance probability. Each term now carries its grinding separately, and grinding counts only in the Fiat–Shamir figures, the ceiling's included. The sweep gives g > 0 rows under the Fiat–Shamir figure only. The headline's count with g = 20 at b = 16 is still 161, now as a Fiat–Shamir count. New test `grinding_counts_only_in_fiat_shamir`. | fixed |
| 3 | **Error.** T5 said v1 is capped "lower elsewhere", but small n gives more: 18.73 bits at n = 1024 and 20.74 at 256. | Confirmed with the CLI. Within today's limits v1 peaks at 27.8 bits, at n = 2. T5 and the README now say "below 17 bits from n = 2¹² up, and below 28 at any size". | fixed |
| 4 | **Error.** "No total changes" under 050's batching charge is false at the largest statements. | Confirmed by hand: there the field terms are within a bit of 100. With 050's charge the 100-bit counts at n = 2¹⁸ and b = 16 become 205 and 212 for the headline (ext, deep), and 123 and 127 for the path bound. Stage 3b and T5 now state this sensitivity. | fixed |
| 5 | **Gap.** The degree lemma's premise "degree ≤ 2" is not enough. First, Last, Deadline and LinearStep factors add degree n − 1, so a quadratic constraint there gives 3n − 2. | Confirmed from the composition factors in `quartic.rs`. The lemma now states the per-scope inventory. `Shape` gained `boundary_degree`, and the headline and path bound refuse any AIR that breaks the inventory. The new `degrees()` measures both degrees from any AIR's residuals on a random line. The CLI and the sweep use it, and its tests confirm 2 and 1 for the VM and mem, and 1 and 1 for Fibonacci. No printed number changed. | fixed |
| 6 | **Gap.** The heading "from published theorems only" hides the local steps, and T2 and T5 omit premises: the degree lemma, the ALI step, the case split, 050 §3's AI-only review, and M5 and M6 for mem. | Confirmed. The heading now names the local steps. T2 lists every premise, and T5 inherits them. | fixed |
| 7 | **Gap.** T1 and the calculator called the ceiling "measured" at every n and b, but every run was at b = 4 with n ≤ 64. The VM's basic attack costs exactly 1 bit per query, not "below 1 bit". | Confirmed from the test configuration. T1's status now separates measured from predicted parameters. The calculator labels every ceiling a predicted rate and says where it was measured. The text now says "at most 1 bit". | fixed |
| 8 | **Gap.** The sweep stopped at b = 16. StarkConfig accepts b = 32 with final_size = 32, where BabyBear⁵ reaches 128 bits with 237 queries, so "q = 258, above the limit of 256" was wrong. | Confirmed. `stark4 security` gained `--final-size`. The sweep now covers b = 32 and 64, with final_size = b, and costs were measured there. The headline reaches 100 bits with 186 queries at b = 32 and 178 at b = 64. Proofs at b = 32 are the same size as at b = 16 and take twice as long. With BabyBear⁵ it reaches 128 bits with 237 queries at b = 32 and 228 at b = 64. Stage 3d, T5, T6, the README and the conclusions are restated. | fixed |
| 9 | **Nit.** p3 and Winterfell charge \|D\|/\|F\| for unique-decoding batching, not (\|D\| + 1)/\|F\|. | Confirmed; no numeric effect. | fixed |
| 10 | **Nit.** "p3 −0.63 bits" holds only at k = 4: −0.91 at k = 1 and −0.53 at k = 5. | Confirmed. | fixed |
| 11 | **Nit.** soundcalc has no collision term. It uses the hash size only for proof size. | Confirmed in the soundcalc source. The minimum over rounds is soundcalc's convention, and the collision cap now cites `p3-security`'s commitment-collision term. | fixed |
| 12 | **Nit.** 98 of the 480 soundcalc rows carry no raw error, so "within a relative 10⁻¹²" applies to 382. | Confirmed: ALI, DEEP and total in 28 rows each, and m in 14. T4 and Stage 3b are corrected. | fixed |
| 13 | **Nit.** The κ note said a false identity agrees with "the committed composition". The lemma bounds agreement between R and the decoded G. | Confirmed. The module documentation is corrected. | fixed |
| 14 | **Nit.** The deep premise δ ≤ 1/2 − ρ is stricter than 050 §3, which needs only \|S\| > n. | Confirmed: δ ≤ (1 − ρ)/2 already gives \|S\| > n. The calculator now applies the source's premise, so deep at b = 2 gets an estimate of about 0 bits instead of none. Two test assertions that encoded the stricter premise now check this. The path bound's refusal at b = 2 is still tested. | fixed |
| 15 | **Nit.** The v1 projection and the v1 three-column fold terms were labelled published, though 061 derives their application. | Confirmed. Both are now derived, with sources that say so. | fixed |

**Checked and found correct by the critic:**
- the degree lemma for every implemented AIR;
- ALI at 1/|F_ch|;
- the case split and its optimum (2+κ)/3;
- the v1 bounds;
- deep through 050 §3, and mem's columns and ordering;
- the path bound for b ≥ 4;
- the reserved-orbit formula;
- the soundcalc mirror;
- every Stage 2 transcript check and fault run;
- the other Stage 3c rows;
- the Stage 3d counts and costs.

**After the fixes.** The [validation](#stage-4--validation) was rerun on the fixed tree. No finding is open.

## Conclusions

These conclusions take the critic review above into account.

### What 061 establishes

1. **No transcript gap (T3).** Every mode binds its statement, parameters and prover messages before the challenges that depend on them. A code audit and an independent replay with 115 fault runs support this.
2. **The in-domain AIR check is a soundness weakness of every mode (T1).** A next-row substitution attack was measured at b = 4 on v1, ext and deep (Fibonacci) and on ext (VM). Its construction predicts the same rates at other sizes. It limits what any analysis can show: about q·log₂(2/(1+ρ)) bits for Fibonacci, 21.7 at the defaults, and q bits for the VM under the basic attack. The legacy q·log₂ b, 64 bits at the defaults, is false for every measured mode.
3. **A calculator with stated premises (T4).** It prints each term with its formula, source and basis, and prints no estimate when a premise fails. For the DEEP-ALI projection it reproduces soundcalc on all 480 rows tested, and it agrees with `p3-security` and `winter-air` up to identified causes.
4. **The measured cost of larger parameters (T6).** Proofs at the 100-bit headline setting are about 8 times today's.

### What remains conditional

- **The headline (T2),** the 061 elementary bound. It is a local derivation, reviewed only by the agent and one fresh-context AI critic. Its premises:
  - unique-decoding correlated agreement (BCIKS20 Theorem 1.7, BCHKS25 Corollary 1.4), applied to our words as F8 maps it;
  - FRI query soundness;
  - its local steps: the degree lemma with its per-scope inventory, the ALI step and the case split;
  - for deep, 050 §3, which has had AI review only;
  - for mem, M5 and M6.
- **The 050 path bound.** Its derivation is informal (F9) and has had AI review only.
- **The sweep (T5).** Every count inherits the premises above.
- **Every Fiat–Shamir figure.** Each assumes round-by-round soundness with the listed per-round errors, which nobody has proven for these protocols, and 128-bit collision resistance for BLAKE3-256.
- **The DEEP-ALI projection.** Its formulas are published, but for a protocol this repository does not implement.

### What remains unknown

- **The gap between the bounds and the attack.** This is the open research question of Dragan's decision 4. At the defaults, ext Fibonacci has between 8.42 bits (headline, conditional) and 21.71 bits (attack ceiling).
  - The attack passes a query with probability (1+ρ)/2.
  - The bounds allow (2+κ)/3, or 1/2 + ρ under the path bound.
  - Whether a better attack exists, or a better bound, needs a new argument. It is deferred to a future mathematical experiment.
- **The VM ceiling.** Whether a reserved-orbit refinement raises the VM attack above 1/2 per query.
- **The attack on v1 VM and mem.** It was not run, so those modes are marked unverified. extmp and deepmp run the same IOP as ext and deep.
- **The Johnson regime** for the implemented protocols. It was not analyzed, because the elementary bound's best δ lies inside unique decoding.
- **Fiat–Shamir.** Round-by-round soundness of these protocols, Fiat–Shamir security in the random-oracle model and computational binding of the commitments (L3).

### Which assumptions need independent review

1. The elementary bound: the per-scope degree lemma, the ALI step, the per-query bounds (2+κ)/3 and (5+κ)/6, and the choice of δ*.
2. The mapping of the correlated-agreement theorems' hypotheses to our words and domains (F8), and the evaluation of the field terms at δ_U.
3. The 050 path bound (F9), and 050 §3 for deep.
4. The ALI term 1/|F_ch| for independent weights, and v1's union bound over three columns.
5. The deep mask term and the mem product term 3n/p⁴ (M5).
6. Whether the premise checks are the right premises.

Only the agent and AI reviewers have checked these, and no external expert has. None of them can support a security claim before an external review.

### What the calculator can and cannot establish

- **It can:**
  - evaluate cited or derived formulas for given parameters, reproducibly;
  - show which term binds;
  - refuse an estimate whose premises fail;
  - show what a parameter change buys and costs;
  - reproduce soundcalc's DEEP-ALI terms.
- **It cannot:**
  - prove that a formula applies to the code. T1 was found by reading the verifier, not by the calculator;
  - find implementation bugs or missing checks;
  - turn a conditional derivation into a proof;
  - give a Fiat–Shamir guarantee without round-by-round soundness;
  - compare the security of different proof systems.

### The limits of formal verification

- **What Lean covers.** The Lean project proves lemmas about FRI folding, backward recovery and one DEEP mask, in a model (F4 to F7).
- **What it leaves out.** The model contains no AIR identity check, no transcript, no concrete domains and no Rust code (L4). So a passing Lean build says nothing about T1, T2 or the calculator.
- **Why it missed T1.** The model could not have caught T1, because the weakness is in a check the model leaves out.
- **What the calculator's tests check.** Only its arithmetic, against soundcalc. The theorems behind the formulas are untested.

### Why DEEP-ALI is a separate experiment

- **What it would fix.** T1 exists because the AIR identity is compared with the trace only at points of D. DEEP-ALI compares them at a random point z outside D. There, a false identity of low degree holds only with probability about its degree over |E|.
- **What the reference tools assume.** All three assume DEEP-ALI. Under their published formulas, the same parameters would give 21.7 bits (unique decoding) and 30.9 bits (Johnson) at the defaults. They would reach 100 bits at b = 16 with q = 110 instead of 202. These are formulas for a protocol that is not implemented here, not results for this prover.
- **Why it is out of scope.** DEEP-ALI changes the proof format, transcript, prover and verifier, which Dragan's decision 1 excludes from 061. It needs its own transcript audit, tests, critic and claims.
- **The `deep` mode is not DEEP-ALI.** Its out-of-domain claim serves FRI. Its AIR check is still at points of D, which is why the attack works on it.

## Claims added/changed

The full text of each entry is in [docs/claims.md](../claims.md#security-analysis-061). This table summarizes it.

| ID | Claim | Status | Evidence | Falsified by |
|---|---|---|---|---|
| T1 | Every mode checks the AIR only at in-domain query points. A measured attack passes each query with probability 1/2, or about (1+ρ)/2 for Fibonacci, capping Fibonacci at 21.7 bits at the defaults. Added in Stage 3a. Changed: the status now separates the measured parameters from the predicted ones. | measured at b = 4 and n ≤ 64; predicted elsewhere | [H2](#h2-air-checked-only-at-query-points), [attack tests](../../tests/query_point_attack.rs) | A rerun that does not reproduce the rates or the accepted forgeries |
| T2 | The 061 elementary bound and the 050 path bound under the in-domain check. Changed: the review status, and premises added for the local steps, deep and mem. | conditional; premises listed | [H2](#h2-air-checked-only-at-query-points) | An error in the derivation, or an attack that beats a bound |
| T3 | No transcript gap in any mode. Added. | measured | [Stage 2](#stage-2--transcript-audit) | A value used before it is bound, or a fault run that authenticates |
| T4 | The calculator reproduces soundcalc on 480 rows, in floor bits, and in raw error on the 382 rows that carry one. Every difference above 1 bit from `p3-security` and `winter-air` has an identified cause. Added. | measured | [Stage 3b](#stage-3b--calculator), [Stage 3c](#stage-3c--reference-comparisons) | A row not reproduced, or a cause that does not account for its difference |
| T5 | Under the headline, 100 bits takes 202, 186 or 178 queries at b = 16, 32 or 64, and 121, 110 or 105 under the path bound. No estimate reaches 128 bits with BabyBear⁴. BabyBear⁵ reaches it with 237 or 228 queries at b = 32 or 64. v1 stays below 17 bits from n = 2¹² up. Added. | conditional (analytical) | [Stage 3d](#stage-3d--parameters-and-costs) | A rerun with other counts, or an error in a term |
| T6 | The 100-bit headline setting makes proofs about 8 times larger. b = 16 and b = 32 give the same size, and b = 16 proves twice as fast. Added. | measured (one run each) | [costs](../results/061-costs.csv) | A rerun with other byte counts |
| L2 | Changed: 061's estimates are conditional too, and T1 caps them. | limitation | — | — |
| L3 | Changed: the audit (T3) is not a reduction, and the Fiat–Shamir figure assumes round-by-round soundness. | limitation | — | — |
| M8 | Changed: mem has conditional per-term estimates, and its attack ceiling is unverified. | limitation | — | — |
| F9 | Changed: the last value is the path bound (T2), and it is consistent with the T1 attack. | conditional | — | — |

## Explained for Dragan

**What we asked.** How many bits of soundness does each proof mode have at the defaults? Does each mode's transcript hash everything before the challenges that depend on it?

**What we found.**
- **The transcripts are fine (T3).** Every mode hashes its statement, parameters and commitments in the right order.
- **The AIR is checked only at query points (T1).** At a query x the verifier opens three rows. It opens x and −x for FRI, and it opens x and ωx for the AIR check. Nothing tests that the ωx row lies on a low-degree polynomial. A Merkle path only shows that it was committed. A cheater therefore splits the domain into good and bad points:
  - **at good points** it stores an honest-looking low-degree row;
  - **at bad points** it stores whatever makes the previous good point's transition hold.

  A query at a good point sees a low-degree row, so FRI passes, and a convenient next row, so the AIR passes. A query at a bad point fails. Each query therefore passes with probability 1/2, whatever the blowup. The attack was run, and it forged proofs of false statements with 8 queries.
- **The numbers at the defaults,** ext Fibonacci with b = 4 and q = 32:

  | Number | Bits | What it is |
  |---|---:|---|
  | Headline, 061 elementary bound | 8.42 | A lower bound, if its derivation and premises hold |
  | 050 path bound | 13.28 | A lower bound with more premises, reviewed by AI only |
  | T1 ceiling | 21.71 | An upper bound: the attack is predicted to succeed with probability 2^−21.71 |
  | Legacy q·log₂ b | 64 | False here: it exceeds the ceiling |

  The truth lies between 8.42 and 21.71 bits. Where exactly is an open question.
- **100 and 128 bits.** Under the headline, 100 bits needs about 180 to 200 queries at blowups 16 to 64, with proofs about 8 times larger (T5, T6). 128 bits is out of reach with BabyBear⁴ challenges. With a degree-5 extension, a format change, it needs 228 to 237 queries at b = 32 or 64. The random constraint weights can cancel a failing constraint with probability up to 1/|E| = 2^−123.6, and more queries cannot change that.
- **The calculator** prints every term with its source, and prints nothing when a premise fails. It matches the reference tools wherever they model the same thing, which is the DEEP-ALI protocol we do not implement (T4).

**Why it matters.** The tools the field uses would print 21 to 64 bits for our parameters, because they assume an out-of-domain AIR check. For our protocols the 64 is false and the 21.7 is a ceiling. The fix, DEEP-ALI, is clear but changes the proof format, so it is a separate experiment.

**What it does not show.**
- **No security level.** Every lower bound is conditional, and no external expert has checked one.
- **No fix.** The weakness is still there. DEEP-ALI is the next step.
- **No formal verification of the code** (L4), and no zero-knowledge.
- **No proof that BLAKE3 behaves like a random oracle,** and no proof of round-by-round soundness, which the Fiat–Shamir figures assume.

**Background.** The rest of this section explains what goes beyond trace → polynomial, low degree, FRI folding, Merkle trees, Fiat–Shamir, the quotient C/Z, the DEEP point z and memory via a sorted table and grand product. The [learning notes](../learning/061-soundness.md) go further, with worked examples for 13 topics.

**What "bits of security" means.** A cheating prover tries to make the verifier accept a false statement. The soundness error ε is the best probability of success. We say the system has λ bits when ε ≤ 2^−λ.

After Fiat–Shamir, the cheater can recompute the hash-derived challenges as often as it likes, by changing something it committed to. So the practical reading is that a cheater needs about 2^λ hash evaluations to get lucky once. 21.7 bits is about 3.4 million tries. If one try cost one BLAKE3 call (85 ns here), that would take under a second. If it cost a whole proof (17 ms at 4,096 rows), it would take about 16 hours on one core. That is an illustration, not a measured attack.

The protocol has rounds: the trace, the constraint weights, each FRI fold and the queries. Each round has its own error, and the cheater can retry the weakest one. So the headline number is the minimum over rounds. This is called round-by-round soundness. ArkLib states the step from round-by-round soundness to Fiat–Shamir soundness as a Lean theorem; 061 does not check its axioms.

**How far a word is from the code.** A committed column is just a table of |D| values. Its distance δ is the fraction of positions you would have to change to make it a polynomial of degree below n. The rate is ρ = n/|D|, which is 1/4 for us.

Three radii matter:
- **Unique decoding, (1−ρ)/2 = 0.375.** Below this, at most one polynomial is that close.
- **Johnson, 1−√ρ = 0.5.** Below this, only a short list of polynomials is that close.
- **Capacity, 1−ρ = 0.75.** This is the limit.

**The query term.** If a committed word is δ-far, one random query catches it with probability about δ, so q queries all miss with probability about (1−δ)^q. At ρ = 1/4 and q = 32:

| Assumption | δ | ε = (1−δ)³² | bits |
|---|---|---|---|
| unique decoding (proven) | 0.375 | 0.625³² | 21.7 |
| Johnson (proven, η = 0.0125) | 0.4875 | 0.5125³² | 30.9 |
| legacy "capacity" heuristic | 0.75 | 0.25³² | 64 |

The last row is the number usually quoted as "conjectured" (q·log₂ b). In November 2025 three papers showed that the conjecture behind it is false in its stated form. The Ethereum Foundation now asks zkVMs for "provable" security, measured by soundcalc: 100 bits by May 2026 and 128 by the end of 2026. So the calculator prints proven or derived rows as its main numbers and names the assumption behind every other number.

**Why the challenge field matters.** Folding and batching use random challenges. For a few "unlucky" challenge values, a far word can fold into a close one. Roughly, there are at most about δ·|D| such values in the unique-decoding regime. The error is that count divided by the number of possible challenges:

| Setting | Error | Bits |
|---|---|---|
| Base-field challenge, \|D\| = 2¹⁴ | 0.375·2¹⁴ / 2³⁰·⁹ ≈ 2^−18.3 | ~18 |
| Quartic challenge, \|D\| = 2¹⁴ | ≈ 2^−111 | ~111 |

This is why the quartic modes exist. It also predicts that v1 has at most about 18 bits at 4,096 rows, however many queries it uses (H3). Stage 3 confirmed it: the sum of v1's terms caps it at 16.7 bits.

**ALI and DEEP.** The verifier combines all constraints with random weights into one quotient. That is ALI, the algebraic linking step. If a constraint fails, the combined quotient stops being a polynomial, except for a few unlucky weights.

The question is where the verifier compares the quotient with the trace:
- **DEEP-ALI (ethSTARK, Plonky3, Winterfell):** at a random point z outside the domain, where a false identity almost never holds.
- **Our ext mode:** only at the FRI query points inside the domain. A false identity of degree about 2n can hold on up to about half of a domain of size 4n.

Stage 3 found that this is the real limit, for every mode (H2, T1).

**Weak Fiat–Shamir, in F₉₇.** Suppose a verifier checks the claim "f(1) = y" for a committed f. The prover also commits to the quotient q(X) = (f(X) − y)/(X − 1). The challenge is r = H(commitments), and the check is f(r) − y = q(r)·(r − 1).

Take f(X) = 3X + 5, so the true value is f(1) = 8, and say r = 10.
- **Honest run.** q = 3, and the check is 35 − 8 = 27 = 3·9. It passes.
- **y not hashed (Frozen Heart).** A cheater commits q = 0 and waits for r = 10. It then claims y = f(10) = 35. The check is 35 − 35 = 0 = 0·9, so the verifier accepts "f(1) = 35", which is false.
- **y hashed into r.** The cheater must fix y = 35 before seeing r. Say its committed q is a constant c. The check then becomes a nonzero polynomial of degree at most 1, (3 − c)X + (5 − 35 + c), evaluated at a random r. It vanishes for at most 1 of the 97 values of r. A q of higher degree only raises the root count to deg q + 1.

The rule is to hash everything the verifier relies on before the challenge that depends on it. Stage 2 found that every mode follows it.


## Check questions

Dragan answers these without AI help.

1. At the defaults (b = 4, q = 32), `stark4 security ext fib 4096` prints 8.42 bits for the headline, 13.28 for the 050 path bound, 21.71 for the T1 ceiling and 64 for the legacy formula. Which reading is correct?
   - A. The protocol has 64 bits, because the legacy formula is the one most projects quote.
   - B. The protocol has at least 13.28 bits, and this is a proven guarantee.
   - C. A known attack is predicted to succeed with probability about 2^−21.71, so no analysis can give more than 21.71 bits. 8.42 and 13.28 are lower bounds that hold only if their derivations and premises are right.
   - D. The protocol has exactly 21.71 bits, because the attack is the best possible.
2. The `deep` mode already samples a point z outside the domain. Why does the next-row substitution attack still pass about half of its queries?
   - A. z is drawn from the base field, so the cheater can predict it.
   - B. The out-of-domain claim in `deep` serves FRI. The AIR identity is still checked only at in-domain query points, where the row at ωx is authenticated by a Merkle path but never tested for low degree.
   - C. The attack finds BLAKE3 collisions.
   - D. `deep` uses fewer queries than ext.
3. Why does no estimate for ext reach 128 bits with BabyBear⁴ challenges, even with 1,000 queries?
   - A. StarkConfig allows at most 256 queries.
   - B. The T1 attack caps every mode at 21.71 bits.
   - C. Some terms do not shrink with more queries. The ALI term alone is 1/|E| ≈ 2^−123.6, and the batching and fold terms are near 2^−111, so the total error stays above 2^−128.
   - D. BLAKE3 is not proven to behave like a random oracle, so no estimate may claim 128 bits.

<details><summary>Answers</summary>

1. **C.** The attack gives an upper bound on soundness: no analysis can exceed 21.71 bits. The headline and the path bound are lower bounds, valid only under their premises. Neither is proven end to end, and the path bound has had AI review only (B). The legacy 64 bits exceeds the ceiling, so it is false here (A). The truth lies somewhere between 8.42 and 21.71 bits, and the attack is not known to be optimal (D).
2. **B.** `deep`'s point z feeds the DEEP step of FRI, which tests the proximity of the mixed word. The AIR identity is still compared with the trace only at query points in D, and the ωx row is never folded by FRI. z is drawn from the quartic field outside BabyBear, after the commitments (A). No hash is attacked (C), and `deep` uses the same number of queries (D).
3. **C.** Queries shrink only the query term. The ALI, batching and fold terms depend on the field size, and with |E| ≈ 2^123.6 their sum stays above 2^−128. The 256-query limit matters too, but lifting it would not help (A). The T1 ceiling grows with q, by about 0.68 bits per query at b = 4 (B). The hash assumption affects only the Fiat–Shamir figure, not the interactive sum (D).

</details>

**Understanding check:** Dragan answered all three questions correctly on 2026-12-15 with AI assistance from another Claude chat (1C, 2B, 3C). This was an assisted learning check, although the plan asked for answers without AI help. Independent understanding was not assessed.

## External validation step

Not due: last drafted in [060](060-vm-memory.md#external-validation-step).
