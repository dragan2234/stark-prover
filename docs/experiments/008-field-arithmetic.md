# 008 — Reduction in BabyBear

## Question

Can a shorter dependent product chain justify changing representation throughout the prover? Run `sh benches/field.sh` at 32b97d0. This builds separate native binaries with identical optimization settings. [Method](../reproduction.md) · [micro](../results/008-micro.csv) · [pilot](../results/008-pilot.csv) · [004 primitive comparison](004-plonky3-comparison.md).

The baseline takes u64 product modulo constant p. Barrett uses q = floor(product × floor(2⁶⁴/p)/2⁶⁴). Since product < p² < 2⁶⁴, q underestimates by at most one and a single subtraction suffices. Montgomery represents a as aR mod p, R=2³². Multiply two residues to x and take m = (−p⁻¹x) mod R. Then (x+mp)/R is integral, congruent to x/R and below 2p. The numerator fits u64 because p < R/2. Convert on construction and before encoding. This also charges conversion in every leaf.

An initial private-field test read Montgomery storage as canonical and failed on residue seven. The temporary harness instead checks bytes, verifies 10,000 products with a u64 oracle and runs release tests in each representation. The original private invariant is retained with the original backend. The chain folds consecutive nonzero elements by multiplication. Throughput multiplies opposed vectors into a new output. Warm ns/input use the last three iterations. P3 canonical outputs are checked after each operation. The paired system test checks archived proof digests, including all transcript challenges indirectly.

In the first part of BabyBear::batch_inverse in the emitted native assembly, the canonical loop uses umulh and msub, Barrett uses umulh and madd, and Montgomery uses umull and umaddl. Inspect with `grep -A110 'BabyBear13batch_inverse:$' target/release/deps/stark_prover*.s`. Constant remainder does not imply a hardware divide here. The standalone control FFT includes a 119 ns/input observation. It remains in the raw data. Both alternatives advanced based on the warm FFT medians. Reproduce with `python3 benches/study.py 008-paired 10 20 combined:control:1 mont:mont:1 barrett:barrett:1`.

| op | n | variant | build | first ns/input | warm median [min,max] ns/input | M/s |
|---|---:|---|---|---:|---:|---:|
| chain | 1048576 | combined | control | 4.197 | 4.541 [4.492,4.903] | 220.22 |
| throughput | 1048576 | combined | control | 1.279 | 0.874 [0.862,0.885] | 1143.95 |
| inv | 1048576 | combined | control | 116.020 | 115.886 [115.256,116.024] | 8.63 |
| fft | 1048576 | combined | control | 20.796 | 19.832 [18.088,119.262] | 50.42 |
| chain | 1048576 | mont | mont | 3.793 | 3.755 [3.746,3.768] | 266.30 |
| throughput | 1048576 | mont | mont | 1.071 | 0.795 [0.756,0.830] | 1257.29 |
| inv | 1048576 | mont | mont | 128.575 | 129.596 [128.889,130.885] | 7.72 |
| fft | 1048576 | mont | mont | 12.710 | 11.840 [11.738,12.075] | 84.46 |
| chain | 1048576 | barrett | barrett | 6.465 | 5.050 [4.352,5.657] | 198.01 |
| throughput | 1048576 | barrett | barrett | 1.047 | 0.724 [0.703,0.860] | 1381.83 |
| inv | 1048576 | barrett | barrett | 109.510 | 111.847 [110.890,113.159] | 8.94 |
| fft | 1048576 | barrett | barrett | 12.897 | 11.887 [11.711,13.041] | 84.13 |

### [008-paired](../results/008-paired.csv)

| n | case / build / threads | k | prove ms median [min,max] | verify ms | MiB | rows/s | proof B | paired ms saved | ratio | reduction % [interval] | sign p |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1048576 | barrett/barrett/1 | 10 | 3342.222 [3299.564,3579.244] | 3.040 | 879.89 | 313736 | 580008 | 66.740 | 1.026 | 1.96 [0.82,4.21] | 0.0215 |
| 1048576 | mont/mont/1 | 10 | 3396.451 [3348.447,3533.837] | 3.090 | 879.88 | 308727 | 580008 | -1.362 | 1.010 | -0.04 [-2.41,1.51] | 1.0000 |
| 1048576 | combined/control/1 | 10 | 3428.862 [3357.371,3595.127] | 3.016 | 879.87 | 305809 | 580008 | 0.000 | 1.000 | 0.00 [0.00,0.00] | 1.0000 |

Primary stage medians, ms. Transform columns are included in LDE. CPU is process core equivalents.

| variant | threads | trace | LDE | FFT | IFFT | trace tree | AIR | AIR tree | FRI | CPU |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| barrett | 1 | 2.922 | 155.471 | 107.399 | 25.490 | 1002.548 | 147.431 | 997.636 | 1030.410 | 0.99 |
| mont | 1 | 2.814 | 169.478 | 122.011 | 27.043 | 1016.109 | 157.951 | 989.897 | 1056.850 | 0.98 |
| combined | 1 | 2.801 | 235.079 | 173.052 | 40.523 | 993.942 | 141.269 | 1000.815 | 1033.700 | 0.99 |

## Decision

Adopt reciprocal reduction on AArch64 only. On these blocks the median paired saving was 66.74 ms and the LDE median fell from 235.079 to 155.471 ms. AIR increased by about 6 ms. Montgomery's chain win did not transfer reliably to complete proofs. Its encoding costs matter in a tree-heavy pipeline, although this experiment cannot isolate that effect. Keep the prior canonical representation and ordinary remainder on unmeasured architectures. Use 32b97d0 for the comparison script and old alternatives. No generalization to arbitrary fields or secure constant-time behavior.
