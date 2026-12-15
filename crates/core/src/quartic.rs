//! Experimental composition on base-field rows with quartic weights.
use crate::{
    BabyBear as F, BabyBearExt4 as E, Domain, FibonacciTrace, PublicInputs, Result,
    challenge::Challenges,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    First,
    Last,
    Deadline,
    All,
    Step,
    LinearStep,
}

pub trait Air<const W: usize> {
    type Row: AsRef<[F]>;
    const KIND: &'static [u8];
    const MEMORY: bool = false;
    /// Retain the original grid for a second commitment only in memory mode.
    fn extend_main(
        &self,
        d: Domain,
        _grid: &mut Vec<Self::Row>,
    ) -> Result<(Vec<Self::Row>, std::time::Duration)> {
        self.extend_timed(d)
    }
    fn bind_memory(&self, _alpha: E, _gamma: E) -> Result<Self>
    where
        Self: Sized,
    {
        Err("not a memory AIR")
    }
    fn append_product(
        &self,
        _d: Domain,
        _grid: &[Self::Row],
        _rows: &mut [Self::Row],
    ) -> Result<Vec<[F; 4]>> {
        Err("not a memory AIR")
    }

    fn height(&self) -> usize;
    fn width(&self) -> usize;
    fn count(&self) -> usize;
    fn statement(&self) -> Vec<u8>;
    fn deadline(&self) -> usize {
        0
    }
    fn extend(&self, d: Domain) -> Result<Vec<Self::Row>> {
        Ok(self.extend_timed(d)?.0)
    }
    fn extend_timed(&self, d: Domain) -> Result<(Vec<Self::Row>, std::time::Duration)>;
    fn leaf(&self, r: &[F]) -> [F; W];
    fn residuals(&self, r: &[F], s: &[F], emit: impl FnMut(Scope, F));
}
impl Air<2> for PublicInputs {
    type Row = [F; 2];
    const KIND: &'static [u8] = b"fib";
    fn height(&self) -> usize {
        self.length
    }
    fn width(&self) -> usize {
        2
    }
    fn count(&self) -> usize {
        6
    }
    fn statement(&self) -> Vec<u8> {
        self.initial
            .into_iter()
            .chain(self.final_state)
            .flat_map(F::to_bytes)
            .collect()
    }
    fn extend_timed(&self, d: Domain) -> Result<(Vec<Self::Row>, std::time::Duration)> {
        let t = FibonacciTrace::generate(self.initial[0], self.initial[1], self.length)?;
        t.validate(self)?;
        let now = std::time::Instant::now();
        Ok((
            crate::domain::trace_lde(d, t.columns(), crate::fft::DEFAULT_FFT).0,
            now.elapsed(),
        ))
    }
    fn leaf(&self, r: &[F]) -> [F; 2] {
        [r[0], r[1]]
    }
    fn residuals(&self, r: &[F], s: &[F], mut emit: impl FnMut(Scope, F)) {
        use Scope::*;
        let q = crate::fibonacci::constraints(self, self.leaf(r), self.leaf(s));
        for (v, k) in q
            .into_iter()
            .zip([LinearStep, LinearStep, First, First, Last, Last])
        {
            emit(k, v);
        }
    }
}
pub struct Weights(pub Vec<[E; 2]>);
impl Weights {
    pub fn draw(t: &mut Challenges, count: usize) -> Self {
        Self(
            (0..count)
                .map(|i| [t.draw(b"air", i), t.draw(b"shift", i)])
                .collect(),
        )
    }
    fn sum<const W: usize>(
        &self,
        air: &impl Air<W>,
        x: F,
        high: F,
        inv: [F; 4],
        r: &[F],
        s: &[F],
    ) -> E {
        use Scope::*;
        let mut it = self.0.iter();
        let mut sum = E::ZERO;
        air.residuals(r, s, |k, v| {
            let &[a, b] = it.next().unwrap();
            let (f, shift) = match k {
                Step => (inv[3], F::ZERO),
                LinearStep => (inv[3], high),
                First => (inv[0], x),
                Last => (inv[1], x),
                Deadline => (inv[2], x),
                All => (inv[3] * inv[1], x),
            };
            sum += (a + b * shift) * (v * f);
        });
        assert!(it.next().is_none());
        sum
    }
    pub fn point<const W: usize>(&self, air: &impl Air<W>, x: F, r: &[F], s: &[F]) -> Result<E> {
        let n = air.height() as u32;
        let w = F::root_of_unity(n as usize);
        let end = x - w.pow(n - 1);
        let inv = |v: F| v.inverse().ok_or("invalid coset");
        let den = [
            inv(x - F::ONE)?,
            inv(end)?,
            inv(x - w.pow(air.deadline() as u32))?,
            end * inv(x.pow(n) - F::ONE)?,
        ];
        Ok(self.sum(air, x, x.pow(n - 1), den, r, s))
    }
    pub fn evaluate<const W: usize, A: Air<W>>(
        &self,
        air: &A,
        d: Domain,
        rows: &[A::Row],
        batch: bool,
    ) -> Result<Vec<E>> {
        let n = air.height();
        let m = d.size();
        if n < 2
            || !n.is_power_of_two()
            || n > m
            || rows.len() != m
            || rows.iter().any(|r| r.as_ref().len() != air.width())
        {
            return Err("AIR dimensions");
        }
        let b = m / n;
        let pair = |i: usize| (rows[i].as_ref(), rows[(i + b) % m].as_ref());
        if !batch {
            return d
                .points()
                .enumerate()
                .map(|(i, x)| {
                    let (r, s) = pair(i);
                    self.point(air, x, r, s)
                })
                .collect();
        }
        let w = F::root_of_unity(n);
        let last = w.pow(n as u32 - 1);
        let deadline = w.pow(air.deadline() as u32);
        let mut high = d.offset().pow(n as u32 - 1);
        let step = d.generator().pow(n as u32 - 1);
        let z: Vec<_> = d
            .points()
            .take(b)
            .map(|x| x.pow(n as u32) - F::ONE)
            .collect();
        let mut out = Vec::with_capacity(m);
        let mut inv = Vec::with_capacity(4096);
        let mut scratch = vec![];
        let mut x = d.offset();
        for start in (0..m).step_by(1024) {
            inv.clear();
            let mut y = x;
            for i in start..(start + 1024).min(m) {
                inv.extend([y - F::ONE, y - last, y - deadline, z[i % b]]);
                y *= d.generator();
            }
            F::batch_inverse(&mut inv, &mut scratch).ok_or("invalid coset")?;
            for &[u, v, t, h] in inv.as_chunks::<4>().0 {
                let (r, s) = pair(out.len());
                out.push(self.sum(air, x, high, [u, v, t, (x - last) * h], r, s));
                x *= d.generator();
                high *= step;
            }
        }
        Ok(out)
    }
}
