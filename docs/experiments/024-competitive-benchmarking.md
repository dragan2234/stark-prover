# 024 · Competitive benchmarking

## Question and controls

Can the selected local CPU or hybrid backend beat the fastest available pinned Plonky3 DFT on the same Fibonacci endpoints? Compare first proofs in fresh processes, then proof three in the same processes as a short warm proxy. The median of paired reductions uses the faster P3 backend **within each block**. This intentionally gives the competitor hindsight. See the [predeclared protocol](024-preregistration.md) committed before pilot and confirmation. Two 25-block sessions reverse timing order, separated by smaller and wider workloads. Each block launches four separate processes, each producing three proofs. Verification and serialization are outside prove. No overlapping benchmarks. Each session retains its own warmup. The comparison against archived implementations uses 30 separate blocks.

[Methods and reproduction](../phase-2-reproduction.md) · [Raw captures](../results/phase2/) · [First-proof distribution](../results/phase2/charts/latency.svg)

## What coincides

For v1 and P3 the statement has two BabyBear columns from (1,1), n−1 Fibonacci transitions and four endpoint equalities. The P3 adapter checks endpoints and verifies its own proof. AIR2 comparisons implement both guarded transition equations and four boundary checks per pair, including distinct initial states. P3 checks all endpoints against the local generator. Local canonical hashes agree across v1 configurations. AIR2 bytes have separate fixtures per shape. P3 proof sizes and digests can vary due to grinding.

## What differs

| Dimension | v1 | Pinned P3 | Supplemental Winterfell |
|---|---|---|---|
| Arithmetic | BabyBear base challenges, canonical rejection | BabyBear, quartic binomial extension | Goldilocks, quadratic extension |
| Coin | tagged BLAKE3 | Poseidon2 duplex width 16 | default random coin, BLAKE3-256 |
| Commitment | indexed binary BLAKE3, coordinate folds | binary Poseidon2 MMCS, two-adic FRI PCS | BLAKE3, DEEP composition |
| Expansion / max fold | 4 / 2 | 2 / 8 | 4 / 8 |
| Queries | 32 with replacement | 100 | 50 |
| Grinding | none | 10 batch, 0 commit, 16 query bits | none |
| End | 16 evaluations | final length 1 | remainder bound 31 |

Use the unmodified high-arity P3 preset in both DFTs. See [004](004-plonky3-comparison.md) and [013](013-final-comparison.md) for locked configurations. These are end-to-end engineering costs. Equal security is neither established nor expected. The Goldilocks recurrence is a different modular statement. The local design has no soundness proof or masking. Hybrid access to the GPU differs from CPU-only P3 and Winterfell. First and third trials include new transcript state and prove setup. The hybrid keeps only the helper and Metal resources across proofs. Process-level CPU percentages cover all three calls and include non-proving work.

## Reading the tables

Units are milliseconds unless marked. For the first table, the denominator is the baseline. AB pools sessions. Later first/second/third tables use small as reference and report the ratio of medians. Process metrics include the separate control sample after the repeated-proof rows. In the smaller-size comparison the local hybrid uses fixed b8. The pilot used the 2²⁰ schedule hint at every size and is excluded. The CPU screen used dense (all levels), compact (8) and sparse (256). Higher-level conclusions use compact. For wide comparisons gpucol is AIR2 b8, and standard and small denote Plonky3 implementations of the same public constraints. No 50-block inference applies to these wider screens.

## Decisions

The prespecified interval clears zero in both sessions and pooled. The hybrid won 50 of 50 first-proof pairs against the per-block minimum, saving 53.84% [53.35,55.03]. P3 small was the faster P3 by pooled median, though standard sometimes won. Local CPU lost all 50 pairs to the per-block minimum. The hardware-assisted result does not transfer to every AIR. At 65,536×32 the small-batch P3 median was 53.725 ms vs 232.720 for the AIR2 hybrid on Fibonacci and 55.118 vs 242.697 on the nonlinear recurrence. Reject a general backend ranking.

