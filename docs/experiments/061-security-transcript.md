# 061 · Security level estimate and Fiat–Shamir transcript audit

**Status:** in progress (Stage 1: prior art and plan, waiting for Dragan's OK) · **Started:** 2026-12-15 · **Branch:** research/061-security-transcript · **Agent:** Claude Code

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

Pending: Stages 2–3.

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
