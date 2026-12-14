# 059 · ArkLib axiom check

**Result.** Two independent kernel-level methods were run on a local from-source build of ArkLib deda469. Both found that all seven ArkLib declarations cited in [058](058-comparative-verification.md) depend only on Lean's standard axioms `propext`, `Classical.choice` and `Quot.sound`. Neither method found `sorryAx` or a custom axiom. The 058 conclusions about ArkLib therefore stand.

The "external admit" docstring in `BCIKS20/EpsCa.lean` is **stale**. `CodingTheory.rs_epsCa_le_in_unique_decoding_range` (BCHKS25 Thm 1.3) is now axiom-clean as well. It was a `sorry` until ArkLib PR #756, merged 2026-08-18 21:42 UTC. The docstring was written about 90 minutes earlier, in PR #762, and was never updated.

| declaration | module | `#print axioms` | axiomsweep |
|---|---|---|---|
| `ProximityGap.RS_correlatedAgreement_affineLines_uniqueDecodingRegime` | `…ProximityGap.BCIKS20.AffineLines.UniqueDecoding` | clean | clean |
| `ProximityGap.correlatedAgreement_affine_spaces` | `…ProximityGap.BCIKS20.AffineSpaces` | clean | clean |
| `ProximityGap.correlatedAgreement_affine_coefficients` | `…ProximityGap.BCIKS20.AffineCoefficients` | clean | clean |
| `ProximityGap.rs_mcaError_le_of_le_relUDR` | `…ProximityGap.BCIKS20.EpsCa` | clean | clean |
| `Fri.FoldTrace.exists_codeword_agree_on` | `ArkLib.ProofSystem.Fri.QuerySoundness` | clean | clean |
| `Fri.Spec.soundness_proximity` | `ArkLib.ProofSystem.Fri.Spec.Soundness` | clean | clean |
| `Fri.Spec.rbr_soundness` | `ArkLib.ProofSystem.Fri.Spec.Soundness` | clean | clean |
| `CodingTheory.rs_epsCa_le_in_unique_decoding_range` (docstring check) | `…ProximityGap.CapacityBounds.UniqueDecoding` | clean | clean |

Here "clean" means the declaration depends on exactly `[propext, Classical.choice, Quot.sound]`.

## Setup

- **Lean.** Official release `lean-4.36.0-darwin_aarch64.zip`, commit 611c117. Its sha256 `35ea8a8e…16e39` matches the asset digest that GitHub records. elan was not used.
- **ArkLib** deda469. The checkout sits at `../upstream/ArkLib`, outside this repository.
- **Mathlib** fc4f59e (v4.36.0). Its oleans came from `lake exe cache get`: 9,117 files in 2 min 56 s.
- **Other dependencies**, built from source at their manifest revisions:
  - VCVio a67dc14
  - CompPoly ab99722
  - PolyFun ecbda70
  - cslib 22b3963
  - batteries b4b25a3
- **Build.** Only the seven modules containing the targets were built (`lake build <modules>`). That took 8,811 jobs in 9 min 34 s on an M1 Pro, of which 355 were ArkLib modules. There were no errors. The one warning was Lake's "building from source; failed to fetch GitHub release". No full ArkLib build or `validate.sh` was run.
- The probe file was a non-module Lean file in `../upstream/checks/`, run with `lake env lean`.

## Method 1 · `#print axioms`, exact output

```
'controlSorry' depends on axioms: [sorryAx]
ProximityGap.RS_correlatedAgreement_affineLines_uniqueDecodingRegime: kind=theorem body=true bodyConstants=(some 141) module=(some ArkLib.Data.CodingTheory.ProximityGap.BCIKS20.AffineLines.UniqueDecoding)
ProximityGap.correlatedAgreement_affine_spaces: kind=theorem body=true bodyConstants=(some 308) module=(some ArkLib.Data.CodingTheory.ProximityGap.BCIKS20.AffineSpaces)
ProximityGap.correlatedAgreement_affine_coefficients: kind=theorem body=true bodyConstants=(some 125) module=(some ArkLib.Data.CodingTheory.ProximityGap.BCIKS20.AffineCoefficients)
ProximityGap.rs_mcaError_le_of_le_relUDR: kind=theorem body=true bodyConstants=(some 57) module=(some ArkLib.Data.CodingTheory.ProximityGap.BCIKS20.EpsCa)
Fri.FoldTrace.exists_codeword_agree_on: kind=theorem body=true bodyConstants=(some 274) module=(some ArkLib.ProofSystem.Fri.QuerySoundness)
Fri.Spec.soundness_proximity: kind=theorem body=true bodyConstants=(some 176) module=(some ArkLib.ProofSystem.Fri.Spec.Soundness)
Fri.Spec.rbr_soundness: kind=theorem body=true bodyConstants=(some 190) module=(some ArkLib.ProofSystem.Fri.Spec.Soundness)
CodingTheory.rs_epsCa_le_in_unique_decoding_range: kind=theorem body=true bodyConstants=(some 176) module=(some ArkLib.Data.CodingTheory.ProximityGap.CapacityBounds.UniqueDecoding)
'ProximityGap.RS_correlatedAgreement_affineLines_uniqueDecodingRegime' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'ProximityGap.correlatedAgreement_affine_spaces' depends on axioms: [propext, Classical.choice, Quot.sound]
'ProximityGap.correlatedAgreement_affine_coefficients' depends on axioms: [propext, Classical.choice, Quot.sound]
'ProximityGap.rs_mcaError_le_of_le_relUDR' depends on axioms: [propext, Classical.choice, Quot.sound]
'Fri.FoldTrace.exists_codeword_agree_on' depends on axioms: [propext, Classical.choice, Quot.sound]
'Fri.Spec.soundness_proximity' depends on axioms: [propext, Classical.choice, Quot.sound]
'Fri.Spec.rbr_soundness' depends on axioms: [propext, Classical.choice, Quot.sound]
'CodingTheory.rs_epsCa_le_in_unique_decoding_range' depends on axioms: [propext, Classical.choice, Quot.sound]
```