First-to-third hybrid trace tree time fell from 79.538 to 27.638 ms. LDE also fell from 30.210 to 22.639 ms. These changes include process and scheduling effects. FRI was largest on proof three (51.035 ms). The 200 ms target is met in the short warm sample only. The repeated-proof sample includes its own first-proof costs in process CPU time. One host, short sessions, possible time dependence, no power or hardware occupancy counters and different proof systems constrain interpretation.

The historical sample has a much heavier tail than A/B. Its fresh hybrid P95 was 862.576 ms, maximum 1036.410 ms. The fresh ratio of original to hybrid medians was 29.282×. The paired reduction against 013 alone was 33.06% [31.62,35.92], 27 wins in 30. All observations remain. Thermal and scheduling causes were not isolated.

Supplementary sustained run, outside the preregistered confirmation, used 30 consecutive proofs (sh benches/phase2/sustain.sh). First and second took 220.383 and 167.409 ms. The remaining 28 had median 169.690 and P95 204.405 ms. Including startup, the sum of proving intervals gives 5,962,997 rows/s and 5.45 seconds of whole-process wall gives about 5.77 million rows/s including verification and encoding. One sequence does not estimate variation across independent service lifetimes.

## Paired confirmation

| Session | proof | denominator | candidate | base ms | ms | saved | % | interval | × | W/L |
|---|---|---|---|---|---|---|---|---|---|---|
| A | 1 | oracle | hybrid | 466.387 | 215.876 | 248.808 | 53.65 | 52.03…55.11 | 2.160 | 25/0 |
| A | 1 | small | hybrid | 466.387 | 215.876 | 248.808 | 53.76 | 52.03…55.56 | 2.160 | 25/0 |
| A | 1 | std | hybrid | 486.497 | 215.876 | 272.897 | 56.41 | 55.26…57.25 | 2.254 | 25/0 |
| A | 1 | oracle | cpu | 466.387 | 557.510 | -96.210 | -20.44 | -23.53…-17.90 | 0.837 | 0/25 |
| B | 1 | oracle | hybrid | 476.760 | 216.246 | 258.855 | 54.73 | 53.19…55.37 | 2.205 | 25/0 |
| B | 1 | small | hybrid | 480.846 | 216.246 | 263.968 | 54.76 | 53.75…55.81 | 2.224 | 25/0 |
| B | 1 | std | hybrid | 488.227 | 216.246 | 271.365 | 55.68 | 55.03…56.30 | 2.258 | 25/0 |
| B | 1 | oracle | cpu | 476.760 | 570.204 | -86.136 | -18.29 | -22.59…-16.76 | 0.836 | 0/25 |
| AB | 1 | oracle | hybrid | 472.216 | 216.061 | 254.772 | 53.84 | 53.35…55.03 | 2.186 | 50/0 |
| AB | 1 | small | hybrid | 472.368 | 216.061 | 257.388 | 54.33 | 53.56…55.37 | 2.186 | 50/0 |
| AB | 1 | std | hybrid | 487.609 | 216.061 | 271.448 | 55.97 | 55.26…56.54 | 2.257 | 50/0 |
| AB | 1 | oracle | cpu | 472.216 | 560.851 | -93.645 | -20.35 | -22.24…-17.57 | 0.842 | 0/50 |
| A | 3 | oracle | hybrid | 433.280 | 153.263 | 279.921 | 64.67 | 64.01…65.18 | 2.827 | 25/0 |
| A | 3 | small | hybrid | 433.280 | 153.263 | 282.412 | 65.18 | 64.08…65.78 | 2.827 | 25/0 |
| A | 3 | std | hybrid | 447.911 | 153.263 | 296.276 | 65.96 | 64.73…66.77 | 2.923 | 25/0 |
| A | 3 | oracle | cpu | 433.280 | 546.264 | -115.208 | -27.44 | -29.20…-23.50 | 0.793 | 0/25 |
| B | 3 | oracle | hybrid | 432.577 | 155.083 | 276.117 | 64.62 | 63.07…65.18 | 2.789 | 25/0 |
| B | 3 | small | hybrid | 437.274 | 155.083 | 279.737 | 64.62 | 63.07…65.18 | 2.820 | 25/0 |
| B | 3 | std | hybrid | 453.705 | 155.083 | 294.457 | 66.09 | 65.08…66.72 | 2.926 | 25/0 |
| B | 3 | oracle | cpu | 432.577 | 560.971 | -125.488 | -28.85 | -33.22…-24.92 | 0.771 | 0/25 |
| AB | 3 | oracle | hybrid | 432.929 | 153.830 | 279.507 | 64.65 | 63.66…65.04 | 2.814 | 50/0 |
| AB | 3 | small | hybrid | 435.315 | 153.830 | 280.217 | 64.91 | 63.66…65.23 | 2.830 | 50/0 |
| AB | 3 | std | hybrid | 451.516 | 153.830 | 295.627 | 66.02 | 65.29…66.63 | 2.935 | 50/0 |
| AB | 3 | oracle | cpu | 432.929 | 550.299 | -120.935 | -28.32 | -29.87…-25.55 | 0.787 | 0/50 |

