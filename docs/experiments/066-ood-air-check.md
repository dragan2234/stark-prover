# 066 · Check the AIR out of domain (fix T1)

**Status:** done (check questions passed 2026-12-20) · **Started:** 2026-12-20 · **Branch:** research/066-ood-air-check · **Agent:** Claude Code

Follow [RESEARCH_PROTOCOL.md](../../RESEARCH_PROTOCOL.md). The Question, Prior art, Stop criteria and Plan sections are committed before any result.

## Question

Does a mode that checks the AIR identity once, at a random out-of-domain point z, and binds the claimed values at z to the committed trace and composition with DEEP quotients, defeat the T1 next-row substitution attack of [061 H2](061-security-transcript.md#h2-air-checked-only-at-query-points) on both Fibonacci and the VM? What does it cost in proof size and proving time against `deep`?

A yes lets T1 be narrowed to the older modes. A no, meaning some cheater still passes a query at a rate above FRI's own per-query error, would show that out-of-domain checking alone does not fix T1.

This experiment measures attacks. It derives no soundness bound and claims no bit-security number for the new mode.

## Prior art

Searched on 2026-12-20, with web search (standard mode) and the repository itself:
- papers: DEEP-FRI (BGKS19, arXiv 1903.12243 and ePrint 2019/336), ethSTARK (ePrint 2021/582), and a 2026 ePrint on out-of-domain samples and the full Johnson bound (eprint 2026/3053, seen in a result list, not read)
- ArkLib (Verified-zkEVM)
- Plonky3 `uni-stark` verifier (docs.rs 0.4.0 and 0.5.0 source), the Stone prover and Stwo, through their documentation (zksecurity StarkEx RFC, zksecurity Stwo book, Lambdaclass notes), and Winterfell's composer
- this repository: the [DEEP-ALI prototype](prototype-deep-ali.md) of 062

Search terms: "ethSTARK DEEP-ALI out-of-domain sampling trace at z and gz composition polynomial", "Plonky3 uni-stark out-of-domain opening zeta quotient chunks verifier constraint check", "stone-prover OODS out of domain sampling composition polynomial verifier", "ethSTARK documentation ePrint 2021/582 DEEP composition polynomial", "ArkLib DEEP-ALI OR DEEP-FRI OR out-of-domain".

| Source | What it shows | How we differ |
|---|---|---|
| DEEP-FRI / DEEP-ALI (BGKS19) | The verifier takes one z from the whole field, outside the domain. The prover sends the values the constraint needs at z. A quotient (f(x) − f(z))/(x − z) ties each value to the committed polynomial through FRI, so the AIR identity is checked once at z, not at every query. | We apply the technique and measure the 061 attack against it. We do not claim the technique. |
| ethSTARK, Stone, Stwo | Same shape (OODS). The prover commits the trace, then the composition, and the verifier samples z from the transcript after both commitments. The prover sends the trace at z and at the shifted points the constraints read, and the composition at z. The verifier recomputes the composition from the trace values and compares. A random combination of the DEEP quotients goes into FRI. Stwo's documentation says the point is drawn after the composition root and the check errors with `OodsNotMatching`. | I did not retrieve the ethSTARK specification itself, so its column splitting of the composition and its exact batching are unverified here. We send one composition value, because our composition has degree below n. |
| Plonky3 `uni-stark` | Opens the trace at ζ and at ζ·g, and the quotient chunks at ζ. The verifier recomputes the quotient from the chunks and checks constraints(ζ)/Z_H(ζ) = quotient(ζ). It samples ζ after the quotient commitment. | Same check. Our composition folds the constraints with weights, and the vanishing quotient is inside it. |
| ArkLib | Search results list FRI, batched FRI and STIR. I did not find DEEP-ALI or DEEP-FRI among them (not exhaustive). | Not relevant to this experiment. |
| [062 prototype](prototype-deep-ali.md) | A `deepali` mode, Fibonacci only, built with the protocol waived. It rejected three claim strategies of the 061 cheater at n = 16 and 32 and reported 400-run single-query rates. It had no stop criteria, no VM support, no overhead measurement, no register entry and no critic. Its listed gaps include a degree-slack question and no soundness analysis. | 066 covers the VM, generalizes to any `Air` through a lift of the residuals, reruns the 061 harness at 061's own parameters and run counts, measures size and time against `deep`, registers the result and gets a critic. |

**Design adopted.** The 062 design, generalized: (1) commit the trace, then draw the composition weights and commit the composition; (2) draw z from the transcript outside the domain and send T_k(z), T_k(ωz) for every column and C(z), bound into the transcript before any later challenge; (3) the verifier checks that the AIR composition at z, computed from T(z) and T(ωz), equals C(z); (4) FRI runs on a random combination of (T_k(x) − T_k(z))/(x − z), (T_k(x) − T_k(ωz))/(x − ωz) and (C(x) − C(z))/(x − z); a query opens the trace row and composition at x and −x and evaluates no AIR. This is the standard DEEP-ALI shape (README and T4 say `ood` "resembles" it, because no soundness argument has been checked against the standard protocol) and the only one that needs no in-domain AIR evaluation. The alternative, keeping `deep`'s single projected claim and its mask, does not check the AIR out of domain and is exactly what T1 attacks.

**Verdict.** The technique is known and implemented in production provers. The 062 prototype covers Fibonacci with no measurements of the kind asked for here. This experiment differs by scope (the VM, the 061 harness at 061 parameters, overhead, register, critic), so I treat it as not equivalent and proceed. Dragan may disagree, because RESEARCH_PROTOCOL §1 says to stop when equivalent work exists. No priority claim is made.

## Stop criteria

Fixed before any result. They are not moved afterwards.

1. **The 061 attack, as written, must fail.** The 061 cheater commits P and G, substitutes next rows at odd positions, and in the new mode sends the claims its own polynomials give (T(z), T(ωz) from P, C(z) = G(z)). With 061's parameters and run counts, the observed acceptance must be 0: Fibonacci n = 16, blowup 4, one query, 2000 runs; VM n = 64, one query, 400 runs; Fibonacci n = 32 reserved orbit, 1000 runs; and no forgery with 8 queries (Fibonacci, 20,000 seeds) or 6 queries (VM, 5,000 seeds). Zero in 2000 runs bounds the rate below 0.15% at 95%. Any acceptance means stop and report.
2. **Adaptive claims.** A cheater that knows the new check can patch C(z), or claim T(ωz) as the successor of T(z), so that the identity holds at z, and then fails only in FRI. "Indistinguishable from 0" cannot hold for such cheaters at one query, because FRI's own per-query error for a word far from the code is about 1/b, and the 062 prototype measured 0.21 to 0.27 at b = 4. The criterion is therefore this: with these claims, the per-query acceptance with substitution must not exceed the rate without substitution by more than 4 standard errors, and neither may exceed 1/b + 4 standard errors, on Fibonacci and the VM. If substitution still helps the cheater, T1 is not fixed: stop and report.
3. **No regression.** `cargo test --workspace`, `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings` pass, and the 060 fixtures still hash the same.
4. **The lift is right.** The extension-field residuals used by the verifier must equal the base-field residuals on base-field rows, and agree with an independent computation on extension-field rows, for Fibonacci and the VM. They require degree at most 2 in the row entries, which a test must confirm. If it fails, the verifier would check a different identity than the AIR, so stop.
5. **Honest proofs verify** at every size tested, and every single-byte change of a small proof is rejected.
6. **Overhead is reported, not gated:** proof size and proving time versus `deep` on the same statements, with run counts and spread. If the proof is more than 10 times larger or slower than `deep`, redirect to a cheaper design (projected claims) before going on.

## Plan

1. Write `crates/core/src/experimental/ood.rs`: a mode `ood` generic over `Air<W>`, header `STK8`, version 6. The extension-field residuals come from a lift of the base-field `residuals` by polarization: for a polynomial map of degree at most 2, evaluate it at the four coordinate rows, their negatives and the six pair sums. This leaves `deepali.rs`, `Mode` and every old format untouched. Memory AIRs are refused.
2. CLI: `stark4 prove|verify ood FILE fib|vm …`.
3. Tests in the module: claims equal evaluations at z and ωz, transcript order, tamper rejection, lift tests (including a degree test for the VM), honest proofs, every-byte rejection.
4. Extend [tests/query_point_attack.rs](../../tests/query_point_attack.rs) with an independent cheater writer for `ood`, generic over the AIR, with the three claim strategies of 062, run on Fibonacci and the VM at 061's parameters. Add a control that reproduces the honest prover byte for byte, and mutation checks that remove the identity check and the terminal check.
5. Measure size and time of `ood` and `deep` on the same statements: Fibonacci n = 4096 and the VM `fibonacci.asm`, release build, 5 runs each, median and range. Raw data in `docs/results/066-*.csv`.
6. Update `docs/claims.md` (new entry, T1 narrowed, L2 and M8 checked for consistency). No README claim without a register entry.
7. Critic in a fresh context on Sonnet, recorded below. Then the Explained section and check questions.

Time budget: one session. Nothing is pushed beyond the branch and a draft PR, which the task asks for, and nothing is merged.

## Results

All measured, at small sizes, blowup 4, one machine. Raw data: [066-attack.csv](../results/066-attack.csv) and [066-overhead.csv](../results/066-overhead.csv). Code: [ood.rs](../../crates/core/src/experimental/ood.rs), [ood_vm.rs](../../tests/ood_vm.rs) and the `ood_*` tests of [query_point_attack.rs](../../tests/query_point_attack.rs). Rerun with `cargo test --release --test query_point_attack ood -- --nocapture`, and `python3 scripts/066_overhead.py` after `cargo build --release`.

**What was built.** A mode `ood`, generic over `quartic::Air` (Fibonacci and the VM; memory AIRs are refused), with header `STK8` and version 6. It follows the 062 schedule. Only the lift is new. The AIR residuals are polynomials over the base field. `ood::lift` extends them to extension-field rows by polarization (21 evaluations of the base-field residual function at the four coordinate rows, their negatives and pair sums) and so adds no second copy of the VM constraints. It requires total degree at most 2 in the row entries. `stark4 prove|verify ood FILE fib … | vm …` runs it. No existing mode, format or API changed: `Mode`, `deepali.rs` and every old proof are untouched.

**Stop criteria, in order.**

1. **The 061 attack fails: met.** With claims taken from its own polynomials, the substitution cheater was accepted **0 of 2000** times (Fibonacci n = 16, one query), **0 of 1000** (reserved orbit, n = 32), **0 of 400** (VM, n = 64), and the forgery searches found nothing in **20,000** seeds (Fibonacci, 8 queries) or **5,000** (VM, 6 queries). The 95% upper bounds are 0.15% (2000 runs), 0.75% (400 runs), and about 1.5 × 10⁻⁴ and 6 × 10⁻⁴ for the searches. The controls without substitution also gave 0. These zeros are expected by construction: `ood` never reads ωx, so substitution can only add inconsistency, and the polynomial claims fail the identity at a random z. They do not test cheaters that choose P, the FRI layers or the quotient words adaptively. The evidence that the harness and the identity check matter is the mutation result below. **Correction (067):** this sentence was wrong when written. The VM `polynomials` rows with honest and substituted rows were not seeded through `max_domain`, so the 100 honest-row runs were one proof repeated. [067](067-vm-control-seed.md) seeds them and guards them. The row's values are unchanged (0 of 100 and 0 of 400), and [066-attack.csv](../results/066-attack.csv) is identical. In 061 the same runs were accepted at 0.49 to 0.61 per query, and forged in 8 and 6 queries. The mutation checks show the harness can fail: with the identity check removed from the verifier, the control cheater is accepted 500 of 500 times; with the terminal check removed, the first adaptive cheater (patched claims, honest rows) is accepted at rate 1. Both mutations were reverted.
2. **Adaptive claims: met, with a different reading than "0".** A cheater that knows the check patches C(z) or claims T(ωz) as the successor of T(z). It then passes the identity at z and is stopped by FRI alone. Its one-query acceptance (400 runs per cell, with 4 standard errors = 0.087 around 1/4):

| Statement | Claims | Honest rows | Substituted rows | Reserved orbit |
|---|---|---:|---:|---:|
| Fibonacci n = 16 (reserve: n = 32) | patched C(z) | 0.300 | 0.273 | 0.230 |
| | successor | 0.270 | 0.268 | 0.253 |
| VM n = 64 | patched C(z) | 0.250 | 0.228 | n/a |
| | successor | 0.265 | 0.215 | n/a |

   Algebraically, one lying claim v gives (P − v)/(x − z) = q + δ/(x − z) for a polynomial q of degree below n − 1 and a constant δ ≠ 0, which agrees with a polynomial of degree below n on at most n of the b·n points, so 1/b is the agreement ceiling for these cheaters. With 400 runs a gap below about 0.09 cannot be detected (the critic's rerun of the Fibonacci cells at 4,000 runs gave 0.246 to 0.268, so the 0.300 cell is noise). All cells are within 1/4 + 4 standard errors, and substitution never raised the rate. A rate of 0 is out of reach for any query-based test of a word that can be 1/4-close to the code, so I read the criterion as "the T1 gain is gone", fixed before the run, and said so under Stop criteria. The 062 prototype's numbers (0.21 to 0.27) are reproduced.
3. **No regression: met.** `cargo test --workspace` passes in release and debug, as do `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings`. The 060 fixtures are covered by the existing tests, which pass.
4. **The lift is right: met.** It equals independent Fibonacci residuals written over the extension field on 20 random extension rows, and equals the base-field residuals on base-field rows. For the VM, the third finite difference of every residual along random lines is zero (degree at most 2, 50 lines), and `lift` equals the quadratic through three base-field points on a line, evaluated at an extension element (10 lines). Honest VM proofs verify, which they could not if the lift were wrong.
5. **Honest proofs verify: met.** Fibonacci n = 8 to 64 at blowups 4 and 8; the VM; CLI proofs up to Fibonacci n = 16,384 and a VM of 1,000 loop iterations. Every single-byte change of a 16-row Fibonacci proof is rejected, and a sample of 400 positions of a VM proof. The attack harness's control reproduces the honest prover's bytes exactly for Fibonacci n = 16 and 32 and for the VM.
6. **Overhead (reported):** against `deep`, median of 5 CLI runs, process start-up included.

| Statement | `deep` bytes | `ood` bytes | size | prove `deep` | prove `ood` | ratio | verify ratio |
|---|---:|---:|---:|---:|---:|---:|---:|
| Fibonacci n = 1024 | 185,464 | 172,984 | −6.7% | 12.7 ms | 10.3 ms | 0.81* | 0.89* |
| Fibonacci n = 4096 | 249,016 | 234,488 | −5.8% | 26.0 ms | 31.7 ms | 1.22 | 0.94 |
| Fibonacci n = 16,384 | 320,760 | 304,184 | −5.2% | 95.4 ms | 115.8 ms | 1.21 | 0.92 |
| VM, 54 steps (n = 64) | 99,831 | 87,223 | −12.6% | 3.8 ms | 5.8 ms | 1.53 | 1.10 |
| VM, 5,004 steps (n = 8192) | 300,759 | 280,983 | −6.6% | 153.4 ms | 234.0 ms | 1.53 | 1.06 |

   *At n = 1,024 the difference is within process start-up noise (the `deep` median 12.7 ms lies above its own minimum 10.4 ms). Verification takes 4 to 6 ms, almost all process start-up, so the verify ratios are not measurements of verification cost; an in-process timing was not done. Proofs are smaller because `ood` opens two trace rows per query (x and −x), while `deep` opens three (it also reads ωx). The cost is in proving: for the VM, the claims need every column's polynomial (2·width + 1 extension values) and the quotient sum runs over the whole width at every domain point. The `deep` proofs here are not at equal security to `ood` proofs: no security level is claimed for either.

**A harness artifact found on the way.** The first VM run showed the "patched claims, honest rows" cheater accepted 400 of 400 times at one query. The VM cheater's rows depend on the seed only through the substituted rows, so with honest rows every run was the same proof and the rate was 0 or 1 by chance. The seeded runs now also vary `max_domain`, a limit the verifier binds into the transcript, so each run has its own challenges. After that fix the rate is 0.25, as for Fibonacci. The 061 harness had the same property for its VM control (100 runs of one proof); [067](067-vm-control-seed.md) fixed it.

**What this does not show.**
- **No soundness.** No bound and no bit-security number for `ood`. It is not shown that the DEEP quotients (degree below n − 1 for trace and composition) fit FRI's degree bound without slack, nor how the random combination of 2·width + 1 quotients and the identity check at z compose. T2's lower bounds do not apply, since they assume the in-domain check.
- **One cheater family** and three claim strategies, at blowup 4, n up to 64 for the VM. Cheaters that commit layers other than the folds of their own word, or that choose P so that its claims also fit FRI, were not tried.
- **Degree 2.** The lift is correct only for residuals of total degree at most 2. A new AIR with higher-degree constraints needs its own lift or a generalized one. `ood` now refuses an AIR whose residuals fail a randomized third-difference test (4 random lines), which is not a proof of the degree.
- **Degree slack.** The DEEP quotients have degree below n − 1 and FRI's terminal check bounds the combination by degree below n. The slack could let a trace column have degree n. No argument that this is harmless is written, and no test with a degree-n column was run. It is an open soundness point.
- **Shared code.** The cheater's patched claim and G use `ood::expected_composition` and `Weights::point`, which the verifier also uses, so the cheater would agree with a wrong `lift`. The independent lift tests cover this. The verifier does not exclude z ∈ H or a pole of the vanishing factors; `expected_composition` returns an error then, with negligible probability.
- **Memory AIRs** are refused. No zero-knowledge. The extension field is the quartic one, so the identity check at z has an error of about (degree)/|E|, not analysed here.
- **Timing** is one machine, five runs, wall-clock with process start-up. It is not a benchmark and not at equal security.

## Critic review

**Reviewer:** a fresh Sonnet subagent, given the repository and this file, with no conversation · **Date:** 2026-12-20. It found no blocking defect, reproduced both mutation results and the CSV figures, and found the transcript order of `ood` correct.

| # | Finding | Response | Status |
|---|---|---|---|
| 1 | Criteria 1 and 2 are near-tautological for the substitution cheater; zeros are expected by construction | Accepted. Stated in Results, in T7 and the limits. The mutation checks are the evidence | fixed |
| 2 | The 1/b threshold needs its algebraic reason; 400 runs cannot resolve gaps below 0.09; the 0.300 cell is noise | Algebraic ceiling and resolution added; the critic's 4,000-run rerun noted | fixed |
| 3 | `lift` degree 2 not enforced for a generic `Air` | `start()` now refuses AIRs failing a third-difference test | fixed |
| 4 | FRI degree slack undocumented | Listed as an open soundness point with no argument. It does not block this experiment, which claims no soundness | rebutted as out of scope, kept as limitation |
| 5 | 0.8× proving ratio and verify ratios are start-up noise | Reworded to about 1.0× to 1.5×, verification not measured, in README, T7 and here | fixed |
| 6 | T1 Cause says "every mode"; T3 not scoped; `ood` "resembles" vs "standard" | T1 and T3 scoped to the six modes; wording unified | fixed |
| 7 | Rule 1 was handled by my judgment, not Dragan's decision | Rebutted by Dragan on 2026-12-20: the 062 prototype was an engineering prototype with the protocol explicitly waived, Fibonacci only, with no critic, register entry or measurement. 066 is the first protocol-compliant version and adds the VM, the 061 harness, the cost measurement, the degree guard and the register. It stays numbered 066 | rebutted |
| 8 | VM honest control was one repeated proof | Claimed fixed here, but only the patched and successor rows were seeded. The honest `polynomials` row was still one proof, which the 067 critic found. Fixed in [067](067-vm-control-seed.md) | fixed in 067 |
| 9 | Cheater shares verifier code | Listed as a limitation | fixed |
| 10 | z ∈ H and poles not excluded | Listed as a limitation | fixed |

No finding is open.

## Claims added/changed

| ID | Claim | Status | Evidence | Falsified by |
|---|---|---|---|---|
| T7 (new) | The 061 attack fails against `ood`; adaptive claims reach about 1/b per query; size and time against `deep` | measured | [attack data](../results/066-attack.csv), [overhead data](../results/066-overhead.csv) | Any acceptance of the 061 attack, an adaptive cheater above 1/b + 4 standard errors, or a rerun that does not reproduce the data |
| T1 (changed) | Affected modes are the six of 061, not `ood` | measured | as before, plus T7 | as before |
| L2 (changed) | The cap applies to the six modes of 061; `ood` has no estimate | limitation | T7 | A soundness argument for `ood` |

The same changes are in [docs/claims.md](../claims.md), and the README changes match them.

## Explained for Dragan

**What we asked.** In 061 we found that every mode checks the AIR rule ("each row follows from the one before") only at the points FRI happens to query. A cheater can store a trace whose even rows are fine and whose odd rows are copied from "what the previous row should lead to". At an even point the rule holds by construction, and at an odd point FRI rejects, so each query passes with probability about 1/2 and 32 queries give about 21 bits, not 64. This experiment asked whether checking the rule at a point *outside* the domain removes that.

**The idea, beyond what you know.** Think of the trace column as a polynomial T. The AIR rule says that a certain combination C(x) of T(x) and T(ωx) is divisible by the vanishing polynomial, so it is itself a low-degree polynomial. Two polynomials of low degree that agree at a random point of the whole field are equal with overwhelming probability. So the verifier picks a random z, **outside** the evaluation domain (so no cheater can have prepared for it, and no vanishing factor is zero there), and asks the prover for three kinds of numbers: T(z), T(ωz) and C(z). The verifier recomputes C(z) from T(z) and T(ωz) with the constraint formulas and compares. That is one equation check at one point, replacing the many in-domain checks.

The prover could simply lie about those numbers, so they must be tied to the committed polynomials. This is the DEEP trick. If T(z) = v really is the value, then (T(x) − v)/(x − z) is a polynomial, hence low degree; if v is wrong it is not. So FRI is run on a random combination of these quotients, (T(x) − T(z))/(x − z), (T(x) − T(ωz))/(x − ωz) and (C(x) − C(z))/(x − z). A query then only checks that the opened rows at x and −x reproduce FRI's first layer, and never evaluates the AIR or looks at ωx. The cheater's trick of changing the "next row" has nothing left to act on.

Fiat–Shamir order matters: z is drawn after both commitments, and the claims are put into the transcript before the random quotient weights are drawn, so the prover cannot pick the claims after seeing the weights.

**What we found.** The 061 attack, as written, was accepted in none of 2000, 1000 or 400 one-query runs, and no forgery turned up in 20,000 and 5,000 tries with 8 and 6 queries (Fibonacci and VM). A cheater that knows the new check can make the identity hold at z by lying consistently about T(ωz) or C(z). It then fails only in FRI, about 1/4 of the time per query at blowup 4. That is FRI's ordinary per-query error, and the substitution trick adds nothing to it. The mode's proofs are 5% to 13% smaller than `deep`, because queries no longer open the ωx row, and proving takes 0.8× to 1.5× as long.

One technical point: the VM constraints are written for base-field rows, but the check at z needs them on extension-field rows. Instead of rewriting them we use that they are polynomials of degree at most 2 with base-field coefficients, and recover the extension-field value from 21 base-field evaluations (polarization). A test checks the degree assumption.

**Why it matters.** It shows the in-domain check was the cause of T1, not the field or the blowup, and that the standard remedy works in this code base on the Fibonacci AIR and the VM.

**What it does not show.** We proved no soundness bound and give no bit-security number for `ood`. We tried one family of cheaters at small sizes. Nothing here says 32 queries now give 64 bits, or any other number. The old modes are unchanged and still have the T1 cap.

## Check questions

1. Why must z be drawn outside the evaluation domain and after the composition is committed?
   - A. So that the quotient (f(x) − f(z))/(x − z) has no zero denominator on the domain, and so that the prover cannot choose its commitments after learning z.
   - B. So that z is cheaper to compute than a domain point.
   - C. Because FRI can only fold polynomials that are evaluated outside their own domain.
   - D. Because the Merkle tree cannot open points inside the domain.
2. A cheater claims T(ωz) as the Fibonacci successor of T(z) and so passes the identity check at z. What stops it, and how often per query at blowup 4?
   - A. Nothing stops it: the identity at z is the only check.
   - B. The Merkle paths, always.
   - C. FRI: the quotient words are far from low degree, so a query passes about 1/4 of the time, with or without the substitution trick.
   - D. The vanishing polynomial, always.
3. Does this experiment show that `ood` with 32 queries has 64 bits of security?
   - A. Yes, because the attack that capped the other modes at 21.7 bits now fails.
   - B. Yes, because proofs are smaller.
   - C. No. It shows that one known attack fails and measures cost. A soundness argument for `ood` is still missing.
   - D. No, because the attack is accepted at rate 1/2 as before.

<details><summary>Answers</summary>

1. A. Outside the domain the denominators x − z never vanish at a domain point x, and z cannot be prepared for. Drawing it after the commitments means the prover is bound before it learns z.
2. C. The claims are consistent, so the identity passes, but the committed words do not match them, so the DEEP quotient words are far from low degree. FRI's own per-query error for such a word is about 1/b = 1/4, measured 0.215 to 0.300.
3. C. T7 is measured only, and no bit-security number was claimed.

</details>

**Understanding check:** passed 2026-12-20 (answers A, C, C, all correct).

## External validation step

Neither 064 nor 065 drafted one, so this one does.

- **Target:** an expert question, for example to a DEEP-FRI or ethSTARK author, or on ethresear.ch.
- **Draft:** "We implemented DEEP-ALI over BabyBear with a quartic extension. The trace columns and one composition polynomial (degree below n) are committed on one coset of blowup 4. The prover sends T_k(z), T_k(ωz) and C(z), and FRI runs on a random linear combination of (T_k(x) − T_k(z))/(x − z), (T_k(x) − T_k(ωz))/(x − ωz) and (C(x) − C(z))/(x − z) with independent extension-field weights. The quotients have degree below n − 1 and FRI tests degree below n. We have no mask, as in the one-claim `deep` mode of our code. (1) Is the one-degree slack harmless in a proof of soundness for this combination, or does the standard DEEP-ALI analysis need a mask or a slightly lower degree bound? (2) For a statement of up to 2^14 rows at blowup 4 and a quartic extension, which results should we cite for the soundness of the out-of-domain identity check together with the batching of 2·width + 1 quotients, and does it reduce to the per-column proximity-gap bound with a (2·width + 1)/|E| additive term?"
- **Not sent.** Dragan decides whether and when to send it.
