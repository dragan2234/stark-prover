# 012 — Metal commitments

## Hypothesis and background

A short-input hash runs independently at every node of a level. GPU parallelism might outweigh setup and transfers if only the checkpoints needed by the CPU cross the process boundary. [Stopar's WHIR study](https://ethresear.ch/t/gpu-accelerated-whir-proving-on-apple-silicon/24762) motivates grouping kernels under one submission. Its multilinear protocol, Poseidon2 tree and grinding are different workloads. We test indexed BLAKE3 with no grinding and leave the STARK transcript on the CPU.

The M1 Pro exposes 14 GPU cores. Xcode's offline metal tool reported a missing component. Swift 6.2.3 and the installed Metal runtime compiled shader source on device without a download. A Swift process owns shared buffers and a command queue. Rust uses safe pipe I/O and retains unsafe-code prohibition. The Swift adapter uses scoped native byte access and Metal buffer pointers. Only use the locally built helper, which receives witness data. This experimental interface adds copies and requires a trusted helper and shader. No GPU side-channel guarantees are made.

## Kernels and measurements

[Sources](../../comparisons/metal/) · [raw kernel data](../results/012-kernels.csv) · [protocol](../reproduction.md)

Two subtractive Montgomery reductions restore canonical products as in 011. The FFT reverses bits and dispatches a stage per power of two with explicit buffer barriers. Fold tests one coordinate given β/x. Merkle first hashes the tagged index plus canonical bytes. Each parent has 65 bytes. Compress the first block with chunk-start, then its one remaining byte with chunk-end and root. The shader implements exactly these short-message cases. Rust checks every returned word against the independent CPU calculation including **every digest** at width two. End-to-end tests include widths one and three. All proof digests must match.

Each size and operation gets a new Rust process. Run zero includes helper launch and compilation. Ten subsequent measurements alternate CPU and GPU order with one persistent helper. Wall includes binary pipe round trip and readback. Inputs and FFT powers are already packed for Metal. CPU FFT includes a plan on first use. Kernel ms are command-buffer GPU timestamps. Raw setup is the same one-time helper cost repeated for context. Allocation includes a shared input copy. Encode precedes commit. Wait includes device time. Buffer bytes are requested lengths, not RSS. A single invocation never runs CPU and GPU benchmarks concurrently.

| op | n | CPU ms | cold wall ms | warm wall ms [min,max] | GPU ms | input + output MiB |
|---|---:|---:|---:|---:|---:|---:|
| mul | 1024 | 0.0011 | 42.884 | 0.209 [0.189,0.283] | 0.010 | 0.01 |
| mul | 4096 | 0.0039 | 37.140 | 0.284 [0.235,0.340] | 0.011 | 0.05 |
| mul | 16384 | 0.0163 | 36.986 | 0.394 [0.335,0.887] | 0.014 | 0.19 |
| mul | 65536 | 0.0605 | 37.932 | 0.505 [0.479,1.027] | 0.020 | 0.75 |
| mul | 262144 | 0.2311 | 39.172 | 1.405 [1.125,2.460] | 0.036 | 3.00 |
| mul | 1048576 | 1.0509 | 43.811 | 6.639 [6.348,7.791] | 0.100 | 12.00 |
| mul | 4194304 | 3.6685 | 66.387 | 25.653 [21.370,29.421] | 0.394 | 48.00 |
| fft | 1024 | 0.0050 | 38.973 | 0.370 [0.330,0.463] | 0.071 | 0.01 |
| fft | 4096 | 0.0206 | 37.513 | 0.379 [0.361,0.487] | 0.108 | 0.05 |
| fft | 16384 | 0.1286 | 44.196 | 0.622 [0.563,1.824] | 0.132 | 0.19 |
| fft | 65536 | 0.4614 | 39.604 | 0.839 [0.780,0.913] | 0.336 | 0.75 |
| fft | 262144 | 2.2798 | 40.689 | 2.318 [2.140,2.610] | 1.037 | 3.00 |
| fft | 1048576 | 11.6018 | 50.786 | 8.273 [7.250,10.035] | 2.489 | 12.00 |
| fft | 4194304 | 47.3410 | 69.957 | 31.076 [25.078,40.266] | 9.309 | 48.00 |
| fold | 1024 | 0.0027 | 37.848 | 0.242 [0.212,0.285] | 0.011 | 0.02 |
| fold | 4096 | 0.0103 | 36.508 | 0.282 [0.251,0.312] | 0.011 | 0.06 |
| fold | 16384 | 0.0399 | 37.639 | 0.351 [0.321,0.384] | 0.014 | 0.25 |
| fold | 65536 | 0.1526 | 40.719 | 0.558 [0.532,0.732] | 0.020 | 1.00 |
| fold | 262144 | 0.6013 | 39.654 | 1.672 [1.534,2.148] | 0.043 | 4.00 |
| fold | 1048576 | 2.4061 | 44.690 | 7.308 [6.861,8.010] | 0.127 | 16.00 |
| fold | 4194304 | 9.7023 | 65.993 | 31.931 [27.371,41.222] | 0.511 | 64.00 |
| tree | 1024 | 0.2313 | 38.174 | 0.498 [0.474,0.644] | 0.230 | 0.07 |
| tree | 4096 | 0.9204 | 37.510 | 0.774 [0.629,0.960] | 0.313 | 0.28 |
| tree | 16384 | 3.6886 | 38.584 | 1.219 [0.985,1.452] | 0.459 | 1.12 |
| tree | 65536 | 14.7326 | 40.355 | 2.358 [1.920,2.669] | 0.865 | 4.50 |
| tree | 262144 | 59.0812 | 46.531 | 8.560 [7.276,10.138] | 2.306 | 18.00 |
| tree | 1048576 | 235.9163 | 67.543 | 30.298 [28.601,34.081] | 3.918 | 72.00 |
| tree | 4194304 | 956.5339 | 148.989 | 149.212 [129.289,181.918] | 15.413 | 288.00 |

### [012-clean](../results/012-clean.csv)

| n | case / build / threads | k | prove ms median [min,max] | verify ms | MiB | rows/s | proof B | paired ms saved | ratio | reduction % [interval] | sign p |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1048576 | gpufft/gpu/8 | 10 | 365.501 [346.827,382.705] | 3.165 | 299.33 | 2868870 | 580008 | 215.241 | 1.588 | 37.25 [35.93,40.03] | 0.0020 |
| 1048576 | gpu256/gpu/8 | 10 | 340.018 [336.028,387.173] | 3.174 | 174.28 | 3083881 | 580008 | 236.112 | 1.707 | 41.07 [38.05,42.24] | 0.0020 |
| 1048576 | gpu/gpu/8 | 10 | 327.881 [309.702,355.974] | 3.001 | 265.35 | 3198041 | 580008 | 255.402 | 1.770 | 44.24 [40.08,46.49] | 0.0020 |
| 1048576 | m8pool/gpu/8 | 10 | 580.302 [572.966,661.045] | 3.189 | 207.52 | 1806949 | 580008 | 0.000 | 1.000 | 0.00 [0.00,0.00] | 1.0000 |

Primary stage medians, ms. Transform columns are included in LDE. CPU is process core equivalents.

| variant | threads | trace | LDE | FFT | IFFT | trace tree | AIR | AIR tree | FRI | CPU |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| gpufft | 8 | 2.834 | 131.418 | 57.713 | 62.042 | 57.256 | 26.218 | 56.540 | 90.407 | 0.96 |
| gpu256 | 8 | 2.783 | 59.301 | 34.798 | 9.122 | 88.143 | 26.407 | 32.665 | 129.761 | 1.59 |
| gpu | 8 | 2.778 | 60.066 | 34.982 | 9.235 | 103.320 | 26.624 | 48.281 | 87.851 | 1.50 |
| m8pool | 8 | 2.739 | 58.914 | 34.412 | 9.011 | 157.974 | 25.754 | 156.984 | 176.957 | 6.96 |

## Interpretation and replication

The first warm tree win appears at 4096 leaves, cold at 262144 among tested sizes. For FFT, warm wall first wins at 2²⁰. Multiplication and folding never win wall time here. Retain CPU arithmetic. Tree submissions start at 16384 leaves to amortize overhead within a proof. Below that size the CPU finishes small FRI layers. Above 2²² the CPU remains the fallback. The Metal tree materializes full levels and returns only the retained upper suffix. A 2²² tree with width two requests 288 MiB of shared buffers even with compact CPU storage.

[System pilot](../results/012-pilot.csv) · [initial paired run](../results/012-paired.csv) · [clean helper peaks](../results/012-clean-profile.csv). An all-feature lint invocation overlapped the initial series, so the full block was repeated without concurrent development commands. The initial file and profile are retained. The table above uses the repeat. Each fresh GPU proof includes runtime setup and all round trips, CPU folds, synchronization, and path recomputation. The profile columns are marker, variant-size-repetition-position, operation, input count, helper max RSS bytes and buffer bytes. At b=8 the median helper peak was 159.44 MiB, separate from 265.35 MiB for Rust. Summing high-water marks would not measure simultaneous usage. Device allocations are not fully captured in host RSS.

Accept the tree-only hybrid at b=8 as an optional path, 327.881 ms and 44.24% paired reduction. The FFT combination was slower. Pipes serialize requests and add traffic. No default GPU use. Run from the root at bebf584 for the complete pilot including the experimental GPU transform, or 1b6f012 for the original kernel screen.

```sh
xcrun swiftc -O comparisons/metal/Study.swift -o target/metal-study
export STARK_METAL_HELPER="$PWD/target/metal-study"
RUSTFLAGS="-C target-cpu=native" cargo build --release --example metal --features metal
python3 comparisons/metal/run.py
python3 comparisons/metal/report.py
sh benches/build-study.sh gpu pool,metal
python3 benches/study.py 012-pilot 0 12,16,18,20 m8pool:gpu:8 gpu1:gpu:1 gpu:gpu:8 gpu256:gpu:8 gpufft:gpu:8
python3 benches/study.py 012-clean 10 20 m8pool:gpu:8 gpu:gpu:8 gpu256:gpu:8 gpufft:gpu:8
cargo run --release --features parallel,compact,metal --example parallel -- 8
```

Unset STARK_METAL_HELPER to keep execution on CPU. Select only a trusted absolute path. No system-wide components were installed.
