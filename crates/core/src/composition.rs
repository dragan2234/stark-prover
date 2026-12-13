use crate::{
    BabyBear as F, Domain, PublicInputs, Result, fibonacci::constraints, transcript::Transcript,
};

/// Prover-side tuning only. No effect on protocol parameters or proof bytes.
pub const DEFAULT_BATCH_SIZE: usize = 1024;

/// Evaluation strategy only. The verifier always uses direct exponentiation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DomainPowers {
    Direct,
    Recurrence,
    Periodic,
    Inverse,
}

pub const DEFAULT_POWERS: DomainPowers = DomainPowers::Periodic;

/// Successive powers on a coset advance by the same fixed ratio across batches.
fn geometric(mut value: F, ratio: F) -> impl FnMut() -> F {
    move || {
        let current = value;
        value *= ratio;
        current
    }
}

/// r^n has order N/n, so one period of Z_H suffices for the entire domain.
fn periodic_zh(start: F, ratio: F, period: usize) -> impl FnMut(F) -> F {
    let mut power = geometric(start, ratio);
    let table: Vec<_> = (0..period).map(|_| power() - F::ONE).collect();
    let mut i = 0;
    move |_| {
        let value = table[i];
        i = (i + 1) & (period - 1);
        value
    }
}

pub struct Composition {
    public: PublicInputs,
    last: F,
    weights: [[F; 2]; 6],
}
impl Composition {
    pub fn new(public: PublicInputs, t: &mut Transcript) -> Result<Self> {
        let h = Domain::new(public.length, F::ONE)?;
        if public.length < 2 {
            return Err("trace too short");
        }
        Ok(Self {
            public,
            last: h.point(public.length - 1),
            weights: std::array::from_fn(|_| [t.field(), t.field()]),
        })
    }
    pub fn quotients(&self, x: F, row: [F; 2], next: [F; 2]) -> Result<[F; 6]> {
        let zh = x.pow(self.public.length as u32) - F::ONE;
        let first = x - F::ONE;
        let last = x - self.last;
        // Invert all three factors with a single Fermat inversion.
        let inv = (zh * first * last)
            .inverse()
            .ok_or("point on trace domain")?;
        Ok(self.scale_constraints(row, next, zh, first, last, inv))
    }
    fn scale_constraints(
        &self,
        row: [F; 2],
        next: [F; 2],
        zh: F,
        first: F,
        last: F,
        inv: F,
    ) -> [F; 6] {
        let mut q = constraints(&self.public, row, next);
        let transition_inv = last * last * first * inv;
        let first_inv = zh * last * inv;
        let last_inv = zh * first * inv;
        for (pair, factor) in
            q.as_chunks_mut::<2>()
                .0
                .iter_mut()
                .zip([transition_inv, first_inv, last_inv])
        {
            pair[0] *= factor;
            pair[1] *= factor;
        }
        q
    }
    pub fn evaluate(&self, x: F, row: [F; 2], next: [F; 2]) -> Result<F> {
        let q = self.quotients(x, row, next)?;
        Ok(self.combine(x, q))
    }
    fn combine(&self, x: F, q: [F; 6]) -> F {
        let high = x.pow(self.public.length as u32 - 1);
        self.combine_with_high(x, q, high)
    }
    fn combine_with_high(&self, x: F, q: [F; 6], high: F) -> F {
        let mut value = F::ZERO;
        for (i, (&term, &[a, c])) in q.iter().zip(&self.weights).enumerate() {
            // Lift degree 0 and n-2 respectively to the common n-1 bound.
            let shift = if i < 2 { high } else { x };
            value += (a + c * shift) * term;
        }
        value
    }
    pub fn evaluations(&self, d: Domain, rows: &[[F; 2]]) -> Result<Vec<[F; 1]>> {
        self.evaluations_with_powers(d, rows, DEFAULT_BATCH_SIZE, DEFAULT_POWERS)
    }

    /// Invert the same denominator products as quotients(), in bounded chunks.
    pub fn evaluations_batched(
        &self,
        d: Domain,
        rows: &[[F; 2]],
        batch_size: usize,
    ) -> Result<Vec<[F; 1]>> {
        self.evaluations_with_powers(d, rows, batch_size, DomainPowers::Direct)
    }