### Proof 1

| log | case | pairs | median | min | max | p95 | saved | % | 95% CI (%) | × | W/L | MiB | verify |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 | small | 50 | 472.368 | 449.152 | 682.800 | 578.745 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 533.90 | 7.770 |
| 20 | hybrid | 50 | 216.061 | 205.704 | 365.581 | 249.864 | 257.388 | 54.33 | 53.56…55.37 | 2.186 | 50/0 | 144.05 | 3.102 |
| 20 | cpu | 50 | 560.851 | 539.079 | 706.324 | 668.913 | -92.137 | -20.11 | -21.50…-17.31 | 0.842 | 3/47 | 213.73 | 3.083 |
| 20 | std | 50 | 487.609 | 470.369 | 855.986 | 563.588 | -16.027 | -3.40 | -4.98…-1.57 | 0.969 | 10/40 | 536.12 | 7.784 |


### Proof 2

| log | case | pairs | median | min | max | p95 | saved | % | 95% CI (%) | × | W/L | MiB | verify |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 | small | 50 | 438.551 | 418.863 | 637.324 | 498.644 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 533.90 | 7.757 |
| 20 | hybrid | 50 | 155.686 | 146.065 | 201.602 | 179.912 | 279.263 | 64.53 | 63.87…65.21 | 2.817 | 50/0 | 144.05 | 3.080 |
| 20 | cpu | 50 | 547.527 | 525.724 | 691.427 | 613.626 | -113.667 | -26.51 | -27.84…-25.29 | 0.801 | 1/49 | 213.73 | 3.079 |
| 20 | std | 50 | 453.763 | 436.626 | 692.868 | 542.075 | -25.401 | -5.78 | -7.60…-3.21 | 0.966 | 8/42 | 536.12 | 7.797 |


### Proof 3

| log | case | pairs | median | min | max | p95 | saved | % | 95% CI (%) | × | W/L | MiB | verify |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 | small | 50 | 435.315 | 415.782 | 579.261 | 528.316 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 533.90 | 7.734 |
| 20 | hybrid | 50 | 153.830 | 144.902 | 231.366 | 172.248 | 280.217 | 64.91 | 63.66…65.23 | 2.830 | 50/0 | 144.05 | 3.091 |
| 20 | cpu | 50 | 550.299 | 524.574 | 719.961 | 633.304 | -114.954 | -26.78 | -28.77…-22.82 | 0.791 | 1/49 | 213.73 | 3.084 |
| 20 | std | 50 | 451.516 | 430.911 | 741.155 | 517.383 | -17.870 | -4.07 | -6.22…-2.89 | 0.964 | 11/39 | 536.12 | 7.734 |

