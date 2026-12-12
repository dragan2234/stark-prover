# 013 — Final comparison

## Question and systems

Does the selected hybrid prove a million-row recurrence faster than the historical implementation and the measured CPU systems on this machine, including setup? Does the ranking persist at smaller sizes? Rebuild at 6f94a5d with `sh benches/final.sh`. Use the current reporting scripts for tables. The driver compiles the original and 003 controls from a Git archive of b9326d5 (the comparison harness around the published library). Original uses the retained pointwise, recursive benchmark hook. Base uses the ordinary 003 defaults. Both therefore predate the 005 Merkle and 008 arithmetic changes.

[Protocol and sampling](../reproduction.md) · [paired observations](../results/013-paired.csv) · [helper memory](../results/013-paired-profile.csv) · [primitives](../results/013-micro.csv) · [P3 parameter comparison](004-plonky3-comparison.md)

The current serial selector uses 005 plus 008. m256 retains one subtree root per 256 leaves. m8pool runs the optional compact CPU implementation on eight workers. GPU adds the Metal tree helper and leaves transforms, composition and folds on that same CPU configuration. Its measured time includes cold startup, pipeline creation, IPC and synchronization. Every local proof must verify and match the historical digest. A different helper or compiler might have different crossover points.

The P3 systems repeat the pinned 004 close and high-arity configurations. Their own proofs must verify. Serial P3 uses the same latest executable as local serial. The parallel build enables the upstream parallel feature. P3 proof length can vary with the grinding witness. The width, row count and public endpoints coincide in BabyBear. Security assumptions do not. P3 is CPU-only in this comparison. A GPU win would not establish a faster CPU prover.

The isolated [Winterfell 0.13.1 adapter](../../comparisons/winterfell/src/main.rs) uses its native f64 Goldilocks field. The stock math crate has f62, f64 and f128 base fields. Recurrence shape, width and endpoint constraints match but the modular statement differs. This supplemental system uses quadratic extension, BLAKE3-256, default coin and DEEP composition, 50 queries, fourfold blowup, no grinding, arity eight, remainder bound 31 and linear batching. It verifies under an explicit allowed option set. Timing ratios against it describe a different task. No field conversion or security equivalence is assumed.

Use `python3 benches/analyze.py 013-paired` for process medians and `python3 benches/final_tables.py` for additional contrasts. Throughput in the primitive table is millions of input elements per second. Tree inputs are rows, and tree hashes differ. P3 parallel indicates an enabled backend and worker budget. Scalar iterators in the field benchmark do not use its pool. The benchmark runs paired transform implementations within the same process for canonical checks. GPU micro throughput is reported separately in [012](012-metal-gpu.md). Process rows for 4096 through 262144 have one post-warmup observation each.

### [013-paired](../results/013-paired.csv)

