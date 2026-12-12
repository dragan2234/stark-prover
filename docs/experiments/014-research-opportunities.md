# 014 — Which findings transfer?

## Scope and evidence

This is a targeted review and one follow-up measurement. No novelty, deployed security, or upstream compatibility is asserted. Each proposal needs a separate protocol-specific test. The same applications can have different hash, field, arity and opening requirements. No maintainer contact or publication is part of this work.

### Selecting a Plonky3 transform

**Question.** Does the single-column advantage observed against Radix2DitParallel survive a backend change? Plonky3 already implements [small-batch transforms](https://github.com/Plonky3/Plonky3/blob/0d803737b681774186cd283b1fd2d8e493655c82/dft/src/radix_2_small_batch.rs). A one-column microbenchmark may select a different algorithm than a prover that transforms traces and quotient matrices.

**Experiment.** The [pilot](../results/014-micro-pilot.csv) included Radix2Dit, Radix2DitParallel (standard) and Radix2DFTSmallBatch. At 2²⁰ their single-thread warm forward medians were 25.378, 23.580 and 5.167 ms. The specialized path advanced. We repeated all-output canonical checks with the same local FFT, then changed only the P3 DFT type for the [system pilot](../results/014-pilot.csv) and paired proof runs. Same P3 revision, fixed high-arity parameters and verifier as [004](004-plonky3-comparison.md). Each [primitive process](../results/014-micro.csv) contributes its warm median of three iterations after first use. Ten fresh blocks follow block zero. See [method](../reproduction.md).

```sh
sh benches/build-study.sh dft ''
sh benches/build-study.sh dftp parallel
OPS=fft,ifft,lde BUILD=dft python3 benches/study.py 014-micro-pilot 0 16,20 dit small standard
python3 benches/study.py 014-pilot 0 12,16,18 p3:dft:1 p3small:dft:1 p3:dftp:8 p3small:dftp:8
OPS=fft,ifft,lde BUILD=dft python3 benches/study.py 014-micro 10 20 standard small
python3 benches/study.py 014-paired 10 20 p3:dft:1 p3small:dft:1 p3:dftp:8 p3small:dftp:8
python3 benches/backend.py
```

| operation | local ms | P3 standard ms | P3 small ms | small paired saving vs standard [interval] |
|---|---:|---:|---:|---:|
| fft | 11.974 | 24.109 | 5.082 | 79.14% [78.39, 79.34] |
| ifft | 12.005 | 24.108 | 5.463 | 77.88% [74.38, 79.10] |
| lde | 77.643 | 140.294 | 23.492 | 83.19% [83.14, 83.45] |

At 1 worker(s) the paired reduction for small-batch versus standard proving was 5.60% [4.41, 6.16].

At 8 worker(s) the paired reduction for small-batch versus standard proving was 6.45% [2.30, 15.14].

### [014-paired](../results/014-paired.csv)

| n | case / build / threads | k | prove ms median [min,max] | verify ms | MiB | rows/s | proof B | paired ms saved | ratio | reduction % [interval] | sign p |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1048576 | p3small/dftp/8 | 10 | 476.498 [446.163,491.054] | 7.695 | 524.52 | 2200589 | 242196 | 1952.123 | 5.069 | 80.23 [80.03,81.37] | 0.0020 |
| 1048576 | p3/dftp/8 | 10 | 500.904 [474.485,603.986] | 7.818 | 528.26 | 2093369 | 242708 | 1909.674 | 4.822 | 79.54 [76.55,80.19] | 0.0020 |
| 1048576 | p3small/dft/1 | 10 | 2284.360 [2266.820,2356.116] | 7.849 | 523.26 | 459024 | 241044 | 135.200 | 1.057 | 5.60 [4.41,6.16] | 0.0020 |
| 1048576 | p3/dft/1 | 10 | 2415.507 [2382.379,2587.990] | 7.758 | 527.33 | 434102 | 241044 | 0.000 | 1.000 | 0.00 [0.00,0.00] | 1.0000 |

Primary stage medians, ms. Transform columns are included in LDE. CPU is process core equivalents.

| variant | threads | trace | LDE | FFT | IFFT | trace tree | AIR | AIR tree | FRI | CPU |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| p3small | 8 | 2.099 | — | — | — | — | — | — | — | 6.09 |
| p3 | 8 | 2.159 | — | — | — | — | — | — | — | 6.10 |
| p3small | 1 | 2.064 | — | — | — | — | — | — | — | 0.99 |
| p3 | 1 | 2.103 | — | — | — | — | — | — | — | 0.99 |

**Decision.** The local single-column lead in 013 applies only to the specified P3 backend. The existing specialized P3 backend wins these three single-column tests. The serial proof digests agreed across DFTs in every block. The smaller end-to-end gain suggests a practical upstream study of plan selection by matrix width, thread budget and reuse count. Sweep widths 1, 2, 4, 8, 16, 64 using real PCS call shapes, measure cold and reused costs and build a held-out dispatch rule. Medium difficulty. The unknown is whether a stable crossover generalizes to other devices and hash choices. This could help small AIRs. No changes were made upstream.

### Direct confirmation

For a new direct comparison run `python3 benches/study.py 014-confirm 10 20 gpu:gpu:8 m8pool:pool:8 p3small:dftp:8` with STARK_METAL_HELPER set as in 012. Reuse the local pool and gpu executables built at 6f94a5d by benches/final.sh. The CSV commit records the 7c3a82a driver and small-batch build. The local library did not change between these revisions. The first case here is the hybrid, so a negative reduction means a slower candidate.

### [014-confirm](../results/014-confirm.csv)

| n | case / build / threads | k | prove ms median [min,max] | verify ms | MiB | rows/s | proof B | paired ms saved | ratio | reduction % [interval] | sign p |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1048576 | p3small/dftp/8 | 10 | 496.234 [459.195,558.119] | 7.980 | 524.57 | 2113068 | 242708 | -141.000 | 0.695 | -41.15 [-64.60,13.13] | 0.1094 |
| 1048576 | m8pool/pool/8 | 10 | 603.857 [585.877,661.068] | 3.116 | 207.50 | 1736463 | 580008 | -253.443 | 0.571 | -75.95 [-81.25,7.31] | 0.1094 |
| 1048576 | gpu/gpu/8 | 10 | 345.031 [326.276,731.446] | 3.068 | 265.09 | 3039074 | 580008 | 0.000 | 1.000 | 0.00 [0.00,0.00] | 1.0000 |

Primary stage medians, ms. Transform columns are included in LDE. CPU is process core equivalents.

| variant | threads | trace | LDE | FFT | IFFT | trace tree | AIR | AIR tree | FRI | CPU |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| p3small | 8 | 2.156 | — | — | — | — | — | — | — | 5.78 |
| m8pool | 8 | 2.771 | 58.859 | 34.019 | 8.656 | 164.190 | 26.536 | 165.286 | 184.961 | 6.61 |
| gpu | 8 | 2.912 | 60.527 | 33.991 | 9.481 | 108.841 | 27.274 | 55.195 | 90.803 | 1.44 |

Using the faster P3 backend as denominator, the hybrid saved a median paired 29.15%, with a 97.85% interval from −15.11% to +39.25%. It won eight blocks out of ten. Two slow hybrid observations remain in the data. This does not establish a reliable advantage over this backend (two-sided sign p=0.1094). Its helper used 159.38 MiB median peak RSS separately from the Rust client. P3 won all ten CPU-only comparisons here. Further work should measure tail latency across independent sessions with predeclared sample counts.

## Further directions

### Adaptive retention for proof queries

**Question.** What subtree size should each layer keep for a fixed peak budget, actual arity and expected query overlap? [ICICLE already exposes partial storage](https://dev.ingonyama.com/3.1.0/icicle/primitives/merkle). Plonky3 has [digest storage accounting](https://github.com/Plonky3/Plonky3/blob/0d803737b681774186cd283b1fd2d8e493655c82/merkle-tree/src/storage.rs) and [multiproof pruning](https://github.com/Plonky3/Plonky3/blob/0d803737b681774186cd283b1fd2d8e493655c82/merkle-tree/src/pruning.rs). Pruning transmitted paths is distinct from reducing retained state.

**Evidence and test.** [007](007-memory-efficient-proving.md) hit 202.79 MiB with b=8 and 114.74 MiB with b=256. Minimize recomputation subject to the sum of 32(2N/b−1) digest bytes across live layers. Compare the fixed schedule with a layer-dependent schedule and an opening cache keyed by tree, height and absolute node index. Reconstruct the original unpruned wire order. Unknowns include irregular query overlap, mixed matrix heights and memory used by cached siblings. Medium effort for this prover, high for a general MMCS. Useful for constrained clients and a possible P3 benchmark with explicit retained bytes.

### Transfer-aware Apple GPU scheduling

**Question.** Can GPU subtree roots be produced without writing every lower digest to shared memory? [The WHIR Metal study](https://ethresear.ch/t/gpu-accelerated-whir-proving-on-apple-silicon/24762) already explores private and shared buffers and kernel grouping. Our [012](012-metal-gpu.md) 2²² full-tree medians were 15.413 ms device time and 149.212 ms warm wall. That difference includes pipe traffic, allocation, and readback. It is not a prediction of removable time.

**Test.** Compare b=8,16,32 threadgroup-local reduction of indexed BLAKE3 against the present full shared tree, exposing only checkpoint roots. Record tile occupancy, per-device allocated bytes, shader spills, process RSS, cold and repeated proofs. Pipeline input copies of the next independent column with current CPU work where transcript dependencies allow. Never speculate on challenges. Unknowns are scratch capacity, launch count and whether copying still dominates. High difficulty. The application is client proving with limited unified memory.

### Low-memory layout beyond retained digests

**Question.** Can a width-aware layout reduce the remaining row peak without replaying all of FRI? [zk-stream](https://github.com/nzengi/zk-stream) describes storage-backed transforms and commitments. Our [007 replay pilot](../results/007-pilot.csv) saved under 1 MiB at b=16. Retaining consecutive layer pairs may set a floor.

**Test.** Track allocation lifetimes and compare interleaved triples, structure-of-arrays, packed canonical bytes and replay from every fourth layer. Hold the digest checkpoint schedule fixed. Report memory over time, bytes read during queries and wall time including replay. Medium effort. The open issue is whether row rearrangement costs exceed gains from smaller overlapping lifetimes. This could help wider AIRs and phones.

### Specialized polynomial arithmetic

**Question.** Can one exploit constant twiddles without paying two reductions per product? [Plonky3's Monty-31 implementation](https://github.com/Plonky3/Plonky3/tree/0d803737b681774186cd283b1fd2d8e493655c82/monty-31) offers a contrasting representation. [008](008-field-arithmetic.md) reduced serial LDE time with Barrett. [011](011-arm-simd.md) lost on four-lane canonical products.

**Test.** Preconvert just the twiddles to wR mod p so REDC(x·wR)=xw mod p. Keep trace data canonical. Include table creation, cold versus repeated plans, compiler assembly and a cross-check at p−1. Uncertainty centers on spill costs and scalar tails. Medium difficulty. Applications include narrow FFT kernels and portable differential benchmark cases, without committing to a whole-field representation change.

### Ethereum and leanVM

**Question.** Which scheduling and retention effects persist with a VM's multitable workloads? [leanVM](https://github.com/leanEthereum/leanVM) uses binary-field machinery and describes Fibonacci in the exponent. Its VM cycles, constraints, field and PCS differ from this two-column AIR. No conversion between rows/s and VM cycles/s follows from this study.

**Test.** Start with public leanVM benchmark matrix dimensions and commitment boundaries. Measure per-stage bytes, retained digest payload, independent hash throughput and query locality in a separate adapter, using the VM's own verifier. Compare CPU/GPU scheduling under identical VM settings. Preserve its protocol and security choices. The [013](013-final-comparison.md) compact result, 207.52 MiB at 591 ms, motivates measuring mobile feasibility, not a VM forecast. High difficulty. Useful to Ethereum client benchmarking if the bottlenecks transfer. Any production assessment needs independent soundness, privacy and verifier-cost analysis first.
