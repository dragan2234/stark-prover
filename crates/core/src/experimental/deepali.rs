//! DEEP-ALI prototype for the Fibonacci AIR (062, engineering prototype).
//!
//! The existing modes check the AIR identity only at the in-domain query
//! points (061, T1). This mode checks it once, at a random point z outside the
//! evaluation domain, and lets FRI link the claimed values at z to the
//! committed polynomials. It is not selected by [`super::Mode`]: the proof has
//! its own header and version, and no existing format changes.
//!
//! Prover schedule (this file, steps 1 and 2):
//! 1. commit the trace, draw the composition weights, commit the composition;
//! 2. draw z from the transcript outside the domain, evaluate every trace
//!    column at z and at ωz and the composition at z, and bind the five claims.
use crate::{
    BabyBear as F, BabyBearExt4 as E, Domain, PublicInputs, Result, StarkConfig,
    challenge::Challenges,
    deep::outside,
    merkle::Tree,
    quartic::{Air, Weights},
};

/// Version byte of the deepali transcript and header (ext is 2, deep 3, mem 4).
pub const VERSION: u8 = 5;
/// Magic of the deepali proof header (ext and deep use STK4, STK5 and STK6).
pub const MAGIC: [u8; 4] = *b"STK7";
/// Trace columns of the Fibonacci AIR.
const WIDTH: usize = 2;

