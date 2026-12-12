use crate::field::BabyBear;

/// Evaluates P at 1, omega, ..., omega^(n-1) in that order, where
/// n is the coefficient count and omega is a primitive n-th root.
///
/// Each of the log2(n) recursion levels does O(n) total butterfly
/// arithmetic across its subproblems, giving O(n log n) field operations.
///
/// # Panics
/// Panics unless the length is a power of two from 1 through 2^27.
pub fn fft_reference(coeffs: &[BabyBear]) -> Vec<BabyBear> {
    let omega = BabyBear::root_of_unity(coeffs.len());
    fft_recursive(coeffs, omega)
}

fn fft_recursive(coeffs: &[BabyBear], omega: BabyBear) -> Vec<BabyBear> {
    let n = coeffs.len();
    #[cfg(test)]
    metrics::call();
    if n == 1 {
        let leaf = vec![coeffs[0]];
        #[cfg(test)]
        metrics::vector(&leaf);
        return leaf;
    }

    // Splitting by index parity gives P(x) = E(x^2) + x O(x^2).
    let even: Vec<_> = coeffs.iter().step_by(2).copied().collect();
    let odd: Vec<_> = coeffs.iter().skip(1).step_by(2).copied().collect();

    #[cfg(test)]
    {
        metrics::vector(&even);
        metrics::vector(&odd);
    }

    // Squaring the evaluation points gives powers of omega^2,
    // a primitive root of order n/2 shared by both halves.
    let omega_squared = omega * omega;
    let e = fft_recursive(&even, omega_squared);
    let o = fft_recursive(&odd, omega_squared);

    let half = n / 2;
    let mut values = vec![BabyBear::new(0); n];
    #[cfg(test)]
    metrics::vector(&values);
    let mut twiddle = BabyBear::new(1);
    for i in 0..half {
        // For x = omega^i, omega^(i + n/2) = -x. The butterfly
        // computes P(x) and P(-x) together since both use the same x^2.
        let term = twiddle * o[i];
        values[i] = e[i] + term;
        values[i + half] = e[i] - term;
        twiddle *= omega;
    }
    values
}

/// Same size requirements as fft. Inverse roots undo the forward phases.
pub fn ifft_reference(values: &[BabyBear]) -> Vec<BabyBear> {
    let root = BabyBear::root_of_unity(values.len()).inverse().unwrap();
    let scale = BabyBear::new(values.len() as u32).inverse().unwrap();
    let mut result = fft_recursive(values, root);
    for x in &mut result {
        *x *= scale;
    }
    result
}

/// B and C retain the old out-of-place LDE pipeline. D and E reuse workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FftVariant {
    Recursive,
    Incremental,
    Precomputed,
    Reuse,
    Combined,
}
impl FftVariant {
    pub fn reuses_buffer(self) -> bool {
        matches!(self, Self::Reuse | Self::Combined)
    }
}
pub const DEFAULT_FFT: FftVariant = FftVariant::Combined;

/// Move index i to its reversal in the low log2(n) bits. The permutation is
/// its own inverse, so exchange only the lower member of each pair.
pub fn bit_reverse(values: &mut [BabyBear]) {
    assert!(values.len().is_power_of_two());
    if values.len() == 1 {
        return;
    }
    let shift = usize::BITS - values.len().ilog2();
    for i in 0..values.len() {
        let j = i.reverse_bits() >> shift;
        if i < j {
            values.swap(i, j);
        }
    }
}

/// Radix-2 transform plan for a fixed length and direction. Inverse transforms
/// use inverse roots and one final multiplication by 1/n for each coefficient.
pub struct FftPlan {
    n: usize,
    inverse: bool,
    variant: FftVariant,
    roots: [BabyBear; 27],
    twiddles: Vec<BabyBear>,
    normalization: BabyBear,
}
impl FftPlan {
    /// Same length requirements as fft().
    pub fn new(n: usize, inverse: bool, variant: FftVariant) -> Self {
        let mut root = BabyBear::root_of_unity(n);
        let mut roots = [BabyBear::ONE; 27];
        let mut twiddles = Vec::new();
        let mut normalization = BabyBear::ONE;
        if variant != FftVariant::Recursive {
            if inverse {
                root = root.inverse().unwrap();
                normalization = BabyBear::new(n as u32).inverse().unwrap();
            }
            // Store the order-2, order-4, ... roots in execution order.
            let levels = n.ilog2() as usize;
            for stage in (0..levels).rev() {
                roots[stage] = root;
                if stage != 0 {
                    root *= root;
                }
            }
            if matches!(variant, FftVariant::Precomputed | FftVariant::Combined) && n > 1 {
                // Each stage occupies a contiguous segment starting at half-1.
                // Its even powers are exactly the preceding stage's powers.
                twiddles.reserve_exact(n - 1);
                #[cfg(test)]
                metrics::vector(&twiddles);
                twiddles.push(BabyBear::ONE);
                for (level, &step) in roots[..levels].iter().enumerate().skip(1) {
                    let prev = 1usize << (level - 1);
                    for i in prev - 1..2 * prev - 1 {
                        let even = twiddles[i];
                        twiddles.push(even);
                        twiddles.push(even * step);
                    }
                }
            }
        }
        Self {
            n,
            inverse,
            variant,
            roots,
            twiddles,
            normalization,
        }
    }

