# stark-prover · agent instructions

CLAUDE.md and AGENTS.md are identical. Edit both together.

This is an experimental STARK prover and algebraic register VM in Rust. It uses the BabyBear field, BLAKE3 Merkle commitments and FRI, with experimental quartic-extension protocols (`stark4`) and optional Apple Metal acceleration. `formal/` holds a Lean 4 learning formalization of FRI soundness lemmas. This is educational research: it has no zero-knowledge and no certified security level.

## Where things live

- `crates/`: the workspace crates: field, polynomial, commitments, metal, runtime, core (AIR, transcript, FRI, Fibonacci), vm and cli.
- `src/`: the root package, including the `vm` binary.
- `formal/`: the Lean 4.19.0 and Mathlib v4.19.0 project (`Stark/*.lean`, `Audit.lean`, `verify.sh`).
- `docs/experiments/`: one file per experiment (`NNN-name.md`).
- `docs/results/`: raw data.
- `docs/phase4/`, `docs/phase5/`: protocol and soundness notes.
- `docs/claims.md`: the claims register.
- `docs/learning/`: learning notes for Dragan.
- `scripts/`, `benches/`: analysis and benchmark harnesses.
- `comparisons/`: Plonky3, Winterfell and security-estimator harnesses with pinned versions, outside the workspace.
- `PHASE*_PROGRESS.md`, `RESEARCH_PROGRESS.md`: progress logs.

## Checks

```sh
cargo test --workspace
cd formal && lake build && bash verify.sh
```

CI also runs `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings`. The first Lean build needs the Mathlib cache; see `formal/README.md`.

## Rules

- Follow RESEARCH_PROTOCOL.md for any experiment. Use docs/experiments/TEMPLATE.md.
- Never add a README claim not in docs/claims.md.
- Never push, publish or contact anyone without explicit approval.