/// What the prover sends outside the domain: both trace columns at z and ωz,
/// and the composition at z. The point z itself is derived, not sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Claims {
    pub z: E,
    pub at_z: [E; WIDTH],
    pub at_wz: [E; WIDTH],
    pub comp: E,
}
impl Claims {
    /// Encoded length: five quartic elements.
    pub const BYTES: usize = (2 * WIDTH + 1) * 16;
    /// `at_z`, then `at_wz`, then `comp`.
    pub fn to_bytes(&self) -> Vec<u8> {
        self.at_z
            .iter()
            .chain(&self.at_wz)
            .chain([&self.comp])
            .flat_map(|v| v.to_bytes())
            .collect()
    }
    /// The claims an honest prover sends, as the evaluations at `z` and `ωz` of
    /// the polynomials of degree below `n` behind the trace rows and composition
    /// values on `d`. Their values on the subcoset `offset·H` determine them.
    pub fn evaluate(n: usize, d: Domain, rows: &[[F; WIDTH]], comp: &[E], z: E) -> Result<Self> {
        let step = d.size() / n;
        let sub = Domain::new(n, d.offset())?;
        let column =
            |k: usize| sub.ifft(&rows.iter().step_by(step).map(|r| r[k]).collect::<Vec<_>>());
        let columns = [column(0)?, column(1)?];
        let wz = z * F::root_of_unity(n);
        let at = |x: E| [horner(&columns[0], x), horner(&columns[1], x)];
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
fn horner(coefficients: &[F], x: E) -> E {
    coefficients.iter().rev().fold(E::ZERO, |a, &c| a * x + c)
}

/// Whether `v` is a point of the evaluation domain.
fn in_domain(d: Domain, v: E) -> bool {
    v.0[1..] == [F::ZERO; 3]
        && (v.0[0] * d.offset().inverse().expect("nonzero offset")).pow(d.size() as u32) == F::ONE
}
/// The out-of-domain point. `deep::outside` already rejects base-field values,
/// so neither z nor ωz can lie in the domain; the loop states that requirement.
pub fn point(t: &mut Challenges, d: Domain, n: usize) -> E {
    let w = F::root_of_unity(n);
    loop {
        let z = outside(t);
        if !in_domain(d, z) && !in_domain(d, z * w) {
            return z;
        }
    }
}

fn start(a: &PublicInputs, c: StarkConfig) -> Result<(Domain, Challenges, Vec<u8>)> {
    let n = a.height();
    let d = c.domain(n)?;
    let mut t = Challenges::new(<PublicInputs as Air<WIDTH>>::KIND, VERSION);
    let header = [
        MAGIC.as_slice(),
        &[VERSION],
        <PublicInputs as Air<WIDTH>>::KIND,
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

/// The prover after steps 1 and 2. `bytes` holds the header, both roots and the
/// claims; `t` is bound through the claims.
pub struct Opened {
    pub domain: Domain,
    pub t: Challenges,
    pub bytes: Vec<u8>,
    pub rows: Vec<[F; WIDTH]>,
    pub trace: Tree<WIDTH>,
    pub weights: Weights,
    pub comp: Vec<E>,
    pub composition: Tree<4>,
    pub claims: Claims,
}
/// Steps 1 and 2 for an honest prover.
pub fn open(air: &PublicInputs, c: StarkConfig) -> Result<Opened> {
    let (domain, mut t, mut bytes) = start(air, c)?;
    let mut grid = Vec::new();
    let (rows, _) = air.extend_main(domain, &mut grid)?;
    let trace = Tree::new(rows.iter().map(|r| air.leaf(r)).collect())?;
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
        weights,
        comp,
        composition,
        claims,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FibonacciTrace;

    fn fibonacci(n: usize) -> PublicInputs {
        FibonacciTrace::generate(F::ONE, F::ONE, n)
            .unwrap()
            .public_inputs()
    }
    /// Σ values[i]·L_i(x) over the points offset·g^i, for x outside that set,
    /// by the barycentric form L_i(x) = p_i (x^k − o^k) / (k o^k (x − p_i)).
    fn lagrange(values: &[E], offset: F, x: E) -> E {
        let k = values.len();
        let g = F::root_of_unity(k);
        let ok = offset.pow(k as u32);
        let mut p = offset;
        let mut sum = E::ZERO;
        for &v in values {
            sum += v * p * (x - p).inverse().unwrap();
            p *= g;
        }
        sum * (x.pow(k as u128) - ok) * (F::new(k as u32) * ok).inverse().unwrap()
    }
    fn lift(values: impl Iterator<Item = F>) -> Vec<E> {
        values.map(E::from).collect()
    }

    #[test]
    fn claims_equal_the_evaluations_at_z_and_wz() {
        let c = StarkConfig::default();
        for n in [16, 64] {
            let air = fibonacci(n);
            let o = open(&air, c).unwrap();
            let w = F::root_of_unity(n);
            let z = o.claims.z;
            assert!(!in_domain(o.domain, z) && !in_domain(o.domain, z * w));
            let trace = FibonacciTrace::generate(F::ONE, F::ONE, n).unwrap();
            for (x, claimed) in [(z, o.claims.at_z), (z * w, o.claims.at_wz)] {
                for k in 0..WIDTH {
                    // Over H, from the raw trace column: no FFT or LDE involved.
                    let raw = lift(trace.columns()[k].iter().copied());
                    assert_eq!(claimed[k], lagrange(&raw, F::ONE, x), "n {n} column {k}");
                    // Over D, from the committed rows, all of them.
                    let lde = lift(o.rows.iter().map(|r| r[k]));
                    assert_eq!(claimed[k], lagrange(&lde, o.domain.offset(), x));
                }
            }
            // The composition has degree below n, so all of D determines it.
            assert_eq!(o.claims.comp, lagrange(&o.comp, o.domain.offset(), z));
        }
    }

    #[test]
    fn z_comes_from_the_transcript_after_both_commitments() {
        let c = StarkConfig::default();
        let air = fibonacci(32);
        let o = open(&air, c).unwrap();
        let (domain, mut t, header) = start(&air, c).unwrap();
        t.bind(b"trace", 0, &o.trace.root());
        Weights::draw(&mut t, air.count());
        t.bind(b"composition", 0, &o.composition.root());
        assert_eq!(point(&mut t, domain, 32), o.claims.z);
        let mut expected = header;
        expected.extend(o.trace.root());
        expected.extend(o.composition.root());
        expected.extend(o.claims.to_bytes());
        assert_eq!(o.bytes, expected);
        assert_eq!(o.bytes.len(), 8 + 32 + 32 + Claims::BYTES);
        assert_eq!(open(&air, c).unwrap().bytes, o.bytes, "deterministic");
    }

    #[test]
    fn domain_membership() {
        let d = StarkConfig::default().domain(16).unwrap();
        let w = F::root_of_unity(16);
        assert!(in_domain(d, E::from(d.point(5))));
        assert!(in_domain(d, E::from(d.point(5) * w)));
        assert!(!in_domain(d, E::ONE), "H and D are disjoint cosets");
        assert!(!in_domain(
            d,
            E::new([d.point(5), F::ONE, F::ZERO, F::ZERO])
        ));
    }
}