## Process metrics

| proof | case | proof B median | rows/s | CPU % | GPU command time / prove % |
|---|---|---|---|---|---|
| 1 | small | 242708 | 2,219,829 | 617.4 | — |
| 1 | hybrid | 580008 | 4,853,152 | 225.5 | 26.0 |
| 1 | cpu | 580008 | 1,869,616 | 700.9 | — |
| 1 | std | 242708 | 2,150,445 | 640.3 | — |
| 2 | small | 242708 | 2,390,999 | 617.4 | — |
| 2 | hybrid | 580008 | 6,735,200 | 225.5 | 34.2 |
| 2 | cpu | 580008 | 1,915,114 | 700.9 | — |
| 2 | std | 242708 | 2,310,843 | 640.3 | — |
| 3 | small | 242708 | 2,408,778 | 617.4 | — |
| 3 | hybrid | 580008 | 6,816,467 | 225.5 | 33.9 |
| 3 | cpu | 580008 | 1,905,466 | 700.9 | — |
| 3 | std | 242708 | 2,322,344 | 640.3 | — |
| 1 | old | 580008 | 160,800 | 98.9 | — |
| 1 | fft | 580008 | 279,176 | 98.8 | — |
| 1 | history | 580008 | 3,130,089 | 147.1 | — |
| 1 | serial | 580008 | 316,776 | 99.1 | — |
| 1 | low | 580008 | 310,746 | 99.4 | — |
| 1 | winter | 137403 | 306,408 | 98.5 | — |
| 1 | hybrid | 580008 | 4,708,550 | 187.0 | 25.2 |

### 024-controls

| log | case | pairs | median | min | max | p95 | saved | % | 95% CI (%) | × | W/L | MiB | verify |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 | old | 30 | 6520.975 | 6338.675 | 7438.673 | 6808.570 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 876.23 | 3.126 |
| 20 | fft | 30 | 3755.966 | 3662.278 | 4954.837 | 4333.302 | 2704.691 | 41.99 | 41.46…42.73 | 1.736 | 30/0 | 875.42 | 3.129 |
| 20 | history | 30 | 334.999 | 303.850 | 809.452 | 779.356 | 6131.972 | 94.80 | 94.55…94.95 | 19.466 | 30/0 | 265.14 | 3.114 |
| 20 | serial | 30 | 3310.155 | 3233.117 | 5565.009 | 5141.365 | 3160.128 | 48.78 | 48.32…49.12 | 1.970 | 30/0 | 879.86 | 3.083 |
| 20 | low | 30 | 3374.388 | 3311.576 | 5389.075 | 5362.423 | 3075.727 | 47.87 | 46.95…48.53 | 1.932 | 30/0 | 118.78 | 3.082 |
| 20 | winter | 30 | 3422.155 | 3285.145 | 6645.703 | 5284.981 | 3054.493 | 47.15 | 46.34…47.82 | 1.906 | 30/0 | 1394.04 | 1.246 |
| 20 | hybrid | 30 | 222.696 | 202.300 | 1036.410 | 862.576 | 6240.942 | 96.55 | 96.42…96.64 | 29.282 | 30/0 | 142.17 | 3.093 |

### 024-cpu

| log | case | pairs | median | min | max | p95 | saved | % | 95% CI (%) | × | W/L | MiB | verify |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 | cpu | 10 | 574.544 | 550.560 | 611.236 | 611.236 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 208.61 | 3.093 |
| 20 | dense | 10 | 612.353 | 599.621 | 716.025 | 716.025 | -43.280 | -7.74 | -19.19…-4.09 | 0.938 | 0/10 | 880.67 | 3.132 |
| 20 | sparse | 10 | 615.145 | 605.446 | 728.153 | 728.153 | -40.128 | -6.95 | -11.58…-1.90 | 0.934 | 0/10 | 135.48 | 3.223 |

### 024-sizes

