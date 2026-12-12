# Historical single-threaded benchmarks

These figures predate [batch inversion](experiments/001-batch-inversion.md). The benchmark command now also uses [periodic domain powers](experiments/002-domain-exponentiation.md) and the [iterative FFT](experiments/003-in-place-fft.md).

Measured on Apple M1 Pro, 16 GiB unified memory, ARM64 macOS 26.2,
rustc 1.98.1, Cargo bench profile. Run from the repository root with

```sh
mkdir -p target
cargo bench --bench stark > target/results.csv
```

Each size runs in a fresh child process, in increasing order. One warmup
precedes three timed repetitions. Times are independent column medians.
Peak RSS is the maximum for that whole child, including warmup, as reported
by macOS `/usr/bin/time -l`. The CSV leaves RSS blank where unavailable.
These are wall times on a shared machine. Short runs are sensitive to
scheduling and CPU frequency. No sizes were skipped.

Inputs start at (1,1) with blowup 4, 32 queries, terminal cap 16 and
maximum extended size 2^22. Every iteration verifies its proof. The
[raw CSV](results.csv) records exact byte counts and times in milliseconds.

| Rows | Prove ms | Verify ms | Proof bytes | Peak MiB |
| ---: | ---: | ---: | ---: | ---: |
| 256 | 2.197 | 1.190 | 128,040 | 2.9 |
| 1,024 | 6.327 | 1.136 | 182,888 | 3.6 |
| 4,096 | 22.220 | 1.349 | 245,928 | 7.9 |
| 16,384 | 91.168 | 1.699 | 317,160 | 23.1 |
| 65,536 | 375.518 | 2.218 | 396,584 | 71.7 |
| 262,144 | 1,536.734 | 2.611 | 484,200 | 240.3 |
| 1,048,576 | 6,360.556 | 3.058 | 580,008 | 894.5 |

## Component medians in milliseconds

| Rows | Trace | FFT | IFFT | LDE | Trace tree | Constraints | Composition | Composition tree | FRI |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 256 | 0.0012 | 0.0573 | 0.0483 | 0.5080 | 0.4190 | 0.0005 | 0.3562 | 0.4012 | 0.4990 |
| 1,024 | 0.0028 | 0.1553 | 0.1515 | 1.5628 | 1.2153 | 0.0017 | 1.1307 | 1.1711 | 1.2817 |
| 4,096 | 0.0086 | 0.5170 | 0.5110 | 5.4123 | 4.1361 | 0.0048 | 4.1321 | 3.9559 | 4.5501 |
| 16,384 | 0.0345 | 2.2450 | 2.1430 | 22.9332 | 16.5097 | 0.0191 | 17.9118 | 16.0503 | 17.7544 |
| 65,536 | 0.1375 | 9.0796 | 9.0824 | 95.2289 | 65.9961 | 0.0755 | 76.7169 | 63.5164 | 74.4047 |
| 262,144 | 0.5591 | 38.5011 | 38.7691 | 399.5208 | 265.5554 | 0.3182 | 329.2308 | 251.6602 | 285.2233 |
| 1,048,576 | 2.2430 | 157.2966 | 157.6608 | 1696.0789 | 1049.2133 | 1.2366 | 1383.7284 | 1017.8083 | 1168.1088 |

FFT and IFFT are separate length-n measurements on one column. The constraints column
measures a standalone boundary and transition check over the witness. Total
proving starts with an existing trace and includes its validation. LDE
includes both column interpolations, coset FFTs and row packing.
Composition includes AIR evaluation, quotient divisions and weighting.
The tree columns measure initial commitments. FRI includes intermediate
trees, terminal reconstruction and opening pairs. Proving also includes
next-row paths and transcript setup. Verification starts from a decoded
proof. Serialization and file I/O are outside both totals. Standalone
measurements overlap work inside proving, so the columns are not additive.

At the largest size the two initial trees together took about 2.07 s,
LDE took 1.70 s and composition took 1.38 s. Subsequent experiments measured FFT buffer reuse and
batched field inversion. Sharing repeated
Merkle siblings across queries could reduce proof size and verification
hashing. None of these optimizations is included in these results.
