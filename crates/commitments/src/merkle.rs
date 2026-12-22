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
#[inline]
fn encode(index: usize, row: &[F], buf: &mut [u8; 17]) -> usize {
    buf[1..5].copy_from_slice(&(index as u32).to_le_bytes());
    for (x, dst) in row.iter().zip(buf[5..].as_chunks_mut::<4>().0) {
        dst.copy_from_slice(&x.to_bytes());
    }
    5 + 4 * row.len()
}
/// Experiment 068: rows of up to 16 limbs are encoded into one stack buffer
/// and hashed in one call. The bytes are those `reference_leaf` feeds to the
/// streaming hasher, so the digest is the same. This is the default; the
/// feature `merkle-legacy-leaf` restores the streaming path for rows of more
/// than 3 limbs, which reproduces the 068 baseline.
#[inline]
fn leaf_oneshot(index: usize, row: &[F]) -> Digest {
    let mut buf = [0; 5 + 4 * 16];
    buf[1..5].copy_from_slice(&(index as u32).to_le_bytes());
    for (x, dst) in row.iter().zip(buf[5..].as_chunks_mut::<4>().0) {
        dst.copy_from_slice(&x.to_bytes());
    }
    *blake3::hash(&buf[..5 + 4 * row.len()]).as_bytes()
}
#[inline]
fn leaf(index: usize, row: &[F]) -> Digest {
    if !cfg!(feature = "merkle-legacy-leaf") && row.len() > 3 && row.len() <= 16 {
        return leaf_oneshot(index, row);
    }
    if row.len() > 3 {
        return reference_leaf(index, row);
    }
    let mut buf = [0; 17];
    let len = encode(index, row, &mut buf);
    *blake3::hash(&buf[..len]).as_bytes()
}
#[inline]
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

// Stream a perfect subtree. Absolute indices are part of each leaf.
fn subtree<const W: usize>(base: usize, rows: &[[F; W]]) -> Digest {
    if rows.len() == 1 {
        return leaf(base, &rows[0]);
    }
    let half = rows.len() / 2;
    node(
        subtree(base, &rows[..half]),
        subtree(base + half, &rows[half..]),
    )
}

