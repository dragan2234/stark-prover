# Research protocol

Every new phase or experiment follows these rules, whoever runs it: Claude Code, Codex or a person. They apply from Experiment 060 onward. An experiment that skips a rule is not done.

Copy [docs/experiments/TEMPLATE.md](docs/experiments/TEMPLATE.md) to `docs/experiments/NNN-short-name.md` and keep its sections in order.

## 1. Prior art first

Before any design, code or proof, search for existing work:
- papers (IACR ePrint, arXiv, proceedings)
- [ArkLib](https://github.com/Verified-zkEVM/ArkLib)
- [Plonky3](https://github.com/Plonky3/Plonky3)
- other repositories relevant to the question

Under **Prior art**, record where you searched, the search terms and the date. Then say what exists and how our question differs.

If equivalent work exists, stop. Write up what you found and report to Dragan before doing anything else.

## 2. Stop criteria before running

Before running anything, fill in **Stop criteria**: which results would make us abandon or redirect the direction. Use thresholds, counterexamples or prior results. Commit the Question, Prior art, Stop criteria and Plan sections before collecting any results, so the history shows they came first.

If a criterion is met, stop and report. Do not move the threshold afterwards.

## 3. Builder ≠ critic

After the results are in, a separate review tries to show that the result is wrong, trivial or already known.
- **Who reviews.** A fresh session or the other agent, with no shared context. Give it the experiment file and the repository, not the conversation.
- **What counts.** A review in the same context does not count.
- **Recording.** Record each finding and its response (fixed, rebutted with reasons, or open) under **Critic review**. An open finding blocks "done".

## 4. Claims register

Every public claim, whether in README.md, a PR description or the docs, has an entry in [docs/claims.md](docs/claims.md). Each entry has a status and one line on what would falsify it:

- **proven**: kernel-checked or a complete written proof, with its scope stated
- **conditional**: proven or derived under premises, which the entry lists
- **measured**: observed, with a link to the raw data
- **speculative**: a hypothesis or inference not yet tested
- **limitation**: a stated gap
- **unverified**: not traced to a source; fix it or remove the public text

A claim is any stated result: a number, comparison, bound, proof, security or novelty statement, or limitation. How-to text and descriptions of the design are not claims.

Add or change the register entry in the same commit as the text that makes the claim. README.md may not state a claim that is missing from the register.

## 5. Understanding gate

Each experiment has two required sections:
- **Explained for Dragan**: a plain-language explanation for a reader who knows trace → polynomial, low degree, basic FRI, Merkle trees and Fiat–Shamir. Explain everything beyond that.
- **Check questions**: three multiple-choice questions with answers.

The agent must stop and ask Dragan before committing the final result. The experiment is done only when Dragan confirms passing the questions. Record that date in the experiment's status line. If a question is missed, improve the explanation and ask again.

## 6. External check cadence

Every two or three experiments, the **External validation step** section drafts one concrete external check. It is one of:
- a question for an expert
- an upstream issue or PR
- an ethresear.ch post

If neither of the previous two experiments drafted one, this one must. Otherwise write "Not due: last drafted in NNN."

Draft only. Never publish, post or contact anyone: Dragan decides whether and when to send. Record replies under **External confirmation** in docs/claims.md.

## 7. Honest metrics

Progress means two things: claims confirmed by people outside this project (see docs/claims.md) and Dragan's understanding (passed checks). Do not present counts of commits, theorems, pages or experiments as progress in the README, PR descriptions or progress logs.

## Done checklist

- [ ] Prior art recorded: no equivalent work found, or the experiment stopped and reported
- [ ] Stop criteria committed before results: none met, or the experiment stopped and reported
- [ ] Critic review from a separate context recorded, with no open findings
- [ ] Every new or changed claim registered in docs/claims.md
- [ ] Explained for Dragan written, and Dragan confirmed passing the check questions
- [ ] External validation step drafted, or marked not due with a reference
- [ ] Nothing pushed, published or sent without Dragan's explicit approval
