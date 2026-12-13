//! One out-of-domain quotient of the implicit FRI input.
use crate::{BabyBear as F, BabyBearExt4 as E, Domain, Result, challenge::Challenges};
pub(crate) struct Mask {
    z: E,
    v: E,
    gamma: E,
}
pub(crate) fn outside(t: &mut Challenges) -> E {
    loop {
        let z = t.draw(b"outside", 0);
        if z.0[1..] != [F::ZERO; 3] {
            return z;
        }
    }
}
impl Mask {
    pub(crate) fn bind(t: &mut Challenges, z: E, v: E) -> Self {
        t.bind(b"claim", 0, &v.to_bytes());
        Self {
            z,
            v,
            gamma: t.draw(b"mask", 0),
        }
    }
    pub(crate) fn apply(&self, x: F, y: E) -> E {
        (y - self.v) * (x + self.gamma) * (x - self.z).inverse().expect("non-base challenge")
    }
}
pub(crate) fn transform(t: &mut Challenges, d: Domain, b: usize, values: &mut [E]) -> Result<E> {
    let z = outside(t);
    let sub = Domain::new(d.size() / b, d.offset())?;
    let mut v = E::ZERO;
    for j in 0..4 {
        let limb = values.iter().step_by(b).map(|y| y.0[j]).collect::<Vec<_>>();
        let mut unit = E::ZERO;
        unit.0[j] = F::ONE;
        let coeff = sub.ifft(&limb)?;
        v += unit * coeff.iter().rev().fold(E::ZERO, |a, &x| a * z + x);
    }
    let mask = Mask::bind(t, z, v);
    for (x, y) in d.points().zip(values) {
        *y = mask.apply(x, *y);
    }
    Ok(v)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identity() {
        let d = Domain::new(32, F::new(31)).unwrap();
        let a = E::new([F::ONE, F::ONE, F::ZERO, F::ONE]);
        let mut ys: Vec<_> = d.points().map(|x| a * (x * x) + F::ONE).collect();
        let mut t = Challenges::new(b"test", 3);
        let v = transform(&mut t, d, 4, &mut ys).unwrap();
        let mut replay = Challenges::new(b"test", 3);
        let z = outside(&mut replay);
        assert_eq!(v, a * z * z + F::ONE);
        let m = Mask::bind(&mut replay, z, v);
        for (x, y) in d.points().zip(ys) {
            assert_eq!(y, a * (x + z) * (x + m.gamma));
        }
    }
}