#[cfg(feature = "research")]
type PathCache = std::sync::Mutex<std::collections::HashMap<(usize, usize), Digest>>;
#[cfg(feature = "research")]
fn planned(n: usize, width: usize) -> Option<usize> {
    let total = 4usize.checked_shl(std::env::var("P2_LOG").ok()?.parse().ok()?)?;
    let slot = match width {
        2 if n == total => 0,
        1 if n == total => 1,
        3 if n < total => 1 + (total / n).ilog2() as usize,
        _ => return None,
    };
    std::env::var("P2_PLAN")
        .ok()?
        .split(',')
        .nth(slot)?
        .parse::<usize>()
        .ok()
        .filter(|b| b.is_power_of_two() && *b <= n)
}
pub struct Tree<const W: usize> {
    rows: Vec<[F; W]>,
    digests: Vec<Digest>,
    block: usize,
    #[cfg(feature = "research")]
    cache: Option<PathCache>,
}
impl<const W: usize> Tree<W> {
    pub fn new(rows: Vec<[F; W]>) -> Result<Self> {
        let n = rows.len();
        if W == 0 || !n.is_power_of_two() || n > 1 << 27 {
            return Err("invalid tree dimensions");
        }
        let block = match crate::study() {
            "gpu" | "gpu1" | "m8" | "m8pool" => 8,
            "gpu256" | "m256" | "m256pool" => 256,
            _ if cfg!(feature = "low-memory") => 256,
            _ if cfg!(feature = "compact") => 8,
            _ => 1,
        }
        .min(n);
        #[cfg(feature = "research")]
        let block = std::env::var("P2_BLOCK")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|b| b.is_power_of_two())
            .unwrap_or(block)
            .min(n);
        #[cfg(feature = "research")]
        let block = planned(n, W).unwrap_or(block);
        #[cfg(feature = "metal")]
        let threshold = if W == 3 {
            std::env::var("P2_FRI")
                .ok()
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(16384)
                .max(128)
        } else {
            16384
        };
        #[cfg(feature = "metal")]
        if W <= 3 && (threshold..=4194304).contains(&n) && crate::metal::active() {
            let digests = crate::metal::dispatch(&rows, block).map_err(|_| "Metal tree failed")?;
            return Ok(Self {
                rows,
                digests,
                block,
                #[cfg(feature = "research")]
                cache: (std::env::var("P2_CACHE").as_deref() == Ok("1")).then(PathCache::default),
            });
        }
        Ok(Self::cpu(rows, block))
    }

    // The kernel screen must always have a CPU oracle, including when
    // STARK_METAL_HELPER is set or checkpoint features are enabled.
    pub(crate) fn cpu(rows: Vec<[F; W]>, block: usize) -> Self {
        let n = rows.len();
        debug_assert!(n.is_power_of_two() && block.is_power_of_two() && block <= n);
        let mut digests = Vec::with_capacity(2 * (n / block) - 1);
        #[cfg(feature = "parallel")]
        if crate::parallel("leaves") && n >= 4096 {
            use rayon::prelude::*;
            rows.par_chunks(block)
                .enumerate()
                .map(|(i, r)| subtree(i * block, r))
                .collect_into_vec(&mut digests);
        }
        if !digests.is_empty() {
            debug_assert_eq!(digests.len(), n / block);
        } else if block == 1 {
            digests.extend(rows.iter().enumerate().map(|(i, row)| leaf(i, row)));
        } else {
            digests.extend(
                rows.chunks_exact(block)
                    .enumerate()
                    .map(|(i, chunk)| subtree(i * block, chunk)),
            );
        }
        let mut offset = 0;
        while digests.len() - offset > 1 {
            let end = digests.len();
            #[cfg(feature = "parallel")]
            if end - offset >= 4096 && crate::parallel("parents") {
                use rayon::prelude::*;
                digests.resize(end + (end - offset) / 2, [0; 32]);
                let (lower, upper) = digests.split_at_mut(end);
                upper
                    .par_iter_mut()
                    .zip(lower[offset..].par_chunks_exact(2))
                    .for_each(|(p, r)| *p = node(r[0], r[1]));
                offset = end;
                continue;
            }
            for j in (offset..end).step_by(2) {
                digests.push(node(digests[j], digests[j + 1]));
            }
            offset = end;
        }
        Self {
            rows,
            digests,
            block,
            #[cfg(feature = "research")]
            cache: (std::env::var("P2_CACHE").as_deref() == Ok("1")).then(PathCache::default),
        }
    }
    #[cfg(feature = "metal")]
    pub(crate) fn digest_bytes(&self) -> Vec<u8> {
        self.digests.as_flattened().to_vec()
    }
    pub fn root(&self) -> Digest {
        *self.digests.last().unwrap()
    }
    pub fn rows(&self) -> &[[F; W]] {
        &self.rows
    }
    pub fn open(&self, mut index: usize) -> Result<Opening<W>> {
        let row = *self.rows.get(index).ok_or("invalid leaf index")?;
        let mut n = self.rows.len();
        let mut path = Vec::with_capacity(n.ilog2() as usize);
        let mut width = 1;
        while width < self.block {
            let sibling = (index ^ 1) * width;
            let compute = || subtree(sibling, &self.rows[sibling..sibling + width]);
            #[cfg(feature = "research")]
            let compute = || match &self.cache {
                Some(cache) => *cache
                    .lock()
                    .expect("cache lock")
                    .entry((sibling, width))
                    .or_insert_with(compute),
                None => compute(),
            };
            path.push(compute());
            index /= 2;
            n /= 2;
            width *= 2;
        }
        let mut offset = 0;
        while n > 1 {
            path.push(self.digests[offset + (index ^ 1)]);
            offset += n;
            n /= 2;
            index /= 2;
        }
        Ok(Opening { row, path })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn oneshot_leaf_equals_reference() {
        let row: Vec<F> = (0..16).map(|i| F::new(u32::MAX - i * 7)).collect();
        for w in 1..=16 {
            for i in [0, 1, 255, 1234567, u32::MAX as usize] {
                assert_eq!(leaf_oneshot(i, &row[..w]), reference_leaf(i, &row[..w]));
            }
        }
    }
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
    fn checkpoint_paths_match_every_full_opening() {
        for n in [1, 2, 16, 512] {
            let rows: Vec<_> = (0..n).map(|i| [F::new(i), F::new(i * i)]).collect();
            let full = Tree::cpu(rows.clone(), 1);
            for block in [2, 8, 16, 256] {
                let tree = Tree::cpu(rows.clone(), block.min(rows.len()));
                assert_eq!(tree.root(), full.root());
                for index in 0..rows.len() {
                    assert_eq!(tree.open(index), full.open(index));
                }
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
pub mod shared;
