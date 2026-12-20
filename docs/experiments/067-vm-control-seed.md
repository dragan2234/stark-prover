# 067 · Seed the 061 VM control

**Status:** awaiting Dragan (critic done, no open findings; check questions pending) · **Started:** 2026-12-20 · **Branch:** research/067-vm-control-seed (local, not pushed) · **Agent:** Claude Code

Follow [RESEARCH_PROTOCOL.md](../../RESEARCH_PROTOCOL.md). The Question, Prior art, Stop criteria and Plan sections are committed before any result. This closes roadmap item 6, which came from critic finding 8 of [066](066-ood-air-check.md).

## Question

The 061 VM test `quartic_vm` in [tests/query_point_attack.rs](../../tests/query_point_attack.rs) reports a control, "without substitution", over 100 seeds. For the VM, the seed only changes the random column 9 of the successor rows, and the control (`Cheat::Honest`) never stores those rows. So all 100 control runs may be the same proof with the same challenges. Is that so, and if it is, does a control with 100 distinct transcripts still accept 0 times?

A yes on both leaves 061's conclusions unchanged and makes the control a real 100-run measurement. A control that accepts at a positive rate would be a finding about 061's attack, and would stop this experiment.

## Prior art

Searched on 2026-12-20, in this repository only: `grep` for `Cheat::Honest`, `control` and `seed` in tests/, docs/experiments/061-security-transcript.md, 066 and docs/claims.md. No outside literature applies, because this is the hygiene of one test and not a protocol question, so no ePrint, ArkLib or Plonky3 search was made.

