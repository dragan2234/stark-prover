# Code map

See the [Cargo workspace](architecture/workspace.md) for crate ownership, flags and build commands.

The crate root exports the statement, trace, configuration, proof, prover
and verifier. The default library depends on BLAKE3. The optional parallel feature adds Rayon. See [backend selection](reproduction.md) for the checkpointed CPU and Metal paths.

```mermaid
flowchart TD
    T[Fibonacci trace] --> L[Two coset LDEs]
    L --> R[Trace tree]
    R --> W[Transcript weights]
    L --> C[Pointwise AIR quotients]
    W --> C
    P[Public inputs and config] --> W
    P --> C
    C --> S[Composition tree]
    R --> F[Coordinate-wise FRI]
    S --> F
    F --> Q[Terminal coefficients and sampled openings]
    Q --> V[Independent verifier]
    P --> V
```

| Rust module | Responsibility |
| --- | --- |
| field, polynomial | Canonical residues and dense ascending coefficients, including reference long division |
| fft, domain | Iterative FFT plans, recursive oracle, reusable LDE buffer, coset scaling and domain squaring |
| trace, fibonacci | Width-generic column storage, two-column generation and direct AIR residuals |
| config | Checked size products, parameter limits and coset construction |
| composition | Quotient evaluation and degree adjustment shared by prover and verifier |
| merkle, transcript | Fixed-width rows, authenticated openings, framed challenges |
| fri | Two initial trees, then one tree of triples per intermediate layer |
| proof | Initial transcript framing, bounded binary reader and proof types |
| prover, verifier | Separate public entry points and orchestration |

The prover checks the witness locally before committing. The verifier never
calls that check. It receives a statement and settings from its caller,
replays the challenges, authenticates queried rows and evaluates only the
needed AIR and terminal expressions. The first FRI pair doubles as the
current-row opening. The next row has a separate trace path unless n=2.

With fixed settings, proving uses $O(N\log N)$ arithmetic and $O(N)$
storage. The retained trees form a geometric series. Independent Merkle
paths at each fold cost $O(q\log^2 N)$ digests and verification work,
plus the bounded terminal evaluation. Small examples can reveal all rows
through repeated openings. The format contains no dedicated witness or
full-layer arrays.

Start with the coefficient reference in [composition.rs](../crates/core/src/composition.rs), then read
the standalone tests in [fri.rs](../crates/core/src/fri.rs) and the public API in [integration.rs](../tests/integration.rs).
The FRI entry points expect a transcript already bound to the initial roots.
Use the crate-level `prove` and `verify` functions for the complete protocol.