| n | case / build / threads | k | prove ms median [min,max] | verify ms | MiB | rows/s | proof B | paired ms saved | ratio | reduction % [interval] | sign p |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 4096 | winter/winter-bin/1 | 1 | 11.121 [11.121,11.121] | 0.585 | 7.84 | 368316 | 52518 | 11.538 | 2.038 | 50.92 | 1.0000 |
| 4096 | p3/multi/8 | 1 | 9.090 [9.090,9.090] | 2.916 | 6.17 | 450595 | 93136 | 13.569 | 2.493 | 59.88 | 1.0000 |
| 4096 | p3/latest/1 | 1 | 22.725 [22.725,22.725] | 2.991 | 5.14 | 180240 | 94256 | -0.066 | 0.997 | -0.29 | 1.0000 |
| 4096 | p3close/latest/1 | 1 | 25.141 [25.141,25.141] | 5.253 | 8.72 | 162921 | 125676 | -2.482 | 0.901 | -10.95 | 1.0000 |
| 4096 | gpu/gpu/8 | 1 | 53.959 [53.959,53.959] | 1.403 | 3.73 | 75909 | 245928 | -31.300 | 0.420 | -138.13 | 1.0000 |
| 4096 | m8pool/pool/8 | 1 | 6.935 [6.935,6.935] | 1.396 | 3.56 | 590620 | 245928 | 15.724 | 3.267 | 69.39 | 1.0000 |
| 4096 | m256/latest/1 | 1 | 50.154 [50.154,50.154] | 1.320 | 2.86 | 81669 | 245928 | -27.494 | 0.452 | -121.34 | 1.0000 |
| 4096 | serial/latest/1 | 1 | 12.601 [12.601,12.601] | 1.304 | 5.59 | 325054 | 245928 | 10.058 | 1.798 | 44.39 | 1.0000 |
| 4096 | base/old/1 | 1 | 13.909 [13.909,13.909] | 1.336 | 5.58 | 294482 | 245928 | 8.750 | 1.629 | 38.62 | 1.0000 |
| 4096 | original/old/1 | 1 | 22.659 [22.659,22.659] | 1.324 | 5.89 | 180765 | 245928 | 0.000 | 1.000 | 0.00 | 1.0000 |
| 65536 | winter/winter-bin/1 | 1 | 185.831 [185.831,185.831] | 0.860 | 89.06 | 352665 | 90228 | 186.345 | 2.003 | 50.07 | 1.0000 |
| 65536 | p3/multi/8 | 1 | 36.990 [36.990,36.990] | 5.109 | 37.39 | 1771714 | 158279 | 335.185 | 10.061 | 90.06 | 1.0000 |
| 65536 | p3/latest/1 | 1 | 151.473 [151.473,151.473] | 5.123 | 37.91 | 432658 | 156519 | 220.702 | 2.457 | 59.30 | 1.0000 |
| 65536 | p3close/latest/1 | 1 | 382.611 [382.611,382.611] | 9.545 | 79.88 | 171286 | 262140 | -10.436 | 0.973 | -2.80 | 1.0000 |
| 65536 | gpu/gpu/8 | 1 | 67.642 [67.642,67.642] | 2.089 | 17.08 | 968861 | 396584 | 304.533 | 5.502 | 81.83 | 1.0000 |
| 65536 | m8pool/pool/8 | 1 | 48.824 [48.824,48.824] | 2.136 | 17.84 | 1342290 | 396584 | 323.351 | 7.623 | 86.88 | 1.0000 |
| 65536 | m256/latest/1 | 1 | 253.135 [253.135,253.135] | 2.198 | 11.28 | 258898 | 396584 | 119.040 | 1.470 | 31.99 | 1.0000 |
| 65536 | serial/latest/1 | 1 | 203.783 [203.783,203.783] | 2.070 | 56.92 | 321597 | 396584 | 168.392 | 1.826 | 45.25 | 1.0000 |
| 65536 | base/old/1 | 1 | 222.444 [222.444,222.444] | 2.132 | 57.03 | 294618 | 396584 | 149.732 | 1.673 | 40.23 | 1.0000 |
| 65536 | original/old/1 | 1 | 372.175 [372.175,372.175] | 2.093 | 57.44 | 176089 | 396584 | 0.000 | 1.000 | 0.00 | 1.0000 |
| 262144 | winter/winter-bin/1 | 1 | 781.183 [781.183,781.183] | 1.102 | 352.02 | 335573 | 110782 | 739.497 | 1.947 | 48.63 | 1.0000 |
| 262144 | p3/multi/8 | 1 | 125.335 [125.335,125.335] | 6.584 | 135.89 | 2091542 | 202632 | 1395.345 | 12.133 | 91.76 | 1.0000 |
| 262144 | p3/latest/1 | 1 | 607.104 [607.104,607.104] | 6.115 | 133.50 | 431794 | 196520 | 913.576 | 2.505 | 60.08 | 1.0000 |
| 262144 | p3close/latest/1 | 1 | 1473.394 [1473.394,1473.394] | 11.847 | 306.92 | 177918 | 348052 | 47.286 | 1.032 | 3.11 | 1.0000 |
| 262144 | gpu/gpu/8 | 1 | 125.436 [125.436,125.436] | 2.583 | 67.09 | 2089860 | 484200 | 1395.244 | 12.123 | 91.75 | 1.0000 |
| 262144 | m8pool/pool/8 | 1 | 164.309 [164.309,164.309] | 2.625 | 54.17 | 1595429 | 484200 | 1356.371 | 9.255 | 89.20 | 1.0000 |
| 262144 | m256/latest/1 | 1 | 866.331 [866.331,866.331] | 2.578 | 30.59 | 302591 | 484200 | 654.350 | 1.755 | 43.03 | 1.0000 |
| 262144 | serial/latest/1 | 1 | 807.244 [807.244,807.244] | 2.533 | 221.56 | 324739 | 484200 | 713.436 | 1.884 | 46.92 | 1.0000 |
| 262144 | base/old/1 | 1 | 894.002 [894.002,894.002] | 2.542 | 220.92 | 293225 | 484200 | 626.679 | 1.701 | 41.21 | 1.0000 |
| 262144 | original/old/1 | 1 | 1520.681 [1520.681,1520.681] | 2.538 | 221.16 | 172386 | 484200 | 0.000 | 1.000 | 0.00 | 1.0000 |
| 1048576 | winter/winter-bin/1 | 10 | 3361.544 [3236.968,3511.560] | 1.206 | 1394.25 | 311933 | 137403 | 2936.916 | 1.869 | 46.42 [44.86,48.08] | 0.0020 |
| 1048576 | p3/multi/8 | 10 | 512.484 [479.263,595.203] | 7.820 | 528.30 | 2046066 | 242708 | 5776.463 | 12.258 | 91.90 [91.03,92.34] | 0.0020 |
| 1048576 | p3/latest/1 | 10 | 2436.561 [2396.223,2703.297] | 7.686 | 527.14 | 430351 | 241044 | 3852.931 | 2.578 | 61.44 [60.02,61.70] | 0.0020 |
| 1048576 | p3close/latest/1 | 10 | 5999.715 [5898.798,6595.189] | 15.028 | 1209.42 | 174771 | 444268 | 268.282 | 1.047 | 4.25 [-2.48,6.06] | 0.1094 |
| 1048576 | gpu/gpu/8 | 10 | 327.237 [307.419,374.382] | 3.063 | 265.36 | 3204335 | 580008 | 5956.019 | 19.197 | 94.83 [94.47,95.06] | 0.0020 |
| 1048576 | m8pool/pool/8 | 10 | 591.009 [575.183,683.726] | 3.110 | 207.52 | 1774213 | 580008 | 5679.470 | 10.629 | 90.56 [89.27,90.80] | 0.0020 |
| 1048576 | m256/latest/1 | 10 | 3366.788 [3314.070,3525.929] | 3.025 | 114.76 | 311447 | 580008 | 2931.229 | 1.866 | 46.65 [45.58,47.09] | 0.0020 |
| 1048576 | serial/latest/1 | 10 | 3283.049 [3265.286,3944.543] | 3.034 | 879.86 | 319391 | 580008 | 2983.477 | 1.913 | 47.62 [43.72,48.32] | 0.0020 |
| 1048576 | base/old/1 | 10 | 3676.415 [3617.804,3821.989] | 3.063 | 875.38 | 285217 | 580008 | 2614.874 | 1.709 | 41.86 [40.96,42.25] | 0.0020 |
| 1048576 | original/old/1 | 10 | 6281.893 [6232.215,6496.384] | 3.080 | 877.29 | 166920 | 580008 | 0.000 | 1.000 | 0.00 [0.00,0.00] | 1.0000 |

