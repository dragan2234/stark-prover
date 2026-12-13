# 037 · Independent CLI processes

From the repository root with stable Rust, run this shell block.

```sh
cargo build --release --bin vm
vm=target/release/vm
f=examples/programs/fibonacci.asm
"$vm" run "$f"
"$vm" trace "$f"
"$vm" prove "$f" --output target/fib.bin
"$vm" verify "$f" target/fib.bin --expected-r0 89
"$vm" verify "$f" target/fib.bin --steps 54 --expected 89,144,0,144,0,0,0,0
for case in addition:42 exponentiation:243 polynomial:310 conditional:7; do
  f=examples/programs/${case%:*}.asm
  "$vm" prove "$f" --output target/example.bin
  "$vm" verify "$f" target/example.bin --expected-r0 "${case#*:}"
done
f=examples/programs/conditional.asm
"$vm" prove "$f" --initial 1,0,0,0,0,0,0,0 --output target/branch.bin
"$vm" verify "$f" target/branch.bin --initial 1,0,0,0,0,0,0,0 --expected-r0 11
```

Registers default to zero. Supply eight canonical decimal values with
`--initial`. Verification requires an expected value. With only R0 pinned,
the remaining outputs and length are claims from the proof. Pin all outputs
and the exact count with `--expected` and `--steps`. Prove discovers the
claim by running once before calling the prover. Verify never executes.

The binary prefix is ASCII STARKVM and byte 1, followed by the step count,
16 registers, wide root, width and inner byte length. Integers and fields
are little-endian u32. The inner v1 codec carries projections, composition,
FRI and next projections. Three wide openings per query follow in positive,
negative and shifted order, each with width residues and depth sibling hashes.
The decoder caps input at 12 MiB and rejects trailing bytes. Always call
[verification](verification.md) after decoding.
