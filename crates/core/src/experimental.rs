//! Explicitly selected experimental protocol. The verifier never infers the AIR.
use crate::merkle::shared;
use crate::{
    BabyBear as F, BabyBearExt4 as E, Domain, Result, StarkConfig,
    challenge::Challenges,
    merkle::{Digest, Opening, Tree},
    quartic::{Air, Weights},
};
use std::time::{Duration, Instant};

pub mod deepali;
pub mod ood;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Ext,
    Deep,
    Extmp,
    Deepmp,
    Mem,
}
impl Mode {
    fn compact(self) -> bool {
        matches!(self, Self::Extmp | Self::Deepmp)
    }
    fn version(self) -> u8 {
        match self {
            Self::Ext | Self::Extmp => 2,
            Self::Deep | Self::Deepmp => 3,
            Self::Mem => 4,
        }
    }
    pub fn parse(s: &str) -> Result<Self> {
        match s {
            "mem" => Ok(Self::Mem),
            "ext" => Ok(Self::Ext),
            "extmp" => Ok(Self::Extmp),
            "deepmp" => Ok(Self::Deepmp),
            "deep" => Ok(Self::Deep),
            _ => Err("unknown experimental mode"),
        }
    }
}
#[derive(Default, Debug)]
pub struct Stats {
    pub trace_lde: Duration,
    pub lde: Duration,
    pub composition: Duration,
    pub commit: Duration,
    pub fold: Duration,
    pub fri: Duration,
    pub encode: Duration,
    pub hashes: usize,
}
fn start<const W: usize, A: Air<W>>(
    a: &A,
    c: StarkConfig,
    mode: Mode,
) -> Result<(Domain, Challenges, Vec<u8>)> {
    if A::MEMORY != (mode == Mode::Mem) {
        return Err("mem requires a memory VM AIR");
    }
    let n = a.height();
    let d = c.domain(n)?;
    let mut t = Challenges::new(A::KIND, mode.version());
    let header = [
        if mode == Mode::Mem {
            b"STK6".as_slice()
        } else if mode.compact() {
            b"STK5".as_slice()
        } else {
            b"STK4".as_slice()
        },
        &[mode.version()],
        A::KIND,
    ]
    .concat();
    let params = [
        c.version,
        c.blowup as u32,
        c.queries as u32,
        c.final_size as u32,
        c.max_domain as u32,
        n as u32,
        a.width() as u32,
        a.count() as u32,
    ];
    t.bind(b"parameters", 0, &params.map(u32::to_le_bytes).concat());
    t.bind(b"statement", 0, &a.statement());
    Ok((d, t, header))
}
fn projection(t: &mut Challenges, width: usize) -> Vec<E> {
    (0..width).map(|i| t.draw(b"column", i)).collect()
}
fn mix(r: &[F], weights: &[E], value: E) -> E {
    r.iter().zip(weights).fold(value, |v, (&x, &w)| v + w * x)
}
fn fold(a: E, b: E, beta_over_x: E) -> E {
    (a + b + (a - b) * beta_over_x) * F::new(crate::MODULUS.div_ceil(2))
}
fn fold_layer(values: &[E], d: Domain, beta: E) -> Vec<E> {
    let mut r = beta * d.offset().inverse().unwrap();
    let step = d.generator().inverse().unwrap();
    let (left, right) = values.split_at(d.size() / 2);
    left.iter()
        .zip(right)
        .map(|(&a, &b)| {
            let v = fold(a, b, r);
            r = r * step;
            v
        })
        .collect()
}
fn interpolate(d: Domain, values: &[E], count: usize) -> Result<Vec<E>> {
    let mut coeffs = vec![E::ZERO; count];
    for j in 0..4 {
        let column = values.iter().map(|v| v.0[j]).collect::<Vec<_>>();
        let p = d.ifft(&column)?;
        if p[count..].iter().any(|&x| x != F::ZERO) {
            return Err("terminal degree exceeded");
        }
        for (c, x) in coeffs.iter_mut().zip(p) {
            c.0[j] = x;
        }
    }
    Ok(coeffs)
}
fn queries(t: &mut Challenges, coeffs: &[E], c: StarkConfig, m: usize) -> Vec<usize> {
    t.bind(
        b"terminal",
        0,
        &coeffs.iter().flat_map(|x| x.to_bytes()).collect::<Vec<_>>(),
    );
    (0..c.queries).map(|i| t.query(i, m)).collect()
}
fn positions(indices: &[usize], size: usize) -> Vec<usize> {
    let h = size / 2;
    indices.iter().flat_map(|&i| [i % h, i % h + h]).collect()
}
fn trace_positions(indices: &[usize], size: usize, b: usize) -> Vec<usize> {
    let mut pos = positions(indices, size);
    pos.extend(indices.iter().map(|&i| (i + b) % size));
    pos
}
fn write_rows<const W: usize>(
    compact: bool,
    out: &mut Vec<u8>,
    tree: &Tree<W>,
    pos: &[usize],
    row: impl Fn(usize) -> Vec<F>,
) -> Result<usize> {
    if compact {
        let keys = shared::canonical(tree.rows().len(), pos)?;
        for &i in &keys {
            out.extend(row(i).into_iter().flat_map(F::to_bytes));
        }
        let frontier = tree.frontier(&keys)?;
        out.extend((frontier.len() as u32).to_le_bytes());
        out.extend_from_slice(frontier.as_flattened());
        return Ok(frontier.len());
    }
    let mut count = 0;
    for &i in pos {
        out.extend(row(i).into_iter().flat_map(F::to_bytes));
        let path = tree.open(i)?.path;
        count += path.len();
        for h in path {
            out.extend(h);
        }
    }
    Ok(count)
}
struct Reader<'a>(&'a [u8], bool);
impl Reader<'_> {
    fn read<const N: usize>(&mut self) -> Result<[u8; N]> {
        let (v, rest) = self
            .0
            .split_at_checked(N)
            .ok_or("short experimental proof")?;
        self.0 = rest;
        Ok(v.try_into().unwrap())
    }
    fn ext(&mut self) -> Result<E> {
        E::from_bytes(self.read()?).ok_or("invalid quartic")
    }
    fn rows<const W: usize>(
        &mut self,
        root: Digest,
        size: usize,
        pos: &[usize],
        width: usize,
        leaf: impl Fn(&[F]) -> [F; W],
    ) -> Result<Vec<Vec<F>>> {
        if self.1 {
            let keys = shared::canonical(size, pos)?;
            let mut rows = std::collections::BTreeMap::new();
            let mut leaves = vec![];
            for &i in &keys {
                let r = (0..width)
                    .map(|_| F::from_bytes(self.read()?).ok_or("bad field"))
                    .collect::<Result<Vec<_>>>()?;
                leaves.push(leaf(&r));
                rows.insert(i, r);
            }
            let count = u32::from_le_bytes(self.read()?) as usize;
            if count > keys.len() * size.ilog2() as usize {
                return Err("oversized frontier");
            }
            let hashes = (0..count)
                .map(|_| self.read())
                .collect::<Result<Vec<_>>>()?;
            shared::verify(root, size, &keys, &leaves, &hashes)?;
            return Ok(pos.iter().map(|i| rows[i].clone()).collect());
        }
        let mut out = Vec::with_capacity(pos.len());
        for &i in pos {
            let r = (0..width)
                .map(|_| F::from_bytes(self.read()?).ok_or("invalid residue"))
                .collect::<Result<Vec<_>>>()?;
            let path = (0..size.ilog2())
                .map(|_| self.read())
                .collect::<Result<_>>()?;
            Opening {
                row: leaf(&r),
                path,
            }
            .verify(root, size, i)?;
            out.push(r);
        }
        Ok(out)
    }
    fn pairs(&mut self, root: Digest, size: usize, indices: &[usize]) -> Result<Vec<E>> {
        Ok(self
            .rows::<4>(root, size, &positions(indices, size), 4, |v| {
                v.try_into().unwrap()
            })?
            .into_iter()
            .map(|r| E::new(r.try_into().unwrap()))
            .collect())
    }
}
fn bind_trace<const W: usize, A: Air<W>>(
    air: &A,
    t: &mut Challenges,
    root: Digest,
) -> Result<Option<A>> {
    t.bind(b"trace", 0, &root);
    if A::MEMORY {
        let alpha = t.draw(b"memory-alpha", 0);
        let gamma = t.draw(b"memory-gamma", 0);
        Ok(Some(air.bind_memory(alpha, gamma)?))
    } else {
        Ok(None)
    }
}

