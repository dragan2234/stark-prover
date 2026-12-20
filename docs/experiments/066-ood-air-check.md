# 066 · Check the AIR out of domain (fix T1)

**Status:** in progress · **Started:** 2026-12-20 · **Branch:** research/066-ood-air-check · **Agent:** Claude Code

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

**Design adopted.** The 062 design, generalized: (1) commit the trace, then draw the composition weights and commit the composition; (2) draw z from the transcript outside the domain and send T_k(z), T_k(ωz) for every column and C(z), bound into the transcript before any later challenge; (3) the verifier checks that the AIR composition at z, computed from T(z) and T(ωz), equals C(z); (4) FRI runs on a random combination of (T_k(x) − T_k(z))/(x − z), (T_k(x) − T_k(ωz))/(x − ωz) and (C(x) − C(z))/(x − z); a query opens the trace row and composition at x and −x and evaluates no AIR. This is the standard DEEP-ALI shape and the only one that needs no in-domain AIR evaluation. The alternative, keeping `deep`'s single projected claim and its mask, does not check the AIR out of domain and is exactly what T1 attacks.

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
