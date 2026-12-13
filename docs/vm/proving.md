# VM v1 · Proving

The public statement is a validated program, eight initial and eight final
BabyBear values and the exact instruction count T. Use n = next_power_of_two(T+1)
and the existing StarkConfig. The VM transcript starts with
`stark-prover/vm/v1`. Absorb version, blowup, queries, final size, domain cap,
T, n and width as little-endian u32. Absorb public instructions in order
(opcode byte, destination or 255, target byte, two operands each with a
register/immediate tag 0/1 and little-endian u32), then both register arrays
and the full trace commitment. Labels and comments have no semantic effect.

Draw two independent base-field scalars per [quotient](polynomial-air.md).
Multiply transition quotients by a and all others by a+bX before summing.
This gives degree below n in every case. Draw another pair per column to form
two random projections of the entire trace. These probabilistic checks reuse
coordinate-wise FRI with the composition as its third coordinate. The original
wide commitment precedes every weight, and both derived roots precede folding.

The CPU prover executes and checks the trace, then applies Domain::lde to
each column on the generator-31 coset of size m = n × blowup. Hash each
packed row of canonical little-endian residues with BLAKE3 and split all
256 bits into 16 little-endian u16 field values for the indexed Merkle tree.
Commit projections and composition in separate trees (transcript tags 9
and 10). Run the existing FRI prover. For each sample i open both wide rows
at ±X and the successor at i+blowup modulo m, including its projection
(already present for n=2). The Fibonacci transcript and format are unchanged.
The existing parallel pool and optional Metal dispatch apply to compatible
tree/FRI operations. Wide hashes and CPU identities remain on CPU.
