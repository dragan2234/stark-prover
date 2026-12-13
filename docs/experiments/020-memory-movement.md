# 020 · Does bounded serialization help?

The trace starts as two n-element columns. 018 holds two transformed N=4n vectors concurrently, then interleaves N pairs for commitment and AIR. The N scalar quotients and fewer than N triples across folded layers remain live for openings. Ignoring plans and spare capacity, retained row payload approaches 8n+24N bytes. Each commitment formerly materialized a full 4WN-byte canonical vector and copied its reply into owned hashes. Keep the structure of arrays for FFTs and array of structures for indexed openings. Encode little-endian chunks in a reusable per-request packet and read straight into the flattened final digest vector. Rust stays safe and Swift reuses shared buffers. Separate processes still cross pipes.

Across ten GPU requests at the primary size, logged payload sizes sum to 100,466,688 bytes out and 12,189,376 back per proof. These imply that much input encoding and a removed 12,189,376-byte reply copy. No physical bus, cache or allocator counters. Additional source scratch falls from up to 32 MiB to 1 MiB. No new SoA tree representation was needed. Tiny 4 KiB packets showed no clear latency gain. Select 1 MiB over 128 KiB by screening median. Confirmation saved 5.571 ms paired and about 41 MiB median peak Rust RSS, with similar P95. Every proof matched the reference digest. Rebuild phase and run

```sh
sh benches/phase2/copy.sh
python3 benches/phase2/run.py 020-final 30 20 ref:gpu:phase:8:1:FUSE=4:REUSE=1:DIRECT=1:LOG=20:PLAN=64,128,64,64,32,32,16,16,8,8,1,1,1,1,1,1,1,1,1:SMALL=1 large:gpu:phase:8:1:FUSE=4:REUSE=1:DIRECT=1:LOG=20:PLAN=64,128,64,64,32,32,16,16,8,8,1,1,1,1,1,1,1,1,1:SMALL=1:CHUNK=262144
```

See [methods and units](../phase-2-reproduction.md) and [raw observations](../results/phase2/).

| log | case | pairs | median | min | max | p95 | saved | % | 95% CI (%) | × | W/L | MiB | verify |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 | ref | 10 | 214.763 | 211.106 | 227.317 | 227.317 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 183.41 | 3.009 |
| 20 | tiny | 10 | 214.516 | 210.453 | 224.175 | 224.175 | -0.836 | -0.40 | -2.78…3.05 | 1.001 | 5/5 | 141.09 | 3.002 |
| 20 | mid | 10 | 209.511 | 204.629 | 240.094 | 240.094 | 6.914 | 3.27 | -9.88…4.31 | 1.025 | 8/2 | 141.26 | 3.007 |
| 20 | large | 10 | 208.124 | 204.873 | 257.055 | 257.055 | 6.303 | 2.97 | 1.46…6.22 | 1.032 | 9/1 | 142.16 | 3.011 |

| log | case | pairs | median | min | max | p95 | saved | % | 95% CI (%) | × | W/L | MiB | verify |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 | ref | 30 | 216.198 | 209.634 | 240.150 | 239.513 | 0.000 | 0.00 | 0.00…0.00 | 1.000 | 0/0 | 183.38 | 3.001 |
| 20 | large | 30 | 209.276 | 203.732 | 250.215 | 239.992 | 5.571 | 2.63 | 0.78…3.93 | 1.033 | 21/9 | 142.49 | 3.015 |
