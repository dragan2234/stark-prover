# Phase 2 performance ledger

[Technical report](phase-2-research-findings.md) · [Methods and reruns](phase-2-reproduction.md) · [Full statistical tables](experiments/024-competitive-benchmarking.md) · [Raw files](results/phase2/)

Apple M1 Pro, 16 GB, 1,048,576 Fibonacci rows, native release. Medians in ms. Separate samples answer different questions. The 30-block controls compare generations. The two-session sample compares the current hybrid and CPU to pinned Plonky3. Do not combine their denominators.

## Archived controls and cumulative speedup

| Case | Median | Min | Max | P95 | Rust RSS MiB | Original / case |
|---|---:|---:|---:|---:|---:|---:|
| Original |6520.975|6338.675|7438.673|6808.570|876.23|1.000×|
| 003 |3755.966|3662.278|4954.837|4333.302|875.42|1.736×|
| Phase 2 serial |3310.155|3233.117|5565.009|5141.365|879.86|1.970×|
| Low-memory serial |3374.388|3311.576|5389.075|5362.423|118.78|1.932×|
| 013 hybrid |334.999|303.850|809.452|779.356|265.14|19.466×|
| Phase 2 hybrid |222.696|202.300|1036.410|862.576|142.17|29.282×|
| Winterfell, different field |3422.155|3285.145|6645.703|5284.981|1394.04|1.906×|

![Cumulative times](results/phase2/charts/time.svg)

![Relative speed](results/phase2/charts/speedup.svg)

![Process peaks](results/phase2/charts/memory.svg)

## Competitive confirmation

| Case | First | Third | P95 first / third | First rows/s | Verification first | Session RSS MiB |
|---|---:|---:|---|---:|---:|---:|
| P3 standard |487.609|451.516|563.588 / 517.383|2,150,445|7.784|536.12|
| P3 small |472.368|435.315|578.745 / 528.316|2,219,829|7.770|533.90|
| Local CPU |560.851|550.299|668.913 / 633.304|1,869,616|3.083|213.73|
| Local hybrid |216.061|153.830|249.864 / 172.248|4,853,152|3.102|144.05|

![Competitive runtime](results/phase2/charts/competitive.svg)

![First-proof distributions](results/phase2/charts/latency.svg)

![Stage attribution](results/phase2/charts/stages.svg)

## Decision record

| Experiment | Evidence | Disposition |
|---|---|---|
| [015](experiments/015-metal-merkle-fusion.md) | 312.481 → 292.534 ms | Fuse four leaves |
| [016](experiments/016-persistent-metal.md) | 279.876 first, 207.883 third | Direct reads and reusable buffers |
| [017](experiments/017-adaptive-checkpointing.md) | 7.36% paired saving in a variable session | Per-tree cut without cache |
| [018](experiments/018-small-batch-fft.md) | 60.966 → 31.234 ms LDE | Inverse DIF to forward DIT |
| [019](experiments/019-backend-autotuning.md) | Three held-out median matches | Keep external selector experimental |
| [020](experiments/020-memory-movement.md) | 183.38 → 142.49 MiB | Bounded encoding and direct replies |
| [021](experiments/021-fri-commitments.md) | All screen intervals crossed zero | Keep original threshold |
| [022](experiments/022-generic-air.md) | Linear and quadratic differential checks | Separate typed AIR2 |
| [023](experiments/023-wide-air-scalability.md) | Width 16 and 32 gains for both AIRs | Shape-dependent hybrid use |
| [024](experiments/024-competitive-benchmarking.md) | 50 fresh wins hybrid, zero CPU vs per-block oracle | Narrow hardware-specific claim |
| [025](experiments/025-research-transfer.md) | Prior implementations already cut or fuse trees | Test joint cost policy |

The helper peak is recorded independently. Each row uses the cited experiment's own baseline. Percentages across rows are not additive.
