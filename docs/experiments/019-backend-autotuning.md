# 019 · Can calibration predict the CPU/Metal crossover?

Metal latency includes fixed setup and transfer costs. Test affine interpolation in rows between measured medians at 2¹², 2¹⁶ and 2²⁰. Reject options above predicted Rust RSS or requiring unavailable workers. The warm hint deducts an estimated 35 ms startup, unvalidated here. Each curve includes its own checkpoint and transfer policy. Scalar and eight-worker CPU use compact 8. Metal alone means offloaded trees with serial host arithmetic. Hybrid also parallelizes the host. Both use 017 scheduling. The fixed policy uses 018 hybrid with its 16384-leaf Metal threshold, static switches at the first winning training size. Cache model choices by input tuple.

Training including warmups took 14.32 process seconds. Only one post-warmup block at the expensive largest anchor, ten at smaller anchors. Held-out measured replay at 2¹⁴, 2¹⁷ and 2¹⁸ chose CPU, hybrid, hybrid (13.915, 75.081, 98.016 ms). Predicted 13.311, 74.976, 96.761 ms. Worst absolute relative error 4.35%. Model and cached model matched all three sample median oracles. Worst observed median regret for fixed and static was 273.61% and 45.30%. Python dispatch took 5193–5289 ns per call, cached 67–68 ns, over 10,000 calls excluding calibration and process launch.

Accept as an experimental external selector. The narrow 2¹⁷ gap needs replication. No runtime learning or guarantees for other widths, budgets, operations or hosts. Use explicit case strings for deterministic manual operation. Every case verified the same proof digest per size, with first local digest as reference at additional sizes. Run `python3 benches/phase2/auto.py measure` with both 018 binaries. Decisions are replayed on observed timings, not independent additional proof samples.

See [methods and units](../phase-2-reproduction.md) and [raw observations](../results/phase2/).

| log | case | pairs | median | min | max | p95 | saved | % | 95% CI (%) | × | W/L | MiB | verify |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 14 | scalar | 10 | 51.006 | 50.107 | 52.064 | 52.064 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 5.37 | 1.712 |
| 14 | cpu | 10 | 13.915 | 13.445 | 14.885 | 14.885 | 36.975 | 72.47 | 71.69…73.52 | 3.666 | 10/0 | 6.06 | 1.702 |
| 14 | hybrid | 10 | 51.988 | 47.041 | 61.700 | 61.700 | -0.977 | -1.92 | -7.62…4.91 | 0.981 | 4/6 | 7.12 | 1.702 |
| 14 | metal | 10 | 55.086 | 50.861 | 58.998 | 58.998 | -4.075 | -7.98 | -15.46…-1.70 | 0.926 | 0/10 | 6.70 | 1.700 |
| 17 | scalar | 10 | 401.261 | 397.567 | 405.702 | 405.702 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 27.64 | 2.373 |
| 17 | cpu | 10 | 76.286 | 75.383 | 91.184 | 91.184 | 323.690 | 80.99 | 78.15…81.19 | 5.260 | 10/0 | 30.46 | 2.298 |
| 17 | hybrid | 10 | 75.081 | 73.199 | 86.542 | 86.542 | 324.672 | 81.24 | 80.49…81.69 | 5.344 | 10/0 | 26.39 | 2.293 |
| 17 | metal | 10 | 99.185 | 96.237 | 113.823 | 113.823 | 301.633 | 75.25 | 73.23…75.54 | 4.046 | 10/0 | 24.46 | 2.291 |
| 18 | scalar | 10 | 801.329 | 792.743 | 816.162 | 816.162 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 52.55 | 2.583 |
| 18 | cpu | 10 | 142.414 | 141.401 | 166.288 | 166.288 | 655.563 | 82.10 | 81.52…82.55 | 5.627 | 10/0 | 54.29 | 2.533 |
| 18 | hybrid | 10 | 98.016 | 96.138 | 103.417 | 103.417 | 701.898 | 87.79 | 87.39…87.89 | 8.175 | 10/0 | 50.52 | 2.524 |
| 18 | metal | 10 | 148.270 | 145.413 | 167.378 | 167.378 | 648.108 | 81.42 | 79.45…81.78 | 5.405 | 10/0 | 48.02 | 2.510 |
