# 021 · Can smaller GPU layers or specialized packets improve FRI?

Each row is (a+b+β(a−b)/x)/2 coordinatewise. The first fold joins the two existing trees directly into canonical triples. Subsequent folds write exactly the next tree's owned rows. Keep them alive for openings, avoiding an extra encoded vector. Trial pack explicitly serializes three words per 12-byte row. Layer blocks follow 017. CPU fallback below 4096 or 65536 leaves competes with 16384. Batch all levels within a tree. Absorb each root before sampling β, ruling out cross-round submissions.

Reference median stage sums in ms were 37.081 construction, 10.495 challenge and folding, 0.006 terminal, 0.004 query indices and 6.465 opening (excludes the later next-row calls). Largest two trees took 15.462 and 8.172. At 8192 leaves early GPU took 0.576 vs 0.861 CPU. At 32768 late CPU took 1.628 vs 0.747 GPU. Separate identical-policy 020-final width-three helper medians total 12.368 read, 1.738 write and 16.950 GPU, nested within construction.

The original 021-profile capture had interleaved Swift and Rust diagnostics. Preserve both damaged sidecars for provenance only. Its complete proof timings remain below. Rerun with helper diagnostics disabled for 021-isolated (second table). No clear ten-block improvement, retain 020. All proofs verified and matched 001. Run `sh benches/phase2/fri.sh` and `python3 benches/phase2/rounds.py` for isolated per-round medians after rebuilding phase.

See [methods and units](../phase-2-reproduction.md) and [raw observations](../results/phase2/).

| log | case | pairs | median | min | max | p95 | saved | % | 95% CI (%) | × | W/L | MiB | verify |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 | ref | 10 | 208.397 | 204.134 | 238.691 | 238.691 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 142.12 | 3.041 |
| 20 | early | 10 | 215.471 | 206.806 | 281.101 | 281.101 | -2.797 | -1.37 | -7.88…1.14 | 0.967 | 2/8 | 142.08 | 3.026 |
| 20 | late | 10 | 211.840 | 205.195 | 240.869 | 240.869 | -3.809 | -1.85 | -8.58…0.99 | 0.984 | 2/8 | 141.19 | 3.073 |
| 20 | pack | 10 | 209.723 | 207.904 | 229.033 | 229.033 | -4.335 | -2.11 | -4.05…8.79 | 0.994 | 3/7 | 142.08 | 3.009 |

| log | case | pairs | median | min | max | p95 | saved | % | 95% CI (%) | × | W/L | MiB | verify |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 | ref | 10 | 210.773 | 203.484 | 230.655 | 230.655 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 141.64 | 3.044 |
| 20 | early | 10 | 209.427 | 206.584 | 249.166 | 249.166 | 0.572 | 0.27 | -1.52…2.86 | 1.006 | 5/5 | 142.07 | 3.035 |
| 20 | late | 10 | 211.609 | 205.626 | 231.776 | 231.776 | 0.252 | 0.12 | -3.37…2.01 | 0.996 | 7/3 | 141.59 | 3.043 |
| 20 | pack | 10 | 210.176 | 209.027 | 216.178 | 216.178 | 0.501 | 0.24 | -2.28…2.96 | 1.003 | 6/4 | 142.38 | 3.024 |
