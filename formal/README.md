# Lean proofs for the Phase 5 argument

> **Status.** This is a learning formalization, and it is not new. [ArkLib](https://github.com/Verified-zkEVM/ArkLib) (checked at deda469) proves equivalent or stronger results. It proves the BCIKS unique-decoding correlated agreement that is assumed here as `BCIKS`/`imageGap`, along with Reed–Solomon line MCA in that regime, recovery on accepting positions, and FRI soundness against adaptive provers. Its proofs use only the three standard axioms. See [058 overlap](../docs/phase5/theorem-overlap.md), [058 originality](../docs/phase5/research-originality.md) and [059 axiom check](../docs/experiments/059-arklib-axioms.md). The original proofs are unchanged.

This is a standalone Lake project. It needs no Cargo build, Rust bindings or proof files. [Stark.lean](Stark.lean) reexports the proofs from the Stark directory, including the original ten in [Basic.lean](Stark/Basic.lean). The [Phase 5D register](../docs/phase5/formalization-progress.md) covers the declarations and their assumptions, including [projection recovery](Stark/Projection.lean), [canonical trace decoding](Stark/Decoder.lean), [base-field descent](Stark/BaseField.lean) and [scoped AIR recovery](Stark/AirRecovery.lean). For the pilot see the [learning guide](../docs/phase5/lean-learning-guide.md) and [scope and axioms](../docs/experiments/052-lean-formalization.md).

## Reproduce

Use Lean 4.19.0 through elan with the checked-in lean-toolchain or put the matching release bin directory on PATH. The [lockfile](lake-manifest.json) pins Mathlib v4.19.0 at c44e0c8ee63ca166450922a373c7409c5d26b00b and its transitive dependencies. Run from the repository root in a POSIX shell. A fresh checkout needs network access for dependencies.

```sh
cd formal
lean --version
MATHLIB_NO_CACHE_ON_UPDATE=1 lake build cache
lake env lean --run .lake/packages/mathlib/Cache/Main.lean get \
  Mathlib.Algebra.Polynomial.Roots Mathlib.LinearAlgebra.Lagrange Mathlib.Data.Fintype.BigOperators \
  Mathlib.Algebra.Order.BigOperators.Group.Finset Mathlib.Data.Rat.Defs Mathlib.Tactic.Ring
lake build
lake env lean Stark.lean
```

The interpreter command avoids executing the compiled cache helper, which macOS rejected on the test machine. The final command rechecks the source for import errors. Run the audit below to print all dependencies on a warm build. With dependencies already cached, only the last two commands are needed. Keep .lake/ untracked.

Run the same verification gate as [Lean CI](../.github/workflows/lean.yml) from this directory with Python 3 and Bash available.

```sh
bash verify.sh
```

The gate checks project sources for placeholders and custom axioms, builds the library, checks Stark.lean directly, then runs [Audit.lean](Audit.lean) against the compiled module. The audit requires all listed declarations to be theorems and checks their transitive axiom dependencies against the documented allowlist. It then checks [AirChecks.lean](AirChecks.lean) on boundary cases. The source check also reserves the standalone placeholder and axiom keywords in comments. Any failing command stops the job.

## Reading the proof

Lean checks a proposition by checking a term of that type. Mathlib supplies finite sets, polynomial roots, finite function spaces and arithmetic. The proofs use ordinary tactic scripts and the kernel checks the resulting terms. The finite domain is represented by a finite type for counting and by a finite set of field elements for polynomial evaluation. Neither representation includes a claim about the Rust code. The [FRI induction](../docs/phase5/backward-induction.md) models the folding transcript and adaptive incoming words. The [single-point recovery](../docs/phase5/deep-formalization.md) adds a mask after the claim. [Experiment 065](../docs/experiments/065-air-cancellation-shifted-identity.md) proves scoped AIR satisfaction under the local check and recovery hypotheses. The projection exception count retains the external imageGap premise. The full interactive transcript, commitment assumptions and Rust correspondence remain outside the proof.
