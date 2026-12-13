use crate::{
    BabyBear as F, Result,
    fft::{DEFAULT_FFT, FftPlan, FftVariant},
};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug)]
pub struct Domain {
    size: usize,
    offset: F,
    root: F,
}

impl Domain {
    pub fn new(size: usize, offset: F) -> Result<Self> {
        if !size.is_power_of_two() || size > 1 << 27 || offset == F::ZERO {
            return Err("invalid domain");
        }
        Ok(Self {
            size,
            offset,
            root: F::root_of_unity(size),
        })
    }
    pub fn size(self) -> usize {
        self.size
    }
    pub fn offset(self) -> F {
        self.offset
    }
    pub fn generator(self) -> F {
        self.root
    }
    pub fn point(self, i: usize) -> F {
        self.offset * self.root.pow((i % self.size) as u32)
    }
    pub fn expand(self, factor: usize) -> Result<Self> {
        Self::new(
            self.size.checked_mul(factor).ok_or("domain overflow")?,
            self.offset,
        )
    }
    pub fn square(self) -> Result<Self> {
        Self::new(self.size / 2, self.offset * self.offset)
    }
    pub fn points(self) -> impl Iterator<Item = F> {
        std::iter::successors(Some(self.offset), move |x| Some(*x * self.root)).take(self.size)
    }
    /// Evaluating P(sX) on a subgroup evaluates P on its s-coset.
    pub fn fft(self, coefficients: &[F]) -> Result<Vec<F>> {
        self.fft_with(coefficients, DEFAULT_FFT)
    }
    pub fn fft_with(self, coefficients: &[F], variant: FftVariant) -> Result<Vec<F>> {
        if coefficients.len() > self.size {
            return Err("too many coefficients");
        }
        let mut padded = Vec::with_capacity(self.size);
        padded.extend_from_slice(coefficients);
        scale(&mut padded, self.offset);
        padded.resize(self.size, F::ZERO);
        let plan = FftPlan::new(self.size, false, variant);
        if variant.reuses_buffer() {
            plan.transform_in_place(&mut padded);
            Ok(padded)
        } else {
            Ok(plan.transform(&padded))
        }
    }
    pub fn ifft(self, values: &[F]) -> Result<Vec<F>> {
        self.ifft_with(values, DEFAULT_FFT)
    }
    pub fn ifft_with(self, values: &[F], variant: FftVariant) -> Result<Vec<F>> {
        if values.len() != self.size {
            return Err("wrong evaluation count");
        }
        let mut coefficients = FftPlan::new(self.size, true, variant).transform(values);
        scale(&mut coefficients, self.offset.inverse().unwrap());
        Ok(coefficients)
    }
    /// Input values are on the unshifted trace subgroup.
    pub fn lde(self, values: &[F]) -> Result<Vec<F>> {
        self.lde_with(values, DEFAULT_FFT)
    }
    pub fn lde_with(self, values: &[F], variant: FftVariant) -> Result<Vec<F>> {
        if !values.len().is_power_of_two() || values.len() > self.size {
            return Err("invalid LDE length");
        }
        let plan = LdePlan::new(self, values.len(), variant);
        let mut output = Vec::new();
        plan.extend(values, &mut output, &mut TransformTimes::default());
        Ok(output)
    }
}

#[derive(Debug, Default)]
pub struct TransformTimes {
    pub setup: Duration,
    pub forward: Duration,
    pub inverse: Duration,
}

