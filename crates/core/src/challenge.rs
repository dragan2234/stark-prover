//! Phase 4 transcript. Purpose, position and data are separate framed inputs.
use crate::{BabyBearExt4 as E, transcript::Transcript};

pub struct Challenges(Transcript);
impl Challenges {
    pub fn new(kind: &[u8], version: u8) -> Self {
        let mut t = Transcript::new(b"stark-prover/phase4/quartic");
        t.absorb(1, kind);
        t.absorb(2, &[version]);
        Self(t)
    }
    pub fn bind(&mut self, label: &[u8], round: usize, data: &[u8]) {
        self.0.absorb(3, label);
        self.0.absorb(4, &(round as u64).to_le_bytes());
        self.0.absorb(5, data);
    }
    pub fn draw(&mut self, label: &[u8], round: usize) -> E {
        self.bind(label, round, &[]);
        E::new(std::array::from_fn(|_| self.0.field()))
    }
    pub fn query(&mut self, i: usize, size: usize) -> usize {
        self.bind(b"query", i, &(size as u64).to_le_bytes());
        self.0.index(size)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vector() {
        let run = |k: &[u8], v, r, label: &[u8]| {
            let mut t = Challenges::new(k, v);
            t.bind(b"statement", 0, b"abc");
            (t.draw(label, r).to_bytes(), t.query(0, 256))
        };
        let a = run(b"fib", 2, 0, b"fold");
        assert_eq!(
            a,
            (
                [
                    84, 188, 233, 1, 55, 85, 159, 5, 163, 2, 153, 46, 189, 27, 136, 52
                ],
                104
            )
        );
        assert_eq!(a, run(b"fib", 2, 0, b"fold"));
        for b in [
            run(b"vm", 2, 0, b"fold"),
            run(b"fib", 3, 0, b"fold"),
            run(b"fib", 2, 1, b"fold"),
            run(b"fib", 2, 0, b"air"),
        ] {
            assert_ne!(a, b);
        }
    }
}
