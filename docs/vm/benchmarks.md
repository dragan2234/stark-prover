# 038 · Cost of proving the Fibonacci loop

Apple M1 Pro, 16 GiB unified memory, macOS, rustc 1.98.1, single-threaded
release defaults, blowup 4, 32 queries and final size 16.
[Raw data](038.csv) includes one warmup pair (pair 0, excluded) and five
alternating measured pairs per size. Each observation starts a fresh process.
Warmup primes the system, with no shared in-process caches. RSS is macOS
wait4 peak bytes for the full child including verification and serialization.
System swapouts stayed unchanged through the runs. With existing swap use
and roughly 4× RSS growth per two additional bits, we stopped at 2^18.

```sh
cargo build --release --example vm_bench
python3 scripts/vm_bench.py 8 10 12 14 16 18 > target/vm-results.csv
```

The size axis is **padded VM rows** N. Start both computations at (1,1).
The VM starts with the loop counter in R2. Each iteration executes ADD,
two MOVs, SUB and JNZ. HALT adds one tick. For k=N/8−1 iterations the
specialized trace has k+1 rows and the VM has 5k+1 instructions before
padding. Each specialized run checks both final values against the interpreter.
The VM proves more state, including scratch registers, PC and clock.
The specialized AIR uses two columns and six constraints. The six-instruction
VM program uses 43 columns and 81 constraints including the final clock.

## Medians of five runs

Times in milliseconds. Overhead is the median of paired prove-time ratios,
calculated before rounding. Both prove times include trace generation and
validation. Verification and encoding are separate.

| VM rows | k | Instructions | VM prove | Specialized prove | Ratio | VM verify | VM bytes | VM peak MiB | Instructions/s |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|256|31|156|2.880|0.137|20.96×|1.030|175388|2.66|54160|
|1024|127|636|10.869|0.436|24.97×|1.334|236380|4.66|58515|
|4096|511|2556|44.206|1.679|26.30×|1.645|305564|12.27|57821|
|16384|2047|10236|178.704|6.235|28.80×|2.038|382940|43.83|57279|
|65536|8191|40956|786.214|24.846|31.33×|2.497|468508|160.09|52093|
|262144|32767|163836|3256.020|99.478|32.73×|2.958|562268|636.62|50318|

| VM rows | Interpreter | Trace + checks | LDE | Commitments | Composition | FRI + openings |
|---:|---:|---:|---:|---:|---:|---:|
|256|0.002|0.064|0.475|1.268|0.733|0.312|
|1024|0.005|0.207|1.828|5.051|2.627|1.119|
|4096|0.021|0.793|7.834|20.179|10.472|4.174|
|16384|0.075|3.181|40.398|77.102|41.462|15.989|
|65536|0.300|12.473|217.221|311.343|168.235|63.587|
|262144|1.197|49.777|980.682|1243.984|684.545|252.360|

Both processes time a separate interpreter run for the public claim outside
proving. VM trace time includes re-execution. Composition includes projections.
Commitments include the wide and both derived trees. Specialized CSV trace
time excludes its validation and FRI excludes next openings, both included
in total. Specialized instruction fields are zero because it has no VM.
Stage medians need not sum to the total.

At the largest size the VM took 99.37 µs per iteration, 19.87 µs per
instruction and 12.42 µs per padded row. Specialized proving took 3.04 µs
per iteration and 3.04 µs per row, verified in 1.857 ms, used 29.53 MiB
median peak RSS and produced 355848 bytes. The 8× row count and roughly
4.1× cost per row account for the workload ratio. Commitments were the
largest VM stage (38% of total). Measure wide hashing separately from
tree construction before selecting an optimization.
