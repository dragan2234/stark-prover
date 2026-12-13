# Phase 4 · Research log

Base 26f4956, nine packages. Workspace [PR #4](https://github.com/dragan2234/stark-prover/pull/4) merged at a734490 with the same tree as the research baseline. See the [plan](docs/phase4/research-plan.md).

- [040](docs/experiments/040-extension-fields.md) Quartic validated by orbit and 16 tests. Multiply 25.74 ns versus 5.33 ns. No security inference. PR #4 CI passed.

- [041](docs/experiments/041-transcript.md) Versioned framed draws. Pinned vector and legacy replay passed. No timing claim or random-oracle proof.

- [042](docs/experiments/042-composition.md) Coefficient checks passed for both AIRs. Quartic batching helps but costs more than legacy. Small 4096-row sample.

- [043](docs/experiments/043-extension-fri.md) Ext passes coefficient, CLI and both AIR checks. Warm pilot 18.224/67.299 ms at 4096 rows. No security estimate.

- [044](docs/experiments/044-soundness.md) Exact membership union bound and 256 configurations checked. No end-to-end target supported. Analytic study only.

- [045](docs/experiments/045-deep.md) Quadratic and integration checks passed. One DEEP claim adds 16 bytes and latency. No full DEEP-FRI theorem.

- [046](docs/experiments/046-multiproofs.md) All extension commitments use canonical optional frontiers. CPU and Metal checks passed. 585128 → 303220 B. Pilot latency uncertain.

- [047](docs/experiments/047-benchmarks.md) Completed both AIR campaigns and backend comparisons. Quartic proving cost rose about 35% at the largest sizes. Shared frontiers saved 48.18% and 49.41% of quartic bytes. The interactive distance bound remains too loose for concrete security claims. Formatting, workspace check, both Clippy configurations, rustdoc, debug and release tests (88 default, 94 all features), separate CLI verification and workspace compatibility passed. Six legacy encodings matched exactly.
