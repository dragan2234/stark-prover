# 050 · Removing the width loss

## Decision

**Conditional result.** Under the [ideal model](../phase5/protocol-model.md), the unique-decoding branch of [BCIKS 1.7](../phase5/literature-map.md) removes the width divisor. A separate [accepted-path derivation](../phase5/joint-proximity.md) removes the accumulated distance loss. The latter requires that a nearby polynomial agrees on the actual queried positions. This is stronger than existence of some common subset. It is subject to mathematical review.

## Numerical comparison

For n=4096, b=4, q=32, ten folds, the following are rounded single-interaction upper bounds. They are not measured failure frequencies. Each includes the field exceptions.

| Method | Protocol 2, w=2 | Protocol 2, w=43 | Protocol 3, w=2 | Protocol 3, w=43 |
|---|---:|---:|---:|---:|
| Phase 4 | 0.88672040 | 0.99185052 | 0.94171149 | 0.99591719 |
| Joint decoding only | 0.69625430 | 0.69625430 | 0.83484587 | 0.83484587 |
| BCIKS and actual paths | 0.00010045243 | 0.00010045243 | 0.00010045243 | 0.00010045243 |
| GKL corollary for projection, BCIKS for paths | 0.00010045243 | 0.00010045243 | 0.00010045243 | 0.00010045243 |
| Elementary path proof | 0.00010045243 | 0.00010045243 | 0.00010045243 | 0.00010045243 |

The displayed paths agree at this precision. At width 43 the GKL projection term is about 1.1714×10⁻²⁸ against 9.9728×10⁻³⁴ for BCIKS. The elementary argument pays about 2.4938×10⁻³⁴ here but has a smaller radius at larger blowups. Single-point DEEP adds a mask term without improving the guaranteed query term.

| b | BCIKS path radius | Protocol 2 total, q=32 | Protocol 2 total, q=128 |
|---:|---:|---:|---:|
| 4 | 1/4 | 1.0045243×10⁻⁴ | 1.0182202×10⁻¹⁶ |
| 8 | 3/8 | 2.9387359×10⁻⁷ | 7.4583447×10⁻²⁷ |
| 16 | 7/16 | 1.0090690×10⁻⁸ | 1.8345019×10⁻³² |

## Reproduce and interpret

Run with Python 3.10 or newer from the repository root.

```sh
python3 scripts/phase5/joint_proximity.py --check
python3 scripts/phase5/joint_proximity.py | cmp - docs/results/phase5/joint-proximity.csv
```

The [script](../../scripts/phase5/joint_proximity.py) computes in exact rational arithmetic and rounds each displayed probability upward independently to 60 decimal places. The [CSV](../results/phase5/joint-proximity.csv) contains 8 widths × 4 heights × 3 blowups × 7 query counts × 2 protocols × 5 methods = 6,720 data rows. The radius column is the failing-position threshold in the final sampling term. It is exact. The four separate exception columns are union bounds. The total is capped at one before display.

The two cases n=2²⁰ with b=8 or 16 exceed the default 2²² cap. Their 1,120 rows are marked math_only_above_default_cap. All other grid points are within that cap. Widths are algebraic scenarios assuming the same degree inventory. Only width 2 represents this Fibonacci AIR and only admissible program lengths can instantiate CPU widths. No Rust configuration was changed. Inapplicable theorem rows in the [matrix](../phase5/theorem-applicability.md) have no numerical bound and are excluded from the five methods. In particular the November 5 display, list transfer, full DEEP-FRI and Fiat–Shamir are undefined here.

**Direct finite checks.** All 390,625 ordered pairs of length-four F₅ words were tested against constants at radius one mismatch for all five scalar choices. At most two draws violated actual-coordinate recovery. All 65,536 subsets of 16 positions passed the fiber and shift inequalities. The script checks the method ordering and width independence on the grid. These examples do not prove the general results.

## Remaining research

**Unresolved.** External review should check the actual-coordinate quantifiers, row shift intersection and AIR semantics first. A useful next question is whether a list of possible trace witnesses can be fixed before the AIR weights with explicit list and cancellation costs. This is a research direction, not a claim of novelty. No concrete executable security level follows.
