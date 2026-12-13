# Quartic challenges and proof transport for two BabyBear AIRs

[Plan](phase4/research-plan.md) · [Raw captures](results/phase4/) · [Performance tables](phase-4-performance-summary.md) · [Reproduction](phase4/reproduction.md)

## Findings

The largest serial workloads took about **35% longer** to prove with the experimental protocol than with v1. Sharing authentication paths then removed **48.18%** of the extension Fibonacci bytes and **49.41%** of the extension VM bytes, with little change in total proving time at those sizes. One additional out-of-domain claim increased prover work. The experiments do not establish any of the four target soundness levels.

The nine-package workspace is unchanged. Existing v1 APIs, binary formats and examples remain available. The separate [stark4 command](../crates/cli/src/lib.rs) requires an experimental mode and externally supplied statement. All versions expose evaluations of unmasked witness polynomials.

## Protocol design

```mermaid
flowchart TD
    A[Public statement and base-field trace] --> B[Coset LDE and trace root]
    B --> C[Quartic AIR draws]
    C --> D[Compose base quotients and commit]
    D --> E[Draw column weights and mix trace with composition]
    E --> F[Protocol 2]
    E --> G[Protocol 3 out-of-domain claim and quotient mask]
    F --> H[Quartic folds on squared base cosets]
    G --> H
    H --> I[Bind terminal coefficients and sample positions]
    I --> J[Independent paths or shared frontier]
    J --> K[Verify AIR samples and folds]
    A -. Public statement only .-> K
```

1. [040](experiments/040-extension-fields.md) establishes that u⁴−11 has a four-element Frobenius orbit. Each [field element](phase4/extension-fields.md) occupies 16 canonical bytes. The measured quartic multiply took 25.74 ns against 5.33 ns for BabyBear.
2. [041](experiments/041-transcript.md) separates AIR, protocol, purpose and ordinal in the [transcript](phase4/transcript.md). Four accepted base samples form a quartic draw.
3. [042](experiments/042-composition.md) keeps the residuals and divisors in the base field. Random [weights](phase4/composition.md) lift them to the extension. Batched inversion reduced the cost of the direct reference without recovering v1 composition latency.
4. [043](experiments/043-extension-fri.md) verifies one implicit combination of the trace columns and the composition after both commitments. The [extension FRI](phase4/fri.md) checks both signs of each fold. The verifier also checks composition at the selected sign using the authenticated successor.
5. [044](experiments/044-soundness.md) separates exact algebra, proximity and cryptographic assumptions. The [analysis](phase4/soundness-analysis.md) includes a conservative interactive distance argument and a [numerical grid](results/phase4/047-distance.csv).
6. [045](experiments/045-deep.md) implements [one DEEP reduction](phase4/deep-fri.md) before ordinary FRI. This does not implement the original paper's sequence of out-of-domain claims and reductions.
7. [046](experiments/046-multiproofs.md) gives both experimental versions a [canonical shared encoding](phase4/multiproofs.md). The two transports preserve commitments and sampled positions within each protocol.
8. [047](experiments/047-benchmarks.md) compares serial, multicore and supported hybrid paths. The retained [Phase 2 study](phase-2-research-findings.md) used different workloads, builds and protocols.

## Matched workloads

Apple M1 Pro, 16 GB unified memory, release defaults, one thread. Medians of ten measured first proofs after a discarded warmup block. The VM has 43 columns, 81 constraints and 163,836 executed instructions at 262,144 padded rows. The specialized case uses 1,048,576 two-column rows. Compare protocols **within** each workload. The two workloads perform different amounts of Fibonacci computation.

| Workload | Mode | Prove ms | Verify ms | Bytes | Peak MiB |
|---|---|---:|---:|---:|---:|
| Fibonacci | legacy | 3283.981 | 3.372 | 580008 | 880.64 |
| Fibonacci | ext | 4439.385 | 3.415 | 585128 | 967.15 |
| Fibonacci | extmp | 4437.335 | 2.597 | 303220 | 967.59 |
| Fibonacci | deep | 5696.055 | 3.463 | 585144 | 967.14 |
| VM | legacy | 3274.100 | 3.476 | 562268 | 636.70 |
| VM | ext | 4419.605 | 3.400 | 504551 | 579.92 |
| VM | extmp | 4405.447 | 2.713 | 255243 | 581.20 |
| VM | deep | 4716.746 | 3.473 | 504567 | 581.05 |

![Fibonacci proof sizes](results/phase4/charts/fib-bytes.svg)
![VM proof sizes](results/phase4/charts/vm-bytes.svg)

At the largest sizes the paired effect of extmp on proving relative to ext was +0.10% for Fibonacci and −0.46% for the VM. VM proof size already drops in ext because the new protocol reconstructs the initial mixed word and folds a single coordinate. Protocol changes confound any attribution of the full timing or memory difference to field arithmetic alone.

![Fibonacci proving](results/phase4/charts/fib-prove_ns.svg)
![VM proving](results/phase4/charts/vm-prove_ns.svg)

Curves overlap where generation time or proof length is nearly equal. Additional charts show [Fibonacci verification](results/phase4/charts/fib-verify_ns.svg), [VM verification](results/phase4/charts/vm-verify_ns.svg), [Fibonacci memory](results/phase4/charts/fib-rss_bytes.svg) and [VM memory](results/phase4/charts/vm-rss_bytes.svg).

## Hardware and outside comparisons

Three measured fresh blocks at 2²⁰ specialized rows, ordered by system. CPU and hybrid local builds used eight workers, compact trees and research transforms. Both Plonky3 and Winterfell adapters exclude trace generation and serialization from proving. Their verification timers exclude decoding. Local totals include these costs. See [driver settings](phase4/reproduction.md).

| System | First prove ms | Second prove ms | First verify ms | Bytes |
|---|---:|---:|---:|---:|
| Compact CPU v1 | 551.486 | 537.873 | 3.363 | 580008 |
| Hybrid v1 | 242.751 | 170.982 | 3.391 | 580008 |
| Compact CPU extmp | 1458.188 | 1435.370 | 2.640 | 303220 |
| Hybrid extmp | 1410.888 | 1323.764 | 2.628 | 303220 |
| Plonky3 small batch | 458.200 | — | 7.831 | 242708 |
| Winterfell | 3296.540 | — | 1.195 | 137403 |

The hybrid only offloads eligible narrow commitments. Its modest difference for extmp is consistent with most extension work remaining on CPU, but these trials do not isolate that cause. The VM extmp CPU pool took 3320.718 ms at the largest VM size. No Metal throughput claim applies to these VM proofs. Plonky3 uses a different hash, PCS and parameter set. Winterfell proves a different modular recurrence. This screen cannot rank equal-security systems.

## Soundness and open research

The quartic cardinality is about 2^123.63. A uniform challenge cancellation term of 1/Q is only one contribution. At 4096 rows, blowup four and 32 queries the conservative interactive distance estimate for width two has a query term around 0.887. This loose upper bound does not estimate an attack probability. It gives no basis for an 80-, 96-, 100- or 128-bit claim. An applicable Fiat–Shamir reduction, analysis of list proximity and independent review remain outstanding.

The most promising next question is how to recover a common set of good positions for all columns without losing a factor proportional to width. A second question is how to track shifted-row and folded-word disagreements along the same query path. On the engineering side, profile four-limb tree construction separately from extension arithmetic, compare streaming frontier generation against the current path-based implementation, and test batch inversion of the one-point quotient. These are research proposals. No novelty or security claim is attached.
