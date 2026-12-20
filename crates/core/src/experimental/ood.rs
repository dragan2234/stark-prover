//! Out-of-domain AIR check for any `Air` (066).
//!
//! The same schedule as the 062 `deepali` prototype, generalized from the
//! Fibonacci AIR to every `quartic::Air` without a memory argument. The AIR
//! identity is checked once, at a random point z outside the evaluation domain.
//! FRI ties the claimed values at z to the committed trace and composition. No
//! query evaluates the AIR or reads a row at ωx.
//!
//! Schedule:
//! 1. commit the trace, draw the composition weights, commit the composition;
//! 2. draw z from the transcript, send T_k(z) and T_k(ωz) for every column and
//!    C(z), and bind them before any later challenge;
//! 3. the verifier checks that the composition the AIR demands at z, from the
//!    claimed rows, equals C(z);
//! 4. draw 2·width + 1 weights and run FRI on the combination of the DEEP
//!    quotients of the claims. A query opens the trace row and composition at
//!    x and −x and checks that they reproduce the first FRI layer.
//!
//! The AIR residuals are polynomials with base-field coefficients, so they
//! extend to extension-field rows. [`lift`] does this without a second copy of
//! the constraints, by polarization, and needs total degree at most 2 in the
//! row entries. `lift_tests` check this for the Fibonacci and VM AIRs.
//!
//! Proof: header `STK8`, version 6, trace root, composition root, the claims,
//! the roots of FRI layers 1.., the terminal coefficients, the trace openings
//! at the pairs (x, −x), then the openings of the composition and each layer.
use super::{Reader, fold, fold_layer, interpolate, positions, queries, write_rows};
use crate::{
    BabyBear as F, BabyBearExt4 as E, Domain, Result, StarkConfig,
    challenge::Challenges,
    deep::outside,
    merkle::{Digest, Tree},
    quartic::{Air, Scope, Weights},
};

/// Version byte of the transcript and header (ext 2, deep 3, mem 4, deepali 5).
pub const VERSION: u8 = 6;
/// Magic of the proof header.
pub const MAGIC: [u8; 4] = *b"STK8";

