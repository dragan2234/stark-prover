# NNN · Title

**Status:** in progress · **Started:** YYYY-MM-DD · **Branch:** research/NNN-short-name · **Agent:** Claude Code or Codex

<!-- Status moves through: in progress → awaiting critic → awaiting Dragan → done (check questions passed YYYY-MM-DD). It can also end as stopped (prior art or stop criterion). -->

Follow [RESEARCH_PROTOCOL.md](../../RESEARCH_PROTOCOL.md). Commit the first four sections before collecting any results.

## Question

State the one question this experiment can answer. Say what a yes or a no would change.

## Prior art

Searched on YYYY-MM-DD:
- papers (IACR ePrint, arXiv, proceedings)
- ArkLib
- Plonky3
- other repositories (name them)

Search terms: …

| Source | What it already shows | How our question differs |
|---|---|---|
| | | |

**Verdict:** either no equivalent found, or equivalent found (then stop and report).

## Stop criteria

Commit these before any result.

- Abandon the direction if …
- Redirect if …

## Plan

Steps, data to collect, commands and time budget.

## Results

What was found, with links to data or proofs. Give the uncertainty and any deviations from the plan.

## Critic review

**Reviewer:** a fresh session or the other agent, with no shared context · **Date:** … · **Brief:** show that the result is wrong, trivial or already known.

| # | Finding | Response | Status |
|---|---|---|---|
| 1 | | | fixed, rebutted or open |

## Claims added/changed

| ID | Claim | Status | Evidence | Falsified by |
|---|---|---|---|---|
| | | proven, conditional (list premises), measured (link data) or speculative | | |

Make the same changes in [docs/claims.md](../claims.md) in the same commit.

## Explained for Dragan

Write for a reader who knows trace → polynomial, low degree, basic FRI, Merkle trees and Fiat–Shamir. Explain anything beyond that in plain words, covering:
- what we asked
- what we found
- why it matters
- what it does not show

## Check questions

1. …
   - A. …
   - B. …
   - C. …
   - D. …
2. …
3. …

<details><summary>Answers</summary>

1. X, because …
2. …
3. …

</details>

**Understanding check:** pending. The agent stops and asks Dragan before committing the final result.

## External validation step

If neither of the previous two experiments drafted a step, draft one here. Otherwise write "Not due: last drafted in NNN."

- **Target:** an expert question, an upstream issue or PR, or an ethresear.ch post
- **Draft:** …
- **Not sent.** Dragan decides whether and when to send it.
