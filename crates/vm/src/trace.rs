use super::{Error, Interpreter, Opcode, Program, Registers, State};
use stark_core::BabyBear as F;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub clock: F,
    pub pc: F,
    pub registers: Registers,
    pub halted: F,
    pub fetch: Vec<F>,
    pub ops: [F; 10],
    pub dst: [F; 8],
    pub a: F,
    pub b: F,
    pub target: F,
    pub product: F,
    pub result: F,
    pub zero: F,
    pub inverse: F,
    pub taken: F,
}

impl Row {
    pub fn width(program: &Program) -> usize {
        37 + program.instructions().len()
    }

    pub(super) fn witness(program: &Program, state: State, next: State) -> Self {
        let instruction = program.instructions()[state.pc].decode();
        let mut fetch = vec![F::ZERO; program.instructions().len()];
        fetch[state.pc] = F::ONE;
        let mut ops = [F::ZERO; 10];
        // Memory flags live in the appended table, outside the ten legacy columns.
        if let Some(flag) = ops.get_mut(instruction.op as usize) {
            *flag = F::ONE;
        }
        let mut dst = [F::ZERO; 8];
        let mut result = F::ZERO;
        if let Some(r) = instruction.dst {
            dst[r as usize] = F::ONE;
            result = next.read(r);
        }
        let a = state.value(instruction.a);
        let b = state.value(instruction.b);
        let zero = a == F::ZERO;
        let taken = match instruction.op {
            Opcode::Jmp => true,
            Opcode::Jz => zero,
            Opcode::Jnz => !zero,
            _ => false,
        };
        Self {
            clock: F::new(state.clock),
            pc: F::new(state.pc as u32),
            registers: state.registers,
            halted: F::new(state.halted as u32),
            fetch,
            ops,
            dst,
            a,
            b,
            target: F::new(instruction.target as u32),
            product: a * b,
            result,
            zero: F::new(zero as u32),
            inverse: a.inverse().unwrap_or(F::ZERO),
            taken: F::new(taken as u32),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trace {
    pub rows: Vec<Row>,
}

impl Trace {
    /// Record one pre-state per step, then the halted state and identical padding.
    pub fn generate(program: &Program, initial: Registers, limit: u32) -> Result<Self, Error> {
        if program.uses_memory() {
            return Err(Error::MemoryProgram);
        }
        let mut vm = Interpreter::new(program, initial, limit)?;
        let mut rows = Vec::new();
        while !vm.state().halted {
            let current = vm.state();
            let next = vm.step()?;
            rows.push(Row::witness(program, current, next));
        }
        let terminal = Row::witness(program, vm.state(), vm.state());
        rows.resize((rows.len() + 1).next_power_of_two(), terminal);
        Ok(Self { rows })
    }
}

impl fmt::Display for Trace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "row clk pc halted op dst a b result taken | R0 R1 R2 R3 R4 R5 R6 R7"
        )?;
        for (i, r) in self.rows.iter().enumerate() {
            let op = r
                .ops
                .iter()
                .position(|x| *x == F::ONE)
                .map(|j| Opcode::ALL[j]);
            let op = op.map_or_else(|| "?".into(), |op| format!("{op:?}").to_ascii_uppercase());
            let dst = r
                .dst
                .iter()
                .position(|x| *x == F::ONE)
                .map_or_else(|| "-".into(), |j| format!("R{j}"));
            write!(
                f,
                "{i} {} {} {} {op} {dst} {} {} {} {} |",
                r.clock, r.pc, r.halted, r.a, r.b, r.result, r.taken
            )?;
            for value in r.registers {
                write!(f, " {value}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
