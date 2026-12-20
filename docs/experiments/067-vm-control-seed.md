# 067 · Seed the 061 VM control

**Status:** in progress · **Started:** 2026-12-20 · **Branch:** research/067-vm-control-seed (local, not pushed) · **Agent:** Claude Code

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
