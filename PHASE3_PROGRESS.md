# Phase 3A · Bounded algebraic VM

Base `2835a4d`. Local development only. No performance runs, RAM or proof integration.

- 026 · Defined the [machine](docs/vm/architecture.md), typed operands, validated public program and initial state.
- 027 · Two-pass assembly, deterministic step/run and atomic errors. Parser, arithmetic and clock-limit tests in tests/vm.rs.
- 028 · Added the 37+P column witness, frozen terminal padding and small-trace printer.
- 029 · Direct field residuals for endpoints, deadline, arithmetic and CPU transitions. Fetch and branch relations are added in 030–031.
- 030 · One-hot public fetch and operand binding. Same-length program substitutions and malformed selectors are rejected.