/// Both trace rows at z and ωz, and the composition at z. z is derived.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claims {
    pub z: E,
    pub at_z: Vec<E>,
    pub at_wz: Vec<E>,
    pub comp: E,
}
impl Claims {
    fn to_bytes(&self) -> Vec<u8> {
        self.at_z
            .iter()
            .chain(&self.at_wz)
            .chain([&self.comp])
            .flat_map(|v| v.to_bytes())
            .collect()
    }
    /// The claims of an honest prover: the evaluations at `z` and `ωz` of the
    /// polynomials of degree below `n` behind the rows and composition values
    /// on `d`, which their values on the subcoset offset·H determine.
    pub fn evaluate(
        n: usize,
        d: Domain,
        rows: &[impl AsRef<[F]>],
        comp: &[E],
        z: E,
    ) -> Result<Self> {
        let step = d.size() / n;
        let sub = Domain::new(n, d.offset())?;
        let width = rows[0].as_ref().len();
        let columns = (0..width)
            .map(|k| {
                sub.ifft(
                    &rows
                        .iter()
                        .step_by(step)
                        .map(|r| r.as_ref()[k])
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<Result<Vec<_>>>()?;
        let wz = z * F::root_of_unity(n);
        let at = |x: E| columns.iter().map(|c| horner(c, x)).collect::<Vec<_>>();
        let mut value = E::ZERO;
        for j in 0..4 {
            let limb = comp
                .iter()
                .step_by(step)
                .map(|v| v.0[j])
                .collect::<Vec<_>>();
            let mut unit = E::ZERO;
            unit.0[j] = F::ONE;
            value += unit * horner(&sub.ifft(&limb)?, z);
        }
        Ok(Self {
            z,
            at_z: at(z),
            at_wz: at(wz),
            comp: value,
        })
    }
}
pub fn horner(coefficients: &[F], x: E) -> E {
    coefficients.iter().rev().fold(E::ZERO, |a, &c| a * x + c)
}

fn in_domain(d: Domain, v: E) -> bool {
    v.0[1..] == [F::ZERO; 3]
        && (v.0[0] * d.offset().inverse().expect("nonzero offset")).pow(d.size() as u32) == F::ONE
}
/// The out-of-domain point. Neither z nor ωz lies in the domain.
pub fn point(t: &mut Challenges, d: Domain, n: usize) -> E {
    let w = F::root_of_unity(n);
    loop {
        let z = outside(t);
        if !in_domain(d, z) && !in_domain(d, z * w) {
            return z;
        }
    }
}

fn start<const W: usize, A: Air<W>>(
    a: &A,
    c: StarkConfig,
) -> Result<(Domain, Challenges, Vec<u8>)> {
    if A::MEMORY {
        return Err("ood does not support memory AIRs");
    }
    if !degree_at_most_two(a) {
        return Err("ood requires AIR residuals of degree at most 2");
    }
    let n = a.height();
    let d = c.domain(n)?;
    let mut t = Challenges::new(A::KIND, VERSION);
    let header = [MAGIC.as_slice(), &[VERSION], A::KIND].concat();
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

/// Whether the residuals have degree at most 2 along fixed pseudo-random lines
/// in row space: the third finite difference vanishes. `lift` is exact only
/// for such AIRs. This is a randomized test, not a proof of the degree.
fn degree_at_most_two<const W: usize, A: Air<W>>(air: &A) -> bool {
    let w = air.width();
    let mut state = 0x2545_F491_4F6C_DD1Du64;
    let mut next = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        F::new(((state >> 33) % 2013265921) as u32)
    };
    for _ in 0..4 {
        let (x, v): (Vec<F>, Vec<F>) = (0..2 * w).map(|_| (next(), next())).unzip();
        let at = |t: u32| {
            let p: Vec<F> = x.iter().zip(&v).map(|(&a, &b)| a + b * F::new(t)).collect();
            let mut out = vec![];
            air.residuals(&p[..w], &p[w..], |_, r| out.push(r));
            out
        };
        let f: Vec<_> = (0..4).map(at).collect();
        let three = F::new(3);
        if (0..f[0].len()).any(|i| f[3][i] - f[2][i] * three + f[1][i] * three - f[0][i] != F::ZERO)
        {
            return false;
        }
    }
    true
}

/// The residuals of `air` at the extension-field rows `r` and `s`: the same
/// polynomials as `Air::residuals`, in the same order, lifted from F to E.
///
/// They have coefficients in F and total degree at most 2 in the entries of
/// (r, s). Write the entries as Σ_k u_k·X_k with X_k over F and u_k = tᵏ. Then
/// Q(Σ u_k X_k) = c + Σ u_k L(X_k) + Σ u_k² q(X_k) + Σ_{k<l} u_k u_l b(X_k, X_l),
/// with Q = c + L + q split by degree, and L, q, b read off Q at ±X_k and ±(X_k + X_l).
pub fn lift<const W: usize, A: Air<W>>(air: &A, r: &[E], s: &[E]) -> Vec<(Scope, E)> {
    let w = r.len();
    let vector = |k: usize| -> Vec<F> { r.iter().chain(s).map(|v| v.0[k]).collect() };
    let eval = |x: &[F]| {
        let mut out = vec![];
        air.residuals(&x[..w], &x[w..], |k, v| out.push((k, v)));
        out
    };
    let half = F::new(crate::MODULUS.div_ceil(2));
    let neg = |x: &[F]| x.iter().map(|&v| -v).collect::<Vec<_>>();
    // Even and odd parts of Q along x: (q(x), L(x)), with c removed from q.
    let parts = |x: &[F], c: &[(Scope, F)]| {
        let (p, m) = (eval(x), eval(&neg(x)));
        let q = (0..c.len())
            .map(|i| (p[i].1 + m[i].1) * half - c[i].1)
            .collect::<Vec<_>>();
        let l = (0..c.len())
            .map(|i| (p[i].1 - m[i].1) * half)
            .collect::<Vec<_>>();
        (q, l)
    };
    let c = eval(&vec![F::ZERO; 2 * w]);
    let u: Vec<E> = (0..4)
        .map(|k| {
            let mut e = E::ZERO;
            e.0[k] = F::ONE;
            e
        })
        .collect();
    let basis: Vec<Vec<F>> = (0..4).map(vector).collect();
    let single: Vec<_> = basis.iter().map(|x| parts(x, &c)).collect();
    let mut out: Vec<E> = c.iter().map(|&(_, v)| E::from(v)).collect();
    for k in 0..4 {
        for (i, o) in out.iter_mut().enumerate() {
            *o += u[k] * single[k].1[i] + u[k] * u[k] * single[k].0[i];
        }
    }
    for k in 0..4 {
        for l in k + 1..4 {
            let sum: Vec<F> = basis[k]
                .iter()
                .zip(&basis[l])
                .map(|(&a, &b)| a + b)
                .collect();
            let (q, _) = parts(&sum, &c);
            for (i, o) in out.iter_mut().enumerate() {
                *o += u[k] * u[l] * (q[i] - single[k].0[i] - single[l].0[i]);
            }
        }
    }
    c.iter().zip(out).map(|(&(k, _), v)| (k, v)).collect()
}

/// The composition `quartic::Weights` defines, at the point `z`, from the rows
/// `at_z` and `at_wz` claimed there.
pub fn expected_composition<const W: usize, A: Air<W>>(
    air: &A,
    weights: &Weights,
    z: E,
    at_z: &[E],
    at_wz: &[E],
) -> Result<E> {
    use Scope::*;
    let n = air.height();
    let w = F::root_of_unity(n);
    let end = z - w.pow(n as u32 - 1);
    let inv = |v: E| v.inverse().ok_or("out-of-domain point on a pole");
    let den = [
        inv(z - F::ONE)?,
        inv(end)?,
        inv(z - w.pow(air.deadline() as u32))?,
        end * inv(z.pow(n as u128) - F::ONE)?,
    ];
    let high = z.pow(n as u128 - 1);
    let res = lift(air, at_z, at_wz);
    if weights.0.len() != res.len() {
        return Err("wrong weight count");
    }
    Ok(res
        .iter()
        .zip(&weights.0)
        .fold(E::ZERO, |sum, (&(k, v), &[a, b])| {
            let (f, shift) = match k {
                Step => (den[3], E::ZERO),
                LinearStep => (den[3], high),
                First => (den[0], z),
                Last => (den[1], z),
                Deadline => (den[2], z),
                All => (den[3] * den[1], z),
            };
            sum + (a + b * shift) * (v * f)
        }))
}

/// The prover after steps 1 and 2.
struct Opened<const W: usize, R> {
    domain: Domain,
    t: Challenges,
    bytes: Vec<u8>,
    rows: Vec<R>,
    trace: Tree<W>,
    comp: Vec<E>,
    composition: Tree<4>,
    claims: Claims,
}
fn open<const W: usize, A: Air<W>>(air: &A, c: StarkConfig) -> Result<Opened<W, A::Row>> {
    let (domain, mut t, mut bytes) = start(air, c)?;
    let mut grid = Vec::new();
    let (rows, _) = air.extend_main(domain, &mut grid)?;
    let trace = Tree::new(rows.iter().map(|r| air.leaf(r.as_ref())).collect())?;
    bytes.extend(trace.root());
    t.bind(b"trace", 0, &trace.root());
    let weights = Weights::draw(&mut t, air.count());
    let comp = weights.evaluate(air, domain, &rows, true)?;
    let composition = Tree::new(comp.iter().map(|v| v.0).collect())?;
    bytes.extend(composition.root());
    t.bind(b"composition", 0, &composition.root());
    let z = point(&mut t, domain, air.height());
    let claims = Claims::evaluate(air.height(), domain, &rows, &comp, z)?;
    bytes.extend(claims.to_bytes());
    t.bind(b"claims", 0, &claims.to_bytes());
    Ok(Opened {
        domain,
        t,
        bytes,
        rows,
        trace,
        comp,
        composition,
        claims,
    })
}

/// The verifier after step 3.
struct Prefix<'a> {
    domain: Domain,
    t: Challenges,
    trace: Digest,
    composition: Digest,
    claims: Claims,
    rest: &'a [u8],
}
fn read_prefix<'a, const W: usize, A: Air<W>>(
    air: &A,
    c: StarkConfig,
    bytes: &'a [u8],
) -> Result<Prefix<'a>> {
    let (domain, mut t, header) = start(air, c)?;
    let mut reader = Reader(
        bytes
            .strip_prefix(header.as_slice())
            .ok_or("wrong proof kind or version")?,
        false,
    );
    let trace: Digest = reader.read()?;
    t.bind(b"trace", 0, &trace);
    let weights = Weights::draw(&mut t, air.count());
    let composition: Digest = reader.read()?;
    t.bind(b"composition", 0, &composition);
    let z = point(&mut t, domain, air.height());
    let width = air.width();
    let at_z = (0..width)
        .map(|_| reader.ext())
        .collect::<Result<Vec<_>>>()?;
    let at_wz = (0..width)
        .map(|_| reader.ext())
        .collect::<Result<Vec<_>>>()?;
    let claims = Claims {
        z,
        at_z,
        at_wz,
        comp: reader.ext()?,
    };
    t.bind(b"claims", 0, &claims.to_bytes());
    if expected_composition(air, &weights, z, &claims.at_z, &claims.at_wz)? != claims.comp {
        return Err(IDENTITY);
    }
    Ok(Prefix {
        domain,
        t,
        trace,
        composition,
        claims,
        rest: reader.0,
    })
}
pub const IDENTITY: &str = "AIR identity fails at the out-of-domain point";

