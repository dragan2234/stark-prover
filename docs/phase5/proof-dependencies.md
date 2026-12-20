# From local statements to a conditional bound

See the [second derivation](mathematical-review.md) for hypotheses and evidence. Arrows denote logical use, not time order. Challenges run forward, but polynomial recovery runs backward.

```mermaid
flowchart TD
  G[External BCIKS image gap] --> C[054 conditional actual-coordinate bound]
  A[053 finite affine counting] --> C
  R[052 uniqueness] --> C
  E[055 signs and one-step recovery] --> B[056 deterministic backward induction]
  S[056 path projection and density] --> B
  C --> F[056 conditional adaptive fold count]
  B --> P2[Protocol 2 recovery outside events]
  P2 --> P3[Protocol 3 recovery outside events]
  D[057 quotient algebra and mask recovery] --> P3
  C --> H[057 conditional mask and fold count]
  F --> H
  P2 --> T[Projection recovery on S given recovers]
  P3 --> T
  C --> T
  A --> X[065 exact AIR cancellation at one fixed failure]
  R --> J[065 shifted identity on joint sites]
  Z[065 scoped clearing and degree budgets] --> J
  Z --> X
  R --> K[062 canonical decoding and invariance given joint witnesses]
  T --> L[062 existence from successful projection]
  K --> L
  M[Mathlib interpolation and 052 polynomial identity] --> V[064 descent from k base evaluations]
  V --> U[064 descent given successful decoding and base inputs]
  K --> U
  L --> U
  K --> X
  X --> Y[065 satisfaction for every qualifying joint recovery]
  J --> Y
  Y --> O[065 conditional recovery and descent]
  U --> O
  C --> O
  O --> I[Open full interactive bound]
  W[Open concrete Rust refinement and binding] --> I
  F --> I
  H --> I
  Q[052 uniform tuple count] --> I
  classDef checked fill:#e0f6e4,color:#142d19
  classDef conditional fill:#fff0c2,color:#443400
  classDef pending fill:#eee,color:#222
  class A,R,E,B,S,P2,P3,D,Q,K,M,V,U,X,J,Z,Y checked
  class C,F,H,T,L,O conditional
  class G,W,I pending
```

The arrows into [projection recovery](../experiments/063-projection-recovery.md) indicate intended inputs. The protocol instantiations remain open.

[Canonical decoding](../experiments/062-canonical-trace-decoding.md) separates two applications. Given joint witnesses, nearOfAgreementOn and uniqueDecoding identify every recovered trace polynomial with the fixed decoder output. Obtaining those witnesses from a projection additionally uses recoverProjectionOn with the good-draw predicate. The comparison between two successful recoveries needs no probability premise.

[Base-field descent](../experiments/064-base-field-descent.md) uses decodeWord_some_iff to count at least k matching positions, then identifies the mapped interpolant with the decoded polynomial. No gap premise is needed once decoding succeeds. The arrow from projection-based existence indicates one way to supply that input. The concrete domain and trace values must still be shown to lie in the base field.

[065](../experiments/065-air-cancellation-shifted-identity.md) fixes the trace exception before drawing weights. The shifted identity needs two recovered trace rows and the local rational check on the start. It uses no base descent. The combined result adds descent and a separate projection count for each later composition word under imageGap. No averaging over the full interaction has been checked.

Green means checked under the local algebraic and transcript hypotheses, including exclusions of bad events where specified. Amber adds the external affine agreement premise. Gray indicates external or unfinished work. The finite-tape proof uses earlier words only. See [056](backward-induction.md) and [057](deep-formalization.md).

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

The review statuses above describe the paper arguments. See the [Phase 5D register](formalization-progress.md) for the current kernel coverage and the [pilot report](../experiments/052-lean-formalization.md) for the original ten lemmas.