    /// Keep Experiment 001's batched direct powers as the comparison path.
    pub fn evaluations_with_powers(
        &self,
        d: Domain,
        rows: &[[F; 2]],
        batch_size: usize,
        method: DomainPowers,
    ) -> Result<Vec<[F; 1]>> {
        if batch_size == 0 {
            return Err("empty inversion batch");
        }
        if rows.len() != d.size() || d.size() < self.public.length {
            return Err("incorrect LDE dimensions");
        }
        let n = self.public.length as u32;
        let r = d.generator();
        let period = d.size() / self.public.length;
        #[cfg(feature = "parallel")]
        if method == DomainPowers::Periodic
            && crate::parallel("air")
            && rows.len() >= 16384
            && batch_size == 1024
        {
            use rayon::prelude::*;
            let mut output = vec![[F::ZERO]; rows.len()];
            let mut table = Vec::with_capacity(period);
            let mut z = d.offset().pow(n);
            let step = r.pow(n);
            for _ in 0..period {
                table.push(z - F::ONE);
                z *= step;
            }
            let ratio = r.pow(n - 1);
            output
                .par_chunks_mut(16384)
                .enumerate()
                .try_for_each(|(i, out)| -> Result<()> {
                    let mut at = i * 16384;
                    let mut x = d.point(at);
                    let mut high = x.pow(n - 1);
                    let mut inv = Vec::with_capacity(1024);
                    let mut scratch = Vec::with_capacity(1024);
                    for chunk in out.chunks_mut(1024) {
                        inv.clear();
                        let mut y = x;
                        for j in 0..chunk.len() {
                            inv.push(table[(at + j) % period] * (y - F::ONE) * (y - self.last));
                            y *= r;
                        }
                        F::batch_inverse(&mut inv, &mut scratch).ok_or("point on trace domain")?;
                        for (dst, &u) in chunk.iter_mut().zip(&inv) {
                            let q = self.scale_constraints(
                                rows[at],
                                rows[(at + period) % rows.len()],
                                table[at % period],
                                x - F::ONE,
                                x - self.last,
                                u,
                            );
                            *dst = [self.combine_with_high(x, q, high)];
                            at += 1;
                            x *= r;
                            high *= ratio;
                        }
                    }
                    Ok(())
                })?;
            return Ok(output);
        }
        match method {
            DomainPowers::Direct => self.chunks::<false>(
                d,
                rows,
                batch_size,
                |x| x.pow(n) - F::ONE,
                |x, _, _| x.pow(n - 1),
            ),
            DomainPowers::Recurrence | DomainPowers::Periodic => {
                let s = d.offset();
                let start = s.pow(n - 1);
                let ratio = r.pow(n - 1);
                let mut high = geometric(start, ratio);
                let high = move |_, _, _| high();
                if method == DomainPowers::Recurrence {
                    let mut power = geometric(start * s, ratio * r);
                    self.chunks::<false>(d, rows, batch_size, move |_| power() - F::ONE, high)
                } else {
                    let table = periodic_zh(start * s, ratio * r, period);
                    self.chunks::<false>(d, rows, batch_size, table, high)
                }
            }
            DomainPowers::Inverse => {
                let table = periodic_zh(d.offset().pow(n), r.pow(n), period);
                // Batch x*d instead of d. If u = 1/(x*d), then x*u = 1/d
                // and d*u = 1/x. Recompute d to avoid another batch buffer.
                self.chunks::<true>(d, rows, batch_size, table, |x, h, u| {
                    let product = h * (x - F::ONE) * (x - self.last);
                    (h + F::ONE) * (product * u)
                })
            }
        }
    }

    fn chunks<const INCLUDE_X: bool>(
        &self,
        d: Domain,
        rows: &[[F; 2]],
        batch_size: usize,
        mut vanishing: impl FnMut(F) -> F,
        mut high: impl FnMut(F, F, F) -> F,
    ) -> Result<Vec<[F; 1]>> {
        let stride = d.size() / self.public.length;
        let capacity = batch_size.min(d.size());
        let mut points = d.points();
        let mut factors = Vec::with_capacity(capacity);
        let mut inverses = Vec::with_capacity(capacity);
        let mut scratch = Vec::with_capacity(capacity - 1);
        let mut output = Vec::with_capacity(d.size());
        for chunk in rows.chunks(capacity) {
            factors.clear();
            inverses.clear();
            for x in points.by_ref().take(chunk.len()) {
                let zh = vanishing(x);
                factors.push((x, zh));
                let product = zh * (x - F::ONE) * (x - self.last);
                inverses.push(if INCLUDE_X { x * product } else { product });
            }
            F::batch_inverse(&mut inverses, &mut scratch).ok_or("point on trace domain")?;
            for ((&row, &(x, zh)), &inv) in chunk.iter().zip(&factors).zip(&inverses) {
                let next = rows[(output.len() + stride) % rows.len()];
                let shift = high(x, zh, inv);
                let reciprocal = if INCLUDE_X { x * inv } else { inv };
                let q =
                    self.scale_constraints(row, next, zh, x - F::ONE, x - self.last, reciprocal);
                output.push([self.combine_with_high(x, q, shift)]);
            }
        }
        Ok(output)
    }

