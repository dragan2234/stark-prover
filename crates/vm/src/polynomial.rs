//! Polynomial identities evaluated at (X, omega X).
use super::{CpuAir, Row, air};
use stark_core::BabyBear as F;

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
        self.identities_with_flags(r, next, None, &mut emit)
    }
    pub(super) fn identities_with_flags(
        &self,
        r: &Row,
        next: &Row,
        flags: Option<[F; 2]>,
        mut emit: impl FnMut(Scope, F),
    ) {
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
        air::bind(self.program, r, flags, &mut row);
        air::cpu(r, flags, &mut row);
        air::control(r, &mut row);
        air::transition(r, next, &mut |_, v| emit(Step, v));
    }
}

use super::Trace;
use stark_core::{Domain, Result};

pub(super) fn extend(trace: &Trace, d: Domain) -> Result<Vec<Vec<F>>> {
    let packed: Vec<_> = trace.rows.iter().map(Row::pack).collect();
    extend_packed(&packed, d)
}

pub(super) fn extend_packed(packed: &[Vec<F>], d: Domain) -> Result<Vec<Vec<F>>> {
    let mut rows = vec![vec![F::ZERO; packed[0].len()]; d.size()];
    for j in 0..packed[0].len() {
        let values: Vec<_> = packed.iter().map(|r| r[j]).collect();
        for (row, x) in rows.iter_mut().zip(d.lde(&values)?) {
            row[j] = x;
        }
    }
    Ok(rows)
}

pub(super) struct Grid {
    n: usize,
    last: F,
    deadline: F,
}
impl Grid {
    pub(super) fn new(n: usize, steps: u32) -> Self {
        let w = F::root_of_unity(n);
        Self {
            n,
            last: w.pow(n as u32 - 1),
            deadline: w.pow(steps),
        }
    }
    pub(super) fn quotients(
        &self,
        air: &CpuAir,
        x: F,
        r: &Row,
        next: &Row,
        mut emit: impl FnMut(Scope, F),
    ) -> Result<()> {
        let mut inv = [
            x - F::ONE,
            x - self.last,
            x - self.deadline,
            x.pow(self.n as u32) - F::ONE,
        ];
        F::batch_inverse(&mut inv, &mut Vec::with_capacity(4)).ok_or("point on trace subgroup")?;
        air.identities(r, next, |scope, v| {
            let factor = match scope {
                Scope::First => inv[0],
                Scope::Last => inv[1],
                Scope::Deadline => inv[2],
                Scope::All => inv[3],
                Scope::Step => (x - self.last) * inv[3],
            };
            emit(scope, v * factor);
        });
        Ok(())
    }
}

impl stark_core::quartic::Air<16> for CpuAir<'_> {
    type Row = Vec<F>;
    const KIND: &'static [u8] = b"vm";
    fn height(&self) -> usize {
        if self.program.uses_memory() || self.limit == 0 || self.limit >= 1 << 27 {
            0
        } else {
            (self.limit as usize + 1).next_power_of_two()
        }
    }
    fn width(&self) -> usize {
        Row::width(self.program)
    }
    fn count(&self) -> usize {
        self.constraint_count() + 1
    }
    fn deadline(&self) -> usize {
        self.limit as usize
    }
    fn statement(&self) -> Vec<u8> {
        let mut bytes = self.limit.to_le_bytes().to_vec();
        bytes.extend(super::composition::encode_program(self.program));
        bytes.extend(
            self.initial
                .into_iter()
                .chain(self.final_registers)
                .flat_map(F::to_bytes),
        );
        bytes
    }
    fn extend_timed(&self, d: Domain) -> Result<(Vec<Self::Row>, std::time::Duration)> {
        let t = Trace::generate(self.program, self.initial, self.limit)
            .map_err(|_| "execution failed")?;
        if t.rows.len() != self.height() || t.rows[self.height() - 1].clock != F::new(self.limit) {
            return Err("wrong execution length");
        }
        self.check(&t).map_err(|_| "invalid CPU witness")?;
        let now = std::time::Instant::now();
        Ok((extend(&t, d)?, now.elapsed()))
    }
    fn leaf(&self, r: &[F]) -> [F; 16] {
        super::proving::digest(r)
    }
    fn residuals(&self, r: &[F], s: &[F], mut emit: impl FnMut(stark_core::quartic::Scope, F)) {
        use stark_core::quartic::Scope as K;
        self.identities(&Row::unpack(r), &Row::unpack(s), |k, v| {
            emit(
                match k {
                    Scope::Step => K::Step,
                    Scope::Deadline => K::Deadline,
                    Scope::First => K::First,
                    Scope::Last => K::Last,
                    Scope::All => K::All,
                },
                v,
            )
        })
    }
}
