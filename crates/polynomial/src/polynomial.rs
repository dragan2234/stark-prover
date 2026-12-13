use crate::field::BabyBear;

/// Dense coefficients in ascending degree order, starting with the constant.
pub struct Polynomial {
    coefficients: Vec<BabyBear>,
}
impl Polynomial {
    pub fn new(coefficients: Vec<BabyBear>) -> Self {
        Self { coefficients }
    }

    pub fn coefficients(&self) -> &[BabyBear] {
        &self.coefficients
    }

    /// Horner's method starts at the highest degree. An empty sum is zero.
    pub fn evaluate(&self, x: BabyBear) -> BabyBear {
        let mut result = BabyBear::new(0);

        for &coeff in self.coefficients.iter().rev() {
            result = result * x + coeff;
        }

        result
    }
}

use crate::{BabyBear as F, Domain, Result};
impl Polynomial {
    pub fn degree(&self) -> Option<usize> {
        self.coefficients.iter().rposition(|&x| x != F::ZERO)
    }
    pub fn interpolate(domain: Domain, values: &[F]) -> Result<Self> {
        Ok(Self::new(domain.ifft(values)?))
    }
    pub fn add(&self, rhs: &Self) -> Self {
        let mut c = self.coefficients.clone();
        c.resize(c.len().max(rhs.coefficients.len()), F::ZERO);
        for (x, &y) in c.iter_mut().zip(&rhs.coefficients) {
            *x += y;
        }
        Self::new(c)
    }
    pub fn scale(&self, k: F) -> Self {
        Self::new(self.coefficients.iter().map(|&x| x * k).collect())
    }
    pub fn sub(&self, rhs: &Self) -> Self {
        self.add(&rhs.scale(-F::ONE))
    }
    pub fn mul(&self, rhs: &Self) -> Result<Self> {
        let (Some(a), Some(b)) = (self.degree(), rhs.degree()) else {
            return Ok(Self::new(vec![]));
        };
        let len = a.checked_add(b + 1).ok_or("product overflow")?;
        let mut c = Vec::new();
        c.try_reserve_exact(len).map_err(|_| "product too large")?;
        c.resize(len, F::ZERO);
        for i in 0..=a {
            for j in 0..=b {
                c[i + j] += self.coefficients[i] * rhs.coefficients[j];
            }
        }
        Ok(Self::new(c))
    }
    pub fn div_rem(&self, rhs: &Self) -> Result<(Self, Self)> {
        let d = rhs.degree().ok_or("division by zero polynomial")?;
        let inverse = rhs.coefficients[d].inverse().unwrap();
        let mut r = self.coefficients.clone();
        let mut q = vec![F::ZERO; r.len().saturating_sub(d)];
        for i in (0..q.len()).rev() {
            q[i] = r[i + d] * inverse;
            for j in 0..=d {
                r[i + j] -= q[i] * rhs.coefficients[j];
            }
        }
        r.truncate(d);
        Ok((Self::new(q), Self::new(r)))
    }
    pub fn exact_div(&self, rhs: &Self) -> Result<Self> {
        let (q, r) = self.div_rem(rhs)?;
        if r.degree().is_some() {
            return Err("nonzero remainder");
        }
        Ok(q)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant() {
        let p = Polynomial::new(vec![BabyBear::new(7)]);
        assert_eq!(p.evaluate(BabyBear::new(4)), BabyBear::new(7));
    }

    #[test]
    fn zero() {
        let p = Polynomial::new(vec![BabyBear::new(0); 3]);
        assert_eq!(p.evaluate(BabyBear::new(4)), BabyBear::new(0));
    }

    #[test]
    fn empty() {
        let p = Polynomial::new(vec![]);
        assert_eq!(p.evaluate(BabyBear::new(4)), BabyBear::new(0));
    }

    #[test]
    fn quadratic_in_ascending_order() {
        let coefficients = [3, 2, 5].map(BabyBear::new);
        let p = Polynomial::new(coefficients.to_vec());
        assert_eq!(p.coefficients(), coefficients);
        assert_eq!(p.evaluate(BabyBear::new(0)), BabyBear::new(3));
        assert_eq!(p.evaluate(BabyBear::new(1)), BabyBear::new(10));
        assert_eq!(p.evaluate(BabyBear::new(4)), BabyBear::new(91));
    }
}
