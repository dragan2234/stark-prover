use super::{Error, Instruction};

/// Limit the number of public fetch selector columns.
pub const MAX_PROGRAM_LEN: usize = 256;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program(Vec<Instruction>);

impl Program {
    pub fn new(code: Vec<Instruction>) -> Result<Self, Error> {
        if !(1..=MAX_PROGRAM_LEN).contains(&code.len()) {
            return Err(Error::ProgramLength(code.len()));
        }
        for (pc, instruction) in code.iter().enumerate() {
            if let Some(target) = instruction.target().filter(|&t| t >= code.len()) {
                return Err(Error::InvalidTarget { pc, target });
            }
        }
        Ok(Self(code))
    }
    pub fn instructions(&self) -> &[Instruction] {
        &self.0
    }
}