    pub(crate) fn fused(&self, data: &mut [BabyBear], shift: BabyBear) {
        bit_reverse(data);
        self.stages(data, 0, self.n.ilog2() as usize, "standard");
        let mut w = self.normalization;
        for v in data {
            *v *= w;
            w *= shift;
        }
    }

    pub fn twiddle_bytes(&self) -> usize {
        self.twiddles.capacity() * std::mem::size_of::<BabyBear>()
    }

    /// Return a natural-order transform without mutating the caller's input.
    pub fn transform(&self, input: &[BabyBear]) -> Vec<BabyBear> {
        assert_eq!(input.len(), self.n);
        if self.variant == FftVariant::Recursive {
            return if self.inverse {
                ifft_reference(input)
            } else {
                fft_reference(input)
            };
        }
        let mut output = input.to_vec();
        #[cfg(test)]
        metrics::vector(&output);
        self.transform_in_place(&mut output);
        output
    }

    /// Iterative variants use no heap workspace. The recursive oracle needs
    /// a separate result, which is copied back if requested through this API.
    pub fn transform_in_place(&self, data: &mut [BabyBear]) {
        assert_eq!(data.len(), self.n);
        if self.variant == FftVariant::Recursive {
            data.copy_from_slice(&self.transform(data));
            return;
        }
        let mode = crate::study();
        if mode == "carry" {
            let mut j = 0;
            for i in 1..self.n {
                let mut bit = self.n >> 1;
                while j & bit != 0 {
                    j ^= bit;
                    bit >>= 1;
                }
                j ^= bit;
                if i < j {
                    data.swap(i, j);
                }
            }
        } else {
            bit_reverse(data);
        }
        let depth = self.n.ilog2() as usize;
        if mode == "blocked" && self.n > 1024 {
            for tile in data.chunks_exact_mut(1024) {
                self.stages(tile, 0, 10, mode);
            }
            self.stages(data, 10, depth, mode);
        } else {
            self.stages(data, 0, depth, mode);
        }
        if self.inverse {
            for x in data {
                *x *= self.normalization;
            }
        }
    }
    fn stages(&self, data: &mut [BabyBear], start: usize, end: usize, mode: &str) {
        let mut level = start;
        while level < end {
            let h = 1 << level;
            if (mode == "radix4" || (mode == "mixed" && h <= 128))
                && level + 1 < end
                && !self.twiddles.is_empty()
            {
                let t = &self.twiddles;
                for g in data.chunks_exact_mut(4 * h) {
                    for j in 0..h {
                        let u = t[h - 1 + j];
                        let a = g[j];
                        let b = g[j + h] * u;
                        let c = g[j + 2 * h];
                        let d = g[j + 3 * h] * u;
                        let x = (c + d) * t[2 * h - 1 + j];
                        let y = (c - d) * t[3 * h - 1 + j];
                        g[j] = a + b + x;
                        g[j + h * 2] = a + b - x;
                        g[j + h] = a - b + y;
                        g[j + 3 * h] = a - b - y;
                    }
                }
                level += 2;
                continue;
            }
            if mode == "strided" && !self.twiddles.is_empty() {
                let offset = self.n / 2 - 1;
                let step = self.n / (2 * h);
                for g in data.chunks_exact_mut(2 * h) {
                    let (a, b) = g.split_at_mut(h);
                    for i in 0..h {
                        butterfly(&mut a[i], &mut b[i], self.twiddles[offset + i * step]);
                    }
                }
                level += 1;
                continue;
            }
            let half = 1usize << level;
            let groups = data.chunks_exact_mut(2 * half);
            if self.twiddles.is_empty() {
                let step = self.roots[level];
                for group in groups {
                    let (left, right) = group.split_at_mut(half);
                    let mut w = BabyBear::ONE;
                    for (a, b) in left.iter_mut().zip(right) {
                        butterfly(a, b, w);
                        w *= step;
                    }
                }
            } else {
                let powers = &self.twiddles[half - 1..2 * half - 1];
                for group in groups {
                    let (left, right) = group.split_at_mut(half);
                    for ((a, b), &w) in left.iter_mut().zip(right).zip(powers) {
                        butterfly(a, b, w);
                    }
                }
            }
            level += 1;
        }
    }
}