    /// Original pointwise loop retained for differential tests and timing.
    pub fn evaluations_reference(&self, d: Domain, rows: &[[F; 2]]) -> Result<Vec<[F; 1]>> {
        if rows.len() != d.size() || d.size() < self.public.length {
            return Err("incorrect LDE dimensions");
        }
        let stride = d.size() / self.public.length;
        d.points()
            .enumerate()
            .map(|(i, x)| Ok([self.evaluate(x, rows[i], rows[(i + stride) % rows.len()])?]))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FibonacciTrace, Polynomial as P, StarkConfig};
    #[test]
    fn coefficient_reference() {
        let trace = FibonacciTrace::generate(F::ONE, F::ONE, 8).unwrap();
        let public = trace.public_inputs();
        assert_eq!(public.final_state, [21, 34].map(F::new));
        trace.validate(&public).unwrap();
        let h = Domain::new(8, F::ONE).unwrap();
        let d = StarkConfig::default().domain(8).unwrap();
        let [a, b] = trace
            .columns()
            .each_ref()
            .map(|v| P::interpolate(h, v).unwrap());
        let shifted = |p: &P| {
            P::new(
                p.coefficients()
                    .iter()
                    .zip(h.points())
                    .map(|(&c, w)| c * w)
                    .collect(),
            )
        };
        let linear = |x: F| P::new(vec![-x, F::ONE]);
        let constant = |x| P::new(vec![x]);
        let mut zh = vec![F::ZERO; 9];
        zh[8] = F::ONE;
        zh[0] = -F::ONE;
        let last = linear(h.point(7));
        let first = linear(F::ONE);
        let zt = P::new(zh).exact_div(&last).unwrap();
        for (i, x) in h.points().enumerate() {
            assert_eq!(zt.evaluate(x) == F::ZERO, i < 7)
        }
        let q = [
            shifted(&a).sub(&b).exact_div(&zt),
            shifted(&b).sub(&a).sub(&b).exact_div(&zt),
            a.sub(&constant(F::ONE)).exact_div(&first),
            b.sub(&constant(F::ONE)).exact_div(&first),
            a.sub(&constant(public.final_state[0])).exact_div(&last),
            b.sub(&constant(public.final_state[1])).exact_div(&last),
        ]
        .map(Result::unwrap);
        let air = Composition::new(public, &mut Transcript::new(b"test")).unwrap();
        let mut c = constant(F::ZERO);
        for (i, p) in q.iter().enumerate() {
            let bound = if i < 2 { 0 } else { 6 };
            assert!(p.degree() <= Some(bound));
            let [u, v] = air.weights[i];
            let mut weight = vec![F::ZERO; 8 - bound];
            weight[0] = u;
            weight[7 - bound] = v;
            c = c.add(&p.mul(&P::new(weight)).unwrap());
        }
        assert!(c.degree() <= Some(7));
        use crate::{BabyBearExt4 as E, challenge::Challenges, quartic::Weights};
        let weights = Weights::draw(&mut Challenges::new(b"fib", 2), 6);
        let row = |x| [a.evaluate(x), b.evaluate(x)];
        let rows: Vec<_> = d.points().map(row).collect();
        let values = weights.evaluate(&public, d, &rows, true).unwrap();
        assert_eq!(values, weights.evaluate(&public, d, &rows, false).unwrap());
        for (v, x) in values.iter().zip(d.points()) {
            let mut expected = E::ZERO;
            for (i, (poly, [u, v])) in q.iter().zip(&weights.0).enumerate() {
                expected += (*u + *v * if i < 2 { x.pow(7) } else { x }) * poly.evaluate(x);
            }
            assert_eq!(*v, expected);
        }
        for x in d.points() {
            let next = row(x * h.generator());
            assert_eq!(
                air.quotients(x, row(x), next).unwrap(),
                q.each_ref().map(|p| p.evaluate(x))
            );
            assert_eq!(air.evaluate(x, row(x), next).unwrap(), c.evaluate(x));
        }
        assert!(
            air.quotients(F::ONE, row(F::ONE), row(h.generator()))
                .is_err()
        );
    }
}

