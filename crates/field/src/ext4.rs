//! Polynomial basis, low coefficient first, u^4 = 11.
use crate::BabyBear as F;
use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BabyBearExt4(pub [F; 4]);
type E = BabyBearExt4;

impl E {
    pub const ZERO: Self = Self([F::ZERO; 4]);
    pub const ONE: Self = Self([F::ONE, F::ZERO, F::ZERO, F::ZERO]);
    pub const fn new(c: [F; 4]) -> Self {
        Self(c)
    }
    pub fn square(self) -> Self {
        self * self
    }
    pub fn pow(mut self, mut e: u128) -> Self {
        let mut r = Self::ONE;
        while e != 0 {
            if e & 1 != 0 {
                r *= self;
            }
            self = self.square();
            e >>= 1;
        }
        r
    }
    pub fn frobenius(self) -> Self {
        let [a, b, c, d] = self.0;
        let l = F::new(1728404513);
        Self([a, b * l, -c, -d * l])
    }
    pub fn inverse(self) -> Option<Self> {
        let a = self.frobenius();
        let b = a.frobenius();
        let numerator = a * b * b.frobenius();
        let norm = self * numerator;
        debug_assert_eq!(norm, Self::from(norm.0[0]));
        Some(numerator * norm.0[0].inverse()?)
    }
    pub fn to_bytes(self) -> [u8; 16] {
        let mut b = [0; 16];
        for (x, c) in self.0.iter().zip(b.as_chunks_mut::<4>().0) {
            *c = x.to_bytes();
        }
        b
    }
    pub fn from_bytes(bytes: [u8; 16]) -> Option<Self> {
        let mut v = Self::ZERO;
        for (x, b) in v.0.iter_mut().zip(bytes.as_chunks::<4>().0) {
            *x = F::from_bytes(*b)?;
        }
        Some(v)
    }
}
impl From<F> for E {
    fn from(x: F) -> Self {
        Self([x, F::ZERO, F::ZERO, F::ZERO])
    }
}
impl Add for E {
    type Output = Self;
    fn add(self, r: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] + r.0[i]))
    }
}
impl Sub for E {
    type Output = Self;
    fn sub(self, r: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] - r.0[i]))
    }
}
impl Neg for E {
    type Output = Self;
    fn neg(self) -> Self {
        Self(self.0.map(|x| -x))
    }
}
impl Mul for E {
    type Output = Self;
    fn mul(self, r: Self) -> Self {
        let [a, b, c, d] = self.0;
        let [e, f, g, h] = r.0;
        let k = F::new(11);
        Self([
            a * e + k * (b * h + c * g + d * f),
            a * f + b * e + k * (c * h + d * g),
            a * g + b * f + c * e + k * d * h,
            a * h + b * g + c * f + d * e,
        ])
    }
}
impl Mul<F> for E {
    type Output = E;
    fn mul(self, r: F) -> E {
        Self(self.0.map(|x| x * r))
    }
}
impl Mul<E> for F {
    type Output = E;
    fn mul(self, r: E) -> E {
        r * self
    }
}
macro_rules! mixed{($tr:ident,$method:ident,$op:tt)=>{
impl $tr<F> for E{type Output=E;fn $method(self,r:F)->E{self $op E::from(r)}}
impl $tr<E> for F{type Output=E;fn $method(self,r:E)->E{E::from(self) $op r}}
}}
mixed!(Add,add,+);
mixed!(Sub,sub,-);
impl AddAssign for E {
    fn add_assign(&mut self, r: E) {
        *self = *self + r;
    }
}
impl SubAssign for E {
    fn sub_assign(&mut self, r: E) {
        *self = *self - r;
    }
}
impl MulAssign for E {
    fn mul_assign(&mut self, r: E) {
        *self = *self * r;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MODULUS as P;
    #[test]
    fn quartic() {
        let x = F::new(11);
        assert_eq!(x.pow((P - 1) / 2), -F::ONE);
        assert_eq!(x.pow((P - 1) / 4), F::new(1728404513));
        let u = E::new([F::ZERO, F::ONE, F::ZERO, F::ZERO]);
        assert_eq!(u.pow(4), E::from(x));
        assert_eq!(E::ZERO.inverse(), None);
        for j in 0..4 {
            let mut b = [0; 16];
            b[4 * j..4 * j + 4].copy_from_slice(&P.to_le_bytes());
            assert!(E::from_bytes(b).is_none());
        }
    }
    #[test]
    fn laws() {
        let mut seed = 15u64;
        let mut draw = || {
            E::new(std::array::from_fn(|_| {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                F::new((seed >> 32) as u32)
            }))
        };
        for _ in 0..512 {
            let (a, b, c) = (draw(), draw(), draw());
            let mut v = [F::ZERO; 7];
            for i in 0..4 {
                for j in 0..4 {
                    v[i + j] += a.0[i] * b.0[j];
                }
            }
            for i in (4..7).rev() {
                v[i - 4] += v[i] * F::new(11);
            }
            assert_eq!(a * b, E::new(v[..4].try_into().unwrap()));
            assert_eq!((a + b) + c, a + (b + c));
            assert_eq!((a * b) * c, a * (b * c));
            assert_eq!(a * b, b * a);
            assert_eq!(a * (b + c), a * b + a * c);
            assert_eq!(a + (-a), E::ZERO);
            assert_eq!(a * a.inverse().unwrap(), E::ONE);
            assert_eq!(a.pow((P as u128).pow(4) - 2), a.inverse().unwrap());
            assert_eq!(a.pow(P as u128), a.frobenius());
            assert_eq!(a.frobenius().frobenius().frobenius().frobenius(), a);
            assert_eq!(a * b.0[0], a * E::from(b.0[0]));
            assert_eq!(a + b.0[0] - b.0[0], a);
            assert_eq!(E::from_bytes(a.to_bytes()), Some(a));
        }
    }
}
