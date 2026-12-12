# 004 — Comparing BabyBear provers

## Question and control

Does the iterative local prover remain competitive when compared on one machine using the same public statement? A narrower LDE could reverse the ranking. The [driver](../../comparisons/plonky3/src/main.rs) follows the [official Fibonacci example](https://github.com/Plonky3/Plonky3/blob/0d803737b681774186cd283b1fd2d8e493655c82/uni-stark/tests/fib_air.rs) and [example configurations](https://github.com/Plonky3/Plonky3/blob/0d803737b681774186cd283b1fd2d8e493655c82/examples/src/proofs.rs). Pinned p3 crates 0.9.0-rc.2 identify source fe5e46d755b8a7d9069778361e21b33e5978b377. Dependencies remain in a separate crate.

For n rows both traces start at (1,1), advance (a,b) to (b,a+b) exactly n−1 times and expose both last coordinates. The P3 AIR constrains both endpoints with four boundary equalities and two transition equalities. It uses safe row slices. At 4096 rows the harness also changes each public field independently and demands rejection. The generated endpoint is checked against the local trace. The comparison assumes the supplied trace length for P3. Its proof encodes degree information. A deploying application must enforce its intended length.

| Property | local base | p3close | p3 |
|---|---|---|---|
| field / challenges | BabyBear / base, rejection sampling | BabyBear / quartic binomial extension | same as p3close |
| commitments | indexed BLAKE3 binary trees, coordinate FRI | two-adic FRI PCS with binary Poseidon2 MMCS | same as p3close |
| transcript | tagged BLAKE3 | width-16 Poseidon2 duplex | same as p3close |
| AIR | six quotients, two columns | six guarded constraints, two columns | same as p3close |
| blowup / max fold arity | 4 / 2 | 4 / 2 | 2 / 8 |
| termination | 16 evaluations | final polynomial length 1 | final polynomial length 1 |
| queries | 32 | 100 | 100 |
| grinding bits batch / commit / query | 0 / 0 / 0 | 0 / 0 / 16 | 10 / 0 / 16 |
| encoding | custom v1 | Postcard | Postcard |

The close case increases the upstream binary benchmark preset's expansion. The fast case uses the upstream high-arity benchmark constructor unchanged. Neither is a security recommendation. Local base-field challenges lack formal soundness analysis. There is no local zero-knowledge masking. Timings compare workloads with different security assumptions. Parallel grinding can change the nonce, digest and encoded length. Native builds allow the target's packed backend. Portable ARM64 can already use NEON.

## Measurements

[Protocol and commands](../reproduction.md) · [pilot](../results/004-pilot.csv) · [paired](../results/004-paired.csv) · [primitives](../results/004-micro.csv)

The same vector 1 through n is represented canonically and in P3's internal representation. We assert equality of the exact roots at both orders and compare every canonical output in natural order, including the shift 31. Inversion inputs exclude zero. The binary arithmetic operand 97 passes through an optimizer barrier per element. Those figures include vector allocation and barrier overhead. A P3 transform clones its consumed vector in the timed region, comparable to local borrowed-input copies. Tree times include packing two identical columns and dropping the commitment. Hash functions, leaf binding and tree formats differ, so there is no meaningful same-hash winner.

### 004-paired 

| n | case / build / threads | k | prove ms median [min,max] | verify ms | MiB | rows/s | proof B | paired ms saved | ratio | reduction % [interval] | sign p |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 4096 | p3/multi/8 | 1 | 9.275 [9.275,9.275] | 2.948 | 6.36 | 441615 | 93136 | 4.846 | 1.523 | 34.32 | 1.0000 |
| 4096 | p3/native/1 | 1 | 21.945 [21.945,21.945] | 3.010 | 5.20 | 186646 | 94256 | -7.824 | 0.643 | -55.40 | 1.0000 |
| 4096 | p3close/native/1 | 1 | 24.441 [24.441,24.441] | 5.116 | 8.62 | 167587 | 125676 | -10.319 | 0.578 | -73.08 | 1.0000 |
| 4096 | base/native/1 | 1 | 14.121 [14.121,14.121] | 1.355 | 5.69 | 290054 | 245928 | 0.000 | 1.000 | 0.00 | 1.0000 |
| 65536 | p3/multi/8 | 1 | 35.612 [35.612,35.612] | 5.046 | 36.34 | 1840283 | 156935 | 189.206 | 6.313 | 84.16 | 1.0000 |
| 65536 | p3/native/1 | 1 | 151.237 [151.237,151.237] | 5.011 | 38.83 | 433334 | 156519 | 73.581 | 1.487 | 32.73 | 1.0000 |
| 65536 | p3close/native/1 | 1 | 378.235 [378.235,378.235] | 9.380 | 79.73 | 173268 | 262140 | -153.417 | 0.594 | -68.24 | 1.0000 |
| 65536 | base/native/1 | 1 | 224.818 [224.818,224.818] | 2.089 | 57.14 | 291507 | 396584 | 0.000 | 1.000 | 0.00 | 1.0000 |
| 262144 | p3/multi/8 | 1 | 131.345 [131.345,131.345] | 6.107 | 134.66 | 1995842 | 196264 | 765.052 | 6.825 | 85.35 | 1.0000 |
| 262144 | p3/native/1 | 1 | 635.674 [635.674,635.674] | 6.085 | 133.92 | 412388 | 196520 | 260.723 | 1.410 | 29.09 | 1.0000 |
| 262144 | p3close/native/1 | 1 | 1489.828 [1489.828,1489.828] | 11.818 | 307.00 | 175956 | 348052 | -593.431 | 0.602 | -66.20 | 1.0000 |
| 262144 | base/native/1 | 1 | 896.397 [896.397,896.397] | 2.678 | 220.94 | 292442 | 484200 | 0.000 | 1.000 | 0.00 | 1.0000 |
| 1048576 | p3/multi/8 | 10 | 498.265 [475.672,540.441] | 7.742 | 528.34 | 2104456 | 242708 | 3158.275 | 7.341 | 86.33 [86.01,87.15] | 0.0020 |
| 1048576 | p3/native/1 | 10 | 2407.339 [2374.395,2537.417] | 7.703 | 527.30 | 435575 | 241044 | 1253.599 | 1.519 | 34.35 [34.18,36.31] | 0.0020 |
| 1048576 | p3close/native/1 | 10 | 6006.801 [5852.451,6196.685] | 15.118 | 1150.81 | 174565 | 444268 | -2280.213 | 0.609 | -61.43 [-68.73,-58.13] | 0.0020 |
| 1048576 | base/native/1 | 10 | 3657.708 [3607.521,4163.436] | 3.084 | 875.41 | 286676 | 580008 | 0.000 | 1.000 | 0.00 [0.00,0.00] | 1.0000 |

### 004-micro 

| operation | inputs | local ns/input | P3 ns/input | local time / P3 | faster |
|---|---:|---:|---:|---:|---|
| fft | 1024 | 7.730 | 14.853 | 0.520 | local |
| ifft | 1024 | 8.301 | 15.137 | 0.548 | local |
| lde | 1024 | 52.694 | 84.595 | 0.623 | local |
| coset | 1024 | 13.103 | 17.863 | 0.733 | local |
| fft | 4096 | 9.237 | 16.306 | 0.566 | local |
| ifft | 4096 | 10.223 | 21.281 | 0.480 | local |
| lde | 4096 | 59.011 | 96.456 | 0.612 | local |
| coset | 4096 | 21.545 | 20.131 | 1.070 | P3 |
| fft | 16384 | 10.445 | 17.387 | 0.601 | local |
| ifft | 16384 | 10.773 | 17.321 | 0.622 | local |
| lde | 16384 | 67.993 | 98.549 | 0.690 | local |
| coset | 16384 | 15.320 | 21.139 | 0.725 | local |
| fft | 65536 | 12.849 | 18.421 | 0.698 | local |
| ifft | 65536 | 13.640 | 18.883 | 0.722 | local |
| lde | 65536 | 82.280 | 109.577 | 0.751 | local |
| coset | 65536 | 18.229 | 22.639 | 0.805 | local |
| fft | 262144 | 15.511 | 20.187 | 0.768 | local |
| ifft | 262144 | 16.073 | 21.564 | 0.745 | local |
| lde | 262144 | 100.449 | 122.116 | 0.823 | local |
| coset | 262144 | 21.091 | 25.119 | 0.840 | local |
| fft | 1048576 | 17.862 | 22.175 | 0.805 | local |
| ifft | 1048576 | 18.350 | 22.165 | 0.828 | local |
| lde | 1048576 | 104.641 | 131.608 | 0.795 | local |
| coset | 1048576 | 23.219 | 26.660 | 0.871 | local |
| add | 1048576 | 0.484 | 0.479 | 1.010 | P3 |
| sub | 1048576 | 0.488 | 0.403 | 1.210 | P3 |
| mul | 1048576 | 0.706 | 0.714 | 0.990 | local |
| inv | 1048576 | 113.653 | 146.355 | 0.777 | local |
| batch | 1048576 | 8.872 | 3.597 | 2.466 | P3 |
| tree | 1048576 | 259.364 | 360.384 | 0.720 | different hashes |
| fft | 4194304 | 19.975 | 27.445 | 0.728 | local |
| ifft | 4194304 | 20.904 | 29.046 | 0.720 | local |
| lde | 4194304 | 119.260 | 148.612 | 0.802 | local |
| coset | 4194304 | 25.159 | 30.502 | 0.825 | local |

## Decision

At 2²⁰ the five largest absolute system gaps in this set across prove and verify (local minus alternative) are +3159 ms against eight workers, −2349 ms against the 4× serial PCS, +1250 ms against the high-arity serial preset, −12.03 ms verification against the 4× PCS and −4.66 ms verification against parallel P3 (differences of marginal medians). Protocol and threading differ. The fastest verifier here also sends the most bytes. Local single-column transforms were faster at 2²⁰, while P3 batch inversion took less than half the local time. Treat small micro differences as provisional. No backend change. Prioritize the large local tree cost before batch arithmetic. See [system chart](../results/p3.svg) and [FFT chart](../results/fft.svg).
