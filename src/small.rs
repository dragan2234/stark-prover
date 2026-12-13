//! Independent radix-two DIF to DIT bridge. Only twiddle constants use Montgomery form.
use crate::BabyBear as F;
use std::time::{Duration, Instant};

pub struct SmallPlan {
    n: usize,
    ratio: usize,
    inv: Vec<F>,
    fwd: Vec<F>,
    scales: Vec<F>,
}
fn table(n: usize, inverse: bool) -> Vec<F> {
    let mut t = vec![F::ONE.mont_constant(); n];
    let mut half = 1;
    while half < n {
        let w = F::root_of_unity(2 * half);
        let w = if inverse { w.inverse().unwrap() } else { w };
        for j in 0..half / 2 {
            let prev = t[half / 2 + j];
            t[half + 2 * j] = prev;
            t[half + 2 * j + 1] = prev * w;
        }
        half *= 2;
    }
    t
}
fn layer<const DIF: bool>(x: &mut [F], tw: &[F]) {
    let (a, b) = x.split_at_mut(tw.len());
    for ((l, r), &w) in a.iter_mut().zip(b).zip(tw) {
        let u = *l;
        if DIF {
            *l = u + *r;
            *r = (u - *r).mul_constant(w);
        } else {
            let v = r.mul_constant(w);
            *l = u + v;
            *r = u - v;
        }
    }
}
fn stage<const DIF: bool>(a: &mut [F], tw: &[F]) {
    let len = 2 * tw.len();
    #[cfg(feature = "parallel")]
    if a.len() >= 16384 && crate::parallel("stages") {
        use rayon::prelude::*;
        if len <= a.len() / 4 {
            a.par_chunks_mut(len.max(1024)).for_each(|part| {
                for x in part.chunks_exact_mut(len) {
                    layer::<DIF>(x, tw);
                }
            });
        } else {
            for x in a.chunks_exact_mut(len) {
                let (l, r) = x.split_at_mut(tw.len());
                l.par_chunks_mut(4096)
                    .zip(r.par_chunks_mut(4096))
                    .zip(tw.par_chunks(4096))
                    .for_each(|((a, b), w)| {
                        for ((l, r), &w) in a.iter_mut().zip(b).zip(w) {
                            let u = *l;
                            if DIF {
                                *l = u + *r;
                                *r = (u - *r).mul_constant(w);
                            } else {
                                let v = r.mul_constant(w);
                                *l = u + v;
                                *r = u - v;
                            }
                        }
                    })
            }
        }
        return;
    }
    for x in a.chunks_exact_mut(len) {
        layer::<DIF>(x, tw);
    }
}
impl SmallPlan {
    pub fn new(n: usize, ratio: usize, offset: F) -> Self {
        assert!(n.is_power_of_two() && ratio.is_power_of_two() && n <= (1 << 27) / ratio);
        let mut scales = vec![F::new(n as u32).inverse().unwrap().mont_constant(); n];
        let mut size = 1;
        let mut w = offset;
        while size < n {
            for j in (0..size).rev() {
                let v = scales[j];
                scales[2 * j] = v;
                scales[2 * j + 1] = v * w;
            }
            w *= w;
            size *= 2;
        }
        Self {
            n,
            ratio,
            inv: table(n, true),
            fwd: table(n * ratio, false),
            scales,
        }
    }
    fn dif(&self, data: &mut [F]) {
        for j in (0..self.n.ilog2()).rev() {
            let h = 1 << j;
            stage::<true>(data, &self.inv[h..2 * h]);
        }
    }
    fn dit(&self, data: &mut [F], start: usize) {
        let mut h = start;
        while h < data.len() {
            stage::<false>(data, &self.fwd[h..2 * h]);
            h *= 2;
        }
    }
    pub fn transform(&self, data: &mut [F], inverse: bool) {
        assert_eq!(data.len(), self.n);
        if inverse {
            self.dif(data);
            crate::fft::bit_reverse(data);
            for v in data {
                *v = v.mul_constant(self.scales[0]);
            }
        } else {
            crate::fft::bit_reverse(data);
            self.dit(data, 1);
        }
    }
    pub fn extend(&self, data: &mut Vec<F>) -> (Duration, Duration) {
        assert_eq!(data.len(), self.n);
        let t = Instant::now();
        self.dif(data);
        let inv = t.elapsed();
        data.resize(self.n * self.ratio, F::ZERO);
        for i in (0..self.n).rev() {
            let x = data[i].mul_constant(self.scales[i]);
            if self.ratio == 4 {
                data[4 * i..4 * i + 4].fill(x);
            } else {
                data[i * self.ratio..(i + 1) * self.ratio].fill(x);
            }
        }
        let t = Instant::now();
        self.dit(data, self.ratio);
        (inv, t.elapsed())
    }
}
#[test]
fn bridge() {
    for log in 1..=11 {
        let n = 1 << log;
        let x: Vec<_> = (0..n)
            .map(|i| F::new((i as u32).wrapping_mul(0xdeadbeef)))
            .collect();
        for ratio in [1, 2, 4, 8] {
            let d = crate::Domain::new(n * ratio, F::new(7)).unwrap();
            let p = SmallPlan::new(n, ratio, F::new(7));
            let mut y = x.clone();
            p.transform(&mut y, false);
            assert_eq!(y, crate::fft(&x));
            p.transform(&mut y, true);
            assert_eq!(y, x);
            p.extend(&mut y);
            assert_eq!(y, d.lde(&x).unwrap());
        }
    }
}
