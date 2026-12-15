use stark_core::BabyBear as F;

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
    Load,
    Store,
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
    Load(Register, Operand),
    Store(Operand, Register),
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

pub(super) struct Decoded {
    pub op: Opcode,
    pub dst: Option<Register>,
    pub a: Operand,
    pub b: Operand,
    pub target: usize,
}
impl Instruction {
    pub(super) fn decode(self) -> Decoded {
        use Operand::{Imm, Reg};
        let zero = Imm(F::ZERO);
        let (op, dst, a, b) = match self {
            Self::Nop => (Opcode::Nop, None, zero, zero),
            Self::Set(d, k) => (Opcode::Set, Some(d), Imm(k), zero),
            Self::Mov(d, x) => (Opcode::Mov, Some(d), Reg(x), zero),
            Self::Add(d, x, y) => (Opcode::Add, Some(d), Reg(x), y),
            Self::Sub(d, x, y) => (Opcode::Sub, Some(d), Reg(x), y),
            Self::Mul(d, x, y) => (Opcode::Mul, Some(d), Reg(x), y),
            Self::Jmp(_) => (Opcode::Jmp, None, zero, zero),
            Self::Jz(x, _) => (Opcode::Jz, None, Reg(x), zero),
            Self::Jnz(x, _) => (Opcode::Jnz, None, Reg(x), zero),
            Self::Load(d, a) => (Opcode::Load, Some(d), a, zero),
            Self::Store(a, r) => (Opcode::Store, None, a, Reg(r)),
            Self::Halt => (Opcode::Halt, None, zero, zero),
        };
        Decoded {
            op,
            dst,
            a,
            b,
            target: self.target().unwrap_or(0),
        }
    }
}
