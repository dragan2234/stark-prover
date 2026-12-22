# Formal verification

The [literature review](phase5/literature-map.md) examines Reed–Solomon proximity gaps. In the unique-decoding regime, [BCIKS Theorem 1.7](https://www.math.toronto.edu/swastik/GS-FRI.pdf) gives correlated agreement on a common set for the composition word and all trace columns. The [protocol model](phase5/protocol-model.md) maps the hypotheses to the Rust prover and verifier.

The [informal derivation](phase5/joint-proximity.md) follows passing FRI paths backward from the terminal polynomial. It uses equal-size fibers and controls accidental agreement at individual positions. The [mathematical review](phase5/mathematical-review.md) clarifies the additional mask exception in protocol 3. See the [proof dependencies](phase5/proof-dependencies.md).

## Lean verification coverage

**What Lean establishes.** Given a good projection draw and enough matching sites, the recovered trace columns agree with the committed words on the original accepting set. Within the unique-decoding radius, every successful recovery of the same fixed columns yields the same trace polynomials, even when later challenges and accepting sets differ. If the domain and trace values come from the base field, those polynomials have base-field coefficients. With the scoped local checks and sufficient shifted overlap, every such recovery outside the fixed AIR exception set satisfies the abstract AIR.

The [Lean project](../formal/Stark.lean) uses Lean 4.19.0 and Mathlib v4.19.0. The [compiled declaration audit](../formal/Audit.lean) permits only `propext`, `Classical.choice` and `Quot.sound`. The [formalization register](phase5/formalization-progress.md) lists the checked statements and their hypotheses.

| Proof step | What Lean checks |
|---|---|
| [052 · Foundations](../formal/Stark/Basic.lean) | Finite sets, polynomial identity, RS distance lower bound, unique decoding and query counts |
| [053 · Affine cancellation](../formal/Stark/Affine.lean) | Uniform fibers, exact zero counts and a union bound over coordinates |
| [054 · Actual-coordinate recovery](../formal/Stark/Agreement.lean) | Outside one exceptional set, every close polynomial recovers joint agreement at every matching site |
| [055 · Binary FRI](../formal/Stark/Folding.lean) | Opposite signs, squaring fibers, degree bounds and one-step recovery |
| [056 · Backward induction](phase5/backward-induction.md) | Recovery on the original passing positions through any finite binary schedule, plus adaptive fold counts |
| [057 · Single-point DEEP](phase5/deep-formalization.md) | Quotient reconstruction, the claimed value at the off-domain point and combined mask and fold counts |
| [063 · Projection recovery](../formal/Stark/Projection.lean) | Given `recovers`, a degree-below-k mixture witness on S with at most e sites outside S yields joint witnesses on S and a polynomial identity for the mixture |
| [062 · Canonical trace decoding](../formal/Stark/Decoder.lean) | The decoder returns `none` exactly when no nearby polynomial exists. For 1 ≤ k ≤ m and 2e < m − k + 1, at most one polynomial fits each word on the m-point domain |
| [064 · Base-field descent](../formal/Stark/BaseField.lean) | Interpolation at k distinct base points with base values identifies the decoded polynomial as the image of a base polynomial of degree below k |
| [065 · Scoped AIR recovery](../formal/Stark/AirRecovery.lean) | For a fixed trace, the exceptional fraction of full independent weight draws is at most 1/Q under uniform sampling. The later projection bound still needs `imageGap` for each composition word. |
| [069 · Honest `ood` construction](../formal/Stark/Ood.lean) | In the polynomial model, DEEP quotients of columns of degree below n and their fixed combinations have degree at most n − 2. Given the honest quotient identity, the composition has degree below n and the check at z passes. No soundness statement |

**Prior work.** This is a learning formalization. The [original comparison](experiments/058-comparative-verification.md) found overlap for 49 of the 68 declarations it surveyed. [ArkLib](https://github.com/Verified-zkEVM/ArkLib) at deda469 already proves unique-decoding correlated agreement, Reed–Solomon line MCA, backward FRI recovery and adaptive FRI soundness. See the [upstream axiom check](experiments/059-arklib-axioms.md).

**External premise.** In the unique-decoding regime, let M be the domain size and Q the field size. The BCIKS hypothesis `imageGap` says that if more than M/Q of the distinct words in a fixed affine family are close to the code, the offset and all directions agree with low-degree polynomials on a common set at the same radius. The conditional proofs take this implication explicitly. Lean has not proved BCIKS here.

**Deterministic recovery.** Outside the defined exceptional draws, the backward induction recovers a polynomial on the same passing paths, including schedules that stop with a nonconstant terminal polynomial. With one DEEP mask it also recovers the original mixed word on those sites and proves P(z) = v.

**Conditional counting.** For uniform fold challenges and incoming words fixed by earlier draws, the exceptional fraction is at most (m − Mᵣ)/Q. A single mask adds at most m/Q when the word, point and claim are fixed before the mask. Here m and Mᵣ are the initial and terminal domain sizes. These counts cover only this part of the interaction.

```mermaid
flowchart TD
    A[Checked affine cancellation and RS lemmas] --> B[Conditional actual-coordinate bound]
    G[External BCIKS premise] --> B
    F[Checked binary FRI and path density] --> R[Deterministic backward recovery outside exceptions]
    R --> D[Single-point DEEP recovery outside exceptions]
    B --> C[Conditional adaptive exception counts]
    R --> T[Projection recovery given a good draw]
    D --> T
    B --> T
    T --> U[Canonical trace under unique decoding]
    U --> V[Base-field descent given embedded nodes and values]
    U --> X[Scoped AIR satisfaction given joint witnesses and local checks]
    A --> X
    X --> Y[Conditional projection and AIR recovery]
    V --> Y
    B --> Y
    Y --> I
    Z[Open Rust refinement and binding] --> I[Open full interactive soundness bound]
    C --> I
    classDef checked fill:#e0f6e4,color:#142d19
    classDef conditional fill:#fff0c2,color:#443400
    classDef openTask fill:#eee,color:#222
    class A,F,R,D,U,V,X checked
    class B,C,T,Y conditional
    class G,Z,I openTask
```

**Remaining obligations**

- Connect verifier openings, the BabyBear embedding and the concrete domain to the model. Show that the committed trace is fixed before the AIR weights and that the recovered FRI word matches the projection on the accepting set.
- Supply `imageGap` or retain it as an explicit assumption. Relate the actual emitted constraints to the scoped Lean model. The CPU all-row expressions still require a concrete translation and degree check.
- Combine the conditional bounds across adaptive histories and final queries. The full interactive theorem remains open. Computational commitment binding, Fiat–Shamir security and verification of the Rust implementation require separate arguments. The single-point construction covers one DEEP step.

[Lean learning guide](phase5/lean-learning-guide.md) · [Detailed proof dependencies](phase5/proof-dependencies.md) · [Reproduction instructions](../formal/README.md)

Phase 5 used AI assistance for the literature search, mathematical derivations, second review, Lean proofs and documentation. The original second review used the same project context. The critics of Experiments 060–065 were AI agents in fresh contexts. None of these reviews is external peer review, and the project makes no novelty claim.
