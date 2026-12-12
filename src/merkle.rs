use crate::{BabyBear as F, Result};
pub type Digest = [u8; 32];

fn reference_leaf(index: usize, row: &[F]) -> Digest {
    let mut h = blake3::Hasher::new();
    h.update(&[0]).update(&(index as u32).to_le_bytes());
    for x in row {
        h.update(&x.to_bytes());
    }
    *h.finalize().as_bytes()
}
fn encode(index: usize, row: &[F], buf: &mut [u8; 17]) -> usize {
    buf[1..5].copy_from_slice(&(index as u32).to_le_bytes());
    for (x, dst) in row.iter().zip(buf[5..].chunks_exact_mut(4)) {
        dst.copy_from_slice(&x.to_bytes());
    }
    5 + 4 * row.len()
}
fn leaf(index: usize, row: &[F]) -> Digest {
    if row.len() > 3 {
        return reference_leaf(index, row);
    }
    let mut buf = [0; 17];
    let len = encode(index, row, &mut buf);
    *blake3::hash(&buf[..len]).as_bytes()
}
fn node(left: Digest, right: Digest) -> Digest {
    let mut input = [1; 65];
    input[1..33].copy_from_slice(&left);
    input[33..].copy_from_slice(&right);
    *blake3::hash(&input).as_bytes()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opening<const W: usize> {
    pub row: [F; W],
    pub path: Vec<Digest>,
}
impl<const W: usize> Opening<W> {
    pub fn verify(&self, root: Digest, size: usize, mut index: usize) -> Result<()> {
        if !size.is_power_of_two()
            || size > 1 << 27
            || index >= size
            || W == 0
            || self.path.len() != size.ilog2() as usize
        {
            return Err("invalid opening dimensions");
        }
        let mut hash = leaf(index, &self.row);
        for &sibling in &self.path {
            hash = if index & 1 == 0 {
                node(hash, sibling)
            } else {
                node(sibling, hash)
            };
            index /= 2;
        }
        if hash != root {
            return Err("Merkle root mismatch");
        }
        Ok(())
    }
}

pub struct Tree<const W: usize> {
    rows: Vec<[F; W]>,
    levels: Vec<Vec<Digest>>,
}
impl<const W: usize> Tree<W> {
    pub fn new(rows: Vec<[F; W]>) -> Result<Self> {
        let n = rows.len();
        if W == 0 || !n.is_power_of_two() || n > 1 << 27 {
            return Err("invalid tree dimensions");
        }
        let mode = crate::study();
        let start = std::time::Instant::now();
        let mut scratch = [0; 17];
        let flat = matches!(mode, "flat" | "combined");
        let mut leaves = Vec::with_capacity(if flat { 2 * n - 1 } else { n });
        for (i, row) in rows.iter().enumerate() {
            let digest = match mode {
                "base" | "flat" | "profile" => reference_leaf(i, row),
                "fixed" if W <= 3 => {
                    let mut buf = [0; 17];
                    let len = encode(i, row, &mut buf);
                    let mut h = blake3::Hasher::new();
                    h.update(&buf[..len]);
                    *h.finalize().as_bytes()
                }
                "reuse" if W <= 3 => {
                    let len = encode(i, row, &mut scratch);
                    let mut h = blake3::Hasher::new();
                    h.update(&scratch[..len]);
                    *h.finalize().as_bytes()
                }
                _ => leaf(i, row),
            };
            leaves.push(digest);
        }
        let leaf_ns = start.elapsed().as_nanos();
        let start = std::time::Instant::now();
        if flat {
            let mut offset = 0;
            while leaves.len() - offset > 1 {
                let end = leaves.len();
                for j in (offset..end).step_by(2) {
                    leaves.push(node(leaves[j], leaves[j + 1]));
                }
                offset = end;
            }
        }
        let mut levels = vec![leaves];
        while !flat && levels.last().unwrap().len() > 1 {
            levels.push(
                levels
                    .last()
                    .unwrap()
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|p| node(p[0], p[1]))
                    .collect(),
            );
        }
        if mode == "profile" && W <= 3 {
            let internal = start.elapsed().as_nanos();
            let start = std::time::Instant::now();
            for (i, row) in rows.iter().enumerate() {
                encode(i, row, &mut scratch);
                std::hint::black_box(&scratch);
            }
            let encode_ns = start.elapsed().as_nanos();
            let start = std::time::Instant::now();
            std::hint::black_box(rows.clone());
            let copy_ns = start.elapsed().as_nanos();
            let start = std::time::Instant::now();
            std::hint::black_box(Vec::<Digest>::with_capacity(n));
            let alloc = start.elapsed().as_nanos();
            let tree = Self { rows, levels };
            let start = std::time::Instant::now();
            for i in 0..1024 {
                std::hint::black_box(tree.open(i % n)?);
            }
            eprintln!(
                "PROFILE,{W},{n},{leaf_ns},{internal},{encode_ns},{copy_ns},{alloc},{}",
                start.elapsed().as_nanos()
            );
            return Ok(tree);
        }
        Ok(Self { rows, levels })
    }
    pub fn root(&self) -> Digest {
        *self.levels.last().unwrap().last().unwrap()
    }
    pub fn rows(&self) -> &[[F; W]] {
        &self.rows
    }
    pub fn open(&self, mut index: usize) -> Result<Opening<W>> {
        let row = *self.rows.get(index).ok_or("invalid leaf index")?;
        let mut path = Vec::with_capacity(self.levels.len() - 1);
        if self.levels.len() == 1 {
            let mut offset = 0;
            let mut n = self.rows.len();
            while n > 1 {
                path.push(self.levels[0][offset + (index ^ 1)]);
                index /= 2;
                offset += n;
                n /= 2;
            }
        }
        for level in &self.levels[..self.levels.len() - 1] {
            path.push(level[index ^ 1]);
            index /= 2;
        }
        Ok(Opening { row, path })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canonical_leaf() {
        let row = [F::new(u32::MAX), F::ZERO, F::ONE, F::new(42)];
        for w in 1..=4 {
            for i in [0, 1, 256, 1234567] {
                assert_eq!(leaf(i, &row[..w]), reference_leaf(i, &row[..w]));
            }
        }
    }
    #[test]
    fn paths() {
        for n in [1, 2, 4, 32] {
            let tree = Tree::new(vec![[F::ONE, F::ZERO]; n]).unwrap();
            if n == 1 {
                assert_eq!(
                    tree.root(),
                    *blake3::hash(&[0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0]).as_bytes()
                );
            }
            for i in 0..n {
                let mut p = tree.open(i).unwrap();
                p.verify(tree.root(), n, i).unwrap();
                assert!(p.verify(tree.root(), n, i ^ 1).is_err());
                p.row[0] += F::ONE;
                assert!(p.verify(tree.root(), n, i).is_err());
            }
        }
    }
}
