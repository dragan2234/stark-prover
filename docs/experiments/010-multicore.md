# 010 — Bounded parallelism

## Question and scheduling

Can the single-thread bottleneck be addressed by assigning disjoint ordered ranges to workers? Run `sh benches/scale.sh` at 014a8a8, then the finalist command below. The [pilot](../results/010-pilot.csv) isolates stages. The [scan](../results/010-scan.csv) covers each worker count at 2²⁰. See [measurement protocol](../reproduction.md). All processes run serially relative to one another.

Each local process constructs and drops one explicit Rayon pool inside proving time. Parallel code requires the parallel feature and a Rayon worker context. The serial selector schedules no parallel stage even inside the pool. The P3 comparison uses its parallel feature and RAYON_NUM_THREADS. Parallel fold, AIR, tree and FFT work all share the same pool. The six performance cores and two efficiency cores are scheduled by macOS. No worker affinity or core identity is inferred from timings.

* Columns share immutable forward and inverse plans and zip the two ordered outputs. FFT stage tasks partition disjoint butterfly groups, with a sequential tail when fewer than four groups remain. The two transform counters in parallel column runs are maxima of each column's corresponding timer. They cannot be added to recover elapsed LDE.
* Parallel leaves preserve enumeration. Parallel parents write a disjoint upper slice after resizing it. Small levels are sequential. Compact variants compute entire aligned subtrees per task.
* AIR tasks start at row j with x = sωʲ and xⁿ⁻¹. They use the shared periodic table, global wraparound indices and private 1024-point batch scratch. FRI tasks initialize their β/x at the start of each 4096-row range.
* The two initial commitments are dependent. The trace root fixes the AIR weights, so the composition tree cannot start independently. Each FRI commitment fixes the next fold challenge. No root or transcript update is reordered.

The release pool test compares full bytes at 8192 rows with one and three workers. Every benchmark process verifies and matches the archived digest. Scaling below uses time at one worker of the same implementation divided by time at t workers. Efficiency divides that speedup by t. Process CPU includes startup and verification. A one-shot screen is noisy and gives no confidence interval for the optimum.

| system | workers | seconds | speedup | efficiency | MiB | LDE ms | trace tree | AIR | AIR tree | FRI |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| all | 1 | 3.4595 | 1.00 | 100.0% | 859.7 | 158.24 | 1025.50 | 159.77 | 1022.05 | 1092.39 |
| all | 2 | 1.7919 | 1.93 | 96.5% | 880.1 | 81.38 | 529.55 | 83.17 | 528.86 | 567.45 |
| all | 3 | 1.3767 | 2.51 | 83.8% | 880.1 | 67.47 | 411.01 | 54.22 | 414.17 | 428.44 |
| all | 4 | 1.0184 | 3.40 | 84.9% | 880.1 | 68.57 | 295.63 | 54.18 | 286.12 | 312.48 |
| all | 5 | 0.8349 | 4.14 | 82.9% | 880.3 | 57.91 | 242.73 | 41.29 | 237.03 | 254.45 |
| all | 6 | 0.7222 | 4.79 | 79.8% | 880.4 | 57.96 | 191.45 | 28.69 | 222.62 | 219.99 |
| all | 7 | 0.7381 | 4.69 | 67.0% | 880.4 | 58.57 | 203.30 | 45.86 | 196.31 | 232.59 |
| all | 8 | 0.6769 | 5.11 | 63.9% | 880.6 | 59.48 | 190.13 | 26.15 | 181.51 | 218.22 |
| p3 | 1 | 2.6403 | 1.00 | 100.0% | 527.6 | — | — | — | — | — |
| p3 | 2 | 1.3031 | 2.03 | 101.3% | 527.6 | — | — | — | — | — |
| p3 | 3 | 0.9626 | 2.74 | 91.4% | 527.8 | — | — | — | — | — |
| p3 | 4 | 0.6987 | 3.78 | 94.5% | 527.9 | — | — | — | — | — |
| p3 | 5 | 0.6232 | 4.24 | 84.7% | 528.0 | — | — | — | — | — |
| p3 | 6 | 0.5680 | 4.65 | 77.5% | 528.2 | — | — | — | — | — |
| p3 | 7 | 0.5248 | 5.03 | 71.9% | 528.4 | — | — | — | — | — |
| p3 | 8 | 0.5393 | 4.90 | 61.2% | 528.5 | — | — | — | — | — |

## Finalist selection

