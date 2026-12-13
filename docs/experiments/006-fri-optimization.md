# 006 — Where FRI spends its time

## Hypothesis

Independent geometric streams may shorten the dependency chain in the fold. A precomputed table might instead let contiguous arithmetic dominate. The 005 control already advances r₀ = β/s by rⱼ₊₁ = rⱼ/ω. Pairing a = f(x), b = f(−x) gives (a+b+rⱼ(a−b))/2 for each of three coordinates. Squaring the domain advances one round. There is no separate pointwise polynomial evaluation in this prover stage. The last three inverse coset transforms recover coefficients and check the degree bound.

## Instrumentation and checks

At 3b65df5, lanes interleaves four recurrences with step ω⁻⁴. Batch materializes the half-domain, batch-inverts it and scales by β. Twiddle fills that point buffer with ratios via the original recurrence, including the cost of initially generating those points. Inplace reuses the first half of a copied layer. Overwriting committed rows directly would destroy information needed after sampling. This tests locality at the cost of an extra copy. The driver verifies and enforces the historical deterministic digest on every run. All controls include 005.

[Method](../reproduction.md) · [pilot](../results/006-pilot.csv) · [instrumented proof](../results/006-scan.csv) · [rounds](../results/006-scan-profile.csv)

Round CSV fields are marker, zero-based round, output rows, Merkle construction of input, absorb and challenge, arithmetic including output allocation, domain progression, standalone empty reserve and drop probe. Times are ns. Round zero uses existing roots. The final record gives interpolation, terminal binding and sampling, and opening ns. The probe omits page touches and does not estimate allocator cost by subtraction. At 2²⁰, summed tree time was 1008.83 ms and folding 34.84 ms. Openings took about 4.25 ms. Neither profiling overhead nor transient memory pressure is corrected for.

```sh
sh benches/build-study.sh research research
export BUILD=research
python3 benches/study.py 006-pilot 0 12,16,18 combined lanes batch twiddle inplace
python3 benches/study.py 006-scan 0 20 rounds
python3 benches/study.py 006-paired 10 20 combined lanes inplace
```

The 2¹⁸ pilot selected lanes and inplace based on FRI time. Batch and twiddle both increased FRI time on that run.

### [006-paired](../results/006-paired.csv)

| n | case / build / threads | k | prove ms median [min,max] | verify ms | MiB | rows/s | proof B | paired ms saved | ratio | reduction % [interval] | sign p |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1048576 | inplace/research/1 | 10 | 3372.301 [3321.091,3522.418] | 3.075 | 903.91 | 310938 | 580008 | -3.029 | 0.996 | -0.08 [-1.49,0.99] | 1.0000 |
| 1048576 | lanes/research/1 | 10 | 3378.436 [3325.170,3486.398] | 2.980 | 879.90 | 310373 | 580008 | -2.318 | 0.994 | -0.07 [-1.24,2.68] | 1.0000 |
| 1048576 | combined/research/1 | 10 | 3357.782 [3319.016,3596.972] | 2.985 | 879.89 | 312282 | 580008 | 0.000 | 1.000 | 0.00 [0.00,0.00] | 1.0000 |

Primary stage medians, ms. Transform columns are included in LDE. CPU is process core equivalents.

| variant | threads | trace | LDE | FFT | IFFT | trace tree | AIR | AIR tree | FRI | CPU |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| inplace | 1 | 2.751 | 234.577 | 171.810 | 40.250 | 983.762 | 139.785 | 981.738 | 1030.397 | 0.99 |
| lanes | 1 | 2.755 | 233.947 | 172.065 | 38.783 | 988.894 | 139.336 | 985.254 | 1023.324 | 0.99 |
| combined | 1 | 2.824 | 231.131 | 169.078 | 38.940 | 984.079 | 139.335 | 985.915 | 1024.836 | 0.99 |

## Decision

Neither candidate reduced total time reliably. Inplace added about 24 MiB. Keep the original geometric fold. The measurement implementation remains available at 3b65df5. Next target retention of committed digests.
