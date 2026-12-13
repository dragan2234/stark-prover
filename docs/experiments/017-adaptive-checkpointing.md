# 017 · Which levels should survive until opening?

Hypothesis: reducing pipe output on large trees pays for reconstruction while small FRI trees should stay dense. For N leaves and aligned b=2ᵏ the retained levels have N/b + … + 1 = 2N/b−1 digests of 32 bytes. This is initialized payload in Tree, excluding rows, spare capacity, scratch and helper memory. A path rebuilds sibling sizes 1…b/2, costing Σ(2·2ʲ−1)=2b−2−k hashes. The cache keys absolute sibling start and width within one immutable tree. It preserves opening order. For q independent draws in M=N/2ʲ bins expected distinct siblings are M(1−(1−1/M)^q). The 96 trace and 64 other openings are correlated pairs and offsets, so this is approximate.

The Python solver prunes dominated (bytes,time) states after each tree. Costs in ns use rounded priors of 110 per rebuilt hash, 30 per path step, 180 per CPU leaf including parents, 5.5 per GPU leaf plus 0.32/input and 0.55/returned byte motivated by 015–016. Constants are hypotheses. Reserve 34N + 12 MiB for non-digest Rust allocations at initial N and 64 bytes per estimated cache slot. This models Rust RSS, never simultaneous unified memory. At 2²⁰ the reserve excludes 128 MiB. Fixed 256 also exceeded that budget. All five higher budgets selected the same plan. A single full pilot used 917.125 MiB. The measured screen frontier trades fixed 256 for c0 and c1 at primary size. The held-out 2¹⁸ screen has uncertain latency effects. Cache benefit over c0 was insufficient to justify locks and extra storage. Retain c0 for confirmation. All proofs matched 001 and CPU path tests passed. Power telemetry reported 2% battery on AC during this noisy session. Avoid comparisons across sessions.

```sh
python3 benches/phase2/schedule.py pilot
python3 benches/phase2/schedule.py screen
python3 benches/phase2/run.py 017-final 30 20 ref:gpu:phase:8:1:FUSE=4:REUSE=1:DIRECT=1 adaptive:gpu:phase:8:1:FUSE=4:REUSE=1:DIRECT=1:LOG=20:PLAN=64,128,64,64,32,32,16,16,8,8,1,1,1,1,1,1,1,1,1
```

Accept the uncached schedule for primary hybrid experiments with a 7.36% paired median reduction, 27/30 wins. RSS feasibility here is empirical. A hard allocator bound requires a different model.

See [methods and units](../phase-2-reproduction.md) and [raw observations](../results/phase2/).

| log | case | pairs | median | min | max | p95 | saved | % | 95% CI (%) | × | W/L | MiB | verify |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 | ref | 10 | 410.440 | 367.160 | 520.441 | 520.441 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 265.80 | 4.991 |
| 20 | low | 10 | 458.280 | 420.940 | 662.280 | 662.280 | -71.013 | -17.27 | -27.25…-5.63 | 0.896 | 0/10 | 174.30 | 4.933 |
| 20 | c0 | 10 | 360.441 | 327.195 | 651.932 | 651.932 | 40.764 | 10.40 | -0.22…17.89 | 1.139 | 8/2 | 183.66 | 4.921 |
| 20 | c1 | 10 | 351.289 | 322.694 | 633.880 | 633.880 | 45.845 | 12.25 | -12.64…18.36 | 1.168 | 8/2 | 184.12 | 5.213 |
| 18 | ref | 10 | 128.319 | 116.377 | 263.541 | 263.541 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 67.48 | 3.214 |
| 18 | low | 10 | 194.310 | 174.592 | 260.725 | 260.725 | -59.026 | -48.09 | -54.25…-24.53 | 0.660 | 1/9 | 44.88 | 3.180 |
| 18 | c0 | 10 | 123.176 | 117.488 | 141.805 | 141.805 | 7.372 | 5.73 | -1.61…33.70 | 1.042 | 7/3 | 50.34 | 3.106 |
| 18 | c1 | 10 | 121.887 | 115.189 | 136.159 | 136.159 | 8.599 | 6.66 | -2.08…37.87 | 1.053 | 8/2 | 50.73 | 3.078 |

| log | case | pairs | median | min | max | p95 | saved | % | 95% CI (%) | × | W/L | MiB | verify |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 | ref | 30 | 459.712 | 286.256 | 682.080 | 623.591 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 265.53 | 6.330 |
| 20 | adaptive | 30 | 428.025 | 262.224 | 752.813 | 524.485 | 35.864 | 7.36 | 6.58…8.88 | 1.074 | 27/3 | 183.74 | 6.340 |