#[cfg(test)]
mod power_tests {
    use super::*;
    use crate::{StarkConfig, field::counts};
    use DomainPowers::{Direct, Inverse, Periodic, Recurrence};

    #[test]
    fn powers_and_period_match_direct_evaluation() {
        for (n, b) in [(2, 2), (4, 8), (16, 1024), (1024, 4), (4096, 2)] {
            for s in [F::ONE, F::new(31), F::new(31).pow(7)] {
                let d = Domain::new(n * b, s).unwrap();
                let r = d.generator();
                let start = s.pow(n as u32 - 1);
                let ratio = r.pow(n as u32 - 1);
                let mut high = geometric(start, ratio);
                let mut xn = geometric(start * s, ratio * r);
                let mut zh = periodic_zh(start * s, ratio * r, b);
                for (i, x) in d.points().enumerate() {
                    assert_eq!(x, d.point(i));
                    let direct = x.pow(n as u32);
                    assert_eq!(xn(), direct);
                    assert_eq!(zh(x), direct - F::ONE);
                    assert_eq!(high(), x.pow(n as u32 - 1));
                    assert_eq!(d.point(i + b).pow(n as u32), direct);
                }
                assert_eq!(xn(), s.pow(n as u32));
                assert_eq!(high(), start);
            }
        }
    }

    #[test]
    fn every_supported_generator_has_expected_period() {
        for log_b in 1..=10 {
            let b = 1usize << log_b;
            for log_n in 1..=27 - log_b {
                let n = 1usize << log_n;
                let d = Domain::new(n * b, F::new(31)).unwrap();
                let step = d.generator().pow(n as u32);
                assert_eq!(step.pow(b as u32), F::ONE);
                assert_ne!(step.pow((b / 2) as u32), F::ONE);
                assert_eq!(d.point(d.size() - 1) * d.generator(), d.offset());
            }
        }
    }

    // Set STARK_COUNT_POWERS to record the four full workloads separately
    // from timing runs. Counts depend on dimensions, not the trace contents.
    #[test]
    fn composition_operation_counts() {
        let logs: &[u32] = if std::env::var_os("STARK_COUNT_POWERS").is_some() {
            &[12, 16, 18, 20]
        } else {
            &[12]
        };
        let cost = |e: u32| u64::from(e.ilog2() + 1 + e.count_ones());
        for &log in logs {
            let n = 1usize << log;
            let d = StarkConfig::default().domain(n).unwrap();
            let p = PublicInputs {
                length: n,
                initial: [F::ONE; 2],
                final_state: [F::ONE; 2],
            };
            let air = Composition::new(p, &mut Transcript::new(b"count")).unwrap();
            let rows = vec![[F::ONE; 2]; d.size()];
            let m = d.size() as u64;
            for (label, method) in [
                ('O', None),
                ('A', Some(Direct)),
                ('B', Some(Recurrence)),
                ('C', Some(Periodic)),
                ('D', Some(Inverse)),
            ] {
                counts::take();
                let result = match method {
                    None => air.evaluations_reference(d, &rows),
                    Some(strategy) => {
                        air.evaluations_with_powers(d, &rows, DEFAULT_BATCH_SIZE, strategy)
                    }
                }
                .unwrap();
                let (powers, inv, muls) = counts::take();
                assert_eq!(result.len(), d.size());
                assert_eq!(inv, if method.is_none() { m } else { m / 1024 });
                let k = n as u32;
                let (expected_powers, extra) = match method {
                    None | Some(Direct) => (2 * m, m * (cost(k) + cost(k - 1))),
                    Some(Recurrence) => (2, 2 * cost(k - 1) + 2 + 2 * m),
                    Some(Periodic) => (2, 2 * cost(k - 1) + 2 + 4 + m),
                    Some(Inverse) => (2, 2 * cost(k) + 4 + 6 * m),
                };
                assert_eq!(powers, expected_powers);
                assert_eq!(
                    muls,
                    28 * m + inv * cost(crate::MODULUS - 2) + 3 * (m - inv) + extra
                );
                println!("counts,{n},{label},{powers},{inv},{muls}");
            }
        }
    }
}
