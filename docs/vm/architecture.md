# Algebraic VM · Phase 3A

The public inputs are an immutable program of 1–256 instructions, eight initial and eight final BabyBear elements, and an execution limit L with 1 ≤ L < p = 2,013,265,921. R0 through R7 are writable. Start at clock 0, PC 0, running. The PC indexes instructions from zero. All sources read the old state before any write. Arithmetic wraps modulo p.

| Instruction | Effect |
|---|---|
| NOP | Preserve registers |
| SET d, k | Write the field constant k |
| MOV d, a | Copy register a |
| ADD / SUB / MUL d, a, b | Write a+b, a−b or ab. Operand b is a register or constant. |
| JMP t | Jump to absolute instruction t |
| JZ / JNZ a, t | Jump if a is zero / nonzero |
| HALT | Set halted and keep the current PC |

The default successor is PC+1. Each instruction, including HALT, costs one tick. HALT at tick L succeeds. Otherwise attempting another tick fails. Stepping after halt, falling off the program and invalid targets are errors. An unsuccessful step leaves the state unchanged. Padding copies the terminal state without executing another instruction.

The instruction table is distinct from mutable CPU state. A later lookup argument could replace its selector columns. Memory and RISC-V semantics are outside this machine.

Assembly uses one instruction per line, comma-separated operands, case-insensitive opcodes and registers, and case-sensitive ASCII identifiers followed by a colon. Labels can precede an instruction on the same line. Comments start with # or a semicolon. Signed decimal constants require magnitude below p. Numeric targets are zero-based. The two-pass parser resolves forward references and checks all targets, even unreachable ones.

## Trace layout

For a program of P instructions the width is **37 + P** field elements. Row i describes the state before step i. After T steps the generator appends the halted state and repeats it to the smallest power of two ≥ T+1. Every terminal row still fetches HALT at its original PC.

| Columns | Meaning |
|---|---|
| clock, pc, halted, registers[8] | Elapsed instructions, address, stopped bit and register file |
| fetch[P] | One bit per public address |
| ops[10] | One bit per opcode in the instruction enum order |
| dst[8] | One bit for the written register, all zero for no write |
| a, b, target | Resolved sources and jump address. SET uses a for its constant. Unused inputs are zero. |
| product, result | a·b and value written (zero for no write) |
| zero, inverse, taken | Is a zero, its inverse or zero, and whether to jump |

For `SET R2, 3` followed by `HALT`, all registers initially zero, the trace printer shows:

```text
row clk pc halted op dst a b result taken | R0 R1 R2 R3 R4 R5 R6 R7
0 0 0 0 SET R2 3 0 3 0 | 0 0 0 0 0 0 0 0
1 1 1 0 HALT - 0 0 0 0 | 0 0 3 0 0 0 0 0
2 2 1 1 HALT - 0 0 0 0 | 0 0 3 0 0 0 0 0
3 2 1 1 HALT - 0 0 0 0 | 0 0 3 0 0 0 0 0
```

## Run the examples

From the repository root, run `cargo run --example vm -- fibonacci`. Replace `fibonacci` with `addition`, `exponentiation` or `polynomial`. Append `--trace` to print the rows. See the [assembly](../../examples/programs/) and [constraint derivation](constraints.md).

The example declares the observed endpoint and checks the supplied trace directly. The [tests](../../tests/vm.rs) instead compute expected endpoints using independent integer arithmetic. For cryptographic proofs use the [VM CLI](examples.md).
