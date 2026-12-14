# From local statements to a conditional bound

See the [second derivation](mathematical-review.md) for hypotheses and evidence. Arrows denote logical use, not time order. Challenges run forward, but polynomial recovery runs backward.

```mermaid
flowchart TD
  R1[RS roots and uniqueness] --> R3[Actual-coordinate lemma]
  R2[BCIKS affine agreement] --> R3
  R8[Elementary substitute at smaller radius] -->|alternative to BCIKS| R3
  R3 --> R4[Backward induction]
  F[Equal fibers and exact terminal] --> R4
  R4 --> M[Recover mixed word]
  R3 -->|optional mask| M
  M --> T[Decode trace and composition on S]
  R3 --> T
  R1 --> D[Fix trace decoder before weights]
  D --> A[AIR noncancellation]
  T --> H[Cleared polynomial identity]
  X[Shift intersection and degree inventory] --> H
  H --> C[Contradiction for large S]
  A --> C
  C --> B[Conditional interactive bound]
  P[Prefix bounds and uniform tuple counts] --> B
```

| Phase 5A claim | Review status | Dependency or qualification |
|---|---|---|
| Code distance, rounding, uniqueness | VERIFIED BY DIRECT DERIVATION | R1, distinct points |
| Uniform image of coefficients | VERIFIED BY DIRECT DERIVATION | R2, equal kernel fibers |
| BCIKS 1.2 and 1.7 | VERIFIED BY PUBLISHED THEOREM | R2, unique interval only |
| §1 every matching site | VERIFIED BY DIRECT DERIVATION | R3, R1–R2 |
| §2 projected sets, sign reconstruction, terminal induction | VERIFIED BY DIRECT DERIVATION | R4, simultaneous R3 |
| §3 one-point recovery | VERIFIED BY DIRECT DERIVATION | R5, z outside domain |
| §4 exception list | REQUIRES CLARIFICATION | Include mask for protocol 3 |
| §4 degree inventory and shifted identity | VERIFIED BY DIRECT DERIVATION | R6, built-in AIRs |
| §5 ideal acceptance bound | CONDITIONALLY VALID | R7, binding oracles and fresh coins |
| §6A old recurrence | CONDITIONALLY VALID | Phase 4 schedule and ideal model |
| §6B joint-only comparison | CONDITIONALLY VALID | R2 in that recurrence |
| §6C normalized GKL comparison | CONDITIONALLY VALID | Revised Corollary 6 as mapped in [048](literature-map.md), not used in R7 |
| Early GKL offset and cardinality wording | UNRESOLVED | Do not import as written |
| §7 affine-line alternative | VERIFIED BY DIRECT DERIVATION | R8, odd characteristic and smaller radius |
| Concrete Rust/Fiat–Shamir security | UNRESOLVED | No computational reduction |

No entry in this register certifies a Lean proof. The [pilot report](../experiments/052-lean-formalization.md) records the separate kernel coverage.
