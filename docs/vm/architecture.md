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