Primary stage medians, ms. Transform columns are included in LDE. CPU is process core equivalents.

| variant | threads | trace | LDE | FFT | IFFT | trace tree | AIR | AIR tree | FRI | CPU |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| winter | 1 | 4.664 | — | — | — | — | — | — | — | 0.99 |
| p3 | 8 | 2.126 | — | — | — | — | — | — | — | 6.02 |
| p3 | 1 | 2.117 | — | — | — | — | — | — | — | 0.99 |
| p3close | 1 | 2.099 | — | — | — | — | — | — | — | 0.99 |
| gpu | 8 | 2.795 | 57.395 | 32.598 | 8.966 | 111.568 | 26.389 | 45.581 | 85.802 | 1.52 |
| m8pool | 8 | 2.861 | 57.402 | 33.089 | 9.304 | 159.391 | 26.229 | 162.477 | 181.417 | 6.75 |
| m256 | 1 | 2.770 | 148.241 | 102.552 | 23.484 | 984.903 | 148.009 | 983.996 | 1082.135 | 0.99 |
| serial | 1 | 2.763 | 147.399 | 102.551 | 23.861 | 985.508 | 146.972 | 982.624 | 1019.502 | 0.99 |
| base | 1 | 2.794 | 230.428 | 168.803 | 39.285 | 1078.589 | 139.782 | 1042.253 | 1154.173 | 0.99 |
| original | 1 | 2.751 | 1647.009 | 1313.810 | 317.878 | 1079.552 | 1377.374 | 1041.702 | 1138.875 | 1.00 |

## Direct paired comparisons

| reference | candidate | median time ratio | paired reduction % [97.85% interval] | faster blocks / 10 |
|---|---|---:|---:|---:|
| base 1T | serial 1T | 1.120 | 9.98 [3.83, 11.07] | 9 |
| serial 1T | m8pool 8T | 5.555 | 82.05 [80.90, 82.67] | 10 |
| m8pool 8T | gpu 8T | 1.806 | 45.01 [43.20, 48.08] | 10 |
| original 1T | gpu 8T | 19.197 | 94.83 [94.47, 95.06] | 10 |
| p3close 1T | serial 1T | 1.827 | 45.00 [41.41, 46.10] | 10 |
| p3 1T | serial 1T | 0.742 | -35.81 [-45.20, -33.18] | 0 |
| p3 8T | m8pool 8T | 0.867 | -19.33 [-23.53, -3.62] | 0 |
| p3 8T | gpu 8T | 1.566 | 33.86 [32.36, 41.39] | 10 |