The output omits one compiler warning, "declaration uses `sorry`", which comes from the deliberate control.

**Controls:**

- `controlSorry` shows that the probe detects `sorryAx`.
- `body=true` with 57–308 constants shows that every proof term was loaded in this non-module client.
- A first run printed `hasValue=false` for every declaration. That is expected: in Lean 4.36, `ConstantInfo.hasValue` is false for theorems unless `allowOpaque := true` is passed (`Lean/Declaration.lean`). The control was rewritten to read `value? (allowOpaque := true)`.

**Caveat.** For imported declarations, Lean 4.36's `CollectAxioms` reads axiom lists that were precomputed when each module was compiled. For ArkLib those lists come from our local compile. For Mathlib they come from the downloaded cache. Method 2 does not depend on these precomputed lists.

## Method 2 · ArkLib `axiomsweep --check`, exact summary

```
axiomsweep: 157 declarations across 10 modules under #[ArkLib.Data.CodingTheory.ProximityGap.BCIKS20.AffineLines.UniqueDecoding, ArkLib.Data.CodingTheory.ProximityGap.BCIKS20.AffineSpaces, ArkLib.Data.CodingTheory.ProximityGap.BCIKS20.AffineCoefficients, ArkLib.Data.CodingTheory.ProximityGap.BCIKS20.EpsCa, ArkLib.Data.CodingTheory.ProximityGap.CapacityBounds.UniqueDecoding, ArkLib.ProofSystem.Fri.QuerySoundness, ArkLib.ProofSystem.Fri.Spec.Soundness]
  sorryAx-tainted: 0
  non-standard-axiom-tainted: 0 (axioms: #[])
axiomsweep: check passed (no sorry or non-standard axioms).
```

**How the sweep works:**

- It walks `getUsedConstantsAsSet` over each constant's type and value, transitively through all dependencies, including Mathlib and core.
- It then repairs mutual-inductive cycles to a fixpoint.
- The 10 swept modules are the 7 roots plus `AffineSpaces.Basic`, `AffineCoefficients.Basic` and `CapacityBounds.UniqueDecoding.Internal`.
- In the JSON report, each of the eight targets lists exactly `["Classical.choice", "Quot.sound", "propext"]`.
- ArkLib's own acceptance test `ArkLibTest/ProofSystem/Fri/Soundness.lean` pins the same output for the three FRI soundness theorems with `#guard_msgs`. That test was not run here.

## Docstring check

`ArkLib/Data/CodingTheory/ProximityGap/BCIKS20/EpsCa.lean`, lines 27–40, says that BCHKS25 Thm 1.3 "is an external admit" and is "still admitted". Three pieces of evidence show this is stale:

- At d713c22, the theorem body was `sorry -- ABF26-T4.9.2; external admit [BCHKS25 Thm 1.3].`
- PR #756 (7d6b127) moved the theorem to `CapacityBounds/UniqueDecoding.lean` with a proof, no `sorry`, and a 1,610-line internal file.
- Both methods above report the theorem clean.

The comparison in that paragraph, that BCIKS has a factor n which Theorem 1.3 removes, remains accurate. Only the admission wording is out of date. This is a candidate first contribution; see [arklib-first-contributions.md](../phase5/arklib-first-contributions.md).

## Effect on 058

There is no correction to the axiom-related conclusions. "No sorry" is now verified at kernel level by two methods, not only by grep. Two items that 058 left unresolved are now settled: `#print axioms` was unverified, and the docstring was unexplained. Update notes have been added to [theorem-overlap.md](../phase5/theorem-overlap.md) and [upstream-opportunities.md](../phase5/upstream-opportunities.md).

**Limits:**

- Mathlib oleans are trusted from cache.mathlib.org.
- Only the dependency cone of these seven modules was checked, not all of ArkLib.
- The statements were not re-audited against their papers.
- Kernel acceptance says nothing about whether a statement means what its docstring claims.

## Reproduce

Run this outside this repository, with the Lean 4.36.0 release `bin` on `PATH`:

```sh
cd ../upstream/ArkLib            # git checkout deda469
lake exe cache get
lake build ArkLib.Data.CodingTheory.ProximityGap.BCIKS20.AffineLines.UniqueDecoding \
  ArkLib.Data.CodingTheory.ProximityGap.BCIKS20.AffineSpaces \
  ArkLib.Data.CodingTheory.ProximityGap.BCIKS20.AffineCoefficients \
  ArkLib.Data.CodingTheory.ProximityGap.BCIKS20.EpsCa \
  ArkLib.Data.CodingTheory.ProximityGap.CapacityBounds.UniqueDecoding \
  ArkLib.ProofSystem.Fri.QuerySoundness ArkLib.ProofSystem.Fri.Spec.Soundness
lake env lean ../checks/AxiomCheck.lean
lake exe axiomsweep --check --root <each module above>
```

`AxiomCheck.lean` imports the seven modules. It defines `theorem controlSorry : (1 : Nat) = 2 := by sorry`, prints the kind, `value? (allowOpaque := true)` and module of each target, and then runs `#print axioms` on each of the eight names above.
