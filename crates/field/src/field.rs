use std::ops::{Add, Mul, Sub};

// Enabled by the core operation-count test. Keep disabled for timing runs.
#[cfg(feature = "operation-counts")]
#[doc(hidden)]
pub mod counts {
    use std::cell::Cell;
    thread_local! {
        pub static MULTIPLIES: Cell<u64> = const { Cell::new(0) };
        pub static POWERS: Cell<u64> = const { Cell::new(0) };
        pub static INVERSES: Cell<u64> = const { Cell::new(0) };
    }
    pub fn take() -> (u64, u64, u64) {
        let inversions = INVERSES.replace(0);
        (
            POWERS.replace(0) - inversions,
            inversions,
            MULTIPLIES.replace(0),
        )
    }
}

/// Since p - 1 = 15 * 2^27, the multiplicative group has roots of
/// every power-of-two order up to 2^27, but none of order 2^28.
pub const MODULUS: u32 = 2_013_265_921;
pub const GENERATOR: u32 = 31;
const MAX_ROOT_ORDER: usize = 1 << 27;

/// The private residue is always in 0..MODULUS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BabyBear(u32);
#[cfg(feature = "research")]
impl BabyBear {
    #[doc(hidden)]
    pub fn mont_constant(self) -> Self {
        self * Self(268435454)
    }
    #[inline(always)]
    #[doc(hidden)]
    pub fn mul_constant(self, w: Self) -> Self {
        let z = self.0 as u64 * w.0 as u64;
        let q = (z as u32).wrapping_mul(2013265919);
        let a = ((z + q as u64 * MODULUS as u64) >> 32) as u32;
        Self(if a >= MODULUS { a - MODULUS } else { a })
    }
}
impl BabyBear {
    #[inline]
    pub fn new(value: u32) -> Self {
        Self(value % MODULUS)
    }

    #[inline]
    pub fn pow(self, mut exp: u32) -> Self {
        #[cfg(feature = "operation-counts")]
        counts::POWERS.set(counts::POWERS.get() + 1);
        let mut result = Self(1);
        let mut base = self;

        while exp > 0 {
            if exp & 1 == 1 {
                result *= base;
            }

            base = base * base;
            exp >>= 1;
        }

        result
    }

    /// Fermat's little theorem gives a^(p-1) = 1 for nonzero a.
    #[inline]
    pub fn inverse(self) -> Option<Self> {
        if self.0 == 0 {
            return None;
        }

        #[cfg(feature = "operation-counts")]
        counts::INVERSES.set(counts::INVERSES.get() + 1);
        Some(self.pow(MODULUS - 2))
    }

    /// Montgomery's trick, in place. An empty batch succeeds. A zero anywhere
    /// returns None without changing values. Scratch can be reused across calls.
    #[inline]
    pub fn batch_inverse(values: &mut [Self], scratch: &mut Vec<Self>) -> Option<()> {
        scratch.clear();
        let Some((first, rest)) = values.split_first_mut() else {
            return Some(());
        };
        let mut product = *first;
        for &value in rest.iter() {
            scratch.push(product);
            product *= value;
        }
        // The total product is zero exactly when some input is zero.
        let mut inverse = product.inverse()?;
        for (value, &prefix) in rest.iter_mut().zip(scratch.iter()).rev() {
            // inverse = 1 / (prefix * value) at the start of each step.
            let original = *value;
            *value = prefix * inverse;
            inverse *= original;
        }
        *first = inverse;
        Some(())
    }

    /// Returns a primitive n-th root of unity.
    ///
    /// # Panics
    /// Panics unless n is a power of two between 1 and 2^27 inclusive.
    pub fn root_of_unity(n: usize) -> Self {
        assert!(
            n.is_power_of_two(),
            "domain size must be a nonzero power of two"
        );
        assert!(n <= MAX_ROOT_ORDER, "domain size exceeds 2^27");

        Self::new(GENERATOR).pow((MODULUS - 1) / n as u32)
    }
}

impl Add for BabyBear {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self {
        // Even twice the largest residue fits in u32.
        let sum = self.0 + rhs.0;

        if sum >= MODULUS {
            Self(sum - MODULUS)
        } else {
            Self(sum)
        }
    }
}

impl Mul for BabyBear {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Self) -> Self {
        #[cfg(feature = "operation-counts")]
        counts::MULTIPLIES.set(counts::MULTIPLIES.get() + 1);
        let product = self.0 as u64 * rhs.0 as u64;

        // Barrett reduction. Truncating the reciprocal loses less than
        // product / 2^64 < 1 in the quotient, so at most one correction.
        #[cfg(target_arch = "aarch64")]
        {
            const RECIPROCAL: u128 = (1u128 << 64) / MODULUS as u128;
            let q = ((product as u128 * RECIPROCAL) >> 64) as u64;
            let r = (product - q * MODULUS as u64) as u32;
            Self(if r >= MODULUS { r - MODULUS } else { r })
        }
        #[cfg(not(target_arch = "aarch64"))]
        Self((product % MODULUS as u64) as u32)
    }
}