pub fn prove<const W: usize, A: Air<W>>(
    air: &A,
    c: StarkConfig,
    mode: Mode,
) -> Result<(Vec<u8>, Stats)> {
    let (domain, mut t, mut bytes) = start(air, c, mode)?;
    let mut stats = Stats::default();
    let now = Instant::now();
    let mut grid = Vec::new();
    let (mut rows, lde) = air.extend_main(domain, &mut grid)?;
    let main_width = air.width() - if A::MEMORY { 4 } else { 0 };
    stats.lde = lde;
    stats.trace_lde = now.elapsed();
    let now = Instant::now();
    let trace = Tree::new(rows.iter().map(|r| air.leaf(r.as_ref())).collect())?;
    stats.commit += now.elapsed();
    bytes.extend(trace.root());
    let bound = bind_trace(air, &mut t, trace.root())?;
    let air = bound.as_ref().unwrap_or(air);
    let auxiliary = if A::MEMORY {
        let now = Instant::now();
        let product = air.append_product(domain, &grid, &mut rows)?;
        stats.trace_lde += now.elapsed();
        let now = Instant::now();
        let tree = Tree::new(product)?;
        stats.commit += now.elapsed();
        bytes.extend(tree.root());
        t.bind(b"memory", 0, &tree.root());
        Some(tree)
    } else {
        None
    };
    drop(grid);
    let now = Instant::now();
    let weights = Weights::draw(&mut t, air.count());
    let comp = weights.evaluate(air, domain, &rows, true)?;
    stats.composition = now.elapsed();
    let now = Instant::now();
    let composition = Tree::new(comp.into_iter().map(|v| v.0).collect())?;
    stats.commit += now.elapsed();
    bytes.extend(composition.root());
    t.bind(b"composition", 0, &composition.root());
    let projection = projection(&mut t, air.width());
    let fri = Instant::now();
    let mut values = rows
        .iter()
        .zip(composition.rows())
        .map(|(r, &v)| mix(r.as_ref(), &projection, E::new(v)))
        .collect::<Vec<_>>();
    if mode.version() == 3 {
        let claim = crate::deep::transform(&mut t, domain, c.blowup, &mut values)?;
        bytes.extend(claim.to_bytes());
    }
    let mut layers = vec![];
    let mut d = domain;
    loop {
        let beta = t.draw(b"fold", layers.len());
        let now = Instant::now();
        values = fold_layer(&values, d, beta);
        stats.fold += now.elapsed();
        d = d.square()?;
        if d.size() <= c.final_size {
            break;
        }
        let now = Instant::now();
        let layer = Tree::new(values.iter().map(|v| v.0).collect())?;
        stats.commit += now.elapsed();
        t.bind(b"layer", layers.len(), &layer.root());
        bytes.extend(layer.root());
        layers.push(layer);
    }
    let coeffs = interpolate(d, &values, d.size() / c.blowup)?;
    let indices = queries(&mut t, &coeffs, c, domain.size());
    stats.fri = fri.elapsed();
    let now = Instant::now();
    bytes.extend(coeffs.iter().flat_map(|x| x.to_bytes()));
    stats.hashes = write_rows(
        mode.compact(),
        &mut bytes,
        &trace,
        &trace_positions(&indices, domain.size(), c.blowup),
        |i| rows[i].as_ref()[..main_width].to_vec(),
    )?;
    if let Some(tree) = auxiliary {
        stats.hashes += write_rows(
            false,
            &mut bytes,
            &tree,
            &trace_positions(&indices, domain.size(), c.blowup),
            |i| tree.rows()[i].to_vec(),
        )?;
    }
    for tree in std::iter::once(&composition).chain(&layers) {
        stats.hashes += write_rows(
            mode.compact(),
            &mut bytes,
            tree,
            &positions(&indices, tree.rows().len()),
            |i| tree.rows()[i].to_vec(),
        )?;
    }
    stats.encode = now.elapsed();
    Ok((bytes, stats))
}