| Source | What it shows | How we differ |
|---|---|---|
| [066 Results](066-ood-air-check.md#results), critic finding 8 | The VM honest cheater produces identical bytes in every run, so a VM control row is one proof repeated. 066 seeded its own VM rows through `max_domain`. | 066 left the 061 test as it was. This experiment fixes it. |
| 061 `quartic_vm` | Control over 100 seeds, asserted equal to 0. | Not seeded. |

**Verdict.** No equivalent work: 066 identified the flaw and did not change the 061 test.

## Stop criteria

Fixed before any result.

1. **No 061 number moves.** The `Substitute` rows of `quartic_vm` (400 runs at one query, and the 6-query forgery search) must print exactly the same values as before the change, which are measured now, before editing. Only the control may change. If a Substitute value changes, I changed more than the control: stop and revert.
2. **The control must be accepted 0 times** with 100 distinct transcripts. Any acceptance means the 061 attack's control is not a control: stop and report.
3. **The flaw must be shown first.** Before the fix, a test must count the distinct proofs among the 100 control runs, and it must find fewer than 100. If it finds 100, the flaw does not exist and the experiment ends as a no-op.
4. **The fix must be guarded.** After the fix, a test asserts that the control runs have pairwise distinct proofs, so the flaw cannot return unseen.
5. **No regression.** `cargo test --workspace`, `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings` pass.
6. **No claim changes.** If docs/claims.md or the README states a number that depends on the VM control, it must be re-registered. Otherwise the register stays as it is, and this file says so.

## Plan

1. Record the current output of `cargo test --release --test query_point_attack quartic_vm -- --nocapture` as the baseline.
2. Split `quartic_attempt` into a function that returns the proof bytes and one that verifies them, with the same behavior, so tests can compare proofs.
3. Add a test that counts the distinct control proofs of the current code (criterion 3).
4. Seed the control through `max_domain`, as in 066: each run uses `max_domain + seed`, a verifier limit bound into the transcript. Leave the `Substitute` runs unseeded so that their numbers stay those of 061.
5. Rerun, compare with the baseline (criteria 1 and 2), add the distinctness guard (criterion 4).
6. Run the full checks, then a critic in a fresh context (Sonnet), recorded below.
7. Write the Explained and Check questions sections, then stop for Dragan.

Nothing is pushed, no PR is opened and nothing is merged.

## Results

All measured with `cargo test --release --test query_point_attack quartic_vm -- --nocapture`.

**Baseline** (before any edit): per-query acceptance with substitution 0.482, without substitution 0.000, and a forgery of the false R0 with 6 queries at seed 22. The refactor that splits `quartic_attempt` into `quartic_proof` and a verifying wrapper left these three outputs unchanged.

**The flaw (criterion 3).** Counting the byte-distinct proofs of the 100 unseeded control runs gave **1 distinct proof in 100 runs**. The control was one measurement repeated, not 100. The cause is as stated in the Question: the seed enters only the random column 9 of the successor rows, and the honest-rows cheater stores none of them.

**The fix.** Each control run uses `max_domain + seed`, a verifier limit that is bound into the transcript through the parameters, as 066 does. The control proofs are now **100 distinct proofs** (asserted in the test). **Criterion 2:** all 100 are rejected, and each with the error "inconsistent composition", which is the reason 061 gives, so none is malformed (asserted). The control rate is still 0.000, now over 100 independent transcripts.

**Criterion 1:** after the fix the output is 0.482, 0.000 and seed 22, as in the baseline. The `Substitute` runs are not seeded this way, so no 061 number moved.

**Criterion 5:** `cargo test --workspace` passes in release, `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings` are clean. The debug run is recorded below. **Criterion 6:** no register entry or README claim states a number that depends on the VM control. T1 cites the substitution rate only, so docs/claims.md is unchanged. The only README change removes the finished roadmap item.

**A second instance, found by the critic.** The 066 test `ood_vm_control_and_attack` had the same flaw in its honest and substituted `polynomials` rows (a probe gave 1 distinct proof in 100 runs), although 066 said it had seeded them. It is now seeded and guarded by the same distinctness check. Its results are unchanged (0 of 100, 0 of 400), so [066-attack.csv](../results/066-attack.csv) is identical, and the false sentence in 066 is corrected there.

**Fibonacci controls.** Every Fibonacci control and attack draws its trace from `fibonacci_rows`, whose interior is random in the seed. A new test checks that the 100 seeds give 100 distinct traces. I did not count distinct proofs for the v1, `ext`, `deep`, `deepali` and `ood` Fibonacci harnesses separately, but they all build their proofs from those traces.

**Changes.** [tests/query_point_attack.rs](../../tests/query_point_attack.rs) only, plus the roadmap line in the README and a pointer in 066. No library code changed.

**What this does not show.** It does not make the 061 VM result stronger: the claim T1 for the VM rests on the 400 substitution runs and the forgery at 6 queries, which were already seeded through the substituted rows. The Fibonacci controls were checked only through their shared trace source (above). The v1 VM and `mem` were never run in this harness.

## Critic review

**Reviewer:** a fresh Sonnet subagent with the repository and this file only · **Date:** 2026-12-20. It confirmed the diagnosis and the fix, the unchanged baseline (0.482, 0.000, seed 22), the refactor and that reverting the seeding fails the guard.

| # | Finding | Response | Status |
|---|---|---|---|
| 1 | Blocking: the `ood` VM honest control has the same flaw, and 066 wrongly said it was seeded | Confirmed. Seeded, guarded with a distinctness assert, results unchanged, 066 corrected | fixed |
| 2 | "Fibonacci controls vary" was never measured | Test added that the 100 seeds give 100 distinct traces; wording now says it is checked through the shared source only | fixed |
| 3 | The error-message assert does not catch a seeding regression; only the distinctness assert does | Correct, and noted. The distinctness assert is the guard (reverting the seeding makes it fail, as the critic ran) | rebutted |
| 4 | The distinctness check should be shared | `distinct` helper now used by both tests | fixed |

## Claims added/changed

None. No claim in [docs/claims.md](../claims.md) depends on the VM control, so the register is unchanged.

## Explained for Dragan

**What we asked.** A control run checks that the test can say "no". The 061 attack test for the VM ran a control, a cheater who stores honest rows and so should always be rejected, 100 times. We asked whether those were really 100 different tries.

**What we found.** They were not. Each run is a Fiat–Shamir proof: the challenges come from hashing everything the prover committed. The test's "seed" only changed one column of rows that this cheater never stores. So every run hashed to the same challenges and produced the same proof byte for byte. A result of "0 accepted in 100" was "0 accepted in 1". We fixed it by also changing a verifier resource limit, `max_domain`, that is hashed into the transcript, so each run gets its own challenges without changing the proof's meaning. Now the control is 100 distinct proofs, all rejected for the reason 061 predicts.

**Why it matters.** A control that is one run gives no estimate of a rate. Here the answer is still 0, so 061's conclusions stand, but they now rest on a real control.

**What it does not show.** It does not change the attack rates or any claim. It does not mean all controls elsewhere are sound: only this one was checked.

## Check questions

1. Why did the 100 unseeded VM control runs give one proof?
   - A. The seed did not reach anything the prover commits or hashes for a cheater that stores honest rows, so every run had the same challenges.
   - B. The Merkle tree is deterministic, so every proof is the same whatever the input.
   - C. The verifier ignores the seed.
   - D. The control was run with 1 query, and one query gives one proof.
2. Why is `max_domain` a legitimate way to vary the transcript?
   - A. It changes the number of FRI layers.
   - B. It is part of the parameters the prover and the verifier both bind into the transcript, so the proof stays valid for a verifier that uses the same value, and each value gives fresh challenges.
   - C. It changes the trace, so it makes the cheater stronger.
   - D. The verifier does not read it, so it is free.
3. After the fix the control rate is still 0.000. What does that tell us?
   - A. The T1 attack is fixed.
   - B. The 061 VM control now rests on 100 independent transcripts and still shows no acceptance, so 061's conclusion stands, and no attack rate changed.
   - C. The substitution runs are also seeded through `max_domain`.
   - D. Honest-row cheaters can never pass any query of any AIR.

<details><summary>Answers</summary>

1. A. For the honest-rows cheater, the seed only affected rows it never stored, so the commitments, the transcript and the proof were identical.
2. B. The limit is in the bound parameters, so both sides hash it, and different values give different challenges for the same proof content.
3. B. Nothing about the attack rates changed (substitution still 0.482). Only the control became a real measurement.

</details>

**Understanding check:** pending. The agent stops and asks Dragan before committing the final result.

## External validation step

Not due: last drafted in [066](066-ood-air-check.md).
