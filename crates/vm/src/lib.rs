#![forbid(unsafe_code)]
//! A bounded register machine and educational VM STARK over BabyBear.
mod instruction;
mod program;
mod state;

pub use instruction::{Instruction, Opcode, Operand, Register};
pub use program::{MAX_PROGRAM_LEN, Program};
pub use state::{Registers, State};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    ProgramLength(usize),
    InvalidTarget {
        pc: usize,
        target: usize,
    },
    Syntax {
        line: usize,
        message: &'static str,
    },
    InvalidLimit(u32),
    StepLimit,
    Halted,
    InvalidPc(usize),
    InvalidTrace,
    Violation {
        row: usize,
        constraint: &'static str,
    },
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Syntax { line, message } => write!(f, "line {line}: {message}"),
            Self::ProgramLength(n) => write!(f, "program length {n} outside 1..={MAX_PROGRAM_LEN}"),
            Self::InvalidTarget { pc, target } => write!(f, "invalid target {target} at pc {pc}"),
            Self::InvalidLimit(n) => write!(f, "invalid clock limit {n}"),
            Self::StepLimit => f.write_str("execution limit reached"),
            Self::InvalidTrace => f.write_str("invalid CPU trace dimensions"),
            Self::Violation { row, constraint } => write!(f, "row {row}: {constraint}"),
            Self::Halted => f.write_str("machine already halted"),
            Self::InvalidPc(pc) => write!(f, "no instruction at pc {pc}"),
        }
    }
}
impl std::error::Error for Error {}

mod interpreter;
pub use interpreter::Interpreter;

mod trace;
pub use trace::{Row, Trace};

mod air;
pub use air::CpuAir;

mod polynomial;
#[cfg(test)]
mod reference;

mod composition;
mod proving;
pub use proving::{VmInputs, VmProof, VmTimings, vm_prove, vm_prove_timed};
mod verification;
pub use verification::vm_verify;
mod wire;
