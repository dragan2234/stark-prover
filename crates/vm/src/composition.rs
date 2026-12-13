use super::{
    CpuAir, Operand, Row,
    polynomial::{Grid, Scope},
};
use stark_core::{BabyBear as F, Result, StarkConfig, merkle::Digest, transcript::Transcript};

pub(super) struct Challenges {
    pub(super) weights: Vec<[F; 2]>,
    projections: Vec<[F; 2]>,
    grid: Grid,
}

impl Challenges {
    pub(super) fn derive(
        air: &CpuAir,
        n: usize,
        c: StarkConfig,
        root: Digest,
    ) -> (Transcript, Self) {
        let mut t = Transcript::new(b"stark-prover/vm/v1");
        let width = Row::width(air.program);
        let settings = [
            c.version,
            c.blowup as u32,
            c.queries as u32,
            c.final_size as u32,
            c.max_domain as u32,
            air.limit,
            n as u32,
            width as u32,
        ];
        t.absorb(1, &settings.map(u32::to_le_bytes).concat());
        let code = encode_program(air.program);
        t.absorb(2, &code);
        t.absorb(
            3,
            &[air.initial, air.final_registers]
                .concat()
                .iter()
                .flat_map(|x| x.to_bytes())
                .collect::<Vec<_>>(),
        );
        t.absorb(4, &root);
        let mut draw = || [t.field(), t.field()];
        let weights = (0..=air.constraint_count()).map(|_| draw()).collect();
        let projections = (0..width).map(|_| draw()).collect();
        (
            t,
            Self {
                weights,
                projections,
                grid: Grid::new(n, air.limit),
            },
        )
    }

    pub(super) fn project(&self, r: &[F]) -> [F; 2] {
        let mut pair = [F::ZERO; 2];
        for (&x, [a, b]) in r.iter().zip(&self.projections) {
            pair[0] += x * *a;
            pair[1] += x * *b;
        }
        pair
    }

    pub(super) fn evaluate(&self, air: &CpuAir, x: F, r: &[F], next: &[F]) -> Result<F> {
        let mut weights = self.weights.iter();
        let mut value = F::ZERO;
        self.grid
            .quotients(air, x, &Row::unpack(r), &Row::unpack(next), |scope, q| {
                let &[a, b] = weights.next().unwrap();
                value += q * if scope == Scope::Step { a } else { a + b * x };
            })?;
        debug_assert!(weights.next().is_none());
        Ok(value)
    }
}

pub(super) fn encode_program(program: &super::Program) -> Vec<u8> {
    let mut code = vec![];
    for instruction in program.instructions() {
        let d = instruction.decode();
        code.extend([d.op as u8, d.dst.map_or(255, |r| r as u8), d.target as u8]);
        for operand in [d.a, d.b] {
            let (tag, value) = match operand {
                Operand::Reg(r) => (0, (r as u32).to_le_bytes()),
                Operand::Imm(x) => (1, x.to_bytes()),
            };
            code.push(tag);
            code.extend(value);
        }
    }
    code
}

impl CpuAir<'_> {
    /// Experiment 042 baseline, using the v1 composition kernel on precomputed rows.
    pub fn legacy_composition_sample(&self, c: StarkConfig, rows: &[Vec<F>]) -> Result<Vec<F>> {
        use stark_core::quartic::Air;
        let n = self.height();
        let d = c.domain(n)?;
        if rows.len() != d.size() || rows.iter().any(|r| r.len() != self.width()) {
            return Err("invalid rows");
        }
        let (_, ch) = Challenges::derive(self, n, c, [0; 32]);
        d.points()
            .enumerate()
            .map(|(i, x)| ch.evaluate(self, x, &rows[i], &rows[(i + c.blowup) % d.size()]))
            .collect()
    }
}