pub fn verify<const W: usize, A: Air<W>>(
    air: &A,
    c: StarkConfig,
    mode: Mode,
    bytes: &[u8],
) -> Result<()> {
    let (domain, mut t, header) = start(air, c, mode)?;
    let mut reader = Reader(
        bytes
            .strip_prefix(header.as_slice())
            .ok_or("wrong proof kind or version")?,
        mode.compact(),
    );
    let trace: Digest = reader.read()?;
    let main_width = air.width() - if A::MEMORY { 4 } else { 0 };
    let bound = bind_trace(air, &mut t, trace)?;
    let air = bound.as_ref().unwrap_or(air);
    let auxiliary = if A::MEMORY {
        let root: Digest = reader.read()?;
        t.bind(b"memory", 0, &root);
        Some(root)
    } else {
        None
    };
    let weights = Weights::draw(&mut t, air.count());
    let comp: Digest = reader.read()?;
    t.bind(b"composition", 0, &comp);
    let projection = projection(&mut t, air.width());
    let mut d = domain;
    let mask = if mode.version() == 3 {
        let z = crate::deep::outside(&mut t);
        Some(crate::deep::Mask::bind(&mut t, z, reader.ext()?))
    } else {
        None
    };
    let mut rounds = vec![];
    let mut root = comp;
    loop {
        let i = rounds.len();
        rounds.push((d, root, t.draw(b"fold", i)));
        d = d.square()?;
        if d.size() <= c.final_size {
            break;
        }
        root = reader.read()?;
        t.bind(b"layer", i, &root);
    }
    let coeffs = (0..d.size() / c.blowup)
        .map(|_| reader.ext())
        .collect::<Result<Vec<_>>>()?;
    let indices = queries(&mut t, &coeffs, c, domain.size());
    let mut rows = reader.rows(
        trace,
        domain.size(),
        &trace_positions(&indices, domain.size(), c.blowup),
        main_width,
        |r| air.leaf(r),
    )?;
    if let Some(root) = auxiliary {
        let z = reader.rows::<4>(
            root,
            domain.size(),
            &trace_positions(&indices, domain.size(), c.blowup),
            4,
            |r| r.try_into().unwrap(),
        )?;
        for (r, v) in rows.iter_mut().zip(z) {
            r.extend(v);
        }
    }
    let mut expected = vec![E::ZERO; c.queries];
    for (round, (grid, root, beta)) in rounds.into_iter().enumerate() {
        let values = reader.pairs(root, grid.size(), &indices)?;
        let h = grid.size() / 2;
        for (q, &i) in indices.iter().enumerate() {
            let j = q * 2;
            let side = i % grid.size() / h;
            let mut pair = [values[j], values[j + 1]];
            if round == 0 {
                let x = grid.point(i);
                let result = weights.point(air, x, &rows[j + side], &rows[2 * c.queries + q])?;
                if pair[side] != result {
                    return Err("inconsistent composition");
                }
                for k in 0..2 {
                    pair[k] = mix(&rows[j + k], &projection, pair[k]);
                    if let Some(m) = &mask {
                        pair[k] = m.apply(grid.point(i % h + k * h), pair[k]);
                    }
                }
            } else if pair[side] != expected[q] {
                return Err("inconsistent FRI layer");
            }
            expected[q] = fold(
                pair[0],
                pair[1],
                beta * grid.point(i % h).inverse().unwrap(),
            );
        }
    }
    for (&i, &v) in indices.iter().zip(&expected) {
        let x = d.point(i % d.size());
        if coeffs.iter().rev().fold(E::ZERO, |y, &a| y * x + a) != v {
            return Err("terminal mismatch");
        }
    }
    if !reader.0.is_empty() {
        return Err("trailing experimental proof bytes");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fold_oracle() {
        let d = Domain::new(32, F::new(31)).unwrap();
        let a: Vec<_> = (1..=8)
            .map(|i| E::new([F::new(i), F::ONE, F::new(i + 1), F::new(i * i)]))
            .collect();
        let beta = E::new([F::ONE, F::ZERO, F::ONE, F::ONE]);
        let v = d
            .points()
            .map(|x| a.iter().rev().fold(E::ZERO, |s, &c| s * x + c))
            .collect::<Vec<_>>();
        let folded = fold_layer(&v, d, beta);
        let sq = d.square().unwrap();
        assert_eq!(
            interpolate(sq, &folded, 4).unwrap(),
            a.as_chunks::<2>()
                .0
                .iter()
                .map(|&[x, y]| x + beta * y)
                .collect::<Vec<_>>()
        );
        assert!(interpolate(sq, &folded, 3).is_err());
    }
}
