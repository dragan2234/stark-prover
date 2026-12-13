# 015 · Can local subtree reduction reduce Metal wall time?

The old helper emits all levels even for a sparse return. A 128-lane tile hashes 0 || LE32(index) || canonical row. At each doubling stride the first lane hashes 1 || left || right after a barrier. Its children occupy distinct slots until consumed, so induction gives identical aligned subtree roots. Each tile uses 4096 bytes. For N leaves and fusion f the global output is 32(2N/f−1) bytes, returned suffix 32(2N/b−1), dispatches 1+log₂(N/f). Logical global digest reads are 64(N/f−1) bytes. These are algorithmic counts, not DRAM counters.

At 2²² trace leaves with b=8 the input and return remain 32 MiB and 32 MiB less 32 bytes. f4 cuts output from 256 to 64 MiB less 32 bytes and dispatches from 23 to 21. Median first command GPU time **increases** from 14.570 to 22.044 ms while commit-to-completion drops from 29.846 to 27.938 ms. Allocation and copy cost 3.473 ms, setup 34.393 ms, pipe read/write 9.238/8.285 ms for f4. Host wait includes scheduling and GPU time. Reduced page provisioning could explain some of the difference. Register pressure, occupancy, physical traffic and isolated barrier time were unavailable.

Pilot full retention took 818.758 ms at 2²⁰. Larger fusion factors also increase checkpoint size and opening work. Select f4 by screen median, then confirm independently against unchanged b8. Reject automatic maximum fusion. The release retained_oracle compared **every digest** at widths 1–3, sizes 128,1024,16384 and b=1…128 with P2_FUSE=128. All recorded proofs passed verification and historical digest checks.

```sh
export STARK_METAL_HELPER="$PWD/target/phase-metal"
P2_FUSE=128 cargo test -p stark-commitments --lib --release --features metal,research retained_oracle
python3 benches/phase2/run.py 015-pilot 0 12,16,18,20 full base f2 f4 f8 f16 f32 f64 f128
python3 benches/phase2/run.py 015-screen 10 20 base f2 f4 f8 f16
python3 benches/phase2/run.py 015-final 30 20 base f4
```

See [methods and units](../phase-2-reproduction.md) and [raw observations](../results/phase2/).

| log | case | pairs | median | min | max | p95 | saved | % | 95% CI (%) | × | W/L | MiB | verify |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 | base | 10 | 310.161 | 305.103 | 347.689 | 347.689 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 265.02 | 2.996 |
| 20 | f2 | 10 | 294.531 | 287.153 | 313.956 | 313.956 | 17.978 | 5.84 | 3.94…8.54 | 1.053 | 10/0 | 264.98 | 2.993 |
| 20 | f4 | 10 | 293.240 | 288.282 | 297.181 | 297.181 | 17.990 | 5.78 | 4.69…13.42 | 1.058 | 10/0 | 264.82 | 2.997 |
| 20 | f8 | 10 | 309.185 | 302.590 | 319.360 | 319.360 | 1.828 | 0.59 | -1.34…9.35 | 1.003 | 6/4 | 265.27 | 2.997 |
| 20 | f16 | 10 | 300.566 | 296.996 | 306.031 | 306.031 | 11.058 | 3.57 | 1.51…11.97 | 1.032 | 10/0 | 221.05 | 3.007 |

| log | case | pairs | median | min | max | p95 | saved | % | 95% CI (%) | × | W/L | MiB | verify |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 | base | 30 | 312.481 | 301.557 | 353.709 | 335.879 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 265.04 | 3.001 |
| 20 | f4 | 30 | 292.534 | 287.169 | 317.632 | 311.146 | 19.973 | 6.47 | 5.85…9.12 | 1.068 | 29/1 | 265.12 | 3.000 |