impl Sub for BabyBear {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self {
        if self.0 >= rhs.0 {
            Self(self.0 - rhs.0)
        } else {
            Self(self.0 + MODULUS - rhs.0)
        }
    }
}

impl BabyBear {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(1);
    #[inline]
    pub fn to_bytes(self) -> [u8; 4] {
        self.0.to_le_bytes()
    }
    #[inline]
    pub fn from_bytes(bytes: [u8; 4]) -> Option<Self> {
        let x = u32::from_le_bytes(bytes);
        (x < MODULUS).then_some(Self(x))
    }
}
impl std::ops::AddAssign for BabyBear {
    #[inline]
    fn add_assign(&mut self, b: Self) {
        *self = *self + b
    }
}
impl std::ops::SubAssign for BabyBear {
    #[inline]
    fn sub_assign(&mut self, b: Self) {
        *self = *self - b
    }
}
impl std::ops::MulAssign for BabyBear {
    #[inline]
    fn mul_assign(&mut self, b: Self) {
        *self = *self * b
    }
}
impl std::ops::Neg for BabyBear {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::ZERO - self
    }
}
impl std::fmt::Display for BabyBear {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inverse() {
        let a = BabyBear::new(123456);
        let inv = a.inverse().unwrap();

        assert_eq!(a * inv, BabyBear::new(1));
    }

    #[test]
    fn test_add() {
        let a = BabyBear::new(MODULUS - 1);
        let b = BabyBear::new(1);

        assert_eq!(a + b, BabyBear::new(0));
    }

    #[test]
    fn test_sub() {
        let a = BabyBear::new(0);
        let b = BabyBear::new(1);

        assert_eq!(a - b, BabyBear::new(MODULUS - 1));
    }

    #[test]
    fn test_mul() {
        let a = BabyBear::new(MODULUS - 1);

        assert_eq!(a * a, BabyBear::new(1));
    }

    #[test]
    fn test_inverse_zero() {
        assert_eq!(BabyBear::new(0).inverse(), None);
    }

    #[test]
    fn fermats_little_theorem() {
        let a = BabyBear::new(123);

        assert_eq!(a.pow(MODULUS - 1), BabyBear::new(1));
    }

    #[test]
    fn canonical_reduction() {
        assert_eq!(BabyBear::new(MODULUS).0, 0);
        assert_eq!(BabyBear::new(MODULUS + 7).0, 7);
        assert_eq!(BabyBear::new(u32::MAX).0, u32::MAX - 2 * MODULUS);
    }

    #[test]
    fn powers_by_squaring() {
        let a = BabyBear::new(3);
        assert_eq!(a.pow(0), BabyBear::new(1));
        assert_eq!(a.pow(1), a);
        assert_eq!(a.pow(5), BabyBear::new(243));
    }

    #[test]
    fn arithmetic_identities() {
        let zero = BabyBear::new(0);
        let one = BabyBear::new(1);
        let b = BabyBear::new(MODULUS - 2);
        let c = BabyBear::new(12345);
        for a in [zero, one, c, b, BabyBear::new(MODULUS - 1)] {
            assert_eq!(a + zero, a);
            assert_eq!(a * one, a);
            assert_eq!(a * zero, zero);
            assert_eq!((a + b) - b, a);
            assert_eq!((a + b) + c, a + (b + c));
            assert_eq!((a * b) * c, a * (b * c));
            assert_eq!(a * (b + c), a * b + a * c);
        }
    }

    #[test]
    fn exact_root_orders_through_maximum() {
        let one = BabyBear::new(1);
        for log_n in 0..=27 {
            let n = 1usize << log_n;
            let omega = BabyBear::root_of_unity(n);
            assert_eq!(omega.pow(n as u32), one);
            if n > 1 {
                let halfway = omega.pow((n / 2) as u32);
                assert_ne!(halfway, one);
                assert_eq!(halfway, BabyBear::new(MODULUS - 1));
            }
        }
    }

    #[test]
    #[should_panic(expected = "nonzero power of two")]
    fn rejects_zero_order() {
        BabyBear::root_of_unity(0);
    }

    #[test]
    #[should_panic(expected = "nonzero power of two")]
    fn rejects_non_binary_order() {
        BabyBear::root_of_unity(3);
    }

    #[test]
    #[should_panic(expected = "exceeds 2^27")]
    fn rejects_oversized_order() {
        BabyBear::root_of_unity(1 << 28);
    }
}

#[test]
fn differential_products() {
    for i in 0..10000u32 {
        let a = i.wrapping_mul(1234567891) % MODULUS;
        let b = MODULUS - 1 - i;
        assert_eq!(
            u32::from_le_bytes((BabyBear::new(a) * BabyBear::new(b)).to_bytes()) as u64,
            a as u64 * b as u64 % MODULUS as u64
        );
    }
}
