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

This binds the executed path to a supplied program. Changing only unreachable code can leave a valid execution unchanged. The [VM proof](proving.md) binds the canonical program and public inputs into its transcript and adds a final clock constraint, giving P+75 relations. Address selectors cost O(P) columns and O(nP) work. A future lookup could replace them with a fixed instruction table.

## Control flow

For every row let z = zero and u = inverse. Require z(z−1) = 0, az = 0, au = 1−z and zu = 0. For a = 0 these force z = 1 and u = 0. Otherwise z = 0 and u = 1/a. The same gadget is used for all instructions to avoid an extra gating factor.

Require taken = JMP + JZ·z + JNZ·(1−z). This is a bit by one-hot selection. Substitution in the PC equation yields target when taken, the same PC on HALT and PC+1 otherwise. Program validation checks every jump address. A fall-through outside the program cannot satisfy the next row's address constraint. Loops require no special rule.

## Degree budget

Let n be the trace height. Each column interpolates to degree ≤ n−1. A shifted column has the same bound. Public instruction fields are constants. The table counts scalar relations, including deliberately redundant opcode checks.

| Scope | Relation | Count | Maximum degree in trace variables |
|---|---|---:|---:|
| Every row | Address bits | P | 2 |
| Every row | Address sum and PC, opcode binding, destination binding, target | 21 | 1 |
| Every row | Resolved inputs | 2 | 2 |
| Every row | Opcode bits | 10 | 2 |
| Every row | Opcode sum | 1 | 1 |
| Every row | Halt bit and halted fetch | 2 | 2 |
| Every row | Product and ALU result | 2 | 2 |
| Every row | Four zero-test equations and branch decision | 5 | 2 |
| Edge | Clock and halt progression | 2 | 1 |
| Edge | PC and register updates | 9 | 2 |
| Boundary | Initial state, final registers, deadline | 20 | 1 |

Total **P+74** relations, or n(P+43)+11(n−1)+20 direct scalar evaluations.

A degree-d relation on m points has quotient degree at most d(n−1)−m after division by its vanishing polynomial, assuming it vanishes there. A negative bound means the zero polynomial.

- Every row, m=n, divisor Xⁿ−1. Quadratic quotients have degree ≤ n−2 and linear quotients vanish identically.
- Edges, m=n−1, divisor (Xⁿ−1)/(X−ωⁿ⁻¹) for trace generator ω. Quadratic quotients have degree ≤ n−1 and linear quotients are constant.
- One boundary at index i, divisor X−ωⁱ. Linear quotients have degree ≤ n−2.

An unshifted linear combination therefore has strict degree bound n. Interpolating the divided quotient needs n disjoint coset samples at minimum. To interpolate the undivided residuals without aliasing requires 2n−1 points, hence **2n** for radix two. A 2n coset also provides the smallest power-of-two expansion with redundancy for a degree-<n codeword. It requires n ≤ 2²⁶ in BabyBear. The default 4n choice would require n ≤ 2²⁵. These are algebraic capacity bounds only. VM v1 uses base-field challenges and a default extended domain cap of 2²². No formal soundness level is claimed.
