//! Direct evaluation on the trace grid. No proof or low-degree test is involved.
use super::{Error, Opcode, Program, Registers, Row, Trace};
use stark_core::{BabyBear as F, MODULUS};

#[derive(Clone, Copy)]
pub struct CpuAir<'a> {
    pub program: &'a Program,
    pub initial: Registers,
    pub final_registers: Registers,
    pub limit: u32,
}

fn bit(x: F) -> F {
    x * (x - F::ONE)
}

// Index only by public program data, never by the witness PC.
pub(super) fn bind(
    program: &Program,
    r: &Row,
    memory: Option<[F; 2]>,
    emit: &mut impl FnMut(&'static str, F),
) {
    use super::Operand;
    let value = |source| match source {
        Operand::Imm(k) => k,
        Operand::Reg(j) => r.registers[j as usize],
    };
    let mut sum = F::ZERO;
    let mut pc = F::ZERO;
    let mut ops = [F::ZERO; 12];
    let mut dst = [F::ZERO; 8];
    let (mut a, mut b, mut target) = (F::ZERO, F::ZERO, F::ZERO);
    for (i, (&weight, entry)) in r.fetch.iter().zip(program.instructions()).enumerate() {
        emit("fetch bit", bit(weight));
        sum += weight;
        pc += weight * F::new(i as u32);
        let decoded = entry.decode();
        ops[decoded.op as usize] += weight;
        if let Some(d) = decoded.dst {
            dst[d as usize] += weight;
        }
        a += weight * value(decoded.a);
        b += weight * value(decoded.b);
        target += weight * F::new(decoded.target as u32);
    }
    emit("one address", sum - F::ONE);
    emit("address", r.pc - pc);
    for (x, y) in r
        .ops
        .into_iter()
        .chain(memory.into_iter().flatten())
        .zip(ops)
    {
        emit("opcode binding", x - y);
    }
    for (x, y) in r.dst.into_iter().zip(dst) {
        emit("destination binding", x - y);
    }
    emit("source a", r.a - a);
    emit("source b", r.b - b);
    emit("target", r.target - target);
}

pub(super) fn cpu(r: &Row, memory: Option<[F; 2]>, emit: &mut impl FnMut(&'static str, F)) {
    use Opcode::*;
    let op = |code: Opcode| r.ops[code as usize];
    let mut sum = F::ZERO;
    for v in r.ops.into_iter().chain(memory.into_iter().flatten()) {
        emit("opcode bit", bit(v));
        sum += v;
    }
    emit("one opcode", sum - F::ONE);
    emit("halt bit", bit(r.halted));
    emit("halted fetch", r.halted * (F::ONE - op(Halt)));
    emit("product", r.product - r.a * r.b);
    let value = (op(Set) + op(Mov)) * r.a
        + op(Add) * (r.a + r.b)
        + op(Sub) * (r.a - r.b)
        + op(Mul) * r.product;
    emit(
        "ALU result",
        r.result - value - memory.map_or(F::ZERO, |m| m[0] * r.result),
    );
}

pub(super) fn control(r: &Row, emit: &mut impl FnMut(&'static str, F)) {
    let z = r.zero;
    emit("zero bit", bit(z));
    emit("zero test", r.a * z);
    emit("inverse test", r.a * r.inverse + z - F::ONE);
    emit("canonical inverse", z * r.inverse);
    let taken = r.ops[Opcode::Jmp as usize]
        + r.ops[Opcode::Jz as usize] * z
        + r.ops[Opcode::Jnz as usize] * (F::ONE - z);
    emit("branch decision", r.taken - taken);
}

pub(super) fn transition(r: &Row, next: &Row, emit: &mut impl FnMut(&'static str, F)) {
    let halt = r.ops[Opcode::Halt as usize];
    emit("clock", next.clock - r.clock - F::ONE + r.halted);
    emit("halt transition", next.halted - halt);
    emit(
        "pc transition",
        next.pc - r.pc - F::ONE + halt - r.taken * (r.target - r.pc - F::ONE),
    );
    for j in 0..8 {
        emit(
            "register transition",
            next.registers[j] - r.registers[j] - r.dst[j] * (r.result - r.registers[j]),
        );
    }
}

impl CpuAir<'_> {
    pub const MAX_DEGREE: usize = 2;

    /// Distinct scalar relations, before repeating row and transition checks.
    pub fn constraint_count(&self) -> usize {
        self.program.instructions().len() + 43 + 11 + 20
    }

    /// Emit (trace index, relation, field residual). All residuals must vanish.
    pub fn evaluate(
        &self,
        trace: &Trace,
        mut emit: impl FnMut(usize, &'static str, F),
    ) -> Result<(), Error> {
        if self.program.uses_memory() {
            return Err(Error::MemoryProgram);
        }
        if !(1..MODULUS).contains(&self.limit) {
            return Err(Error::InvalidLimit(self.limit));
        }
        let rows = &trace.rows;
        let n = rows.len();
        if n < 2
            || !n.is_power_of_two()
            || rows
                .iter()
                .any(|r| r.fetch.len() != self.program.instructions().len())
        {
            return Err(Error::InvalidTrace);
        }
        let first = &rows[0];
        emit(0, "initial clock", first.clock);
        emit(0, "initial pc", first.pc);
        emit(0, "initial halt", first.halted);
        for j in 0..8 {
            emit(0, "initial register", first.registers[j] - self.initial[j]);
            emit(
                n - 1,
                "final register",
                rows[n - 1].registers[j] - self.final_registers[j],
            );
        }
        // A stopped processor must stutter. Check the public deadline without
        // a field ordering comparison or a witness-dependent boundary index.
        let deadline = (self.limit as usize).min(n - 1);
        emit(deadline, "halt deadline", rows[deadline].halted - F::ONE);
        for (i, row) in rows.iter().enumerate() {
            let mut at = |label, value| emit(i, label, value);
            bind(self.program, row, None, &mut at);
            cpu(row, None, &mut at);
            control(row, &mut at);
            if let Some(next) = rows.get(i + 1) {
                transition(row, next, &mut at);
            }
        }
        Ok(())
    }

    pub fn check(&self, trace: &Trace) -> Result<(), Error> {
        let mut result = Ok(());
        self.evaluate(trace, |row, constraint, value| {
            if value != F::ZERO && result.is_ok() {
                result = Err(Error::Violation { row, constraint });
            }
        })?;
        result
    }
}
