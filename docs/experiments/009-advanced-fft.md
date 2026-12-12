# 009 — Fewer passes through FFT data

## Question and design

Can fusing consecutive radix-2 stages or changing locality improve the 003 plan after 008? At f6fb0ee the same plan and canonical coefficient ordering support these alternatives.

* Radix4 combines two DIT stages. For quarter length h and lane j, multiply the second and fourth inputs by the order-2h twiddle uʲ. From resulting a,b,c,d form a±b, c±d. Scale c+d by the order-4h root to j and c−d by its power j+h. Add and subtract each into the corresponding first pair. Binary reversal remains correct because the fused kernel consumes exactly two ordinary stages. Odd depths end with a radix-2 stage.
* Mixed caps fusion at h=128. Blocked performs the first ten stages per 1024-element tile. Strided reads powers from the final stage with stride N/(2h), retaining the existing storage for a fair access-pattern screen. Carry increments a reversed index. Fused starts the coset scaling recurrence at 1/n after an unnormalized inverse. Its inverse timer includes the scale.
* Combined is the ordinary 003 plan using 008 arithmetic. See [004](004-plonky3-comparison.md) for the earlier arithmetic and [009 micro data](../results/009-micro.csv) for same-process P3 outputs. Every transformed coefficient is checked. The plan is reused for plain FFTs. LDE includes setup each call. No cache counters were collected.

[Method](../reproduction.md)

```sh
sh benches/build-study.sh research research
export BUILD=research
OPS=fft,ifft,lde python3 benches/study.py 009-micro 0 16,20 combined radix4 mixed blocked strided carry fused
```

| op | n | variant | build | first ns/input | warm median [min,max] ns/input | M/s |
|---|---:|---|---|---:|---:|---:|
| fft | 65536 | combined | research | 11.335 | 8.330 [8.091,8.872] | 120.05 |
| ifft | 65536 | combined | research | 11.255 | 11.127 [10.960,11.326] | 89.87 |
| lde | 65536 | combined | research | 62.300 | 56.287 [50.589,56.553] | 17.77 |
| fft | 65536 | radix4 | research | 9.705 | 9.014 [8.589,9.019] | 110.94 |
| ifft | 65536 | radix4 | research | 10.361 | 9.033 [8.979,9.278] | 110.71 |
| lde | 65536 | radix4 | research | 59.772 | 59.851 [59.139,61.203] | 16.71 |
| fft | 65536 | mixed | research | 9.922 | 8.692 [8.214,8.847] | 115.04 |
| ifft | 65536 | mixed | research | 10.084 | 9.159 [9.076,9.167] | 109.18 |
| lde | 65536 | mixed | research | 60.407 | 57.812 [57.589,59.738] | 17.30 |
| fft | 65536 | blocked | research | 8.144 | 6.802 [6.727,7.383] | 147.01 |
| ifft | 65536 | blocked | research | 8.602 | 7.522 [7.226,8.052] | 132.94 |
| lde | 65536 | blocked | research | 50.730 | 49.500 [49.098,51.636] | 20.20 |
| fft | 65536 | strided | research | 14.805 | 12.826 [12.636,13.613] | 77.96 |
| ifft | 65536 | strided | research | 14.175 | 13.306 [13.217,13.956] | 75.16 |
| lde | 65536 | strided | research | 86.045 | 85.172 [84.386,88.520] | 11.74 |
| fft | 65536 | carry | research | 8.647 | 7.565 [7.378,7.659] | 132.20 |
| ifft | 65536 | carry | research | 9.024 | 7.914 [7.860,8.314] | 126.36 |
| lde | 65536 | carry | research | 51.950 | 51.924 [51.118,52.453] | 19.26 |
| fft | 65536 | fused | research | 8.060 | 6.837 [6.802,7.470] | 146.26 |
| ifft | 65536 | fused | research | 8.938 | 7.719 [7.228,7.807] | 129.55 |
| lde | 65536 | fused | research | 50.369 | 49.028 [48.483,49.794] | 20.40 |
| fft | 1048576 | combined | research | 11.665 | 10.273 [10.261,10.394] | 97.35 |
| ifft | 1048576 | combined | research | 12.235 | 10.801 [10.793,10.877] | 92.58 |
| lde | 1048576 | combined | research | 65.924 | 62.272 [61.658,63.269] | 16.06 |
| fft | 1048576 | radix4 | research | 12.969 | 12.097 [12.017,12.147] | 82.67 |
| ifft | 1048576 | radix4 | research | 14.415 | 12.461 [12.203,12.499] | 80.25 |
| lde | 1048576 | radix4 | research | 73.031 | 71.253 [70.727,72.859] | 14.03 |
| fft | 1048576 | mixed | research | 12.615 | 11.538 [11.415,12.049] | 86.67 |
| ifft | 1048576 | mixed | research | 13.325 | 12.134 [12.122,12.297] | 82.41 |
| lde | 1048576 | mixed | research | 71.938 | 69.352 [68.889,70.864] | 14.42 |
| fft | 1048576 | blocked | research | 11.079 | 9.924 [9.860,10.470] | 100.76 |
| ifft | 1048576 | blocked | research | 11.468 | 10.480 [10.360,10.679] | 95.42 |
| lde | 1048576 | blocked | research | 63.747 | 61.009 [60.786,62.443] | 16.39 |
| fft | 1048576 | strided | research | 19.794 | 18.815 [18.639,18.860] | 53.15 |
| ifft | 1048576 | strided | research | 20.099 | 19.392 [19.349,20.822] | 51.57 |
| lde | 1048576 | strided | research | 136.705 | 127.422 [126.156,137.057] | 7.85 |
| fft | 1048576 | carry | research | 11.195 | 10.111 [10.003,10.211] | 98.90 |
| ifft | 1048576 | carry | research | 11.877 | 10.789 [10.766,11.316] | 92.69 |
| lde | 1048576 | carry | research | 69.074 | 63.785 [62.050,65.180] | 15.68 |
| fft | 1048576 | fused | research | 11.292 | 10.432 [10.110,10.946] | 95.86 |
| ifft | 1048576 | fused | research | 11.687 | 10.664 [10.586,10.794] | 93.78 |
| lde | 1048576 | fused | research | 63.841 | 62.736 [62.549,67.658] | 15.94 |

