# 005 — Indexed BLAKE3 commitments

## Hypothesis and implementation

Reducing incremental hasher calls should help more than eliminating level allocations. For row width w, preserve exactly a zero byte, little-endian u32 index and w canonical little-endian residues. Internal messages remain 1 followed by left and right 32-byte digests. Hashing the initialized prefix of a 17-byte stack array works for widths one through three. Other widths fall back to the original update loop.

A (base) streams index and fields separately. B (fixed) makes a single update. C (flat) stores 2N−1 digests consecutively, computing a sibling at level offset plus (i XOR 1) and adding the current width to advance. D (reuse) moves the fixed encoder buffer outside the loop. E (hash) uses blake3::hash on the prefix. F (combined) combines E and C. All use the same parent code. Tree digest payload is unchanged. Derived digest allocations fall from log₂ N + 1 to one with flat storage, excluding vector headers. Results include allocations and all query paths. The verifier checks the same input with the one-shot function. A differential test includes a wider fallback, and the driver independently checks all proof bytes via the original digest.

## Profile and replication

[Driver methodology](../reproduction.md) · [pilot](../results/005-pilot.csv) · [profile process](../results/005-scan.csv) · [profile detail](../results/005-scan-profile.csv) · [paired](../results/005-paired.csv)

Profile fields in order are marker, width, leaves, leaf build ns including allocation, internal build ns, isolated fixed serialization ns, row clone and drop ns, reserve and release ns without touching pages, then ns for 1024 openings. Width three identifies FRI. These extra diagnostics overlap conceptually and must not be added to end-to-end stage totals. The copy probe is a proxy. Ownership of the actual row vector moves without cloning.

```sh
sh benches/build-study.sh research research
export BUILD=research
python3 benches/study.py 005-pilot 0 12,16,18 base fixed flat reuse hash combined
python3 benches/study.py 005-scan 0 20 profile
python3 benches/study.py 005-paired 10 12,16,18,20 base hash combined
python3 benches/analyze.py 005-pilot 005-paired
```

| tree | ns/leaf | M leaves/s | ns/parent | M parents/s | encode ms | clone ms | reserve µs | ns/path |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| width 2 | 104.27 | 9.59 | 155.74 | 6.42 | 3.842 | 4.622 | 3.46 | 77.43 |
| width 1 | 94.65 | 10.57 | 156.03 | 6.41 | 2.115 | 1.689 | 2.83 | 74.95 |
| width 3 | 119.86 | 8.34 | 153.95 | 6.50 | 2.941 | 5.164 | 34.54 | 50.97 |

### [005-paired](../results/005-paired.csv)

| n | case / build / threads | k | prove ms median [min,max] | verify ms | MiB | rows/s | proof B | paired ms saved | ratio | reduction % [interval] | sign p |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 4096 | combined/research/1 | 1 | 12.704 [12.704,12.704] | 1.344 | 5.61 | 322414 | 245928 | 1.582 | 1.125 | 11.07 | 1.0000 |
| 4096 | hash/research/1 | 1 | 12.804 [12.804,12.804] | 1.324 | 5.73 | 319890 | 245928 | 1.482 | 1.116 | 10.37 | 1.0000 |
| 4096 | base/research/1 | 1 | 14.286 [14.286,14.286] | 1.297 | 5.67 | 286713 | 245928 | 0.000 | 1.000 | 0.00 | 1.0000 |
| 65536 | combined/research/1 | 1 | 206.920 [206.920,206.920] | 2.058 | 57.64 | 316722 | 396584 | 16.434 | 1.079 | 7.36 | 1.0000 |
| 65536 | hash/research/1 | 1 | 205.931 [205.931,205.931] | 2.055 | 57.08 | 318242 | 396584 | 17.422 | 1.085 | 7.80 | 1.0000 |
| 65536 | base/research/1 | 1 | 223.353 [223.353,223.353] | 2.069 | 57.16 | 293418 | 396584 | 0.000 | 1.000 | 0.00 | 1.0000 |
| 262144 | combined/research/1 | 1 | 837.870 [837.870,837.870] | 2.537 | 222.25 | 312870 | 484200 | 67.423 | 1.080 | 7.45 | 1.0000 |
| 262144 | hash/research/1 | 1 | 825.421 [825.421,825.421] | 2.496 | 220.89 | 317588 | 484200 | 79.872 | 1.097 | 8.82 | 1.0000 |
| 262144 | base/research/1 | 1 | 905.293 [905.293,905.293] | 2.494 | 220.98 | 289568 | 484200 | 0.000 | 1.000 | 0.00 | 1.0000 |
| 1048576 | combined/research/1 | 10 | 3366.069 [3311.402,3846.742] | 3.060 | 880.04 | 311513 | 580008 | 305.218 | 1.095 | 8.32 [7.46,9.72] | 0.0215 |
| 1048576 | hash/research/1 | 10 | 3373.943 [3291.047,3828.379] | 3.004 | 875.38 | 310787 | 580008 | 284.403 | 1.092 | 7.76 [-0.80,10.09] | 0.1094 |
| 1048576 | base/research/1 | 10 | 3684.289 [3599.301,3758.423] | 2.999 | 875.41 | 284607 | 580008 | 0.000 | 1.000 | 0.00 [0.00,0.00] | 1.0000 |

Primary stage medians, ms. Transform columns are included in LDE. CPU is process core equivalents.

| variant | threads | trace | LDE | FFT | IFFT | trace tree | AIR | AIR tree | FRI | CPU |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| combined | 1 | 2.710 | 227.335 | 165.901 | 38.487 | 990.523 | 139.082 | 986.245 | 1018.180 | 0.99 |
| hash | 1 | 2.829 | 233.262 | 172.779 | 40.274 | 982.774 | 139.641 | 986.127 | 1020.316 | 0.99 |
| base | 1 | 2.733 | 230.397 | 170.021 | 39.523 | 1084.074 | 139.461 | 1049.976 | 1168.565 | 0.99 |

## Decision

Accept F. Its median paired reduction was 8.32% and the sign test gives 0.0215 before multiple-comparison adjustments. E was close, with an interval crossing zero. This does not isolate a benefit from contiguity alone. The stronger case for contiguous storage is one predictable allocation. The median RSS increase was 4.63 MiB. B and D trailed E at 2¹⁸, C alone showed little change. The final implementation removes selector dispatch and the redundant level header. Reproduce the full screen at 3f632e1. The next experiment remeasures the simplified default. The pre-change tree remains on main.
