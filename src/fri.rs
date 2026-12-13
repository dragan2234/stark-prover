//! Coordinate-wise FRI. The first layer lives in two existing Merkle trees.
use crate::{
    BabyBear as F, Domain, Result, StarkConfig,
    merkle::{Digest, Opening, Tree},
    transcript::Transcript,
};

pub type Row = [F; 3];
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    pub trace: [Opening<2>; 2],
    pub composition: [Opening<1>; 2],
    pub layers: Vec<[Opening<3>; 2]>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriProof {
    pub roots: Vec<Digest>,
    pub terminal: Vec<Row>,
    pub queries: Vec<Query>,
}
#[derive(Clone, Copy)]
pub struct Parameters {
    domain: Domain,
    rounds: usize,
    count: usize,
    queries: usize,
}
impl Parameters {
    pub fn new(config: StarkConfig, n: usize) -> Result<Self> {
        let domain = config.domain(n)?;
        let rounds = domain
            .size()
            .ilog2()
            .saturating_sub(config.final_size.ilog2())
            .max(1) as usize;
        Ok(Self {
            domain,
            rounds,
            count: ((n - 1) >> rounds) + 1,
            queries: config.queries,
        })
    }
    pub fn rounds(self) -> usize {
        self.rounds
    }
}
fn join([a, b]: [F; 2], [c]: [F; 1]) -> Row {
    [a, b, c]
}

/// The difference is 2x O(x²), the sum is 2 E(x²).
fn fold(a: Row, b: Row, beta_over_x: F) -> Row {
    let half = F::new(crate::MODULUS.div_ceil(2));
    std::array::from_fn(|k| ((a[k] + b[k]) + beta_over_x * (a[k] - b[k])) * half)
}
fn fold_layer(d: Domain, beta: F, get: impl Fn(usize) -> Row + Sync) -> Vec<Row> {
    let half = d.size() / 2;
    let mut ratio = beta * d.point(0).inverse().unwrap();
    let step = d.generator().inverse().unwrap();
    #[cfg(feature = "parallel")]
    if half >= 16384 && crate::parallel("fold") {
        use rayon::prelude::*;
        let mut out = vec![[F::ZERO; 3]; half];
        out.par_chunks_mut(4096).enumerate().for_each(|(i, chunk)| {
            let start = i * 4096;
            let mut w = ratio * step.pow(start as u32);
            for (j, y) in chunk.iter_mut().enumerate() {
                *y = fold(get(start + j), get(start + j + half), w);
                w *= step;
            }
        });
        return out;
    }
    (0..half)
        .map(|j| {
            let row = fold(get(j), get(j + half), ratio);
            ratio *= step;
            row
        })
        .collect()
}
fn absorb_terminal(t: &mut Transcript, coeffs: &[Row]) {
    let bytes: Vec<_> = coeffs.iter().flatten().flat_map(|x| x.to_bytes()).collect();
    t.absorb(6, &bytes);
}
fn pair<const W: usize>(tree: &Tree<W>, index: usize) -> Result<[Opening<W>; 2]> {
    let half = tree.rows().len() / 2;
    let j = index % half;
    Ok([tree.open(j)?, tree.open(j + half)?])
}

/// Caller has already absorbed both initial commitments in protocol order.
pub fn prove(
    params: Parameters,
    t: &mut Transcript,
    trace: &Tree<2>,
    composition: &Tree<1>,
) -> Result<(FriProof, Vec<usize>)> {
    prove_with_fft(params, t, trace, composition, crate::fft::DEFAULT_FFT)
}

pub(crate) fn prove_with_fft(
    params: Parameters,
    t: &mut Transcript,
    trace: &Tree<2>,
    composition: &Tree<1>,
    variant: crate::fft::FftVariant,
) -> Result<(FriProof, Vec<usize>)> {
    let mut d = params.domain;
    if trace.rows().len() != d.size() || composition.rows().len() != d.size() {
        return Err("FRI input length");
    }
    #[cfg(feature = "research")]
    let timer = std::env::var_os("P2_ROUNDS").map(|_| std::time::Instant::now());
    #[cfg(feature = "research")]
    let mut last = 0;
    #[cfg(feature = "research")]
    let mut mark = |n: usize, kind: &str| {
        if let Some(t) = timer {
            let now = t.elapsed().as_nanos();
            eprintln!("FRI,{n},{kind},{}", now - last);
            last = t.elapsed().as_nanos();
        }
    };
    let mut trees: Vec<Tree<3>> = Vec::new();
    let mut values = fold_layer(d, t.field(), |i| {
        join(trace.rows()[i], composition.rows()[i])
    });
    #[cfg(feature = "research")]
    mark(d.size(), "fold");
    d = d.square()?;
    for _ in 1..params.rounds {
        let tree = Tree::new(values)?;
        #[cfg(feature = "research")]
        mark(d.size(), "tree");
        t.absorb(5, &tree.root());
        values = fold_layer(d, t.field(), |i| tree.rows()[i]);
        #[cfg(feature = "research")]
        mark(d.size(), "fold");
        trees.push(tree);
        d = d.square()?;
    }
    let mut terminal = vec![[F::ZERO; 3]; params.count];
    for k in 0..3 {
        let column: Vec<_> = values.iter().map(|row| row[k]).collect();
        let coefficients = d.ifft_with(&column, variant)?;
        if coefficients[params.count..].iter().any(|&c| c != F::ZERO) {
            return Err("FRI degree exceeded");
        }
        for (row, c) in terminal.iter_mut().zip(coefficients) {
            row[k] = c;
        }
    }
    absorb_terminal(t, &terminal);
    #[cfg(feature = "research")]
    mark(d.size(), "terminal");
    let indices: Vec<_> = (0..params.queries)
        .map(|_| t.index(params.domain.size()))
        .collect();
    #[cfg(feature = "research")]
    mark(params.domain.size(), "indices");
    let mut queries = Vec::with_capacity(params.queries);
    for &i in &indices {
        let layers = trees
            .iter()
            .map(|tree| pair(tree, i))
            .collect::<Result<_>>()?;
        queries.push(Query {
            trace: pair(trace, i)?,
            composition: pair(composition, i)?,
            layers,
        });
    }
    #[cfg(feature = "research")]
    mark(params.domain.size(), "open");
    Ok((
        FriProof {
            roots: trees.iter().map(Tree::root).collect(),
            terminal,
            queries,
        },
        indices,
    ))
}

