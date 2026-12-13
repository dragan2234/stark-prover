//! Research protocol 2. Independent pairs, fixed 4x coset and base-field FRI.
//! Typed verification only. This module is independent of the Fibonacci wire API.
use crate::{
    BabyBear as F, Result, StarkConfig, StarkProof, fri,
    merkle::{Digest, Tree},
    transcript::Transcript,
};
use std::time::{Duration, Instant};
pub type Pair = [F; 2];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    Fibonacci,
    Quadratic,
}
impl Rule {
    pub fn degree(self) -> usize {
        if self == Self::Quadratic { 2 } else { 1 }
    }
    pub fn step(self, [a, b]: Pair) -> Pair {
        match self {
            Self::Fibonacci => [b, a + b],
            Self::Quadratic => [a * a + b, a],
        }
    }
    pub fn constraints(self, x: Pair, next: Pair) -> Pair {
        let y = self.step(x);
        [next[0] - y[0], next[1] - y[1]]
    }
}
#[derive(Clone)]
pub struct Statement {
    pub rule: Rule,
    pub height: usize,
    pub endpoints: Vec<[Pair; 2]>,
}
impl Statement {
    pub fn width(&self) -> usize {
        2 * self.endpoints.len()
    }
    pub fn quotient_degree(&self) -> Result<usize> {
        self.config()?;
        Ok(((self.rule.degree() - 1) * (self.height - 1)).max(self.height - 2))
    }
    fn config(&self) -> Result<StarkConfig> {
        if !(1..=64).contains(&self.endpoints.len()) {
            return Err("pair count");
        }
        let c = StarkConfig::default();
        c.domain(self.height)?;
        Ok(c)
    }
}
pub struct Witness(Vec<Vec<Pair>>);
impl Witness {
    pub fn generate(rule: Rule, height: usize, instances: usize) -> Result<(Statement, Self)> {
        let mut public = Statement {
            height,
            rule,
            endpoints: vec![],
        };
        if !(1..=64).contains(&instances) {
            return Err("pair count");
        }
        StarkConfig::default().domain(height)?;
        let mut pairs = Vec::new();
        for j in 1..=instances {
            let first = [F::new(j as u32), F::ONE];
            let rows: Vec<_> = std::iter::successors(Some(first), |&r| Some(rule.step(r)))
                .take(height)
                .collect();
            public.endpoints.push([first, rows[height - 1]]);
            pairs.push(rows);
        }
        Ok((public, Self(pairs)))
    }
}
#[derive(Default)]
pub struct Profile {
    pub lde: Duration,
    pub commit: Duration,
    pub composition: Duration,
    pub fri: Duration,
    pub open: Duration,
}
#[derive(Clone)]
pub struct Proof {
    pub roots: Vec<Digest>,
    pub inner: StarkProof,
}
impl Proof {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = b"AIR2".to_vec();
        bytes.extend((self.roots.len() as u32).to_le_bytes());
        bytes.extend(self.roots.as_flattened());
        bytes.extend(self.inner.to_bytes());
        bytes
    }
}
struct Coins {
    alpha: [F; 6],
    mix: F,
}
fn challenges(p: &Statement, roots: &[Digest]) -> (Transcript, Vec<Coins>) {
    let mut t = Transcript::new(b"pair-air-v2-fixed-4x-32q-16");
    t.absorb(
        1,
        &[p.rule.degree() as u32, p.height as u32, p.width() as u32]
            .map(u32::to_le_bytes)
            .concat(),
    );
    for e in &p.endpoints {
        t.absorb(
            2,
            &e.iter()
                .flatten()
                .flat_map(|x| x.to_bytes())
                .collect::<Vec<_>>(),
        );
    }
    for r in roots {
        t.absorb(3, r);
    }
    let coins = roots
        .iter()
        .map(|_| Coins {
            alpha: std::array::from_fn(|_| t.field()),
            mix: t.field(),
        })
        .collect();
    (t, coins)
}
fn combine(
    p: &Statement,
    coins: &[Coins],
    rows: impl Iterator<Item = (Pair, Pair)>,
    factors: [F; 3],
) -> (Pair, [F; 1]) {
    let mut mix = [F::ZERO; 2];
    let mut sum = F::ZERO;
    for (((row, next), e), c) in rows.zip(&p.endpoints).zip(coins) {
        let trans = p.rule.constraints(row, next);
        for k in 0..2 {
            mix[k] += row[k] * c.mix;
            sum += c.alpha[k] * trans[k] * factors[0]
                + c.alpha[k + 2] * (row[k] - e[0][k]) * factors[1]
                + c.alpha[k + 4] * (row[k] - e[1][k]) * factors[2];
        }
    }
    (mix, [sum])
}
pub fn prove(p: &Statement, w: &Witness) -> Result<(Proof, Profile)> {
    let c = p.config()?;
    let d = c.domain(p.height)?;
    let n = d.size();
    if w.0.len() != p.endpoints.len() {
        return Err("witness width");
    }
    let mut stats = Profile::default();
    let mut trees = Vec::new();
    for (rows, e) in w.0.iter().zip(&p.endpoints) {
        if rows.len() != p.height
            || [rows[0], rows[p.height - 1]] != *e
            || rows.windows(2).any(|s| p.rule.step(s[0]) != s[1])
        {
            return Err("invalid trace");
        }
        let t = Instant::now();
        let columns = std::array::from_fn(|j| rows.iter().map(|r| r[j]).collect());
        let (values, _) = crate::domain::trace_lde(d, &columns, crate::fft::DEFAULT_FFT);
        stats.lde += t.elapsed();
        let t = Instant::now();
        trees.push(Tree::new(values)?);
        stats.commit += t.elapsed();
    }
    let t = Instant::now();
    let roots: Vec<_> = trees.iter().map(Tree::root).collect();
    let (mut transcript, coins) = challenges(p, &roots);
    let last = F::root_of_unity(p.height).inverse().unwrap();
    let periodic: Vec<_> = d
        .points()
        .take(c.blowup)
        .map(|x| (x.pow(p.height as u32) - F::ONE).inverse().unwrap())
        .collect();
    // Benchmark the cost of converting pair columns to contiguous full rows.
    let stride = trees.len();
    let packed = if std::env::var("P2_COLUMNS").as_deref() != Ok("0") {
        None
    } else {
        let mut buf = Vec::with_capacity(n * stride);
        for i in 0..n {
            buf.extend(trees.iter().map(|tree| tree.rows()[i]));
        }
        Some(buf)
    };
    let mut projected = Vec::with_capacity(n);
    let mut quotient = Vec::with_capacity(n);
    let mut scratch = vec![];
    let mut denominators = Vec::new();
    for start in (0..n).step_by(1024) {
        let len = (n - start).min(1024);
        let mut x = d.point(start);
        denominators.clear();
        for _ in 0..len {
            denominators.extend([x - F::ONE, x - last]);
            x *= d.generator();
        }
        F::batch_inverse(&mut denominators, &mut scratch).ok_or("bad coset")?;
        x = d.point(start);
        for (j, z) in denominators.as_chunks::<2>().0.iter().enumerate() {
            let i = start + j;
            let next = (i + c.blowup) % n;
            let factors = [(x - last) * periodic[i % c.blowup], z[0], z[1]];
            let (m, q) = if let Some(buf) = &packed {
                let rows = buf[i * stride..(i + 1) * stride]
                    .iter()
                    .copied()
                    .zip(buf[next * stride..].iter().copied());
                combine(p, &coins, rows, factors)
            } else {
                combine(
                    p,
                    &coins,
                    trees.iter().map(|a| (a.rows()[i], a.rows()[next])),
                    factors,
                )
            };
            projected.push(m);
            quotient.push(q);
            x *= d.generator();
        }
    }
    stats.composition = t.elapsed();
    let t = Instant::now();
    let a = Tree::new(projected)?;
    let b = Tree::new(quotient)?;
    stats.commit += t.elapsed();
    transcript.absorb(9, &a.root());
    transcript.absorb(10, &b.root());
    let t = Instant::now();
    let (fri, indices) = fri::prove(fri::Parameters::new(c, p.height)?, &mut transcript, &a, &b)?;
    stats.fri = t.elapsed();
    let t = Instant::now();
    let mut next = Vec::new();
    for i in indices {
        for tree in &trees {
            next.extend([tree.open(i)?, tree.open((i + c.blowup) % n)?]);
        }
    }
    stats.open = t.elapsed();
    Ok((
        Proof {
            roots,
            inner: StarkProof {
                version: 2,
                trace_root: a.root(),
                composition_root: b.root(),
                fri,
                next,
            },
        },
        stats,
    ))
}
pub fn verify(p: &Statement, proof: &Proof) -> Result<()> {
    let c = p.config()?;
    let d = c.domain(p.height)?;
    let inner = &proof.inner;
    if inner.version != 2
        || proof.roots.len() != p.endpoints.len()
        || inner.next.len() != c.queries * p.width()
    {
        return Err("AIR2 dimensions");
    }
    let (mut t, coins) = challenges(p, &proof.roots);
    t.absorb(9, &inner.trace_root);
    t.absorb(10, &inner.composition_root);
    let indices = fri::verify(
        fri::Parameters::new(c, p.height)?,
        &mut t,
        inner.trace_root,
        inner.composition_root,
        &inner.fri,
    )?;
    let last = F::root_of_unity(p.height).pow((p.height - 1) as u32);
    for ((i, query), open) in indices
        .into_iter()
        .zip(&inner.fri.queries)
        .zip(inner.next.chunks_exact(p.width()))
    {
        for (pair, &root) in open.as_chunks::<2>().0.iter().zip(&proof.roots) {
            pair[0].verify(root, d.size(), i)?;
            pair[1].verify(root, d.size(), (i + c.blowup) % d.size())?;
        }
        let x = d.point(i);
        let factors = [
            (x - last) * (x.pow(p.height as u32) - F::ONE).inverse().unwrap(),
            (x - F::ONE).inverse().unwrap(),
            (x - last).inverse().unwrap(),
        ];
        let (mix, q) = combine(
            p,
            &coins,
            open.as_chunks::<2>().0.iter().map(|v| (v[0].row, v[1].row)),
            factors,
        );
        let side = i / (d.size() / 2);
        if mix != query.trace[side].row || q != query.composition[side].row {
            return Err("AIR2 consistency");
        }
    }
    Ok(())
}
#[test]
fn pair_oracle() {
    for rule in [Rule::Fibonacci, Rule::Quadratic] {
        for (n, count) in [(2, 1), (16, 3), (512, 2)] {
            let (mut public, mut witness) = Witness::generate(rule, n, count).unwrap();
            assert!(public.quotient_degree().unwrap() < n);
            for (i, segment) in witness.0.iter().enumerate() {
                let (mut a, mut b) = (i as u64 + 1, 1u64);
                for row in segment {
                    assert_eq!(*row, [F::new(a as u32), F::new(b as u32)]);
                    (a, b) = if rule == Rule::Fibonacci {
                        (b, (a + b) % crate::MODULUS as u64)
                    } else {
                        ((a * a + b) % crate::MODULUS as u64, a)
                    };
                }
            }
            let (mut proof, _) = prove(&public, &witness).unwrap();
            verify(&public, &proof).unwrap();
            public.endpoints[0][1][0] += F::ONE;
            assert!(verify(&public, &proof).is_err());
            public.endpoints[0][1][0] -= F::ONE;
            proof.inner.next[0].row[0] += F::ONE;
            assert!(verify(&public, &proof).is_err());
            witness.0[0][0][0] += F::ONE;
            assert!(prove(&public, &witness).is_err());
        }
    }
}