/// The 2·width + 1 weights of step 4, in the order of `Claims::to_bytes`.
pub fn combination(t: &mut Challenges, width: usize) -> Vec<E> {
    (0..2 * width + 1).map(|i| t.draw(b"deep", i)).collect()
}
/// The FRI input at x ∈ D from the trace row and composition value there: the
/// random combination of the DEEP quotients of the claims.
pub fn quotient(x: F, row: &[F], comp: E, k: &Claims, wz: E, lambda: &[E]) -> E {
    let width = row.len();
    let mut over_z = lambda[2 * width] * (comp - k.comp);
    let mut over_wz = E::ZERO;
    for (j, &v) in row.iter().enumerate() {
        over_z += lambda[j] * (v - k.at_z[j]);
        over_wz += lambda[width + j] * (v - k.at_wz[j]);
    }
    // x is in the base field and z is not, so neither denominator vanishes.
    over_z * (x - k.z).inverse().expect("z is outside the domain")
        + over_wz * (x - wz).inverse().expect("wz is outside the domain")
}

/// An honest proof.
pub fn prove<const W: usize, A: Air<W>>(air: &A, c: StarkConfig) -> Result<Vec<u8>> {
    let Opened {
        domain,
        mut t,
        mut bytes,
        rows,
        trace,
        comp,
        composition,
        claims,
    } = open(air, c)?;
    let lambda = combination(&mut t, air.width());
    let wz = claims.z * F::root_of_unity(air.height());
    let mut values: Vec<E> = domain
        .points()
        .zip(rows.iter().zip(&comp))
        .map(|(x, (r, &v))| quotient(x, r.as_ref(), v, &claims, wz, &lambda))
        .collect();
    let mut layers = vec![];
    let mut d = domain;
    loop {
        let beta = t.draw(b"fold", layers.len());
        values = fold_layer(&values, d, beta);
        d = d.square()?;
        if d.size() <= c.final_size {
            break;
        }
        let layer = Tree::new(values.iter().map(|v| v.0).collect())?;
        t.bind(b"layer", layers.len(), &layer.root());
        bytes.extend(layer.root());
        layers.push(layer);
    }
    let coeffs = interpolate(d, &values, d.size() / c.blowup)?;
    let indices = queries(&mut t, &coeffs, c, domain.size());
    bytes.extend(coeffs.iter().flat_map(|x| x.to_bytes()));
    write_rows(
        false,
        &mut bytes,
        &trace,
        &positions(&indices, domain.size()),
        |i| rows[i].as_ref().to_vec(),
    )?;
    for tree in std::iter::once(&composition).chain(&layers) {
        let at = positions(&indices, tree.rows().len());
        write_rows(false, &mut bytes, tree, &at, |i| tree.rows()[i].to_vec())?;
    }
    Ok(bytes)
}

