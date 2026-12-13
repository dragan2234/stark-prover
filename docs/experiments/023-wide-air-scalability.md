# 023 · How far do pair commitments scale?

Hypothesis: Metal setup amortizes over many independent pair trees. With W columns, n rows, each trace pair has its own 4n-leaf commitment and each opening adds two paths per query per pair. Arithmetic grows as Wn log n for transforms, Wn for quotient evaluation, plus width-independent projected FRI. This tests segmented commitments, not a single W-field GPU leaf. Both rules follow identical shapes.

Pilot logs 12,14,16,18,20, widths 2…128, nW ≤ 2²³. One observation per pilot cell. At 65536×128, Fibonacci CPU b8 took 1481.239 ms and GPU b64 884.278 ms, quadratic 1427.100 and 863.849 ms. Each proof was 2,772,016 bytes. The two policies differ in retention. No extrapolation. Fresh worker pools and helpers. All corresponding encodings matched after typed verification.

Ten-block 4096-row layout screen: cpu materializes a full contiguous row copy, cpucol traverses pair columns, old disables 018 and 64 increases retention stride. At width 128 Fibonacci full rows saved 0.11% [−3.80,7.01], old FFT lost 10.84% and stride 64 lost 36.48%. Neither rule established a consistent full-row advantage. Keep pair columns. At 65536 rows b8 GPU lost every width-two pair. Width eight intervals include zero. Width 32 Fibonacci b64 GPU reduced median Rust peak from b8 GPU 89.13 to 57.11 MiB while time rose from 237.641 to 252.330 ms.

Run `sh benches/phase2/wide.sh && sh benches/phase2/study23.sh`. See the 023-*-summary CSVs including per-stage medians, nearest-rank P95, paired sign intervals and throughput in millions of input cells/s for combined LDE. Per-constraint normalization divides total by 3Wn (six quotient terms per pair per trace row), not the time of one field operation. Helper GPU allocation is peak requested capacity. The comparison uses fresh processes with no cross-proof reuse.

Independent 30-block b8 confirmation at 65,536 rows

| width | rule | CPU ms | hybrid ms | paired reduction [95% CI] | wins |
|---|---|---:|---:|---|---:|
|16|Fibonacci|183.380|157.041|14.20% [9.34,15.95]|29|
|16|quadratic|182.688|156.486|14.61% [12.80,15.89]|30|
|32|Fibonacci|334.619|236.057|28.18% [26.72,30.44]|29|
|32|quadratic|381.138|251.476|33.57% [32.58,36.99]|30|

Accept hybrid at these measured shapes. Scheduling variability between runs limits interpolation.

See [methods and units](../phase-2-reproduction.md) and [raw observations](../results/phase2/).
