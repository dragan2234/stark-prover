use super::{Error, Instruction, Program, Registers, State};
use stark_core::{BabyBear as F, MODULUS};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Access {
    pub clock: u32,
    pub address: u8,
    pub value: F,
    pub write: bool,
}

pub struct Interpreter<'a> {
    program: &'a Program,
    state: State,
    limit: u32,
    memory: [F; 256],
    accesses: Vec<Access>,
}
impl<'a> Interpreter<'a> {
    pub fn new(program: &'a Program, initial: Registers, limit: u32) -> Result<Self, Error> {
        if !(1..MODULUS).contains(&limit) {
            return Err(Error::InvalidLimit(limit));
        }
        Ok(Self {
            program,
            state: State::new(initial),
            limit,
            memory: [F::ZERO; 256],
            accesses: Vec::new(),
        })
    }
    pub fn accesses(&self) -> &[Access] {
        &self.accesses
    }
    pub fn state(&self) -> State {
        self.state
    }
    pub fn program(&self) -> &'a Program {
        self.program
    }

    /// Compute against the old register file and commit only a valid successor.
    pub fn step(&mut self) -> Result<State, Error> {
        use Instruction::*;
        let s = self.state;
        if s.halted {
            return Err(Error::Halted);
        }
        if s.clock == self.limit {
            return Err(Error::StepLimit);
        }
        let mut next = State {
            clock: s.clock + 1,
            pc: s.pc + 1,
            ..s
        };
        let mut access = None;
        let instruction = self.program.instructions()[s.pc];
        match instruction {
            Load(_, a) | Store(a, _) => {
                let raw = u32::from_le_bytes(s.value(a).to_bytes());
                let address = u8::try_from(raw).map_err(|_| Error::Address(raw))?;
                let value = match instruction {
                    Load(d, _) => {
                        let v = self.memory[address as usize];
                        next.registers[d as usize] = v;
                        v
                    }
                    Store(_, r) => s.read(r),
                    _ => unreachable!(),
                };
                access = Some(Access {
                    clock: s.clock,
                    address,
                    value,
                    write: matches!(instruction, Store(..)),
                });
            }
            Nop => {}
            Set(d, k) => next.registers[d as usize] = k,
            Mov(d, a) => next.registers[d as usize] = s.read(a),
            Add(d, a, b) => next.registers[d as usize] = s.read(a) + s.value(b),
            Sub(d, a, b) => next.registers[d as usize] = s.read(a) - s.value(b),
            Mul(d, a, b) => next.registers[d as usize] = s.read(a) * s.value(b),
            Jmp(t) => next.pc = t,
            Jz(a, t) if s.read(a) == F::ZERO => next.pc = t,
            Jnz(a, t) if s.read(a) != F::ZERO => next.pc = t,
            Jz(..) | Jnz(..) => {}
            Halt => {
                next.pc = s.pc;
                next.halted = true;
            }
        }
        if next.pc >= self.program.instructions().len() {
            return Err(Error::InvalidPc(next.pc));
        }
        if let Some(a) = access {
            if a.write {
                self.memory[a.address as usize] = a.value;
            }
            self.accesses.push(a);
        }
        self.state = next;
        Ok(next)
    }
    pub fn run(&mut self) -> Result<State, Error> {
        while !self.state.halted {
            self.step()?;
        }
        Ok(self.state)
    }
}