/// Steps 1 to 3, then the FRI queries. The AIR is never evaluated at a query.
pub fn verify<const W: usize, A: Air<W>>(air: &A, c: StarkConfig, bytes: &[u8]) -> Result<()> {
    let Prefix {
        domain,
        mut t,
        trace,
        composition,
        claims,
        rest,
    } = read_prefix(air, c, bytes)?;
    let mut reader = Reader(rest, false);
    let width = air.width();
    let lambda = combination(&mut t, width);
    let wz = claims.z * F::root_of_unity(air.height());
    let mut d = domain;
    let mut rounds = vec![];
    let mut root = composition;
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
    let rows = reader.rows(
        trace,
        domain.size(),
        &positions(&indices, domain.size()),
        width,
        |r| air.leaf(r),
    )?;
    let mut expected = vec![E::ZERO; c.queries];
    for (round, (grid, root, beta)) in rounds.into_iter().enumerate() {
        let values = reader.pairs(root, grid.size(), &indices)?;
        let h = grid.size() / 2;
        for (q, &i) in indices.iter().enumerate() {
            let j = q * 2;
            let side = i % grid.size() / h;
            let mut pair = [values[j], values[j + 1]];
            if round == 0 {
                for (k, v) in pair.iter_mut().enumerate() {
                    let x = grid.point(i % h + k * h);
                    *v = quotient(x, &rows[j + k], *v, &claims, wz, &lambda);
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
    use crate::{FibonacciTrace, PublicInputs};

    fn fibonacci(n: usize) -> PublicInputs {
        FibonacciTrace::generate(F::ONE, F::ONE, n)
            .unwrap()
            .public_inputs()
    }
    fn config(blowup: usize, queries: usize, final_size: usize) -> StarkConfig {
        StarkConfig {
            blowup,
            queries,
            final_size,
            ..StarkConfig::default()
        }
    }
    fn random(state: &mut u64) -> F {
        *state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        F::new(((*state >> 33) % 2013265921) as u32)
    }
    fn random_ext(state: &mut u64) -> E {
        E::new(std::array::from_fn(|_| random(state)))
    }

    /// The Fibonacci residuals written out over E, independent of `lift`.
    fn direct(p: &PublicInputs, [a, b]: [E; 2], [c, d]: [E; 2]) -> Vec<E> {
        vec![
            c - b,
            d - a - b,
            a - p.initial[0],
            b - p.initial[1],
            a - p.final_state[0],
            b - p.final_state[1],
        ]
    }

    #[test]
    fn lift_equals_the_residuals_written_over_the_extension() {
        let air = fibonacci(16);
        let mut s = 7;
        for _ in 0..20 {
            let (r, n) = (
                [random_ext(&mut s), random_ext(&mut s)],
                [random_ext(&mut s), random_ext(&mut s)],
            );
            let got: Vec<E> = lift(&air, &r, &n).into_iter().map(|(_, v)| v).collect();
            assert_eq!(got, direct(&air, r, n));
        }
    }

    #[test]
    fn lift_is_the_identity_on_base_rows() {
        let air = fibonacci(16);
        let mut s = 9;
        let r = [random(&mut s), random(&mut s)];
        let n = [random(&mut s), random(&mut s)];
        let mut base = vec![];
        air.residuals(&r, &n, |k, v| base.push((k, E::from(v))));
        assert_eq!(base, lift(&air, &r.map(E::from), &n.map(E::from)));
    }

    #[test]
    fn claims_equal_the_evaluations_at_z_and_wz() {
        let c = StarkConfig::default();
        let air = fibonacci(32);
        let o = open(&air, c).unwrap();
        let w = F::root_of_unity(32);
        let z = o.claims.z;
        assert!(!in_domain(o.domain, z) && !in_domain(o.domain, z * w));
        let trace = FibonacciTrace::generate(F::ONE, F::ONE, 32).unwrap();
        // Barycentric evaluation over H from the raw trace column.
        let eval = |col: &[F], x: E| {
            let mut sum = E::ZERO;
            let mut p = F::ONE;
            for &v in col {
                sum += (x - p).inverse().unwrap() * (v * p);
                p *= w;
            }
            sum * (x.pow(32) - F::ONE) * F::new(32).inverse().unwrap()
        };
        for k in 0..2 {
            assert_eq!(o.claims.at_z[k], eval(&trace.columns()[k], z));
            assert_eq!(o.claims.at_wz[k], eval(&trace.columns()[k], z * w));
        }
    }

    #[test]
    fn honest_proofs_verify_and_every_byte_matters() {
        for (n, b, q, f) in [(8, 4, 8, 16), (64, 4, 32, 16), (64, 8, 16, 32)] {
            let c = config(b, q, f);
            let air = fibonacci(n);
            let proof = prove(&air, c).unwrap();
            verify(&air, c, &proof).unwrap();
        }
        let c = config(4, 4, 16);
        let air = fibonacci(16);
        let proof = prove(&air, c).unwrap();
        for i in 0..proof.len() {
            let mut bad = proof.clone();
            bad[i] ^= 1;
            assert!(verify(&air, c, &bad).is_err(), "byte {i}");
        }
        assert!(verify(&air, c, &proof[..proof.len() - 1]).is_err());
    }

    #[test]
    fn claims_are_checked_against_the_identity_and_the_statement() {
        let c = StarkConfig::default();
        let air = fibonacci(32);
        let o = open(&air, c).unwrap();
        let tail = o.bytes.len() - 5 * 16;
        for k in 0..5 {
            let mut bytes = o.bytes.clone();
            let at = tail + 16 * k..tail + 16 * (k + 1);
            let v = E::from_bytes(bytes[at.clone()].try_into().unwrap()).unwrap();
            bytes[at].copy_from_slice(&(v + E::ONE).to_bytes());
            assert_eq!(read_prefix(&air, c, &bytes).err(), Some(IDENTITY));
        }
        let mut false_air = air;
        false_air.final_state[1] += F::ONE;
        assert_eq!(read_prefix(&false_air, c, &o.bytes).err(), Some(IDENTITY));
    }

    #[test]
    fn other_formats_and_parameters_are_refused() {
        use crate::experimental::{self, Mode};
        let c = StarkConfig::default();
        let air = fibonacci(64);
        let proof = prove(&air, c).unwrap();
        for mode in [Mode::Ext, Mode::Deep] {
            let other = experimental::prove(&air, c, mode).unwrap().0;
            assert!(verify(&air, c, &other).is_err());
            assert!(experimental::verify(&air, c, mode, &proof).is_err());
        }
        assert!(super::super::deepali::verify(&air, c, &proof).is_err());
        assert!(verify(&air, config(8, 32, 16), &proof).is_err());
    }
}
