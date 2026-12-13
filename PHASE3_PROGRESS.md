# Phase 3A · Bounded algebraic VM

Base `2835a4d`. Local development only. No performance runs, RAM or proof integration.

- 026 · Defined the [machine](docs/vm/architecture.md), typed operands, validated public program and initial state.
- 027 · Two-pass assembly, deterministic step/run and atomic errors. Parser, arithmetic and clock-limit tests in tests/vm.rs.
- 028 · Added the 37+P column witness, frozen terminal padding and small-trace printer.
- 029 · Direct field residuals for endpoints, deadline, arithmetic and CPU transitions. Fetch and branch relations are added in 030–031.
- 030 · One-hot public fetch and operand binding. Same-length program substitutions and malformed selectors are rejected.
- 031 · Completed conditional jumps, inverse witnesses and branch decisions. All six experiments are complete.

The [CPU AIR](docs/vm/constraints.md) has P+74 scalar relations, maximum degree two and quotient degree below the trace height. Eleven VM tests include integer oracles, altered witnesses and a quadratic finite-difference check. All four [examples](examples/vm.rs) passed. R0 outputs were 89, 42, 243 and 310.

Validation passed with 69 tests in each default profile and 73 in all-feature release. Formatting and both default and all-feature Clippy passed with warnings denied.

## Phase 3B · VM proofs

- 032 · [Polynomial AIR](docs/vm/polynomial-air.md) validated by coefficient polarization and exact division on four traces.
- 033 · Coset LDE and scope-specific quotients match every long-division result at all 2n test points.
- 034 · Bound program, endpoints, dimensions and configuration. Random composition agrees with the coefficient sum.
- 035 · Timed CPU prover with wide commitments, random projections and existing coordinate FRI. Deterministic proving passed.
- 036 · Independent sampled verifier passed all ten opcodes, three blowups, statement binding and CPU pool equality.
- 037 · Versioned binary codec and [CLI examples](docs/vm/examples.md). Five programs verified in separate processes.
