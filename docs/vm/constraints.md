# CPU AIR

`CpuAir::evaluate` emits field residuals on the supplied trace. `check` requires every residual to vanish. The public program, limit L and register endpoints are independent of the witness. Shape checks require a power-of-two height n ≥ 2 and P fetch columns in every row. The generator uses minimum padding. Additional complete powers of two of terminal padding are harmless.

## CPU equations

Write h for halted, H for the HALT selector and a prime for the next row. Opcode names denote selector columns. Booleanity means x(x−1)=0.

- On every row the ten opcodes are boolean and sum to 1. Require h boolean and h(1−H)=0.
- Require product = ab and result = (SET+MOV)a + ADD(a+b) + SUB(a−b) + MUL·product. The extra product column avoids a cubic term. NOP, jumps and HALT have zero result.
- On each nonfinal edge require clock′ = clock+1−h, h′ = H and pc′ = pc+1−H+taken·(target−pc−1).
- For each register j require R′ⱼ = Rⱼ + dstⱼ(result−Rⱼ). Only a selected destination changes.
- At row 0 require clock = pc = h = 0 and the public initial registers. At row n−1 require the public final registers. At row min(L,n−1) require h = 1. Once halted the machine fetches HALT forever, so this enforces both termination and the public deadline without comparing field elements. L < p prevents clock wrap before that deadline.
