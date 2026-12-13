# 016 · Can a long-lived Metal worker remove startup and copy costs?

The existing Rust mutex already holds a process-local worker. Extend its lifetime by repeating independent prove/verify calls, reinitializing the transcript and trace on each call. A single Swift device, queue, library and pipeline set serve all requests. The helper waits for completion, writes the logical suffix and only then accepts another header. High-water source and destination buffers may exceed logical lengths. Exact reads handle short transfers and interruptions. Only the current request's prefix is consumed. The retained oracle varies dimensions on the same worker. All v1 digests matched.

A K-proof session amortizes setup S to S/K. In ten alternating ten-proof blocks (proofs 3–10 pooled for latency), medians in ms were

| configuration | first | second | steady | steady P95 | proofs/s over ten |
|---|---:|---:|---:|---:|---:|
| fresh each |291.353| — | — | — |3.432|
| persistent |291.894|232.043|229.800|251.087|4.188|
| pooled |281.680|210.431|211.590|227.415|4.567|

Rates use summed proving intervals. Per-block steady medians saved 21.19% [19.92,24.23] then 7.82% [7.14,9.05], each 10/10. Sustained 30-proof rates were 4.080 and 4.655/s. But helper high-water RSS by proof ten reached 1020 and 1067 MB decimal respectively. Reject either alone for long sessions. Reading directly into the shared buffer reached 117 MB by proof thirty, 212.996 ms steady median, 4.53/s over that pilot. This isolates a path associated with growth without establishing a Foundation leak.

The fresh helper spent 34.556 ms in combined device/queue/library/pipeline initialization, 10.496 ms allocating/copying, 0.470 ms encoding, 70.364 ms waiting (53.385 device) and 27.814/26.385 ms reading/writing. Pooled proof ten spent 3.349 ms allocating/copying and 59.044 waiting. Direct timing charges source acquisition to read. Persistent pool capacity reached 100,663,264 bytes. Timers overlap pipe peers. Pipeline setup includes compilation or driver cache hits. No independent cold shader cache flush. Each tree already batches all levels in one command buffer. Cross-tree batching is blocked by transcript dependencies. Independent sessions are serial by design. Native FFI would require a separately audited safe interface.

Run `sh benches/phase2/session.sh` at 5a70a55. The extra 016-pre smoke rows ran the same Swift code before that commit, with parent HEAD. At 11b8a59 run `python3 benches/phase2/run.py 016-direct 0 20 direct:gpu:phase:8:30:FUSE=4:REUSE=1:DIRECT=1`, then `sh benches/phase2/confirm.sh`, `python3 benches/phase2/series.py` and `python3 benches/phase2/components.py 016-series`. The table below uses first proofs only.

Third proofs in 30 confirmation blocks (each vs preceding strategy, warm vs fresh)

|case|median|min|max|P95|saved ms|% [CI]|×|W/L|
|---|---:|---:|---:|---:|---:|---|---:|---:|
|warm|239.269|228.925|327.891|297.234|65.747|21.92 [19.06,23.25]|1.266|29/1|
|pool|220.940|208.124|371.382|257.596|17.562|7.54 [4.66,10.21]|1.083|27/3|
|direct|207.883|199.748|321.161|247.925|13.130|6.00 [4.22,7.24]|1.063|26/4|

Carry direct plus reuse forward. One observation below 200 ms does not establish that median target.

See [methods and units](../phase-2-reproduction.md) and [raw observations](../results/phase2/).

| log | case | pairs | median | min | max | p95 | saved | % | 95% CI (%) | × | W/L | MiB | verify |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 | single | 30 | 302.891 | 287.760 | 321.854 | 316.782 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 265.10 | 3.023 |
| 20 | warm | 30 | 304.556 | 293.878 | 371.095 | 346.678 | -1.711 | -0.57 | -2.50…0.26 | 0.995 | 13/17 | 266.50 | 3.038 |
| 20 | pool | 30 | 295.208 | 285.046 | 421.198 | 312.227 | 5.575 | 1.84 | 0.08…3.77 | 1.026 | 21/9 | 266.49 | 3.042 |
| 20 | direct | 30 | 279.876 | 270.810 | 387.217 | 313.456 | 19.738 | 6.65 | 5.71…8.89 | 1.082 | 28/2 | 266.52 | 3.035 |