### [009-paired](../results/009-paired.csv)

| n | case / build / threads | k | prove ms median [min,max] | verify ms | MiB | rows/s | proof B | paired ms saved | ratio | reduction % [interval] | sign p |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 4096 | blocked/research/1 | 1 | 12.515 [12.515,12.515] | 1.298 | 5.55 | 327277 | 245928 | -0.124 | 0.990 | -1.00 | 1.0000 |
| 4096 | combined/research/1 | 1 | 12.391 [12.391,12.391] | 1.298 | 5.56 | 330565 | 245928 | 0.000 | 1.000 | 0.00 | 1.0000 |
| 65536 | blocked/research/1 | 1 | 200.103 [200.103,200.103] | 2.059 | 56.94 | 327511 | 396584 | 1.740 | 1.009 | 0.86 | 1.0000 |
| 65536 | combined/research/1 | 1 | 201.843 [201.843,201.843] | 2.061 | 56.94 | 324688 | 396584 | 0.000 | 1.000 | 0.00 | 1.0000 |
| 262144 | blocked/research/1 | 1 | 806.572 [806.572,806.572] | 2.501 | 221.59 | 325010 | 484200 | -2.094 | 0.997 | -0.26 | 1.0000 |
| 262144 | combined/research/1 | 1 | 804.479 [804.479,804.479] | 2.497 | 221.61 | 325856 | 484200 | 0.000 | 1.000 | 0.00 | 1.0000 |
| 1048576 | blocked/research/1 | 10 | 3281.238 [3251.783,3299.364] | 3.008 | 879.87 | 319567 | 580008 | 5.539 | 1.000 | 0.17 [-0.58,0.80] | 0.7539 |
| 1048576 | combined/research/1 | 10 | 3281.273 [3240.931,3326.633] | 2.997 | 879.87 | 319564 | 580008 | 0.000 | 1.000 | 0.00 [0.00,0.00] | 1.0000 |

Primary stage medians, ms. Transform columns are included in LDE. CPU is process core equivalents.

| variant | threads | trace | LDE | FFT | IFFT | trace tree | AIR | AIR tree | FRI | CPU |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| blocked | 1 | 2.781 | 137.751 | 95.137 | 22.132 | 986.768 | 146.857 | 985.588 | 1021.500 | 1.00 |
| combined | 1 | 2.785 | 138.341 | 94.074 | 23.129 | 987.366 | 147.053 | 985.670 | 1022.058 | 0.99 |

## Decision

Only blocking improved the large standalone LDE median. Run `BUILD=research python3 benches/study.py 009-paired 10 12,16,18,20 combined blocked`. Amdahl's bound from 138.341 ms of 3281.273 ms is 1.044× even for a free LDE. Substituting 137.751 ms predicts just 0.590 ms saved if everything else stays fixed. Observed median totals differed by 0.035 ms and paired reductions spanned zero. Reject the changes, keep the 003 layout and 008 arithmetic. No cache explanation follows from these timings alone.