In the scan, full retention stopped improving monotonically after six workers. Eight gave the lowest local full-tree time. P3 reached its lowest single observation at seven. The compact eight-worker screen beat full retention, so the paired comparison also probes the neighboring counts. Compared with the single-worker serial selector, parallel stage dispatch at one worker added about 14.7 ms in this scan. This is an aggregate algorithm and scheduling difference, not isolated pool creation cost. At 2¹⁸ the tree-only pilot measured 279 ms against 811 ms serial. AIR alone did not help that run, and the full combination reached 202 ms.

```sh
python3 benches/study.py 010-paired 10 20 serial:pool:1 all:pool:8 m8pool:pool:6 m8pool:pool:7 m8pool:pool:8 m256pool:pool:8 p3:multi:7 p3:multi:8
```

### [010-paired](../results/010-paired.csv)

| n | case / build / threads | k | prove ms median [min,max] | verify ms | MiB | rows/s | proof B | paired ms saved | ratio | reduction % [interval] | sign p |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1048576 | p3/multi/8 | 10 | 494.820 [476.865,574.573] | 7.775 | 528.34 | 2119106 | 241300 | 2773.385 | 6.612 | 84.86 [82.93,85.25] | 0.0020 |
| 1048576 | p3/multi/7 | 10 | 514.137 [500.385,552.604] | 7.754 | 528.28 | 2039488 | 242708 | 2761.112 | 6.364 | 84.28 [83.79,84.64] | 0.0020 |
| 1048576 | m256pool/pool/8 | 10 | 637.310 [625.555,675.572] | 3.061 | 131.33 | 1645316 | 580008 | 2633.614 | 5.134 | 80.54 [79.93,80.71] | 0.0020 |
| 1048576 | m8pool/pool/8 | 10 | 579.741 [572.688,816.968] | 3.057 | 207.48 | 1808696 | 580008 | 2690.123 | 5.643 | 82.27 [81.36,82.50] | 0.0020 |
| 1048576 | m8pool/pool/7 | 10 | 612.587 [596.847,1103.792] | 3.076 | 207.39 | 1711718 | 580008 | 2658.817 | 5.341 | 81.28 [78.61,81.58] | 0.0020 |
| 1048576 | m8pool/pool/6 | 10 | 640.830 [630.805,886.015] | 3.058 | 207.32 | 1636278 | 580008 | 2633.324 | 5.105 | 80.42 [80.08,80.72] | 0.0020 |
| 1048576 | all/pool/8 | 10 | 628.775 [617.836,766.607] | 3.060 | 880.53 | 1667650 | 580008 | 2644.277 | 5.203 | 80.78 [78.58,81.08] | 0.0020 |
| 1048576 | serial/pool/1 | 10 | 3271.752 [3264.910,3335.110] | 3.036 | 880.05 | 320494 | 580008 | 0.000 | 1.000 | 0.00 [0.00,0.00] | 1.0000 |

Primary stage medians, ms. Transform columns are included in LDE. CPU is process core equivalents.

| variant | threads | trace | LDE | FFT | IFFT | trace tree | AIR | AIR tree | FRI | CPU |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| p3 | 8 | 2.094 | — | — | — | — | — | — | — | 6.35 |
| p3 | 7 | 2.121 | — | — | — | — | — | — | — | 5.65 |
| m256pool | 8 | 2.735 | 57.967 | 33.758 | 8.797 | 153.838 | 26.467 | 154.689 | 234.244 | 6.39 |
| m8pool | 8 | 2.769 | 57.052 | 32.964 | 8.737 | 156.709 | 25.851 | 159.168 | 177.267 | 6.94 |
| m8pool | 7 | 2.775 | 58.093 | 34.066 | 8.796 | 167.236 | 27.314 | 165.941 | 183.803 | 6.12 |
| m8pool | 6 | 2.756 | 57.393 | 34.517 | 8.546 | 175.677 | 28.565 | 175.433 | 195.205 | 5.40 |
| all | 8 | 2.750 | 57.910 | 33.516 | 8.609 | 172.374 | 25.715 | 172.464 | 199.415 | 6.50 |
| serial | 1 | 2.745 | 139.657 | 95.857 | 23.058 | 984.960 | 146.839 | 983.837 | 1017.048 | 1.00 |

## Decision

Accept bounded parallelism as opt-in. Run `cargo run --release --features parallel,compact --example parallel -- 8`. Without a pool the ordinary path stays serial. Eight compact workers gave the best local paired median of 579.741 ms, 5.643× the serial selector (70.5% efficiency relative to that control), using 207.48 MiB. Full retention cost 628.775 ms. The seven-worker compact maximum exceeded a second. The faster P3 median at eight was 494.820 ms with 528.34 MiB under different proof assumptions. [Thread chart](../results/threads.svg). These are observed settings, with no optimality claim outside this host and workload.
