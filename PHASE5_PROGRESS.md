# Phase 5A · Mathematical soundness

PR #5 merged at 7d02130. Local branch research/phase-5a-proximity-soundness starts there. No protocol or benchmark changes.

- [048](docs/experiments/048-proximity-literature.md) Reviewed primary versions. BCIKS Theorem 1.7 includes the offset. The two Gao–Kan–Li versions differ. Use the unique-decoding regime and verify path preservation separately. No Fiat–Shamir transfer.

- [049](docs/experiments/049-theorem-transfer.md) Matched commitments, folding and terminal queries to Rust. Verified equal fibers and the shifted-row identity on the grid. Selected BCIKS unique branch. The hash transform and AIR semantics remain assumptions.