fn butterfly(a: &mut BabyBear, b: &mut BabyBear, w: BabyBear) {
    let product = w * *b;
    *b = *a - product;
    *a += product;
}

/// Forward transform in natural evaluation order.
pub fn fft(coeffs: &[BabyBear]) -> Vec<BabyBear> {
    FftPlan::new(coeffs.len(), false, DEFAULT_FFT).transform(coeffs)
}

/// Inverse transform in ascending coefficient order.
pub fn ifft(values: &[BabyBear]) -> Vec<BabyBear> {
    FftPlan::new(values.len(), true, DEFAULT_FFT).transform(values)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Polynomial;

    #[test]
    fn single_coefficient() {
        let a = BabyBear::new(7);
        assert_eq!(fft(&[a]), [a]);
    }

    #[test]
    fn two_coefficients() {
        assert_eq!(fft(&[7, 3].map(BabyBear::new)), [10, 4].map(BabyBear::new));
    }

    #[test]
    fn zero_polynomial() {
        let zeros = [BabyBear::new(0); 8];
        assert_eq!(fft(&zeros), zeros);
    }

    #[test]
    fn padded_constant() {
        let coeffs = [7, 0, 0, 0].map(BabyBear::new);
        assert_eq!(fft(&coeffs), [BabyBear::new(7); 4]);
    }

    #[test]
    #[should_panic(expected = "nonzero power of two")]
    fn rejects_empty_input() {
        fft(&[]);
    }

    #[test]
    #[should_panic(expected = "nonzero power of two")]
    fn rejects_non_power_of_two() {
        fft(&[BabyBear::new(1); 6]);
    }

    #[test]
    fn matches_horner_in_natural_order() {
        for log_n in 0..=10 {
            let n = 1usize << log_n;
            let omega = BabyBear::root_of_unity(n);
            // A fixed seed and wrapping arithmetic give reproducible coefficients.
            let mut state = 42u32;
            let coeffs = (0..n)
                .map(|_| {
                    state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    BabyBear::new(state)
                })
                .collect();
            let polynomial = Polynomial::new(coeffs);
            let values = fft(polynomial.coefficients());
            assert_eq!(values.len(), n);
            for (i, &value) in values.iter().enumerate() {
                let expected = polynomial.evaluate(omega.pow(i as u32));
                assert_eq!(value, expected, "n = {n}, i = {i}");
            }
        }
    }
}

// Observe the FFT's own nonempty Vec allocations and capacities in test builds
// only. These counters do not intercept the system allocator or time its calls.
#[cfg(test)]
mod metrics {
    use super::*;
    use std::cell::Cell;
    thread_local! {
        static CALLS:Cell<usize>=const {Cell::new(0)};
        static VECTORS:Cell<usize>=const {Cell::new(0)};
        static BYTES:Cell<u64>=const {Cell::new(0)};
    }
    pub(super) fn call() {
        CALLS.set(CALLS.get() + 1);
    }
    pub(super) fn vector(v: &Vec<BabyBear>) {
        VECTORS.set(VECTORS.get() + 1);
        BYTES.set(BYTES.get() + v.capacity() as u64 * 4);
    }
    fn take() -> (usize, usize, u64) {
        (CALLS.replace(0), VECTORS.replace(0), BYTES.replace(0))
    }
    #[test]
    fn allocation_counts() {
        use FftVariant::*;
        let top = if std::env::var_os("STARK_FFT_COUNTS").is_some() {
            22
        } else {
            10
        };
        for log in (10..=top).step_by(2) {
            let n = 1usize << log;
            let mut data = vec![BabyBear::ONE; n];
            for inverse in [false, true] {
                for (label, method) in [
                    ('A', Recursive),
                    ('B', Incremental),
                    ('C', Precomputed),
                    ('D', Reuse),
                    ('E', Combined),
                ] {
                    take();
                    let plan = FftPlan::new(n, inverse, method);
                    let (_, tables, storage) = take();
                    if method.reuses_buffer() {
                        plan.transform_in_place(&mut data);
                    } else {
                        std::hint::black_box(plan.transform(&data));
                    }
                    let (calls, vectors, bytes) = take();
                    let output = usize::from(!method.reuses_buffer());
                    let temporary = vectors - output;
                    assert_eq!(calls, if method == Recursive { 2 * n - 1 } else { 0 });
                    assert_eq!(temporary, if method == Recursive { 4 * n - 4 } else { 0 });
                    assert_eq!(
                        tables,
                        usize::from(matches!(method, Precomputed | Combined))
                    );
                    let direction = if inverse { "ifft" } else { "fft" };
                    println!(
                        "counts,{n},{direction},{label},{calls},{temporary},{output},{bytes},{tables},{storage}"
                    );
                }
            }
        }
    }
}