| log | case | pairs | median | min | max | p95 | saved | % | 95% CI (%) | × | W/L | MiB | verify |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 12 | small | 10 | 6.229 | 5.134 | 19.389 | 19.389 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 6.30 | 2.919 |
| 12 | std | 10 | 6.980 | 5.362 | 13.519 | 13.519 | 0.032 | 1.87 | -90.27…41.98 | 0.892 | 5/5 | 6.32 | 2.905 |
| 12 | cpu | 10 | 6.117 | 5.872 | 6.816 | 6.816 | 0.128 | 2.06 | -14.38…32.07 | 1.018 | 6/4 | 3.67 | 1.358 |
| 12 | hybrid | 10 | 44.656 | 43.493 | 46.322 | 46.322 | -37.586 | -603.38 | -733.89…-365.10 | 0.139 | 0/10 | 3.69 | 1.346 |
| 16 | small | 10 | 35.282 | 34.052 | 39.197 | 39.197 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 37.20 | 5.100 |
| 16 | std | 10 | 39.984 | 35.901 | 44.946 | 44.946 | -3.538 | -9.69 | -19.28…-0.30 | 0.882 | 1/9 | 37.62 | 5.097 |
| 16 | cpu | 10 | 43.237 | 40.890 | 88.087 | 88.087 | -8.187 | -23.36 | -29.39…-8.21 | 0.816 | 0/10 | 15.62 | 2.149 |
| 16 | hybrid | 10 | 65.998 | 61.146 | 72.142 | 72.142 | -31.041 | -86.40 | -93.45…-71.34 | 0.535 | 0/10 | 18.19 | 2.147 |
| 18 | small | 10 | 129.689 | 119.707 | 138.848 | 138.848 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 133.08 | 6.357 |
| 18 | std | 10 | 128.127 | 124.718 | 135.379 | 135.379 | 3.290 | 2.47 | -4.63…4.46 | 1.012 | 7/3 | 134.17 | 6.356 |
| 18 | cpu | 10 | 149.384 | 142.288 | 173.077 | 173.077 | -19.367 | -14.97 | -20.39…-10.29 | 0.868 | 0/10 | 54.33 | 2.582 |
| 18 | hybrid | 10 | 107.280 | 98.840 | 112.719 | 112.719 | 21.664 | 16.74 | 12.21…23.14 | 1.209 | 10/0 | 56.30 | 2.604 |

## AIR2 and matched P3 pairs

| width | rule | case | median ms | paired reduction vs local % | interval | wins | proof B |
|---|---|---|---|---|---|---|---|
| 8 | fib | gpucol | 109.370 | 0.00 | 0.00…0.00 | 0 | 527536.0 |
| 8 | fib | p3wide | 43.969 | 62.19 | 53.05…66.39 | 10 | 159911.0 |
| 8 | fib | p3widesmall | 43.377 | 62.27 | 57.63…64.72 | 10 | 159767.0 |
| 8 | quad | gpucol | 107.880 | 0.00 | 0.00…0.00 | 0 | 527536.0 |
| 8 | quad | p3wide | 37.557 | 66.22 | 62.28…70.14 | 10 | 160487.0 |
| 8 | quad | p3widesmall | 37.214 | 66.12 | 59.91…71.58 | 10 | 160487.0 |
| 32 | fib | gpucol | 232.720 | 0.00 | 0.00…0.00 | 0 | 976432.0 |
| 32 | fib | p3wide | 54.754 | 76.45 | 74.40…78.02 | 10 | 170343.0 |
| 32 | fib | p3widesmall | 53.725 | 76.82 | 73.51…78.08 | 10 | 170183.0 |
| 32 | quad | gpucol | 242.697 | 0.00 | 0.00…0.00 | 0 | 976432.0 |
| 32 | quad | p3wide | 58.356 | 77.03 | 70.74…78.19 | 10 | 168679.0 |
| 32 | quad | p3widesmall | 55.118 | 77.32 | 71.10…78.39 | 10 | 168887.0 |
