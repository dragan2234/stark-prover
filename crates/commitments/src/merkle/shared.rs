//! Canonical frontier. Traverse bottom-up, then left-to-right within a level.
use super::{Digest, F, Result, Tree, leaf, node, subtree};
use std::collections::{BTreeMap, BTreeSet};

pub fn canonical(size: usize, indices: &[usize]) -> Result<Vec<usize>> {
    if !size.is_power_of_two()
        || size > 1 << 27
        || indices.is_empty()
        || indices.iter().any(|&i| i >= size)
    {
        return Err("invalid query positions");
    }
    Ok(indices
        .iter()
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect())
}

impl<const W: usize> Tree<W> {
    /// Positions may contain repeats. Transmit rows in canonical order separately.
    /// Experiment 068 (feature `merkle-stream`): the frontier read level by
    /// level from the stored digests. It builds no path per key and no map per
    /// level, and returns the same hashes in the same order as `frontier_paths`.
    pub fn frontier_streaming(&self, indices: &[usize]) -> Result<Vec<Digest>> {
        let size = self.rows().len();
        let mut current = canonical(size, indices)?;
        let low = self.block.ilog2() as usize;
        let (mut offset, mut count) = (0, size >> low);
        let mut hashes = vec![];
        for level in 0..size.ilog2() as usize {
            let mut parents = Vec::with_capacity(current.len());
            let mut j = 0;
            while j < current.len() {
                let i = current[j];
                if i % 2 == 0 && current.get(j + 1) == Some(&(i + 1)) {
                    j += 1;
                } else {
                    let sibling = i ^ 1;
                    hashes.push(if level < low {
                        let width = 1 << level;
                        let start = sibling * width;
                        subtree(start, &self.rows[start..start + width])
                    } else {
                        self.digests[offset + sibling]
                    });
                }
                parents.push(i / 2);
                j += 1;
            }
            current = parents;
            if level >= low {
                offset += count;
                count /= 2;
            }
        }
        Ok(hashes)
    }
    pub fn frontier(&self, indices: &[usize]) -> Result<Vec<Digest>> {
        if cfg!(feature = "merkle-stream") {
            self.frontier_streaming(indices)
        } else {
            self.frontier_paths(indices)
        }
    }
    /// The frontier collected from one full authentication path per key.
    pub fn frontier_paths(&self, indices: &[usize]) -> Result<Vec<Digest>> {
        let size = self.rows().len();
        let keys = canonical(size, indices)?;
        let mut current = BTreeMap::new();
        for i in keys {
            current.insert(i, self.open(i)?.path);
        }
        let mut hashes = vec![];
        for level in 0..size.ilog2() as usize {
            for (&i, path) in &current {
                if !current.contains_key(&(i ^ 1)) {
                    hashes.push(path[level]);
                }
            }
            // Any descendant supplies the same path above its parent.
            current = current.into_iter().map(|(i, p)| (i / 2, p)).collect();
        }
        Ok(hashes)
    }
}

pub fn verify<const W: usize>(
    root: Digest,
    size: usize,
    indices: &[usize],
    rows: &[[F; W]],
    hashes: &[Digest],
) -> Result<()> {
    if W == 0 || canonical(size, indices)? != indices || rows.len() != indices.len() {
        return Err("noncanonical opening set");
    }
    let mut current = indices
        .iter()
        .zip(rows)
        .map(|(&i, r)| (i, leaf(i, r)))
        .collect::<BTreeMap<_, _>>();
    let mut iter = hashes.iter();
    for _ in 0..size.ilog2() {
        let mut next = BTreeMap::new();
        for (&i, &h) in &current {
            if i % 2 == 1 && current.contains_key(&(i - 1)) {
                continue;
            }
            let other = match current.get(&(i ^ 1)) {
                Some(v) => *v,
                None => *iter.next().ok_or("missing sibling")?,
            };
            next.insert(
                i / 2,
                if i % 2 == 0 {
                    node(h, other)
                } else {
                    node(other, h)
                },
            );
        }
        current = next;
    }
    if iter.next().is_some() || current.get(&0) != Some(&root) {
        return Err("wrong Merkle frontier");
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn streaming_frontier_equals_the_path_frontier() {
        let mut state = 7u64;
        let mut next = move |m: usize| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) as usize % m
        };
        for size in [1usize, 2, 4, 64, 512] {
            let rows: Vec<_> = (0..size).map(|x| [F::new(x as u32), F::ONE]).collect();
            for block in [1, 2, 8, 256] {
                let tree = Tree::cpu(rows.clone(), block.min(size));
                for count in [1, 2, 3, 7, 40] {
                    for _ in 0..20 {
                        let keys: Vec<usize> = (0..count).map(|_| next(size)).collect();
                        assert_eq!(
                            tree.frontier_streaming(&keys).unwrap(),
                            tree.frontier_paths(&keys).unwrap(),
                            "size {size} block {block} keys {keys:?}"
                        );
                    }
                }
                let all: Vec<usize> = (0..size).collect();
                assert_eq!(
                    tree.frontier_streaming(&all).unwrap(),
                    tree.frontier_paths(&all).unwrap()
                );
            }
        }
        assert!(
            Tree::cpu(vec![[F::ONE]; 4], 1)
                .frontier_streaming(&[])
                .is_err()
        );
        assert!(
            Tree::cpu(vec![[F::ONE]; 4], 1)
                .frontier_streaming(&[4])
                .is_err()
        );
    }

    #[test]
    fn checkpoints() {
        let rows: Vec<_> = (0..64).map(|x| [F::new(x)]).collect();
        let tree = Tree::cpu(rows.clone(), 1);
        let keys = canonical(64, &[31, 4, 3, 3, 4, 5, 0]).unwrap();
        let values: Vec<_> = keys.iter().map(|&i| rows[i]).collect();
        let hashes = tree.frontier(&keys).unwrap();
        for stride in [1, 2, 8, 64] {
            let other = Tree::cpu(rows.clone(), stride);
            assert_eq!(other.root(), tree.root());
            assert_eq!(other.frontier(&[31, 4, 3, 3, 4, 5, 0]).unwrap(), hashes);
            verify(tree.root(), 64, &keys, &values, &hashes).unwrap();
        }
        let mut bad = hashes.clone();
        bad.push([0; 32]);
        assert!(verify(tree.root(), 64, &keys, &values, &bad).is_err());
        let mut bad = keys.clone();
        bad.swap(0, 1);
        assert!(verify(tree.root(), 64, &bad, &values, &hashes).is_err());
        assert!(verify(tree.root(), 64, &keys, &values, &hashes[1..]).is_err());
        let all = (0..64).collect::<Vec<_>>();
        assert!(tree.frontier(&all).unwrap().is_empty());
        verify(tree.root(), 64, &all, &rows, &[]).unwrap();
    }
}
