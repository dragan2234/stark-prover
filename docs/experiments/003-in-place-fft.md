# Experiment 003 — In-place radix-2 FFT

**Result.** The combined in-place transform reduced median million-row proving time to 3.653 s from a fresh 5.096 s Experiment 002 control. The paired reduction was 28.12%. [Results and decision](#results-and-decision) discusses the measurement ranges and limitations.

## What the experiment isolates

The prover interpolates two columns of length $n$ and evaluates each at $N=4n$ coset points. It also interpolates three terminal FRI coordinates of length 16 under the benchmark settings. [Experiment 002](002-domain-exponentiation.md) measured 5.034 s proving and 1.644 s LDE at a million rows. The comparisons here use fresh controls from the same executable, including the cost of building transform plans.

| Label | Transform | LDE storage | Composition |
| --- | --- | --- | --- |
| O | Original recursive | Original separate vectors | Original scalar inversion and direct powers |
| A | Original recursive | Original separate vectors | Experiment 002 |
| B | Iterative, incremental twiddles | Separate vectors | Experiment 002 |
| C | Iterative, stored twiddles | Separate vectors | Experiment 002 |
| D | Iterative, incremental twiddles | Reused workspace | Experiment 002 |
| E | Iterative, stored twiddles | Reused workspace | Experiment 002 |

A through E use Montgomery batch inversion over 1,024 points and the periodic vanishing table with a degree-shift recurrence. No new protocol parameters enter the transcript. The field representation, cryptographic settings, FRI equations, Merkle construction, verifier and binary format stay fixed. No parallelism, explicit SIMD, GPU kernels, Montgomery multiplication, higher radix or unsafe Rust were added.

## From recursion to iteration

### Mathematical convention

For $m=2^k$ and primitive root $w$ of order $m$, the output at index $i$ is $P(w^i)$ with $P(X)=\sum_{j=0}^{m-1}a_jX^j$. Input coefficients are in ascending degree order. Output evaluations are in natural order. The inverse uses $w^{-1}$ and multiplies every final entry by $m^{-1}$. Orthogonality of powers gives the inverse identity because the sum of $w^{ij}$ over all $i$ is zero unless $j=0$ modulo $m$.

The [recursive oracle](../../crates/polynomial/src/fft.rs) splits coefficients by parity. With $P(X)=E(X^2)+XO(X^2)$, the transforms of the even and odd halves supply the two values at the shared square. Combining them at $x$ and $-x$ gives a butterfly. This recursion consumes the index bits least significant first.

### Bit reversal

The iterative algorithm performs that rearrangement once, before the first butterfly. Reverse the lowest $k$ bits of input index $i$ to obtain $j$. Swap positions only for $i<j$. Every pair is visited exactly once because reversing twice returns the original index. Length one is handled separately to avoid a full-width shift. A length-$m$ transform has $2^{\lceil k/2\rceil}$ fixed points (palindromic indices) and $(m-2^{\lceil k/2\rceil})/2$ swaps.

The reordered leaves now sit together in the order needed by each bottom-up merge. This is decimation in time. Returning this permutation to the caller would break next-row indexing in the AIR. After all merges, no further permutation is required.

### Butterfly stages and twiddle factors

For widths $L=2,4,8,\ldots,m$, split every contiguous block of $L$ entries into two halves. At position $j$ within a half, the twiddle is $t=(w^{m/L})^j$. Given the previous partial transforms $a$ and $b$, write $a+tb$ to the left and $a-tb$ to the right. Compute $tb$ once and preserve the old $a$ until both expressions are formed. The stage combines transforms of length $L/2$ into a transform of length $L$. Induction from singleton transforms yields the desired length-$m$ result.

In [FftPlan](../../crates/polynomial/src/fft.rs) the order-$L$ roots are obtained by squaring in descending order. B and D advance a running twiddle by multiplication within each block. C and E store one segment per stage. If $h=L/2$, the segment starts at $h-1$ and contains $h$ elements. Even powers are copied from the preceding stage and each odd power costs one multiplication. This produces $m-1$ field elements in one allocation with $m/2-1$ multiplications for $m\ge2$. All groups in the stage use the same segment. No iterative butterfly stage allocates a vector.

### Worked example over the field of 17 elements

Choose $m=8$, root $w=2$ and coefficients $[0,1,2,3,4,5,6,7]$. Here $2^4=16=-1$ and $2^8=1$ modulo 17, so the order really is eight. Three-bit reversal gives indices $0,4,2,6,1,5,3,7$. For example, index 3 (011) swaps with 6 (110).

| Step | Stage root | Twiddles | Array after the step, reduced modulo 17 |
| --- | ---: | --- | --- |
| Bit reversal | — | — | 0, 4, 2, 6, 1, 5, 3, 7 |
| Width 2 | 16 | 1 | 4, 13, 8, 13, 6, 13, 10, 13 |
| Width 4 | 4 | 1, 4 | 12, 14, 13, 12, 16, 14, 13, 12 |
| Width 8 | 2 | 1, 2, 4, 8 | 11, 8, 14, 6, 13, 3, 12, 1 |

For the final butterfly at $j=1$, $a=14$, $b=14$ and $t=2$. The product is 11 modulo 17. The outputs are 8 and 3 at indices 1 and 5. Index zero is the coefficient sum $28\bmod17=11$. Direct evaluation at $1,2,4,8,16,15,13,9$ gives the final row. Using inverse root 9 and normalization $8^{-1}=15$ returns the input. This numerical illustration uses a small field for legibility. The Rust implementation remains BabyBear.

### Coset transforms and LDE

To evaluate on $s\langle w\rangle$, scale coefficient $a_j$ by $s^j$ before the FFT. To recover coefficients after the inverse, scale by $s^{-j}$. For an LDE the input values live on the original unshifted subgroup. Interpolate first, scale by the destination offset, zero-pad and transform. The standard LDE is the special case $s=1$.

The [LDE implementation](../../crates/polynomial/src/domain.rs) creates one inverse plan for $n$ and one forward plan for $N$. Both columns share those plans. D and E reserve one length-$N$ working vector, copy the immutable trace column into its prefix, interpolate in place, scale that prefix, zero the tail, transform in place and write the result to its column of the final row vector. Clearing the work vector before reusing it prevents the first column from contaminating the second. This trades a second pass over the row array for fewer intermediate buffers. The [FRI terminal transforms](../../crates/core/src/fri.rs) use the selected variant, with their own small plans included in FRI time.

## Baseline operation and storage analysis

For a length-$m$ transform there are $m$ leaves and $m-1$ internal nodes. The recursive routine executes $2m-1$ calls including the initial call. Each internal node allocates two parity vectors and one result. Each leaf returns a one-element vector. That gives $4m-3$ vectors including the returned result, or $4m-4$ temporary vectors.

There are $H=mk/2$ butterflies. Each performs one multiplication of the odd value by the twiddle and two additions or subtractions. A and the incremental methods also execute $H$ running-twiddle updates in the source, including final unused updates. A additionally squares an order root at each internal node. B through E use $k-1$ root squarings in a nontrivial plan. C and E remove running updates from the butterfly loop. Inverse normalization adds $m$ multiplications. These counts exclude root derivation, field inversion and coset scaling. They describe source operations, not hardware instructions.

Copying every parity split moves $mk$ field elements into new vectors. Copying the singleton leaves adds $m$ elements. The derived copy payload is $4m(k+1)$ bytes, counting each destination once. It excludes arithmetic writes, zero filling, allocator behavior and reads. It is not a memory-bandwidth measurement. The peak live recursive vector payload including output is about $3m$ elements, excluding the caller's input. This follows from the two split halves, two child results and combined output, with deeper subproblems bounded by the same geometric recurrence. The table reports the extra $2m$ elements beyond the returned result. Stack frames and allocation rounding are excluded.

At $n=2^{20}$ the four LDE transforms alone account for 20,971,516 recursive calls, 41,943,028 vectors including results, 113,246,208 butterflies, the same number of twiddle updates, and 904 MiB of split and leaf copy payload. Including three 16-point terminal IFFTs gives 20,971,609 calls, 41,943,211 vectors, 113,246,304 butterflies and 947,913,664 copied bytes. These figures are derived. Separate [test-build counters](003-counts.csv) record actual recursive entries, vector creation sites and capacity bytes by transform. They do not intercept the operating system allocator. Capacity bytes sum across the whole call, not just simultaneously live buffers.

The two full C/E stage tables at this size occupy $4(n+N-2)$ bytes, just under 20 MiB. E's LDE also needs one 16 MiB work vector and 32 MiB of output rows. These allocations do not all persist to the end of proving. Process peak RSS includes FRI and Merkle trees, so it cannot isolate LDE memory.

## Measurement design

- Apple M1 Pro with 16 GiB unified memory, ARM64 macOS 26.2, rustc 1.98.1, LLVM 22.1.8. Cargo optimized bench profile with no custom flags. One process runs at a time, using one CPU thread. Inputs and protocol settings are fixed. No measurements were removed as outliers.
- [Standalone harness](../../benches/fft_experiment.rs) uses deterministic inputs and checks every result against the original recursive oracle. For each direction and size it discards one warmup and records three passes, reversing variant order on alternate passes. Cold means a newly constructed plan, with setup included. Reused means a second transform with that same plan. Neither label implies a hardware cache flush. Setup includes root derivation and table creation where applicable. A computes its recursive roots inside the transform. Values outside the timer include fixture generation, validation and plan destruction.
- B and C copy borrowed input to an owned result inside the transform timer. D and E transform caller-provided mutable storage. Restoring that input before each standalone timing is excluded, while actual column copies are included in LDE and proving. Nanoseconds per element and per butterfly use total time, including setup on cold runs. A standalone permutation is timed once per direction, size and repetition. Its value is repeated on the corresponding rows of the CSV. Its ratio to a transform is an estimate, not an embedded stage profile.
- [End-to-end driver](../../benches/run_fft.py) uses a fresh child per proof. The pilot at 65,536 rows includes A through E, alternating order with one warmup and three measured passes. The two fastest median proving methods advance. At each trace length, one warmup block precedes ten measured blocks. Odd blocks run O, A, C, A, E. Even blocks reverse that order. Each finalist has a separate adjacent A control. Both share the same original O control per block. O is not necessarily adjacent. Rows with repetition or pair zero are warmups.
- Proving includes validation, setup, computation, openings and cleanup. It excludes trace generation, serialization and verification. Verification starts from a decoded object. Every proof verifies and its byte digest must match the archived scalar result. macOS time -l gives peak resident bytes for the entire process. FFT and IFFT timers sum the two corresponding transforms inside LDE. Setup, coefficient scaling, padding and row packing sit outside those timers but inside LDE. The three small terminal transforms are part of FRI.
- Unless otherwise specified, times are milliseconds. Brackets contain minima and maxima around the median. Saved time, speedup and reduction are medians of pairwise $a-z$, $a/z$ and $100(1-z/a)$, so they may differ from calculations on the two reported medians. The Amdahl calculation uses ratios of medians instead.

Raw data are in [standalone](003-micro.csv), [pilot](003-pilot.csv), [paired](003-paired.csv) and [allocation counter](003-counts.csv) files.

### FFT standalone medians

| Length | Variant | Plan | Setup ms | Transform ms | Total ms | ns / element | ns / butterfly |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1,024 | A | cold | 0.00013 | 0.1325 | 0.1327 | 129.60 | 25.920 |
| 1,024 | B | cold | 0.00017 | 0.0186 | 0.0188 | 18.35 | 3.670 |
| 1,024 | C | cold | 0.00079 | 0.0078 | 0.0086 | 8.42 | 1.685 |
| 1,024 | C | reused | 0.00000 | 0.0079 | 0.0079 | 7.73 | 1.546 |
| 1,024 | D | cold | 0.00017 | 0.0185 | 0.0188 | 18.35 | 3.670 |
| 1,024 | E | cold | 0.00075 | 0.0077 | 0.0085 | 8.26 | 1.652 |
| 1,024 | E | reused | 0.00000 | 0.0077 | 0.0077 | 7.53 | 1.506 |
| 4,096 | A | cold | 0.00013 | 0.7506 | 0.7508 | 183.30 | 30.550 |
| 4,096 | B | cold | 0.00021 | 0.1329 | 0.1332 | 32.51 | 5.419 |
| 4,096 | C | cold | 0.00375 | 0.0519 | 0.0558 | 13.61 | 2.268 |
| 4,096 | C | reused | 0.00000 | 0.0518 | 0.0518 | 12.65 | 2.109 |
| 4,096 | D | cold | 0.00025 | 0.1326 | 0.1329 | 32.45 | 5.408 |
| 4,096 | E | cold | 0.00367 | 0.0515 | 0.0552 | 13.48 | 2.246 |
| 4,096 | E | reused | 0.00000 | 0.0514 | 0.0515 | 12.57 | 2.096 |
| 16,384 | A | cold | 0.00013 | 3.4672 | 3.4674 | 211.63 | 30.233 |
| 16,384 | B | cold | 0.00025 | 0.6918 | 0.6921 | 42.24 | 6.034 |
| 16,384 | C | cold | 0.01421 | 0.2411 | 0.2554 | 15.59 | 2.227 |
| 16,384 | C | reused | 0.00000 | 0.2412 | 0.2413 | 14.73 | 2.104 |
| 16,384 | D | cold | 0.00021 | 0.6418 | 0.6421 | 39.19 | 5.599 |
| 16,384 | E | cold | 0.01425 | 0.2391 | 0.2535 | 15.47 | 2.210 |
| 16,384 | E | reused | 0.00000 | 0.2395 | 0.2395 | 14.62 | 2.089 |
| 65,536 | A | cold | 0.00008 | 9.0511 | 9.0512 | 138.11 | 17.264 |
| 65,536 | B | cold | 0.00017 | 2.1385 | 2.1387 | 32.63 | 4.079 |
| 65,536 | C | cold | 0.03783 | 0.8323 | 0.8702 | 13.28 | 1.660 |
| 65,536 | C | reused | 0.00000 | 0.8222 | 0.8223 | 12.55 | 1.568 |
| 65,536 | D | cold | 0.00013 | 2.1842 | 2.1844 | 33.33 | 4.166 |
| 65,536 | E | cold | 0.03737 | 0.8177 | 0.8551 | 13.05 | 1.631 |
| 65,536 | E | reused | 0.00000 | 0.8181 | 0.8181 | 12.48 | 1.560 |
| 262,144 | A | cold | 0.00021 | 37.3005 | 37.3008 | 142.29 | 15.810 |
| 262,144 | B | cold | 0.00017 | 10.2168 | 10.2170 | 38.97 | 4.331 |
| 262,144 | C | cold | 0.15058 | 4.0184 | 4.1702 | 15.91 | 1.768 |
| 262,144 | C | reused | 0.00000 | 4.1124 | 4.1124 | 15.69 | 1.743 |
| 262,144 | D | cold | 0.00013 | 10.1672 | 10.1675 | 38.79 | 4.310 |
| 262,144 | E | cold | 0.15446 | 3.9809 | 4.1355 | 15.78 | 1.753 |
| 262,144 | E | reused | 0.00000 | 4.0853 | 4.0853 | 15.58 | 1.732 |
| 1,048,576 | A | cold | 0.00021 | 156.5437 | 156.5439 | 149.29 | 14.929 |
| 1,048,576 | B | cold | 0.00025 | 46.5435 | 46.5439 | 44.39 | 4.439 |
| 1,048,576 | C | cold | 0.60654 | 19.4825 | 20.0972 | 19.17 | 1.917 |
| 1,048,576 | C | reused | 0.00000 | 18.8050 | 18.8050 | 17.93 | 1.793 |
| 1,048,576 | D | cold | 0.00025 | 47.6206 | 47.6209 | 45.41 | 4.541 |
| 1,048,576 | E | cold | 0.61671 | 20.3410 | 20.9464 | 19.98 | 1.998 |
| 1,048,576 | E | reused | 0.00000 | 19.1140 | 19.1140 | 18.23 | 1.823 |
| 4,194,304 | A | cold | 0.00025 | 647.9178 | 647.9182 | 154.48 | 14.043 |
| 4,194,304 | B | cold | 0.00033 | 212.1481 | 212.1485 | 50.58 | 4.598 |
| 4,194,304 | C | cold | 2.38646 | 82.4023 | 84.7888 | 20.22 | 1.838 |
| 4,194,304 | C | reused | 0.00000 | 89.8436 | 89.8437 | 21.42 | 1.947 |
| 4,194,304 | D | cold | 0.00046 | 205.6320 | 205.6325 | 49.03 | 4.457 |
| 4,194,304 | E | cold | 2.37621 | 81.7763 | 84.1525 | 20.06 | 1.824 |
| 4,194,304 | E | reused | 0.00000 | 85.4623 | 85.4625 | 20.38 | 1.852 |

### IFFT standalone medians

| Length | Variant | Plan | Setup ms | Transform ms | Total ms | ns / element | ns / butterfly |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1,024 | A | cold | 0.00017 | 0.1800 | 0.1802 | 176.03 | 35.205 |
| 1,024 | B | cold | 0.00054 | 0.0271 | 0.0278 | 27.10 | 5.420 |
| 1,024 | C | cold | 0.00142 | 0.0117 | 0.0132 | 12.94 | 2.588 |
| 1,024 | C | reused | 0.00000 | 0.0118 | 0.0118 | 11.52 | 2.303 |
| 1,024 | D | cold | 0.00054 | 0.0270 | 0.0276 | 26.98 | 5.396 |
| 1,024 | E | cold | 0.00150 | 0.0117 | 0.0133 | 13.02 | 2.604 |
| 1,024 | E | reused | 0.00000 | 0.0118 | 0.0118 | 11.56 | 2.311 |
| 4,096 | A | cold | 0.00013 | 0.7713 | 0.7716 | 188.38 | 31.396 |
| 4,096 | B | cold | 0.00054 | 0.1365 | 0.1371 | 33.47 | 5.578 |
| 4,096 | C | cold | 0.00404 | 0.0550 | 0.0590 | 14.41 | 2.402 |
| 4,096 | C | reused | 0.00000 | 0.0549 | 0.0550 | 13.42 | 2.236 |
| 4,096 | D | cold | 0.00050 | 0.1358 | 0.1365 | 33.32 | 5.553 |
| 4,096 | E | cold | 0.00413 | 0.0545 | 0.0588 | 14.35 | 2.392 |
| 4,096 | E | reused | 0.00000 | 0.0548 | 0.0549 | 13.40 | 2.233 |
| 16,384 | A | cold | 0.00008 | 2.6085 | 2.6086 | 159.22 | 22.745 |
| 16,384 | B | cold | 0.00046 | 0.5424 | 0.5429 | 33.14 | 4.734 |
| 16,384 | C | cold | 0.01200 | 0.2102 | 0.2223 | 13.57 | 1.938 |
| 16,384 | C | reused | 0.00000 | 0.2095 | 0.2096 | 12.79 | 1.827 |
| 16,384 | D | cold | 0.00046 | 0.5406 | 0.5411 | 33.03 | 4.718 |
| 16,384 | E | cold | 0.01204 | 0.2082 | 0.2203 | 13.45 | 1.921 |
| 16,384 | E | reused | 0.00000 | 0.2079 | 0.2080 | 12.69 | 1.813 |
| 65,536 | A | cold | 0.00008 | 9.2877 | 9.2878 | 141.72 | 17.715 |
| 65,536 | B | cold | 0.00038 | 2.1907 | 2.1911 | 33.43 | 4.179 |
| 65,536 | C | cold | 0.04321 | 0.8579 | 0.9018 | 13.76 | 1.720 |
| 65,536 | C | reused | 0.00000 | 0.8928 | 0.8928 | 13.62 | 1.703 |
| 65,536 | D | cold | 0.00038 | 2.2045 | 2.2049 | 33.64 | 4.205 |
| 65,536 | E | cold | 0.03767 | 0.8524 | 0.8906 | 13.59 | 1.699 |
| 65,536 | E | reused | 0.00000 | 0.8595 | 0.8595 | 13.11 | 1.639 |
| 262,144 | A | cold | 0.00008 | 37.9421 | 37.9423 | 144.74 | 16.082 |
| 262,144 | B | cold | 0.00038 | 10.2598 | 10.2601 | 39.14 | 4.349 |
| 262,144 | C | cold | 0.15517 | 4.1364 | 4.2845 | 16.34 | 1.816 |
| 262,144 | C | reused | 0.00000 | 4.1340 | 4.1341 | 15.77 | 1.752 |
| 262,144 | D | cold | 0.00038 | 10.2339 | 10.2344 | 39.04 | 4.338 |
| 262,144 | E | cold | 0.14821 | 4.0607 | 4.2090 | 16.06 | 1.784 |
| 262,144 | E | reused | 0.00000 | 4.0698 | 4.0698 | 15.53 | 1.725 |
| 1,048,576 | A | cold | 0.00008 | 155.2864 | 155.2865 | 148.09 | 14.809 |
| 1,048,576 | B | cold | 0.00042 | 46.8481 | 46.8485 | 44.68 | 4.468 |
| 1,048,576 | C | cold | 0.59521 | 18.9489 | 19.5441 | 18.64 | 1.864 |
| 1,048,576 | C | reused | 0.00000 | 19.0940 | 19.0941 | 18.21 | 1.821 |
| 1,048,576 | D | cold | 0.00054 | 46.6913 | 46.6919 | 44.53 | 4.453 |
| 1,048,576 | E | cold | 0.59404 | 19.0702 | 19.6643 | 18.75 | 1.875 |
| 1,048,576 | E | reused | 0.00000 | 18.7678 | 18.7679 | 17.90 | 1.790 |
| 4,194,304 | A | cold | 0.00054 | 669.4043 | 669.4046 | 159.60 | 14.509 |
| 4,194,304 | B | cold | 0.00054 | 212.8177 | 212.8185 | 50.74 | 4.613 |
| 4,194,304 | C | cold | 2.40150 | 97.9825 | 100.4707 | 23.95 | 2.178 |
| 4,194,304 | C | reused | 0.00000 | 84.0262 | 84.0263 | 20.03 | 1.821 |
| 4,194,304 | D | cold | 0.00054 | 211.1572 | 211.1598 | 50.34 | 4.577 |
| 4,194,304 | E | cold | 2.38371 | 85.0262 | 87.3942 | 20.84 | 1.894 |
| 4,194,304 | E | reused | 0.00000 | 85.3800 | 85.3802 | 20.36 | 1.851 |

### Per-transform work and storage

| Length | Recursive calls | A temporary vectors | Butterflies | A copied MiB | A extra MiB | Table MiB | Bit reversal ms | % of E reused FFT |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1,024 | 2,047 | 4,092 | 5,120 | 0.0430 | 0.0078 | 0.0039 | 0.0008 | 9.8% |
| 4,096 | 8,191 | 16,380 | 24,576 | 0.2031 | 0.0312 | 0.0156 | 0.0037 | 7.1% |
| 16,384 | 32,767 | 65,532 | 114,688 | 0.9375 | 0.1250 | 0.0625 | 0.0151 | 6.3% |
| 65,536 | 131,071 | 262,140 | 524,288 | 4.2500 | 0.5000 | 0.2500 | 0.1084 | 13.2% |
| 262,144 | 524,287 | 1,048,572 | 2,359,296 | 19.0000 | 2.0000 | 1.0000 | 0.7167 | 17.5% |
| 1,048,576 | 2,097,151 | 4,194,300 | 10,485,760 | 84.0000 | 8.0000 | 4.0000 | 3.9808 | 20.8% |
| 4,194,304 | 8,388,607 | 16,777,212 | 46,137,344 | 368.0000 | 32.0000 | 16.0000 | 17.0437 | 19.9% |

### Pilot medians at 65,536 rows

| Method | Setup | Forward | Inverse | LDE | Prove | Verify | RSS MiB |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| A | 0.0003 | 74.5356 | 18.0776 | 93.3792 | 304.6902 | 2.0999 | 57.33 |
| B | 0.0006 | 20.4655 | 4.4052 | 25.8604 | 237.5688 | 2.0898 | 56.94 |
| C | 0.2766 | 8.3156 | 1.7633 | 11.2469 | 222.8502 | 2.0882 | 56.92 |
| D | 0.0007 | 20.4176 | 4.3826 | 25.8833 | 238.4133 | 2.0918 | 56.92 |
| E | 0.2900 | 8.2445 | 1.7147 | 11.2491 | 224.1201 | 2.0931 | 56.94 |

### End-to-end medians

| Rows | Method | Setup | Forward | Inverse | LDE | Prove | Verify | RSS MiB | Proof bytes |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4,096 | O | 0.0003 | 4.3393 | 1.1098 | 5.5244 | 22.4878 | 1.3296 | 5.91 | 245,928 |
| 4,096 | A for C | 0.0003 | 4.3336 | 1.1039 | 5.5137 | 18.9577 | 1.3276 | 5.91 | 245,928 |
| 4,096 | C | 0.0197 | 0.3444 | 0.0790 | 0.5176 | 13.8888 | 1.3274 | 5.50 | 245,928 |
| 4,096 | A for E | 0.0003 | 4.3229 | 1.1077 | 5.5082 | 18.9781 | 1.3309 | 5.94 | 245,928 |
| 4,096 | E | 0.0195 | 0.3317 | 0.0772 | 0.4955 | 13.8809 | 1.3290 | 5.48 | 245,928 |
| 65,536 | O | 0.0003 | 75.7154 | 18.3265 | 94.9967 | 374.9027 | 2.1129 | 57.38 | 396,584 |
| 65,536 | A for C | 0.0003 | 75.4174 | 18.3821 | 94.6791 | 307.1545 | 2.1053 | 57.36 | 396,584 |
| 65,536 | C | 0.2785 | 8.2262 | 1.7553 | 11.1690 | 222.7254 | 2.1119 | 56.94 | 396,584 |
| 65,536 | A for E | 0.0003 | 75.3042 | 18.1998 | 94.2995 | 305.7246 | 2.1282 | 57.35 | 396,584 |
| 65,536 | E | 0.2729 | 8.1473 | 1.7209 | 11.1354 | 222.6141 | 2.1157 | 56.94 | 396,584 |
| 262,144 | O | 0.0004 | 311.9953 | 75.1503 | 391.1817 | 1523.7197 | 2.5362 | 221.35 | 484,200 |
| 262,144 | A for C | 0.0005 | 311.3352 | 75.0960 | 390.3526 | 1237.1562 | 2.5329 | 221.78 | 484,200 |
| 262,144 | C | 1.1349 | 38.4725 | 8.5565 | 52.1274 | 901.6740 | 2.5364 | 220.79 | 484,200 |
| 262,144 | A for E | 0.0004 | 314.8144 | 75.7392 | 394.9736 | 1242.2964 | 2.5401 | 223.01 | 484,200 |
| 262,144 | E | 1.1116 | 37.5046 | 8.3221 | 51.4025 | 901.1617 | 2.5354 | 220.75 | 484,200 |
| 1,048,576 | O | 0.0004 | 1316.0039 | 319.3729 | 1650.5881 | 6341.5312 | 3.0774 | 878.35 | 580,008 |
| 1,048,576 | A for C | 0.0004 | 1320.6145 | 316.0928 | 1653.9061 | 5083.6199 | 3.0747 | 876.15 | 580,008 |
| 1,048,576 | C | 4.4796 | 173.5798 | 40.4106 | 236.3573 | 3661.4284 | 3.0258 | 875.20 | 580,008 |
| 1,048,576 | A for E | 0.0005 | 1315.2601 | 321.5340 | 1662.6790 | 5096.4089 | 3.0546 | 876.57 | 580,008 |
| 1,048,576 | E | 4.4917 | 167.7299 | 39.3630 | 230.3974 | 3653.4579 | 3.0327 | 875.21 | 580,008 |

### LDE paired improvements

| Rows | Change | Control ms | Candidate ms | Saved ms | Speedup | Reduction % | Wins / 10 |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4,096 | A → C | 5.514 [5.407, 33.678] | 0.518 [0.509, 0.541] | 4.992 | 10.640× | 90.60 [90.13, 98.48] | 10 |
| 4,096 | A → E | 5.508 [5.419, 5.683] | 0.495 [0.492, 0.521] | 5.006 | 11.105× | 91.00 [90.83, 91.24] | 10 |
| 65,536 | A → C | 94.679 [93.097, 96.299] | 11.169 [11.115, 11.943] | 83.468 | 8.454× | 88.17 [87.36, 88.38] | 10 |
| 65,536 | A → E | 94.299 [93.323, 96.798] | 11.135 [11.001, 11.792] | 83.168 | 8.480× | 88.21 [87.36, 88.51] | 10 |
| 262,144 | A → C | 390.353 [385.806, 411.228] | 52.127 [51.055, 54.029] | 338.092 | 7.536× | 86.73 [86.19, 87.38] | 10 |
| 262,144 | A → E | 394.974 [389.201, 431.703] | 51.403 [49.793, 80.085] | 340.897 | 7.749× | 87.10 [79.90, 88.34] | 10 |
| 1,048,576 | A → C | 1653.906 [1628.062, 1840.806] | 236.357 [225.192, 238.491] | 1417.460 | 7.111× | 85.94 [85.56, 87.72] | 10 |
| 1,048,576 | A → E | 1662.679 [1633.382, 1783.047] | 230.397 [220.656, 242.219] | 1425.830 | 7.301× | 86.30 [85.51, 86.77] | 10 |

### Proving paired improvements

| Rows | Change | Control ms | Candidate ms | Saved ms | Speedup | Reduction % | Wins / 10 |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4,096 | A → C | 18.958 [18.698, 53.569] | 13.889 [13.777, 14.247] | 5.057 | 1.363× | 26.65 [25.93, 73.40] | 10 |
| 4,096 | O → C | 22.488 [22.168, 23.670] | 13.889 [13.777, 14.247] | 8.496 | 1.612× | 37.96 [36.75, 40.96] | 10 |
| 4,096 | A → E | 18.978 [18.660, 41.831] | 13.881 [13.767, 14.002] | 5.086 | 1.367× | 26.85 [25.61, 66.72] | 10 |
| 4,096 | O → E | 22.488 [22.168, 23.670] | 13.881 [13.767, 14.002] | 8.600 | 1.619× | 38.23 [37.42, 41.17] | 10 |
| 65,536 | A → C | 307.154 [303.559, 333.494] | 222.725 [221.700, 225.601] | 83.683 | 1.375× | 27.29 [26.54, 33.18] | 10 |
| 65,536 | O → C | 374.903 [371.506, 381.037] | 222.725 [221.700, 225.601] | 151.715 | 1.680× | 40.46 [39.77, 41.72] | 10 |
| 65,536 | A → E | 305.725 [304.356, 416.011] | 222.614 [221.850, 224.202] | 83.377 | 1.374× | 27.22 [26.42, 46.52] | 10 |
| 65,536 | O → E | 374.903 [371.506, 381.037] | 222.614 [221.850, 224.202] | 151.771 | 1.681× | 40.52 [39.93, 41.78] | 10 |
| 262,144 | A → C | 1237.156 [1225.556, 1285.423] | 901.674 [891.356, 952.068] | 334.991 | 1.373× | 27.15 [22.62, 29.10] | 10 |
| 262,144 | O → C | 1523.720 [1506.352, 1527.641] | 901.674 [891.356, 952.068] | 616.461 | 1.685× | 40.67 [37.52, 41.15] | 10 |
| 262,144 | A → E | 1242.296 [1224.502, 1291.355] | 901.162 [888.359, 1072.267] | 338.434 | 1.373× | 27.16 [16.97, 27.82] | 10 |
| 262,144 | O → E | 1523.720 [1506.352, 1527.641] | 901.162 [888.359, 1072.267] | 618.874 | 1.688× | 40.76 [29.19, 41.07] | 10 |
| 1,048,576 | A → C | 5083.620 [5025.829, 5254.068] | 3661.428 [3608.531, 3825.703] | 1416.137 | 1.390× | 28.07 [24.48, 30.96] | 10 |
| 1,048,576 | O → C | 6341.531 [6248.145, 6582.839] | 3661.428 [3608.531, 3825.703] | 2693.939 | 1.731× | 42.22 [39.35, 43.19] | 10 |
| 1,048,576 | A → E | 5096.409 [5004.421, 5433.577] | 3653.458 [3583.160, 4002.201] | 1434.812 | 1.391× | 28.12 [22.91, 29.24] | 10 |
| 1,048,576 | O → E | 6341.531 [6248.145, 6582.839] | 3653.458 [3583.160, 4002.201] | 2707.189 | 1.748× | 42.78 [36.56, 43.52] | 10 |

### Amdahl comparison

| Rows | Method | Transforms / A LDE | A LDE / A prove | Predicted prove ms | Actual ms | Predicted speedup | Actual speedup |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4,096 | C | 98.62% | 29.08% | 13.962 | 13.889 | 1.358× | 1.365× |
| 4,096 | E | 98.59% | 29.02% | 13.965 | 13.881 | 1.359× | 1.367× |
| 65,536 | C | 99.07% | 30.82% | 223.644 | 222.725 | 1.373× | 1.379× |
| 65,536 | E | 99.16% | 30.84% | 222.561 | 222.614 | 1.374× | 1.373× |
| 262,144 | C | 99.00% | 31.55% | 898.931 | 901.674 | 1.376× | 1.372× |
| 262,144 | E | 98.88% | 31.79% | 898.725 | 901.162 | 1.382× | 1.379× |
| 1,048,576 | C | 98.96% | 32.53% | 3666.071 | 3661.428 | 1.387× | 1.388× |
| 1,048,576 | E | 98.44% | 32.62% | 3664.127 | 3653.458 | 1.391× | 1.395× |

### Largest-workload stage medians

| Method | LDE | Trace tree | Composition | Composition tree | FRI | Prove |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| O | 1650.588 | 1078.767 | 1391.144 | 1050.821 | 1153.613 | 6341.531 |
| C | 236.357 | 1085.902 | 140.929 | 1044.995 | 1154.310 | 3661.428 |
| E | 230.397 | 1079.821 | 140.128 | 1035.108 | 1168.259 | 3653.458 |

## Interpretation and limitations

**Memory access.** Recursion reads alternating entries into new vectors at each level and combines separate child results. Iteration starts with scattered permutation swaps, then processes consecutive blocks of increasing length. Each butterfly pairs entries separated by half a block. A precomputed plan reads the same contiguous twiddle segment repeatedly within a stage. Incremental generation saves these loads but makes the next twiddle depend on the preceding multiply. E also writes one field at a time into the final two-field rows. These access patterns follow from the source. No cache-miss, memory-bandwidth or CPU performance counters were collected, so locality improvements and cache pressure remain hypotheses.

**Attribution.** Comparing B versus C and D versus E tests the twiddle policy with storage held fixed. Comparing B versus D and C versus E tests buffer reuse and the corresponding change to row packing. The latter also changes when input copies occur relative to the transform timers. The end-to-end LDE timer includes them in every case. The microbenchmark's separate permutation trial runs on freshly copied input and cannot establish the exact fraction of LDE runtime due to bit reversal. More precise CPU profiling would be necessary to separate permutation cost from the effects of memory layout.

**Amdahl model.** Let $T_A$ and $L_A$ be the baseline median proof and LDE times, and $L_Z$ the optimized median LDE time. With $f=L_A/T_A$ and $s=L_A/L_Z$, the prediction is $S=1/((1-f)+f/s)$ or $T_{pred}=T_A-L_A+L_Z$. This assumes the same cost outside the LDE. The terminal FRI transforms also change but are only 16 points each. Deviations reflect the other measured stages and the use of independent medians. The model is a comparison against an unchanged remainder, not a confidence interval.

## Correctness and reproduction

The [differential tests](../../tests/fft_variants.rs) exercise the exact eight-element permutation, permutation involution, singletons, repeated plan execution, inverse normalization, both round trips and recursive output equality. Coset and subgroup transforms are checked at natural-order points against Horner evaluation, including padding, multiple offsets, three trace configurations in proof comparisons and multiple blowups. Large standalone transforms are independently compared with the recursive oracle at every benchmark length. The pre-existing scalar arithmetic, domain-power, batch inversion, AIR, FRI and proof tests remain enabled.

The educational recursive functions remain public as `fft_reference` and `ifft_reference`. To reuse a plan for several same-size in-place transforms with natural-order inputs and outputs, create it once outside the loop.

```rust
use stark_prover::{BabyBear, fft::{FftPlan, FftVariant}};

let plan = FftPlan::new(1024, false, FftVariant::Combined);
let mut columns = vec![vec![BabyBear::ONE; 1024]; 2];
for column in &mut columns {
    plan.transform_in_place(column);
}
```

Run on macOS with Python 3.10 or newer and access to the RSS counters required by time -l. The archived results are independent of reruns, which default to target/experiment-003.

```sh
cargo fmt --check
cargo test
cargo test --release
cargo clippy --all-targets -- -D warnings
STARK_FFT_COUNTS=1 cargo test -p stark-polynomial --release --lib fft::metrics::allocation_counts -- --nocapture
python3 benches/run_fft.py micro
python3 benches/run_fft.py pilot
python3 benches/run_fft.py paired C E
python3 -B benches/summarize_fft.py target/experiment-003
```

Use `python3 -B benches/summarize_fft.py` to validate and render the archived timing data. For the allocation CSV, the counter test prints one line per configuration prefixed with `counts,`. Vector counts in the microbenchmark CSV describe per-transform temporary and result allocations separately from the cold plan's table. Reused plans retain the same table bytes without another allocation. The fixed root array holds 27 field elements and is not part of heap workspace.

## Results and decision

**E is enabled by default.** It recorded the lowest median LDE and proving times at all four paired sizes and beat its adjacent A control in all 40 proof comparisons. At 1,048,576 rows, E reduced LDE from 1,662.679 to 230.397 ms. Paired median LDE speedup was 7.301× and median proof savings were 1,434.812 ms (28.12%) against Experiment 002. Against the fresh original scalar control, median proof savings were 2,707.189 ms (42.78%). The median total of 3,653.458 ms corresponds to about 287,009 trace rows per second.

The C/E gap was much smaller than the gain over A. C proved the largest workload in 3,661.428 ms versus E's 3,653.458 ms, about 0.22% apart and well inside the observed ranges. The data support using E's smaller LDE allocation footprint and its consistently low medians. They do not establish a statistically reliable whole-proof speed advantage over C. Both finalists retain the precomputed tables. At pilot size, going from B to C more than halved LDE time, whereas going from B to D left LDE almost unchanged. Faster execution with tables is consistent with avoiding repeated twiddle multiplications. We did not measure the relative contribution of instruction dependencies and memory access.

At $2^{22}$ points the standalone recursive FFT and IFFT took 647.918 and 669.405 ms. E took 84.153 and 87.394 ms including cold setup, or 85.463 and 85.380 ms with a reused plan. Although reuse removes the setup work, the forward reused median was slightly slower in these three passes. The separate bit-reversal measurement was about 17.044 ms for the forward case. It represents roughly one fifth of the reused transform time. Table setup was 2.376 ms for that cold FFT. In the actual million-row LDE, forward and inverse plans together took 4.492 ms and were each used twice. A's two forward and two inverse transforms accounted for approximately 98.44% of baseline LDE time using stage medians.

For that workload Amdahl's prediction was 3,664.127 ms and E measured 3,653.458 ms, about 0.29% below the prediction. Individual paired proof reductions ranged from 22.91% to 29.24%. One 4,096-row A run for C took 53.569 ms versus its 18.958 ms median. On the largest workload macOS system-wide swap counters rose during the measurement window. These counters cannot identify the originating process. All observations remain in the CSV. A for E had median peak RSS 876.57 MiB (792.36–885.03) versus 875.21 MiB (702.06–875.23) for E. The timing and capacity data support much less transform allocation churn, with no convincing change to overall peak RSS. Median verification was 3.055 versus 3.033 ms. Proof size remained exactly 580,008 bytes.

All 240 pilot and paired observations including warmups verified and matched the original proof digests. All 392 standalone observations matched the recursive oracle. After selecting E, the release example regenerated proofs at every benchmark trace length. Direct comparisons with the archived Experiment 002 and scalar files found every byte identical. Formatting, Clippy with warnings denied, and all 55 tests in both debug and release passed.

## Experiment 004 recommendation

At the largest workload E spent 6.31% of proving time in LDE. The largest individual timer is now FRI at 1,168.259 ms (31.98%). Initial trace and composition commitments took 1,079.821 and 1,035.108 ms. Their medians sum to 2,114.929 ms, about 57.89% of total proving time. FRI also builds intermediate trees. Its entire timer must not be counted as hashing.

Next, isolate leaf hashing, internal node hashing, tree allocation and FRI folding. Compare the current single-threaded trees with a contiguous level layout and a fixed-size leaf encoding buffer that preserves the exact existing bytes. Measure roots, paths and proof equality, hash counts, proof latency, peak memory and verification separately. This is a proposed experiment. No Merkle implementation changed here.
