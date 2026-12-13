//! Polynomial identities evaluated at (X, omega X).
use super::{CpuAir, Row, air};
use crate::BabyBear as F;

impl Row {
    pub(super) fn pack(&self) -> Vec<F> {
        let mut v = Vec::with_capacity(37 + self.fetch.len());
        v.extend([
            self.clock,
            self.pc,
            self.halted,
            self.a,
            self.b,
            self.target,
            self.product,
            self.result,
            self.zero,
            self.inverse,
            self.taken,
        ]);
        v.extend(self.registers);
        v.extend(self.ops);
        v.extend(self.dst);
        v.extend(&self.fetch);
        v
    }

    // Internal layout. Callers check the public width before decoding.
    pub(super) fn unpack(v: &[F]) -> Self {
        Self {
            clock: v[0],
            pc: v[1],
            halted: v[2],
            a: v[3],
            b: v[4],
            target: v[5],
            product: v[6],
            result: v[7],
            zero: v[8],
            inverse: v[9],
            taken: v[10],
            registers: v[11..19].try_into().unwrap(),
            ops: v[19..29].try_into().unwrap(),
            dst: v[29..37].try_into().unwrap(),
            fetch: v[37..].to_vec(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Scope {
    First,
    Last,
    Deadline,
    All,
    Step,
}

impl CpuAir<'_> {
    pub(super) fn identities(&self, r: &Row, next: &Row, mut emit: impl FnMut(Scope, F)) {
        use Scope::*;
        emit(First, r.clock);
        emit(First, r.pc);
        emit(First, r.halted);
        for j in 0..8 {
            emit(First, r.registers[j] - self.initial[j]);
            emit(Last, r.registers[j] - self.final_registers[j]);
        }
        emit(Deadline, r.halted - F::ONE);
        emit(Last, r.clock - F::new(self.limit));
        let mut row = |_, v| emit(All, v);
        air::bind(self.program, r, &mut row);
        air::cpu(r, &mut row);
        air::control(r, &mut row);
        air::transition(r, next, &mut |_, v| emit(Step, v));
    }
}