## Warm primitive throughput

| operation | input length | 003 | current serial | P3 serial | P3 eight workers |
|---|---:|---:|---:|---:|---:|
| fft | 1024 | 113.778 | 219.460 | 66.784 | 17.467 |
| ifft | 1024 | 119.878 | 195.048 | 66.784 | 16.000 |
| lde | 1024 | 18.934 | 30.836 | 11.901 | 3.336 |
| coset | 1024 | 77.283 | 103.267 | 54.494 | 18.395 |
| fft | 4096 | 109.960 | 112.475 | 62.976 | 40.190 |
| ifft | 4096 | 100.926 | 194.271 | 62.935 | 44.806 |
| lde | 4096 | 17.396 | 30.482 | 10.960 | 11.100 |
| coset | 4096 | 54.857 | 100.005 | 50.104 | 39.832 |
| fft | 16384 | 98.452 | 195.048 | 57.877 | 58.891 |
| ifft | 16384 | 93.179 | 178.816 | 57.656 | 85.612 |
| lde | 16384 | 14.177 | 24.771 | 9.907 | 21.120 |
| coset | 16384 | 65.264 | 99.197 | 47.256 | 84.237 |
| fft | 65536 | 79.054 | 143.405 | 54.439 | 87.806 |
| ifft | 65536 | 76.135 | 135.603 | 54.156 | 99.991 |
| lde | 65536 | 11.715 | 20.376 | 9.118 | 24.318 |
| coset | 65536 | 54.754 | 84.558 | 44.252 | 92.931 |
| fft | 262144 | 64.686 | 108.945 | 48.019 | 115.127 |
| ifft | 262144 | 61.781 | 100.543 | 46.290 | 128.863 |
| lde | 262144 | 9.858 | 16.651 | 8.389 | 30.907 |
| coset | 262144 | 46.108 | 64.676 | 39.090 | 121.349 |
| fft | 1048576 | 55.818 | 96.003 | 44.618 | 154.631 |
| ifft | 1048576 | 47.119 | 92.427 | 44.982 | 157.420 |
| lde | 1048576 | 9.144 | 13.050 | 7.541 | 26.364 |
| coset | 1048576 | 42.725 | 64.416 | 37.341 | 93.711 |
| add | 1048576 | 2078.446 | 2112.999 | 1902.034 | 1990.493 |
| sub | 1048576 | 2065.818 | 2051.839 | 2463.615 | 2489.692 |
| mul | 1048576 | 1421.719 | 1401.995 | 1373.454 | 1382.053 |
| inv | 1048576 | 8.644 | 9.082 | 6.836 | 6.562 |
| batch | 1048576 | 112.670 | 127.160 | 271.353 | 1288.243 |
| tree | 1048576 | 3.807 | 4.251 | 2.706 | 16.211 |
| fft | 4194304 | 48.720 | 87.550 | 33.256 | 145.738 |
| ifft | 4194304 | 46.816 | 76.641 | 36.360 | 147.688 |
| lde | 4194304 | 8.636 | 13.943 | 6.707 | 28.113 |
| coset | 4194304 | 40.202 | 57.466 | 32.829 | 130.184 |

## Findings

At 2²⁰ rows the hybrid was faster in ten of ten blocks than the tested CPU-only Plonky3 preset. It saved 33.86% on the median paired comparison. This is an unequal hardware backend comparison for two distinct protocols. With eight CPU workers and no Metal, P3 won all ten against local compact. P3 also won serial with the high-arity preset. Local verification was quicker than either P3 setting, with larger proofs. The GPU helper's median per-process peak was 159.37 MiB in addition to the separately measured 265.36 MiB client high-water mark. Neither their sum nor the client's CPU accounting measures whole-device resource use.

On the diagnostic small runs, local compact CPU beat local hybrid at 4096 and 65536. At 262144 the hybrid and parallel P3 differed by about 0.1 ms in a single post-warmup run. Do not rank them from that observation. Across warm 2²⁰ single-column operations the local forward FFT exceeded P3 serial throughput. P3 parallel won and P3 batch inversion was substantially faster even serially. Winterfell verified quickest here with a different field and different public values. No configuration changes were made from this confirmatory run.