/// Plans are local to a proof. Both trace columns share the stage tables.
struct LdePlan {
    domain: Domain,
    variant: FftVariant,
    inverse: FftPlan,
    forward: FftPlan,
}
impl LdePlan {
    fn new(domain: Domain, n: usize, variant: FftVariant) -> Self {
        Self {
            domain,
            variant,
            inverse: FftPlan::new(n, true, variant),
            forward: FftPlan::new(domain.size, false, variant),
        }
    }
    fn extend(&self, values: &[F], output: &mut Vec<F>, times: &mut TransformTimes) {
        if self.variant.reuses_buffer() {
            // The first n cells successively hold trace values and coefficients.
            // Grow to N in the same allocation, clearing any old column tail.
            output.clear();
            output.reserve_exact(self.domain.size);
            output.extend_from_slice(values);
            let start = Instant::now();
            self.inverse.transform_in_place(output);
            times.inverse += start.elapsed();
            scale(output, self.domain.offset);
            output.resize(self.domain.size, F::ZERO);
            let start = Instant::now();
            self.forward.transform_in_place(output);
            times.forward += start.elapsed();
        } else {
            let start = Instant::now();
            let coefficients = self.inverse.transform(values);
            times.inverse += start.elapsed();
            let mut padded = coefficients.to_vec();
            scale(&mut padded, self.domain.offset);
            padded.resize(self.domain.size, F::ZERO);
            let start = Instant::now();
            *output = self.forward.transform(&padded);
            times.forward += start.elapsed();
        }
    }
}

pub(crate) fn trace_lde(
    d: Domain,
    columns: &[Vec<F>; 2],
    variant: FftVariant,
) -> (Vec<[F; 2]>, TransformTimes) {
    let start = Instant::now();
    #[cfg(feature = "research")]
    if std::env::var("P2_SMALL").as_deref() == Ok("1") && variant == FftVariant::Combined {
        let n = columns[0].len();
        let plan = crate::small::SmallPlan::new(n, d.size / n, d.offset);
        let mut times = TransformTimes {
            setup: start.elapsed(),
            ..Default::default()
        };
        let run = |i: usize| {
            let mut x = Vec::with_capacity(d.size);
            x.extend_from_slice(&columns[i]);
            let t = plan.extend(&mut x);
            (x, t)
        };
        #[cfg(feature = "parallel")]
        if crate::parallel("columns") && d.size >= 16384 {
            use rayon::prelude::*;
            let ((a, t), (b, u)) = rayon::join(|| run(0), || run(1));
            times.inverse = t.0.max(u.0);
            times.forward = t.1.max(u.1);
            return (
                a.into_par_iter().zip(b).map(|(x, y)| [x, y]).collect(),
                times,
            );
        }
        let mut out = vec![[F::ZERO; 2]; d.size];
        for i in 0..2 {
            let (x, t) = run(i);
            times.inverse += t.0;
            times.forward += t.1;
            for (y, v) in out.iter_mut().zip(x) {
                y[i] = v;
            }
        }
        return (out, times);
    }
    let plan = LdePlan::new(d, columns[0].len(), variant);
    let mut times = TransformTimes {
        setup: start.elapsed(),
        ..Default::default()
    };
    #[cfg(feature = "parallel")]
    if crate::parallel("columns") && d.size >= 16384 {
        use rayon::prelude::*;
        let run = |j: usize| {
            let mut out = Vec::new();
            let mut t = TransformTimes::default();
            plan.extend(&columns[j], &mut out, &mut t);
            (out, t)
        };
        let ((a, t), (b, u)) = rayon::join(|| run(0), || run(1));
        times.inverse = t.inverse.max(u.inverse);
        times.forward = t.forward.max(u.forward);
        return (
            a.into_par_iter().zip(b).map(|(x, y)| [x, y]).collect(),
            times,
        );
    }
    let mut work = Vec::new();
    let rows = if variant.reuses_buffer() {
        let mut rows = vec![[F::ZERO; 2]; d.size];
        for (j, column) in columns.iter().enumerate() {
            plan.extend(column, &mut work, &mut times);
            for (row, &value) in rows.iter_mut().zip(&work) {
                row[j] = value;
            }
        }
        rows
    } else {
        plan.extend(&columns[0], &mut work, &mut times);
        let mut second = Vec::new();
        plan.extend(&columns[1], &mut second, &mut times);
        work.into_iter().zip(second).map(|(a, b)| [a, b]).collect()
    };
    (rows, times)
}
fn scale(values: &mut [F], ratio: F) {
    let mut power = F::ONE;
    for value in values {
        *value *= power;
        power *= ratio;
    }
}
