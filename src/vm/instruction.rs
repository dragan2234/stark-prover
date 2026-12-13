use crate::BabyBear as F;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Register {
    R0,
    R1,
    R2,
    R3,
    R4,
    R5,
    R6,
    R7,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operand {
    Reg(Register),
    Imm(F),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Opcode {
    Nop,
    Set,
    Mov,
    Add,
    Sub,
    Mul,
    Jmp,
    Jz,
    Jnz,
    Halt,
}

impl Opcode {
    pub const ALL: [Self; 10] = [
        Self::Nop,
        Self::Set,
        Self::Mov,
        Self::Add,
        Self::Sub,
        Self::Mul,
        Self::Jmp,
        Self::Jz,
        Self::Jnz,
        Self::Halt,
    ];
}

/// Write instructions take the destination first. Targets are absolute instruction indices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Instruction {
    Nop,
    Set(Register, F),
    Mov(Register, Register),
    Add(Register, Register, Operand),
    Sub(Register, Register, Operand),
    Mul(Register, Register, Operand),
    Jmp(usize),
    Jz(Register, usize),
    Jnz(Register, usize),
    Halt,
}

impl Instruction {
    pub fn target(self) -> Option<usize> {
        match self {
            Self::Jmp(pc) | Self::Jz(_, pc) | Self::Jnz(_, pc) => Some(pc),
            _ => None,
        }
    }
}
