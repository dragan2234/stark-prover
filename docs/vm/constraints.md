# CPU AIR

`CpuAir::evaluate` emits field residuals on the supplied trace. `check` requires every residual to vanish. The public program, limit L and register endpoints are independent of the witness. Shape checks require a power-of-two height n ≥ 2 and P fetch columns in every row. The generator uses minimum padding. Additional complete powers of two of terminal padding are harmless.

## CPU equations

Write h for halted, H for the HALT selector and a prime for the next row. Opcode names denote selector columns. Booleanity means x(x−1)=0.

- On every row the ten opcodes are boolean and sum to 1. Require h boolean and h(1−H)=0.
- Require product = ab and result = (SET+MOV)a + ADD(a+b) + SUB(a−b) + MUL·product. The extra product column avoids a cubic term. NOP, jumps and HALT have zero result.
- On each nonfinal edge require clock′ = clock+1−h, h′ = H and pc′ = pc+1−H+taken·(target−pc−1).
- For each register j require R′ⱼ = Rⱼ + dstⱼ(result−Rⱼ). Only a selected destination changes.
- At row 0 require clock = pc = h = 0 and the public initial registers. At row n−1 require the public final registers. At row min(L,n−1) require h = 1. Once halted the machine fetches HALT forever, so this enforces both termination and the public deadline without comparing field elements. L < p prevents clock wrap before that deadline.

## Public program binding

For every address i require a boolean fetch weight fᵢ. Require Σfᵢ = 1 and pc = Σi·fᵢ. Since P ≤ 256 < p this selects exactly one legal instruction. For every opcode, destination register and target, equate the witness to the corresponding public table column dotted with f. The destination vector is consequently one-hot for writes and zero otherwise.

For each source, expand the public operand of entry i into a constant, zero for an unused input, or the corresponding current register. Require the operand column to equal the sum of those expressions weighted by fᵢ. The register case has degree two. The evaluator never indexes the instruction table with a witness value.

This binds the executed path to a supplied program. Changing only unreachable code can leave a valid execution unchanged. A future proof must bind the canonical program and public inputs into its transcript. Address selectors cost O(P) columns and O(nP) work. A future lookup could replace them with a fixed instruction table.
