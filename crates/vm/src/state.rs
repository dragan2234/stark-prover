use super::{Operand, Register};
use stark_core::BabyBear as F;

pub type Registers = [F; 8];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    pub clock: u32,
    pub pc: usize,
    pub registers: Registers,
    pub halted: bool,
}
impl State {
    pub fn new(registers: Registers) -> Self {
        Self {
            clock: 0,
            pc: 0,
            registers,
            halted: false,
        }
    }
    pub fn read(&self, reg: Register) -> F {
        self.registers[reg as usize]
    }
    pub fn value(&self, operand: Operand) -> F {
        match operand {
            Operand::Reg(r) => self.read(r),
            Operand::Imm(x) => x,
        }
    }
}