fn authenticate<const W: usize>(
    openings: &[Opening<W>; 2],
    root: Digest,
    size: usize,
    j: usize,
) -> Result<()> {
    openings[0].verify(root, size, j)?;
    openings[1].verify(root, size, j + size / 2)
}
/// Returns the authenticated initial query indices for the AIR checks.
/// The caller must bind the supplied roots before invoking this function.
pub fn verify(
    params: Parameters,
    t: &mut Transcript,
    trace: Digest,
    composition: Digest,
    proof: &FriProof,
) -> Result<Vec<usize>> {
    if proof.roots.len() != params.rounds - 1
        || proof.terminal.len() != params.count
        || proof.queries.len() != params.queries
    {
        return Err("FRI dimensions");
    }
    let mut betas = vec![t.field()];
    for root in &proof.roots {
        t.absorb(5, root);
        betas.push(t.field());
    }
    absorb_terminal(t, &proof.terminal);
    let mut indices = Vec::with_capacity(params.queries);
    for query in &proof.queries {
        if query.layers.len() != proof.roots.len() {
            return Err("FRI layer count");
        }
        let mut d = params.domain;
        let mut i = t.index(d.size());
        indices.push(i);
        let mut expected = None;
        for (round, &beta) in betas.iter().enumerate() {
            let half = d.size() / 2;
            let j = i % half;
            let rows: [Row; 2] = if round == 0 {
                authenticate(&query.trace, trace, d.size(), j)?;
                authenticate(&query.composition, composition, d.size(), j)?;
                std::array::from_fn(|k| join(query.trace[k].row, query.composition[k].row))
            } else {
                let pair = &query.layers[round - 1];
                authenticate(pair, proof.roots[round - 1], d.size(), j)?;
                [pair[0].row, pair[1].row]
            };
            if expected.is_some_and(|value| value != rows[i / half]) {
                return Err("inconsistent FRI fold");
            }
            expected = Some(fold(rows[0], rows[1], beta * d.point(j).inverse().unwrap()));
            i = j;
            d = d.square()?;
        }
        let x = d.point(i);
        let value = proof.terminal.iter().rev().fold([F::ZERO; 3], |acc, c| {
            std::array::from_fn(|k| acc[k] * x + c[k])
        });
        if expected != Some(value) {
            return Err("FRI terminal mismatch");
        }
    }
    Ok(indices)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coefficient_fold() {
        let mut d = Domain::new(64, F::new(31)).unwrap();
        let mut c: Vec<_> = (1..=16).map(F::new).collect();
        for k in 1..=4 {
            let y = d.fft(&c).unwrap();
            let beta = F::new(k);
            let folded = fold_layer(d, beta, |i| [y[i]; 3]);
            c = c
                .as_chunks::<2>()
                .0
                .iter()
                .map(|p| p[0] + beta * p[1])
                .collect();
            let next = d.square().unwrap();
            for (i, x) in next.points().enumerate() {
                assert_eq!(x, d.point(i).pow(2))
            }
            d = next;
            assert_eq!(
                folded,
                d.fft(&c)
                    .unwrap()
                    .iter()
                    .map(|&x| [x; 3])
                    .collect::<Vec<_>>()
            );
        }
    }
    #[test]
    fn standalone() {
        let params = Parameters::new(StarkConfig::default(), 64).unwrap();
        let y = params
            .domain
            .fft(&(0..64).map(F::new).collect::<Vec<_>>())
            .unwrap();
        let a = Tree::new(y.iter().map(|&x| [x, x + x]).collect()).unwrap();
        let b = Tree::new(y.iter().map(|&x| [-x]).collect()).unwrap();
        let transcript = || {
            let mut t = Transcript::new(b"fri");
            t.absorb(3, &a.root());
            t.absorb(4, &b.root());
            t
        };
        let (mut proof, indices) = prove(params, &mut transcript(), &a, &b).unwrap();
        let check = |p: &FriProof| verify(params, &mut transcript(), a.root(), b.root(), p);
        assert_eq!(check(&proof).unwrap(), indices);
        proof.terminal[0][0] += F::ONE;
        assert!(check(&proof).is_err());
        proof.terminal.pop();
        assert!(check(&proof).is_err());
    }
}
