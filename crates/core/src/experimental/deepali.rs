//! DEEP-ALI prototype for the Fibonacci AIR (062, engineering prototype).
//!
//! The existing modes check the AIR identity only at the in-domain query
//! points (061, T1). This mode checks it once, at a random point z outside the
//! evaluation domain, and lets FRI link the claimed values at z to the
//! committed polynomials. It is not selected by [`super::Mode`]: the proof has
//! its own header and version, and no existing format changes.
//!
//! Schedule so far:
//! 1. the prover commits the trace, draws the composition weights and commits
//!    the composition;
//! 2. it draws z from the transcript outside the domain, evaluates every trace
//!    column at z and at ωz and the composition at z, and binds the five claims;
//! 3. the verifier replays the transcript to z and checks, once, that the
//!    composition the AIR demands at z equals the claimed C(z). It uses the
//!    weights of `ext`, and the factors and shifts of `quartic::Weights`, over
//!    the extension field.
use super::Reader;
use crate::{
    BabyBear as F, BabyBearExt4 as E, Domain, PublicInputs, Result, StarkConfig,
    challenge::Challenges,
    deep::outside,
    merkle::{Digest, Tree},
    quartic::{Air, Scope, Weights},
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

/// `PublicInputs::residuals` over the extension field: the same polynomials in
/// the same order and scopes, at rows with extension-field entries.
fn residuals(p: &PublicInputs, [a, b]: [E; WIDTH], next: [E; WIDTH]) -> [(Scope, E); 6] {
    use Scope::*;
    [
        (LinearStep, next[0] - b),
        (LinearStep, next[1] - a - b),
        (First, a - p.initial[0]),
        (First, b - p.initial[1]),
        (Last, a - p.final_state[0]),
        (Last, b - p.final_state[1]),
    ]
}
/// The composition `quartic::Weights` defines, at the extension-field point `z`
/// from the trace rows `at_z` and `at_wz` there. Each residual is multiplied by
/// its vanishing factor and by `a + b·shift`, as in `Weights::sum`.
pub fn expected_composition(
    air: &PublicInputs,
    weights: &Weights,
    z: E,
    at_z: [E; WIDTH],
    at_wz: [E; WIDTH],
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
    let res = residuals(air, at_z, at_wz);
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

/// The verifier after step 3: the transcript is bound through the claims, and
/// the AIR identity at z holds.
pub struct Prefix<'a> {
    pub domain: Domain,
    pub t: Challenges,
    pub trace: Digest,
    pub composition: Digest,
    pub claims: Claims,
    /// The proof bytes after the claims.
    pub rest: &'a [u8],
}
/// Steps 1 to 3 for the verifier: read the roots and claims, replay the
/// transcript to z and check the AIR identity there.
pub fn read_prefix<'a>(air: &PublicInputs, c: StarkConfig, bytes: &'a [u8]) -> Result<Prefix<'a>> {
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
    let claims = Claims {
        z,
        at_z: [reader.ext()?, reader.ext()?],
        at_wz: [reader.ext()?, reader.ext()?],
        comp: reader.ext()?,
    };
    t.bind(b"claims", 0, &claims.to_bytes());
    if expected_composition(air, &weights, z, claims.at_z, claims.at_wz)? != claims.comp {
        return Err("AIR identity fails at the out-of-domain point");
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

    const IDENTITY: &str = "AIR identity fails at the out-of-domain point";

    #[test]
    fn lifted_residuals_equal_the_base_field_ones() {
        let air = fibonacci(16);
        let trace = FibonacciTrace::generate(F::ONE, F::ONE, 16).unwrap();
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        let mut random = move || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            F::new(((state >> 33) % 2013265921) as u32)
        };
        let mut rows: Vec<([F; 2], [F; 2])> = (0..8)
            .map(|_| ([random(), random()], [random(), random()]))
            .collect();
        // Genuine consecutive rows make every transition residual vanish.
        let c = trace.columns();
        rows.push(([c[0][3], c[1][3]], [c[0][4], c[1][4]]));
        for (r, s) in rows {
            let mut base = vec![];
            air.residuals(&r, &s, |k, v| base.push((k, E::from(v))));
            assert_eq!(base, residuals(&air, r.map(E::from), s.map(E::from)));
        }
    }

    #[test]
    fn composition_formula_matches_the_committed_values_in_domain() {
        let c = StarkConfig::default();
        let air = fibonacci(32);
        let o = open(&air, c).unwrap();
        let (m, b) = (o.domain.size(), o.domain.size() / 32);
        for i in [0, 1, 5, 17, m / 2, m - 1] {
            let (r, s) = (o.rows[i], o.rows[(i + b) % m]);
            let x = E::from(o.domain.point(i));
            let got = expected_composition(&air, &o.weights, x, r.map(E::from), s.map(E::from));
            assert_eq!(got.unwrap(), o.comp[i], "point {i}");
        }
        // Outside the domain, the honest claims satisfy the same formula.
        let k = o.claims;
        assert_eq!(
            expected_composition(&air, &o.weights, k.z, k.at_z, k.at_wz).unwrap(),
            k.comp
        );
    }

    #[test]
    fn honest_prefix_is_accepted_and_replays_the_prover() {
        let c = StarkConfig::default();
        let air = fibonacci(64);
        let mut o = open(&air, c).unwrap();
        let mut p = read_prefix(&air, c, &o.bytes).unwrap();
        assert_eq!(
            (p.trace, p.composition),
            (o.trace.root(), o.composition.root())
        );
        assert_eq!(p.claims, o.claims);
        assert!(p.rest.is_empty());
        // Both sides stand at the same transcript state.
        assert_eq!(p.t.draw(b"next", 0), o.t.draw(b"next", 0));
    }

    #[test]
    fn tampered_claims_are_rejected() {
        let c = StarkConfig::default();
        let air = fibonacci(32);
        let o = open(&air, c).unwrap();
        let start = o.bytes.len() - Claims::BYTES;
        let names = ["T_0(z)", "T_1(z)", "T_0(wz)", "T_1(wz)", "C(z)"];
        for (k, name) in names.iter().enumerate() {
            // A change in the base coordinate and one in an extension coordinate.
            for delta in [E::ONE, E::new([F::ZERO, F::ZERO, F::ONE, F::ZERO])] {
                let mut bytes = o.bytes.clone();
                let at = start + 16 * k..start + 16 * (k + 1);
                let value = E::from_bytes(bytes[at.clone()].try_into().unwrap()).unwrap();
                bytes[at].copy_from_slice(&(value + delta).to_bytes());
                assert_eq!(read_prefix(&air, c, &bytes).err(), Some(IDENTITY), "{name}");
            }
        }
    }

    #[test]
    fn claims_are_tied_to_the_commitments_and_the_statement() {
        let c = StarkConfig::default();
        let air = fibonacci(32);
        let o = open(&air, c).unwrap();
        // Another root changes the weights or z, so the old claims no longer fit.
        for byte in [8, 8 + 31, 8 + 32, 8 + 63] {
            let mut bytes = o.bytes.clone();
            bytes[byte] ^= 1;
            assert_eq!(
                read_prefix(&air, c, &bytes).err(),
                Some(IDENTITY),
                "byte {byte}"
            );
        }
        // The same proof under a false final state.
        let mut false_air = air;
        false_air.final_state[1] += F::ONE;
        assert_eq!(read_prefix(&false_air, c, &o.bytes).err(), Some(IDENTITY));
        // Framing.
        assert!(read_prefix(&air, c, &o.bytes[..o.bytes.len() - 1]).is_err());
        let mut other = o.bytes.clone();
        other[3] = b'4';
        assert_eq!(
            read_prefix(&air, c, &other).err(),
            Some("wrong proof kind or version")
        );
    }
}
