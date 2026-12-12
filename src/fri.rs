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
fn fold_layer(d: Domain, beta: F, get: impl Fn(usize) -> Row) -> Vec<Row> {
    let half = d.size() / 2;
    let mut ratio = beta * d.point(0).inverse().unwrap();
    let step = d.generator().inverse().unwrap();
    let case = crate::study();
    if case == "twiddle" || case == "batch" {
        let mut weights: Vec<F> = d.points().take(half).collect();
        if case == "twiddle" {
            for x in &mut weights {
                *x = ratio;
                ratio *= step;
            }
        } else {
            F::batch_inverse(&mut weights, &mut vec![]).unwrap();
            for x in &mut weights {
                *x *= beta;
            }
        }
        return weights
            .into_iter()
            .enumerate()
            .map(|(j, r)| fold(get(j), get(j + half), r))
            .collect();
    }
    if case == "lanes" {
        let mut out = Vec::with_capacity(half);
        let mut w = [ratio; 4];
        for j in 1..4 {
            w[j] = w[j - 1] * step;
        }
        let step4 = step.pow(4);
        for j in 0..half {
            out.push(fold(get(j), get(j + half), w[j % 4]));
            w[j % 4] *= step4;
        }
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
// A committed layer must survive until the transcript samples its queries.
fn copy_fold(d: Domain, beta: F, rows: &[Row]) -> Vec<Row> {
    let mut values = rows.to_vec();
    let mut ratio = beta * d.offset().inverse().unwrap();
    let step = d.generator().inverse().unwrap();
    let half = values.len() / 2;
    for j in 0..half {
        values[j] = fold(values[j], values[j + half], ratio);
        ratio *= step;
    }
    values.truncate(half);
    values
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
    let mut trees: Vec<Tree<3>> = Vec::new();
    let profile = crate::study() == "rounds";
    let mut values = Vec::new();
    for round in 0..params.rounds {
        let now = std::time::Instant::now;
        let start = now();
        if round > 0 {
            trees.push(Tree::new(std::mem::take(&mut values))?);
        }
        let tree = start.elapsed().as_nanos();
        let start = now();
        if let Some(last) = trees.last() {
            t.absorb(5, &last.root());
        }
        let beta = t.field();
        let challenge = start.elapsed().as_nanos();
        let start = now();
        values = match trees.last() {
            None => fold_layer(d, beta, |i| join(trace.rows()[i], composition.rows()[i])),
            Some(last) if crate::study() == "inplace" => copy_fold(d, beta, last.rows()),
            Some(last) => fold_layer(d, beta, |i| last.rows()[i]),
        };
        let arithmetic = start.elapsed().as_nanos();
        let start = now();
        d = d.square()?;
        let domain = start.elapsed().as_nanos();
        if profile {
            let start = now();
            std::hint::black_box(Vec::<Row>::with_capacity(values.len()));
            eprintln!(
                "PROFILE,{round},{},{tree},{challenge},{arithmetic},{domain},{}",
                values.len(),
                start.elapsed().as_nanos()
            );
        }
    }
    let start = std::time::Instant::now();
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
    let interpolation = start.elapsed().as_nanos();
    let start = std::time::Instant::now();
    absorb_terminal(t, &terminal);
    let indices: Vec<_> = (0..params.queries)
        .map(|_| t.index(params.domain.size()))
        .collect();
    let sampling = start.elapsed().as_nanos();
    let start = std::time::Instant::now();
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
    if profile {
        eprintln!(
            "PROFILE,end,{interpolation},{sampling},{}",
            start.elapsed().as_nanos()
        );
    }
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
