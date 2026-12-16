# 062 · DEEP-ALI prototype

**Status:** prototype · **Started:** 2026-12-16 · **Branch:** research/062-deep-ali, from research/061-security-transcript at 34e86e3 · **Agent:** Claude Code

This is an engineering prototype, not an experiment under [RESEARCH_PROTOCOL.md](../../RESEARCH_PROTOCOL.md). Dragan waived the protocol for it: no critic review, no reference-tool comparison, no parameter sweep, no benchmark, no calculator change, no claims entry and no README claim. It establishes no security level.

## Why

[061](061-security-transcript.md) found that every mode checks the AIR identity only at in-domain query points (claim T1). A next-row substitution passes each query of a false statement with probability about 1/2, at any blowup. DEEP-ALI checks the identity once, at a random point z outside the evaluation domain, and uses FRI to tie the values claimed there to the committed polynomials. The technique is from BGKS19 (DEEP-FRI, ePrint 2019/336), not re-read for this prototype. Nothing here is new.

## What was built

A mode `deepali` for the Fibonacci AIR, on `ext` (quartic challenges). The code is [deepali.rs](../../crates/core/src/experimental/deepali.rs), a child module of `experimental`.

1. The prover commits the trace, draws the `ext` composition weights and commits the composition.
2. It draws z with `deep::outside`, which never returns a base-field value, so neither z nor ωz lies in the domain. It sends T_k(z) and T_k(ωz) for both columns and C(z), and binds them in the transcript.
3. The verifier checks once that the composition the AIR demands at z, from T(z) and T(ωz), equals C(z). The check lifts `quartic::Weights` to the extension field: the same weights, vanishing factors and degree shifts.
4. Both draw five weights and run FRI on the combination of (T_k(x) − T_k(z))/(x − z), (T_k(x) − T_k(ωz))/(x − ωz) and (C(x) − C(z))/(x − z). The folds, layers and queries are those of `ext`. A query opens the trace row and the composition value at x and −x and checks only that they reproduce the first layer. It reads no row at ωx and evaluates no AIR.

The proof has header `STK7` and version 5, and `Mode` does not list it. `stark4 prove|verify deepali FILE fib N A B X Y` runs it, and the `vm` form is refused.

Outside the new file the changes are one `pub mod deepali;` line in `experimental.rs`, a `deepali` branch in the CLI, and in [query_point_attack.rs](../../tests/query_point_attack.rs) a new test with its helpers and a `Debug` derive on `Cheat`. No existing mode, format or API changed, and the four [060 fixture](060-vm-memory.md) proofs still match their SHA-256 hashes.

## Results

All measured, at small sizes.

- **Honest proofs verify** for n = 8 to 256 at blowups 4 and 8, and through the CLI at n = 4096. The CLI proof is 234,488 bytes, against 249,000 for `ext` on the same statement. That is one run each. It is not a benchmark and not a comparison at equal security.
- **Tampering is rejected.** A changed T_k(z), T_k(ωz) or C(z), a changed root, a false final state, other parameters and another format all fail. Flipping any single byte of a 16-row proof fails, at every position.
- **The 061 attack is rejected.** `deepali_rejects_the_substitution` writes the deepali schedule independently, with the 061 cheater's rows. Its control reproduces the honest prover byte for byte, so a rejection is not a malformed proof. The cheater picks its claims in three ways:
  - the evaluations of its low-degree P and G, which fail the identity at z;
  - the same with C(z) patched so that the identity holds;
  - the attack lifted to z: T(ωz) is claimed to be the successor of T(z), so the transitions hold at z.

  With the default 32 queries, all 300 forged proofs were rejected (n = 16 and 32, 25 seeds, with and without the substitution). The first kind fails at the identity. The other two pass it and fail in FRI.
- **One query, 400 runs, n = 16, blowup 4.**

| Cheater's claims | Stored rows = P | Substituted rows |
|---|---:|---:|
| P's values at z and ωz, G(z) | 0.000 | 0.000 |
| C(z) patched | 0.273 | 0.240 |
| T(ωz) = successor of T(z) | 0.212 | 0.237 |

  `ext` and `deep` accept the substitution at 0.5 per query (061, T1). Here the substitution no longer helps: the rate is the same without it. For this cheater what remains is FRI's own per-query error. Its terminal polynomial matches 4 of the 16 final values, so 1/4 per query, and 32 queries leave (1/4)^32 = 2^−64. That describes this cheater, not every cheater.
- **The test has teeth.** With the identity check removed from the verifier, or with the terminal check removed, it fails with "forgery accepted". Both mutations were reverted.

## What was not checked

- **Soundness.** No theorem was applied or derived. Open points:
  - the DEEP quotients have degree below n − 1, but FRI tests degree below n, and the one-degree slack was not analysed (`deep` multiplies by a mask (x + γ) for a related reason, and this mode does not);
  - the random combination of five quotients;
  - the error of the identity at z;
  - how the proximity-gap results apply.

  So nothing says what this prototype's soundness is, only that this cheater fails.
- **The 061 calculator** has no `deepali` mode and does not describe it. `docs/claims.md` and the README are unchanged.
- **The transcript.** The order was built so that each prover message is bound before the challenges that depend on it, but the 061 Stage 2 audit (independent replay, fault runs) was not repeated.
- **Attacks.** One cheater family, with three claim strategies, at n = 16 and 32 and blowup 4. Not tried: the reserved-orbit refinement, cheaters that commit layers other than the folds of their own word, a P chosen so that the claims also fit FRI, other blowups and larger n.
- **Scope.** Fibonacci only. The extension-field residuals are written by hand for this AIR and tested against the base-field ones. A general AIR needs an extension-field `residuals` in the `Air` trait, which was not changed. The VM and `mem` are not supported.
- **Review.** No critic and no external review. Only these tests have checked the code.
- **Zero knowledge.** None. The claims reveal evaluations of the trace and the composition outside the domain, and the `deep` mask is not used.
- **Cost.** One proof-size observation, with no timing, no sweep and no comparison at equal security.
- **Format.** `STK7` version 5 is not stable.

## Reproduce

```sh
cargo test -p stark-core --lib deepali
cargo test --release --test query_point_attack deepali -- --nocapture
cargo run --release --bin stark4 -- prove deepali /tmp/da.bin fib 4096 1 1 269186017 253024456
cargo run --release --bin stark4 -- verify deepali /tmp/da.bin fib 4096 1 1 269186017 253024456
```

The last two numbers are the final row of the Fibonacci trace of 4,096 rows modulo p.
