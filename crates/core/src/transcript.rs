use crate::{BabyBear as F, merkle::Digest};
pub struct Transcript(Digest);
impl Transcript {
    pub fn new(label: &[u8]) -> Self {
        let mut t = Self([0; 32]);
        t.absorb(0, label);
        t
    }
    pub fn absorb(&mut self, tag: u8, data: &[u8]) {
        let mut h = blake3::Hasher::new();
        h.update(&self.0)
            .update(&[tag])
            .update(&(data.len() as u64).to_le_bytes())
            .update(data);
        self.0 = *h.finalize().as_bytes();
    }
    fn draw(&mut self, tag: u8) -> [u8; 4] {
        self.absorb(tag, &[]);
        self.0[..4].try_into().unwrap()
    }
    pub fn field(&mut self) -> F {
        loop {
            if let Some(x) = F::from_bytes(self.draw(7)) {
                return x;
            }
        }
    }
    pub fn index(&mut self, size: usize) -> usize {
        assert!(size.is_power_of_two() && size <= 1 << 27);
        u32::from_le_bytes(self.draw(8)) as usize & (size - 1)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replay() {
        let sample = |label: &[u8], tag| {
            let mut t = Transcript::new(label);
            t.absorb(tag, b"ab");
            (t.field(), t.index(64), t.field())
        };
        assert_eq!(sample(b"a", 3), sample(b"a", 3));
        assert_ne!(sample(b"a", 3), sample(b"a", 4));
        assert_ne!(sample(b"a", 3), sample(b"b", 3));
    }
}
