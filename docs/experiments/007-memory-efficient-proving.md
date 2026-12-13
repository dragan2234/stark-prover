# 007 — Checkpointed commitments

## Question and algorithm

Can the prover meet 768, 512, 384 and 256 MiB targets by keeping just enough of each tree for cheap openings? Partition N rows into aligned groups of b = 2ᵏ. Compute each root by depth-first recursion with absolute leaf indices. Only the 2N/b−1 digests above and including this frontier survive. This streams each subtree with O(log b) digest stack and the same N leaves and N−1 parents. For a query, recompute sibling subtrees of sizes 1 through b/2 from the retained rows. Their total cost is 2(b−1)−k extra hashes per path. Clamp b to the layer size. Use ordinary stored siblings above the checkpoint. The path remains bottom-up in the exact original order. No tree reconstruction buffer is needed.

At 2²⁰ the initial trace and composition require 96 and 64 openings, then each of 17 committed FRI layers needs 64. Thus b=16 adds 31,200 hash invocations before any duplicate elimination (1248 paths × 26). A replay variant drops each FRI row vector after use and replays folds from the cached challenges after sampling. It trades an extra pass over the committed folded rows for fewer simultaneously live vectors. It never samples the transcript twice.

## Memory accounting

At 2²⁰, derived field payloads from actual vector lengths and four bytes per residue are 8 MiB trace, 32 MiB extended rows, 16 MiB composition and just under 48 MiB FRI rows. The three families of complete trees total just under 768 MiB of digests. A reused 16 MiB column and about 20 MiB of FFT twiddles die before the trees. The 1024-point AIR scratch includes 8 KiB factors, 4 KiB reciprocals and just under 4 KiB prefix products. These counts exclude allocator, process and proof overhead and do not all coexist. RSS measurements below cover the whole process. Compression can depress reported RSS. The pilot also measures early row release via replay.

## Replication

Use 8c48fc2 for the full screen. See [methodology](../reproduction.md) and [pilot](../results/007-pilot.csv). Tests with low-memory exercise short domains where the clamp matters. All measured configurations verify the historical proof digest.

```sh
sh benches/build-study.sh research research
export BUILD=research
python3 benches/study.py 007-pilot 0 12,16,18,20 combined m2 m4 m8 m16 m64 m256 replay
cargo test --release --features low-memory
```

### [007-paired](../results/007-paired.csv)

| n | case / build / threads | k | prove ms median [min,max] | verify ms | MiB | rows/s | proof B | paired ms saved | ratio | reduction % [interval] | sign p |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1048576 | m256/research/1 | 10 | 3423.629 [3395.811,3458.136] | 3.027 | 114.74 | 306276 | 580008 | -57.025 | 0.979 | -1.69 [-2.41,-1.02] | 0.0215 |
| 1048576 | m8/research/1 | 10 | 3353.801 [3340.766,3421.996] | 3.008 | 202.79 | 312653 | 580008 | -3.451 | 1.000 | -0.10 [-0.62,0.64] | 0.7539 |
| 1048576 | combined/research/1 | 10 | 3353.182 [3337.445,3480.956] | 3.008 | 879.83 | 312711 | 580008 | 0.000 | 1.000 | 0.00 [0.00,0.00] | 1.0000 |

Primary stage medians, ms. Transform columns are included in LDE. CPU is process core equivalents.

| variant | threads | trace | LDE | FFT | IFFT | trace tree | AIR | AIR tree | FRI | CPU |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| m256 | 1 | 2.813 | 231.085 | 168.434 | 39.809 | 979.351 | 140.082 | 981.377 | 1078.285 | 0.99 |
| m8 | 1 | 2.754 | 232.788 | 170.161 | 38.810 | 982.134 | 140.938 | 981.277 | 1016.191 | 0.99 |
| combined | 1 | 2.726 | 231.725 | 172.124 | 38.456 | 980.528 | 139.778 | 983.309 | 1019.122 | 0.99 |

## Decision and [Pareto plot](../results/pareto.svg)

Run `BUILD=research python3 benches/study.py 007-paired 10 20 combined m8 m256` at the screen revision. m8 was quickest in the pilot, m256 smallest. Both met every target in the median. Use `cargo run --release --features compact --example fibonacci -- --rows 1048576` for b=8 (13,728 extra hashes), or substitute low-memory for b=256 (557,248 extra hashes). The latter takes precedence when combined. They reduced peak RSS to 202.79 and 114.74 MiB. The b=8 time difference was unresolved. The b=256 overhead was 1.69% paired. The full tree stays default. Replay saved under 1 MiB relative to m16 in the primary pilot. A live adjacent pair plus other process peaks can hide savings. Dropping replay avoids an additional fold pass. No claim about peak behavior on other machines.

## Follow-up capacity measurements

Run `python3 benches/capacity.py` in a checkout with an empty destination file path. This script instruments a temporary archive of 7c3a82a and checks its proof digest before saving [observations](../results/007-capacity.csv). At 2²⁰ the backing capacities in bytes were 8,388,608 for the input trace, 33,554,432 for the extended rows, 16,777,216 for composition rows, 50,331,264 across committed FRI rows, 20,971,512 for the two twiddle tables, 16,777,216 for the reused LDE column and 16,380 for AIR batch scratch. Digest buffers summed to 805,303,712 bytes for serial, 100,662,432 for m8 and 3,145,248 for m256. These are instrumented Vec capacities multiplied by element size. They exclude stack objects, short-lived terminal vectors, the allocator's internal fragmentation and process overhead. They measure storage at the relevant stages, not process peak.
