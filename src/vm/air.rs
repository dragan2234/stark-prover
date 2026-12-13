//! Direct evaluation on the trace grid. No proof or low-degree test is involved.
use super::{Error, Opcode, Program, Registers, Row, Trace};
use crate::{BabyBear as F, MODULUS};

pub struct CpuAir<'a> {
    pub program: &'a Program,
    pub initial: Registers,
    pub final_registers: Registers,
    pub limit: u32,
}

fn bit(x: F) -> F {
    x * (x - F::ONE)
}

fn cpu(r: &Row, emit: &mut impl FnMut(&'static str, F)) {
    use Opcode::*;
    let op = |code: Opcode| r.ops[code as usize];
    let mut sum = F::ZERO;
    for &v in &r.ops {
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
    emit("ALU result", r.result - value);
}

fn transition(r: &Row, next: &Row, emit: &mut impl FnMut(&'static str, F)) {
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

    /// Emit (trace index, relation, field residual). All residuals must vanish.
    pub fn evaluate(
        &self,
        trace: &Trace,
        mut emit: impl FnMut(usize, &'static str, F),
    ) -> Result<(), Error> {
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
            cpu(row, &mut at);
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
