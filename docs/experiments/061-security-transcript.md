# 061 · Security level estimate and Fiat–Shamir transcript audit

**Status:** in progress (Stage 2 done: no transcript gap; Stage 3: H2 confirmed by a measured attack, calculator next) · **Started:** 2026-12-15 · **Branch:** research/061-security-transcript · **Agent:** Claude Code

## Handoff (2026-12-15)

Work stopped partway through Stage 3 because the session was running out of context. Nothing has been pushed.

### Done

| Stage | Commit | What |
|---|---|---|
| 1 | 47fa159 | Prior art, plan, stop criteria. Dragan approved and added two requests. Both are done: the November 2025 papers are cited under [Results](#the-november-2025-papers-on-proximity-gaps), and H2 was treated first. |
| 2 | 5dafbc9 | Transcript audit: no gap in any mode. Evidence: [tests/transcript_replay.rs](../../tests/transcript_replay.rs), 6 tests with 115 fault controls. |
| 3a | 0304f6d | H2 confirmed by a measured attack. Evidence: [tests/query_point_attack.rs](../../tests/query_point_attack.rs), 3 tests (about 1.8 s release, 21 s debug). The derivation and bounds are in [H2](#h2-air-checked-only-at-query-points). [claims.md](../claims.md) gained T1 (measured finding, all six modes) and T2 (conditional bounds, critic pending). |

At 0304f6d `cargo test --workspace` passes 105 of 105 tests in 31 binaries, and fmt and clippy are clean. `formal/` is unchanged.

### In progress: Stage 3b, the calculator

**State.**
- **Code.** No repository file exists yet: there is no `crates/core/src/security.rs` and no `stark4 security` command.
- **What exists.** Only the reading below and the design. Nothing is broken.

**Reference formulas, read in source.** The soundcalc clone lives in the session scratchpad and may be gone. Re-clone it at `aa654545cf8c`, outside the repository, read it, and run it only with `python3 -I`.
- **soundcalc**, `proxgaps/`, `pcs/fri.py`, `pcs/pcs.py`, `circuits/deep_ali.py`:
  - **Unique decoding.** δ = (1−ρ)/2. `error_linear` = ((1−ρ)/2 · dim/ρ + 1)/\|F\|, and `error_powers` = linear·(ff − 1).
  - **Johnson.** δ = 1 − √ρ − η, where η = max(ρ/20, √ρ/100) if \|F\| ≤ 2¹⁵⁰, else √ρ/100. Then m = max(⌈√ρ/(2η)⌉, 3), L = 1/(2η√ρ), and `error_linear` = ((2(m+½)⁵ + 3(m+½)δρ)·(dim/ρ)/(3ρ√ρ) + (m+½)/√ρ)/\|F\|.
  - **Float detail.** soundcalc recomputes η as 1 − √ρ − δ before taking the ceiling. With BabyBear⁵ this gives m = 51, not 50, at b = 2, 16 and 32. Mirror its exact operation order.
  - **Per-round terms.** Commit round i uses `error_powers`(ρ, n/2^(i+1), 2). Affine batching uses `error_linear`(ρ, n). The query term is (1−δ)^q·2^−g.
  - **DEEP-ALI terms.** ALI = L·C/\|F\|; soundcalc keeps the factor C even for linear batching (a TODO in its source). DEEP = L·(d(n + 2 − 1) + n − 1)/(\|F\| − n − \|D\|).
  - **Totals.** bits = ⌊−log₂ ε⌋, and the total is the minimum over terms.
- **p3-uni-stark and p3-security =0.9.0-rc.2**, already in `~/.cargo/registry`:
  - **API.** `StarkSecurityParams::new(FriRegime{..}, modulus_bits, collision, constraints, max_degree, max_combo, batched_functions, quotient_chunks)`, then `ProvenSecurity`, `ConjecturedSecurity` and `LegacySecurity`.
  - **Unique decoding.** α = (1 + (n + combo)/\|D\|)/2, and each commit round costs (ff − 1)(\|D\| + 1)/\|F\|.
  - **List decoding.** DKT26 line count 8n(m+½)³/(3ρ⁻), with the best m searched.
  - **Random words.** q·(−log₂(ρ + η)) with η = log₂(e/ρ)·ρ/modulus_bits, plus a commit term.
  - **Batching.** Plonky3 batches with powers. Pass 2 batched functions to model our independent weights.
- **winter-air =0.13.1**, `proof/security.rs`:
  - **Proven.** `ProvenSecurity::compute` implements ePrint 2024/1553, Theorems 2 and 3. It uses blowup + 1 as the degree bound, 2 openings and α_UDR = (1 + (n+2)/\|D\|)/2.
  - **No quartic option.** Model BabyBear⁴ as a 62-bit base field with a quadratic extension: 124 bits against 123.63, a 0.37-bit difference to explain.
  - **Conjectured.** min(field bits, q·log₂ b) − 1. Grinding counts only once the query term reaches 80 bits.

**Design, decided.**
- **Implemented protocols, unique decoding only.** Johnson cannot help, because the H2 optimum lies inside the unique-decoding radius. The terms are:

  | Term | Formula |
  |---|---|
  | Batching | Quartic modes: unique-decoding `error_linear` over E. v1 Fibonacci: none, since its FRI is coordinate-wise. v1 VM: the projection over the base field |
  | Fold rounds | soundcalc's unique-decoding commit terms |
  | ALI | 1/\|F_ch\| |
  | Memory product (mem) | 3n/\|E\| (M5) |
  | DEEP mask (deep, deepmp) | \|D\|/\|E\| (050 §3) |
  | Query, 061 elementary | q·log₂(3/(2+κ)) for the quartic modes, q·log₂(6/(5+κ)) for v1 |
  | Query, 050 path bound | q·log₂(1/(½+ρ)), for ext, extmp, deep and deepmp only |
  | Hash collision | 128 bits |

  Add the grinding g to every query term.
- **Ceiling from T1.**
  - **Fibonacci:** q·log₂(bn/max(bn/2, n − 3 + (b−1)n/2)) + g.
  - **VM:** q + g, from the basic attack only.
- **Legacy figure.** Print q·log₂ b + g labelled "does not hold (T1)".
- **DEEP-ALI projection.** Mirror soundcalc's unique-decoding and Johnson terms exactly. This is the "after the fix" view and the basis of the cross-check, and it is labelled as not implemented.
- **Statements.** Report the given statement and the worst case n = max_domain/b.
- **CLI.** `stark4 security MODE (fib N | vm SOURCE STEPS) [--blowup B] [--queries Q] [--grinding G] [--extension K]`. Grinding above 0 and K = 5 are labelled as format changes.
- **Plan deviation, to record.** p3's Johnson numbers come from running p3-security in the harness, not from a re-implementation in the calculator.

**Expected values, by hand, still to be confirmed by the calculator.**
- **H2 terms.** The numbers in the H2 table above.
- **Unique-decoding field terms.**
  - Quartic modes: about 111 bits at \|D\| = 2¹⁴ and 103 bits at \|D\| = 2²².
  - v1, on the base field: 18.3 bits at 2¹⁴ and 10.3 bits at 2²² (H3).
- **Johnson batching term with BabyBear⁴.** About 85 bits at b = 4 and about 75 bits at b = 16, both at n = 2¹². So 100 bits are out of reach under Johnson.
- **100 bits without a format change.** b = 16 with about 202 queries, under the 061 elementary bound (0.4975 bits per query, field terms about 108 bits).
- **128 bits.** Out of reach without a format change. Queries are capped at 256, and BabyBear⁴ allows at most about 111 bits under unique decoding. It needs DEEP-ALI and BabyBear⁵ (H4).

### Next steps

1. **Module.** Write `crates/core/src/security.rs` with no new dependencies, and add `pub mod security;` in `crates/core/src/lib.rs`. Its unit tests must reproduce:
   - the H2 table: 8.42, 4.02 and 13.28 bits at n = 2¹², b = 4 and q = 32;
   - soundcalc's numbers for one configuration.
2. **CLI.** Add `security` to `phase4()` in `crates/cli/src/lib.rs`. `Mode::parse` knows only the quartic modes, so handle `v1` separately.
3. **Cross-check.**
   - **soundcalc.** Write a driver in the scratchpad that puts the clone on `sys.path`, then builds `FRIConfig` and `DeepAliConfig`, and run it outside the repository with `python3 -I`. Configuration:

     | Parameter | Value |
     |---|---|
     | Field | BabyBear^4 |
     | rho | 0.25 |
     | trace_length | n |
     | batch_size | w + 1 |
     | power_batching, multilinear_batching | False, False |
     | num_queries | 32 |
     | FRI_folding_factors | [2]·r |
     | FRI_early_stop_degree | 16, the final domain size |
     | Grinding | 0 |
     | hash_size_bits | 256 |
     | num_constraints, AIR_max_degree, max_combo | C, d, 2 |

   - **p3-security and winter-air.** Create a new harness in `comparisons/security/` that pins the crates with `=` versions, and add it to the workspace `exclude` list.
   - **Differences.** Explain every difference above 1 bit. An unexplained one is a stop criterion.
4. **Costs.** Generate one proof per implementable candidate (b = 4, 8 or 16; q ≤ 256) for Fibonacci 2¹² and the VM, and read the byte counts. Scale prover time from the 047 runs. Estimate the format-change candidates.
5. **Record.** Write the Stage 3 results and the H1, H3 and H4 verdicts into this file, then commit.
6. **Stage 4.**
   - **Critic.** Run a fresh-context review. It must check the H2 derivation, the elementary bound and the v1 VM projection case.
   - **Claims and README.** Update claims.md (L2, L3, M8, and an F9 cross-reference to T1 and T2), then make README match.
   - **Explanation.** Finish "Explained for Dragan".
   - **Check questions.** Write three, then STOP for Dragan to answer them without AI.

### Open questions for Dragan

1. **The fix.** An out-of-domain AIR check (DEEP-ALI) changes the proof format. Should it be a follow-up experiment rather than part of 061?
2. **Headline bound.** Should the headline proven number be the 061 elementary bound, which uses published theorems only, or the 050 path bound, which only AI has reviewed? The current plan prints both and headlines the elementary bound.
3. **Unrun attacks.** The v1 VM and mem attacks were not run. Should they be, before the critic? Running them needs a cheating prover for the `VmProof` format and for the product column.
4. **Remaining gap.** Between the attack, (1+ρ)/2, and the path bound, ½ + ρ, a gap of ρ/2 per query remains. Is it worth closing?
5. **Building downloaded crates.** Building p3-security and winter-air in `comparisons/security/` runs downloaded build scripts, as the existing Plonky3 and Winterfell harnesses already do. Is that acceptable here?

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
- **Check questions.** Three questions. Dragan answers them without AI help this time, and the record states honestly whether he passed.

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
- **The attack.** A cheating prover makes a false statement pass each query with probability 1/2, at any blowup. A refinement raises this toward (1+ρ)/2.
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

**Bounds from below (derived; critic pending).** The attack bounds security from above. Three conditional analyses bound it from below. All are for one ideal interaction without Fiat–Shamir, a false statement and unique decoding. Let κ = (2n − 1)/|D|.

*Degree lemma.* Take any polynomial G of degree < n and any decoded trace P. Write R(x) for the right-hand side of the check, evaluated on P(x) and P(ωx).
- **Degree.** Every scope denominator divides Z_H = Xⁿ − 1, and every constraint has degree ≤ 2. So Z_H·R is a polynomial of degree ≤ 2n − 1, as [050 §4](../phase5/joint-proximity.md) also counts, and so is Z_H·(G − R).
- **ALI.** If the statement is false, fix P before the AIR weights. In mem this also needs P to lie outside M5's product-collision event. Except with probability 1/|F_ch| over those weights, R is not a polynomial: some unmet relation contributes an independent weight. Then Z_H·(G − R) is nonzero.
- **Agreement set.** Z_H has no root on D. So G(x) = R(x) on a set I with |I| ≤ 2n − 1 = κ|D|.

1. **061 elementary bound, from published theorems only.** Fix δ < (1−ρ)/2. There are two cases.
   - **The FRI input is δ-far from the code.** Unique-decoding FRI soundness then accepts each query with probability ≤ 1 − δ, up to the fold exceptions. In deep, [050 §3](../phase5/joint-proximity.md) carries this from the masked word back to C + Σγⱼ Tⱼ, at a cost of |D|/|E|. That step needs δ ≤ 1/2 − ρ, which the optimum below meets for b ≥ 4.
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

At any blowup the attack keeps each query below 1 bit. Reaching 128 bits therefore needs more than 128 queries even under the best analysis: about 141 at b = 16.

**What fixes it.** An out-of-domain AIR check, as in ethSTARK, Plonky3 and Winterfell (DEEP-ALI):
1. After the composition root, draw z ∈ E outside D.
2. The prover sends T(z), T(ωz) and C(z), and the verifier checks the AIR there.
3. FRI then tests the quotients (T − T(z))/(X − z), (T − T(ωz))/(X − ωz) and (C − C(z))/(X − z).

A false identity then survives only for O(n) of the |E| possible z; this is soundcalc's DEEP term. The per-query term returns to FRI's own 1 − δ, up to unique decoding or Johnson.

Our deep mode does not do this: its one point is on the FRI input, and "no AIR evaluation at z occurs" ([protocol model](../phase5/protocol-model.md)). The fix changes the proof format and waits for approval.

**H2 verdict.** Confirmed in its conclusion and wrong in its mechanism.
- **Predicted:** a false identity agreeing on about d·n points, costing log₂(b/d) bits per query.
- **Found:** the attack substitutes the next row, which no low-degree test reads. Per-query security stays below 1 bit at every blowup and constraint degree.

## Critic review

Pending: Stage 4.

## Claims added/changed

Pending: Stage 4.

## Explained for Dragan

*Draft for Stage 1. It explains only what goes beyond trace → polynomial, low degree, FRI folding, Merkle trees, Fiat–Shamir, the quotient C/Z, the DEEP point z and memory via a sorted table and grand product. The final version adds the results.*

**What "bits of security" means.** A cheating prover tries to make the verifier accept a false statement. The soundness error ε is the best probability of success. We say the system has λ bits when ε ≤ 2^−λ.

After Fiat–Shamir, the cheater can recompute the hash-derived challenges as often as it likes, by changing something it committed to. So the practical reading is that a cheater needs about 2^λ hash evaluations to get lucky once. 21 bits is about 3.4 million tries, roughly seconds of hashing on a laptop. That is an illustration, not a measured attack.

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

The last row is the number usually quoted as "conjectured" (q·log₂ b). In November 2025 three papers showed that the conjecture behind it is false in its stated form. The Ethereum Foundation now asks zkVMs for "provable" security, measured by soundcalc: 100 bits by May 2026 and 128 by the end of 2026. So we will print the proven rows as our main numbers. Any conjectured number will name its conjecture.

**Why the challenge field matters.** Folding and batching use random challenges. For a few "unlucky" challenge values, a far word can fold into a close one. Roughly, there are at most about δ·|D| such values in the unique-decoding regime. The error is that count divided by the number of possible challenges:

| Setting | Error | Bits |
|---|---|---|
| Base-field challenge, \|D\| = 2¹⁴ | 0.375·2¹⁴ / 2³⁰·⁹ ≈ 2^−18.3 | ~18 |
| Quartic challenge, \|D\| = 2¹⁴ | ≈ 2^−111 | ~111 |

This is why the quartic modes exist. It also predicts that v1 has about 18 bits at 4,096 rows however many queries it uses (H3). We check this in Stage 3.

**ALI and DEEP.** The verifier combines all constraints with random weights into one quotient. That is ALI, the algebraic linking step. If a constraint fails, the combined quotient stops being a polynomial, except for a few unlucky weights.

The question is where the verifier compares the quotient with the trace:
- **DEEP-ALI (ethSTARK, Plonky3, Winterfell):** at a random point z outside the domain, where a false identity almost never holds.
- **Our ext mode:** only at the FRI query points inside the domain. A false identity of degree about 2n can hold on up to about half of a domain of size 4n.

Stage 3 must find out what that costs (H2). It may be the real limit for ext.

**Weak Fiat–Shamir, in F₉₇.** Suppose a verifier checks the claim "f(1) = y" for a committed f. The prover also commits to the quotient q(X) = (f(X) − y)/(X − 1). The challenge is r = H(commitments), and the check is f(r) − y = q(r)·(r − 1).

Take f(X) = 3X + 5, so the true value is f(1) = 8, and say r = 10.
- **Honest run.** q = 3, and the check is 35 − 8 = 27 = 3·9. It passes.
- **y not hashed (Frozen Heart).** A cheater commits q = 0 and waits for r = 10. It then claims y = f(10) = 35. The check is 35 − 35 = 0 = 0·9, so the verifier accepts "f(1) = 35", which is false.
- **y hashed into r.** The cheater must fix y = 35 before seeing r. Say its committed q is a constant c. The check then becomes a nonzero polynomial of degree at most 1, (3 − c)X + (5 − 35 + c), evaluated at a random r. It vanishes for at most 1 of the 97 values of r. A q of higher degree only raises the root count to deg q + 1.

The rule is to hash everything the verifier relies on before the challenge that depends on it. Stage 2 checks this for every mode.

**What this experiment will not show.**
- It gives estimates under stated theorems and conjectures, not a full proof of our implementation's soundness. L4 still applies: the Rust code is not formally verified.
- It does not analyze zero-knowledge.
- It does not prove that BLAKE3 behaves like a random oracle.

## Check questions

Pending: Stage 4. Dragan answers these without AI help.

**Understanding check:** pending. The agent stops and asks Dragan before committing the final result.

## External validation step

Not due: last drafted in [060](060-vm-memory.md#external-validation-step).
