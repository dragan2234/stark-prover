# 011 — Safe packed arithmetic on ARM64

## Question

Does explicitly packing four canonical residues help beyond ordinary release compilation? At 3daa3dc run `sh benches/simd.sh`. The script disables LLVM loop and SLP vectorizers for scalar, leaves native defaults for auto, uses wide 1.7.1 for explicit four-lane kernels and adds the 010 pool for vector. Disabling two passes does not guarantee scalar execution of library calls, BLAKE3 assembly or all compiler idioms. See [method](../reproduction.md), [primitive observations](../results/011-micro.csv) and [pilot](../results/011-pilot.csv).

## Arithmetic and correctness

Let R=2³². Compute low and high words of x=ab. With q=low(x)p⁻¹ mod R, x−qp has zero low word. Compute high(x)+p−high(qp), reduce once, then apply the same operation using R² mod p to restore canonical form. Each step stays below 2p. A wrapping subtract followed by unsigned minimum reduces sums below 2p. Half an odd residue after adding p is its modular half. Thus no internal representation change is needed.

The FFT groups four adjacent butterflies. FRI packs the three coordinates of a row with a dummy zero lane, leaving 25% of the lanes unused. The simdfft control retains ordinary FRI. The eight-worker vector case includes both. Independent arithmetic operates on a vector and its reverse. Comparisons use canonical P3 outputs, release tests and the archived digest. No project unsafe code or unstable intrinsics are required.

The [partial run](../results/011-micro-partial.csv) recorded scalar and auto before an existing non-executable file at the output path prevented starting the packed binary. The copy step now explicitly sets executable permissions. All configurations were rerun. The emitted ARM64 library contained umull.2d, umull2.2d and umin.4s. Presence of those instructions alone establishes neither ideal scheduling nor a speedup.

| op | n | variant | build | first ns/input | warm median [min,max] ns/input | M/s |
|---|---:|---|---|---:|---:|---:|
| plus | 1048576 | serial | scalar | 1.171 | 0.861 [0.855,0.892] | 1161.70 |
| minus | 1048576 | serial | scalar | 1.313 | 0.950 [0.935,0.986] | 1052.74 |
| times | 1048576 | serial | scalar | 1.175 | 0.913 [0.897,0.927] | 1095.45 |
| fft | 1048576 | serial | scalar | 19.094 | 16.160 [16.016,18.447] | 61.88 |
| plus | 1048576 | serial | auto | 1.143 | 0.868 [0.858,0.894] | 1152.44 |
| minus | 1048576 | serial | auto | 1.247 | 0.939 [0.934,0.966] | 1064.50 |
| times | 1048576 | serial | auto | 1.217 | 0.899 [0.898,0.905] | 1111.81 |
| fft | 1048576 | serial | auto | 11.713 | 10.696 [10.490,12.067] | 93.50 |
| plus | 1048576 | simdfft | wide | 2.795 | 1.585 [1.391,2.288] | 630.94 |
| minus | 1048576 | simdfft | wide | 1.488 | 1.022 [0.938,1.024] | 978.07 |
| times | 1048576 | simdfft | wide | 4.504 | 3.926 [3.868,3.982] | 254.73 |
| fft | 1048576 | simdfft | wide | 53.506 | 50.544 [50.128,50.732] | 19.78 |
| plus | 1048576 | simd | wide | 1.124 | 0.855 [0.854,0.927] | 1168.93 |
| minus | 1048576 | simd | wide | 1.038 | 0.778 [0.777,0.865] | 1286.00 |
| times | 1048576 | simd | wide | 4.003 | 3.730 [3.729,3.803] | 268.07 |
| fft | 1048576 | simd | wide | 51.961 | 52.622 [51.180,53.034] | 19.00 |

## Screening decision

The two wide field screens use identical code and illustrate run-to-run variance. Explicit packed multiplication was more than four times as costly as the ordinary loop here. Four-lane FFT and full packed pilots measured 3.773 and 3.817 s, versus 3.334 s auto. The eight-worker packed proof took 732 ms versus 595 ms with ordinary compilation. Reject this packed design. Its double reduction, data rearrangement and incomplete FRI lanes are plausible costs, not isolated causes. Confirm compiler defaults against the scalar control with `python3 benches/study.py 011-paired 10 20 serial:scalar:1 serial:auto:1`.

### [011-paired](../results/011-paired.csv)

| n | case / build / threads | k | prove ms median [min,max] | verify ms | MiB | rows/s | proof B | paired ms saved | ratio | reduction % [interval] | sign p |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1048576 | serial/auto/1 | 10 | 3320.264 [3239.201,3368.343] | 3.025 | 879.89 | 315811 | 580008 | 56.068 | 1.016 | 1.66 [0.72,2.46] | 0.0020 |
| 1048576 | serial/scalar/1 | 10 | 3373.272 [3325.087,3384.084] | 3.027 | 879.91 | 310848 | 580008 | 0.000 | 1.000 | 0.00 [0.00,0.00] | 1.0000 |

Primary stage medians, ms. Transform columns are included in LDE. CPU is process core equivalents.

| variant | threads | trace | LDE | FFT | IFFT | trace tree | AIR | AIR tree | FRI | CPU |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| serial | 1 | 2.738 | 151.340 | 106.518 | 23.852 | 990.645 | 147.414 | 989.046 | 1023.905 | 0.99 |
| serial | 1 | 2.772 | 219.772 | 159.678 | 36.031 | 992.381 | 142.845 | 988.418 | 1023.404 | 0.99 |

Keep ordinary native compilation. It saved 1.66% paired over disabled vectorization. Stage rows above follow auto then scalar. Retrieve the isolated packed implementation and its dependency graph at 3daa3dc.
