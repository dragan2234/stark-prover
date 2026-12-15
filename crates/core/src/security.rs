//! Soundness estimates for this repository's protocols (Experiment 061).
//!
//! This module turns protocol parameters into soundness-error terms. It proves
//! nothing. Every term records its formula, the source of the formula and a
//! [`Basis`]. Every total says which notion of soundness it measures. The
//! derivations, premises and cross-checks are in
//! `docs/experiments/061-security-transcript.md`.
//!
//! # Notation
//!
//! | Symbol | Meaning |
//! |---|---|
//! | p | BabyBear modulus 2013265921; log₂ p ≈ 30.907 |
//! | F_ch | Challenge field F_{p^k}: k = 1 in v1 and k = 4 in stark4, as implemented |
//! | n, b, ρ | Trace height, blowup and rate ρ = 1/b |
//! | \|D\| | Evaluation domain size b·n |
//! | r | FRI folds: max(log₂\|D\| − log₂ final_size, 1) |
//! | q, g | Queries and grinding bits. No implemented protocol grinds, so g = 0 |
//! | δ_U | Unique-decoding radius (1 − ρ)/2 |
//! | κ | (2n − 1)/\|D\|. For a false statement, the check's right-hand side R agrees with the decoded composition G on at most κ\|D\| points of D (061, degree lemma) |
//!
//! # Estimates
//!
//! - [`Report::elementary`] is the headline. It covers the implemented protocol
//!   under unique decoding, with the 061 elementary query bound. It is
//!   conditional on a derivation made in this repository.
//! - [`Report::path`] uses the same field terms with the 050 path bound, for
//!   ext, extmp, deep and deepmp. It is conditional and has had AI review only.
//! - [`Report::ceiling`] is an upper bound from the T1 attack. No analysis can
//!   give more.
//! - [`Report::legacy`] is q·log₂ b + g, the ethSTARK-style heuristic. T1 shows
//!   it does not hold for these protocols.
//! - [`Report::deep_ali`] applies soundcalc's formulas to a DEEP-ALI protocol
//!   with the same parameters. No such protocol is implemented.
//!
//! When a premise of a bound fails, the estimate is [`Estimate::NotApplicable`]
//! with the reason. No other bound is substituted.
//!
//! # Soundness notions
//!
//! - **Interactive:** −log₂ of the sum of every error term except the hash
//!   term. It bounds one execution of the interactive protocol with ideal
//!   commitments. Grinding does not enter it: proof-of-work changes no
//!   acceptance probability.
//! - **Fiat–Shamir:** the minimum over all terms, each with its grinding bits
//!   added. Taking the minimum over rounds is soundcalc's round-by-round
//!   convention (Canetti et al., ePrint 2019/1261). The 128-bit cap for
//!   BLAKE3-256 collisions plays the role of `p3-security`'s
//!   commitment-collision term; soundcalc has none. The figure assumes
//!   round-by-round soundness with these per-round errors, which nobody has
//!   proven for these protocols. An adversary that makes 2^t hash calls then
//!   succeeds with probability about 2^(t − bits).

use crate::{
    BabyBear, BabyBearExt4 as E, MODULUS, Result, StarkConfig,
    quartic::{Air, Scope},
};
use std::f64::consts::LN_2;
use std::fmt;

const ELEMENTARY: &str = "061 H2 bound 1: case split at δ = (1 − κ)/3, or (1 − κ)/6 in v1, over BCIKS20 unique-decoding correlated agreement and FRI query soundness. Local derivation, reviewed by one AI critic";
const PATH: &str =
    "050 §2–§5, claim F9: common agreement along the query paths. Local derivation, AI review only";
const BATCHING: &str = "BCHKS25 Cor. 1.4 at δ_U, affine batching, as soundcalc's unique-decoding error_linear applies it";
const PROJECTION: &str = "BCHKS25 Cor. 1.4 as for batching, applied to one of the two v1 VM projections by the 061 H2 v1 VM case. Local application";
const FOLD: &str = "BCHKS25 Cor. 1.4 per fold, as soundcalc's _get_commit_phase_error";
const FOLD_V1: &str = "BCHKS25 Cor. 1.4 per fold, with a union bound over v1's three coordinate-wise folded columns (061). Local application";
const ALI: &str = "061 degree lemma, ALI step: with independent weights the bad weights form a proper subspace. Local derivation";
const MEMORY: &str = "060 M5, product collision. Local derivation, conditional";
const MASK: &str = "050 §3, the DEEP mask on the FRI input. Local derivation";
const HASH: &str = "BLAKE3-256 generic collision bound. Computational assumption, Fiat–Shamir only";
const SC_BATCHING: &str =
    "soundcalc _get_batching_error: BCHKS25 Cor. 1.4 (unique) or Thm 4.2 (Johnson)";
const SC_FOLD: &str = "soundcalc _get_commit_phase_error: BCHKS25 Cor. 1.4 or Thm 4.2 per fold";
const SC_QUERY: &str = "soundcalc _get_query_phase_error: (1 − θ)^q · 2^−g";
const SC_ALI: &str = "soundcalc _get_DEEP_ALI_errors: Ha22 Thm 8, keeping the factor C";
const SC_DEEP: &str = "soundcalc _get_DEEP_ALI_errors: Ha22 Thm 8, two opening points";

fn log2_p() -> f64 {
    f64::from(MODULUS).log2()
}

/// log₂ Σ 2^lᵢ, without leaving the log domain.
fn log2_sum(logs: impl Iterator<Item = f64>) -> f64 {
    let logs: Vec<f64> = logs.collect();
    let max = logs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if !max.is_finite() {
        return max;
    }
    max + logs.iter().map(|l| (l - max).exp2()).sum::<f64>().log2()
}

/// One of the six proof modes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protocol {
    /// Wire protocol 1 (`stark` and `vm`). Every challenge is in F_p, and FRI
    /// folds three columns coordinate-wise.
    V1,
    /// `stark4 ext`. Challenges are in F_{p^4}, and FRI tests one input C + Σ γⱼTⱼ.
    Ext,
    /// `stark4 extmp`: the `ext` IOP with a compact opening encoding.
    Extmp,
    /// `stark4 deep`: `ext` with one DEEP point on the FRI input. It does not
    /// evaluate the AIR out of domain.
    Deep,
    /// `stark4 deepmp`: the `deep` IOP with a compact opening encoding.
    Deepmp,
    /// `stark4 mem`: `ext` with the 060 memory argument.
    Mem,
}

impl Protocol {
    pub const ALL: [Self; 6] = [
        Self::V1,
        Self::Ext,
        Self::Extmp,
        Self::Deep,
        Self::Deepmp,
        Self::Mem,
    ];

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == s)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::V1 => "v1",
            Self::Ext => "ext",
            Self::Extmp => "extmp",
            Self::Deep => "deep",
            Self::Deepmp => "deepmp",
            Self::Mem => "mem",
        }
    }

    /// The challenge-field degree k as implemented: 1 in v1 and 4 in stark4.
    pub fn implemented_extension(self) -> u32 {
        if self == Self::V1 { 1 } else { 4 }
    }

    fn deep(self) -> bool {
        matches!(self, Self::Deep | Self::Deepmp)
    }
}

/// Which AIR the statement is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AirKind {
    Fibonacci,
    Vm,
}

impl AirKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Fibonacci => "Fibonacci",
            Self::Vm => "VM",
        }
    }
}

/// The AIR as the calculator sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    pub air: AirKind,
    /// Trace height n.
    pub height: usize,
    /// Committed trace columns w. In mem this includes the memory and product columns.
    pub width: usize,
    /// Constraint count C, as the composition weights count them.
    pub constraints: usize,
    /// The largest constraint degree d, over every scope.
    pub degree: usize,
    /// The largest degree among First, Last, Deadline and LinearStep
    /// constraints. Their composition factors add degree n − 1 (Z_H/(X − c)
    /// times a shift, or the shift x^(n−1)), so the 061 degree lemma needs 1
    /// here, against 2 for Step and All.
    pub boundary_degree: usize,
}

impl Shape {
    /// The Fibonacci AIR: two columns and six linear constraints, two
    /// LinearStep, two First and two Last.
    pub fn fibonacci(height: usize) -> Self {
        Self {
            air: AirKind::Fibonacci,
            height,
            width: 2,
            constraints: 6,
            degree: 1,
            boundary_degree: 1,
        }
    }
}

/// The largest residual degrees of an AIR, over every scope and over the
/// boundary scopes (First, Last, Deadline and LinearStep).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Degrees {
    pub all: usize,
    pub boundary: usize,
}

/// Measures [`Degrees`] for a quartic AIR. Every residual is restricted to a
/// line through two fixed pseudo-random rows, and the degree of the
/// restriction is read from its finite differences at t = 0, …, 5. Degrees up
/// to 4 are exact, and 5 means at least 5. The restriction of a degree-d
/// residual has lower degree only if its top form vanishes in the line's
/// direction, which happens with probability at most d/p (Schwartz–Zippel).
/// A memory AIR is measured with fixed nonzero challenges bound.
pub fn degrees<const W: usize, A: Air<W>>(air: &A) -> Degrees {
    if A::MEMORY {
        let alpha = E::new([3, 5, 7, 11].map(BabyBear::new));
        let gamma = E::new([13, 17, 19, 23].map(BabyBear::new));
        if let Ok(bound) = air.bind_memory(alpha, gamma) {
            return measure(&bound);
        }
    }
    measure(air)
}

fn measure<const W: usize>(air: &impl Air<W>) -> Degrees {
    const POINTS: u32 = 6;
    let width = air.width();
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = || {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        BabyBear::new(((z ^ (z >> 31)) % u64::from(MODULUS)) as u32)
    };
    let start: Vec<BabyBear> = (0..2 * width).map(|_| next()).collect();
    let direction: Vec<BabyBear> = (0..2 * width).map(|_| next()).collect();
    let mut samples: Vec<Vec<(Scope, BabyBear)>> = vec![];
    for t in 0..POINTS {
        let t = BabyBear::new(t);
        let point: Vec<BabyBear> = start
            .iter()
            .zip(&direction)
            .map(|(&a, &d)| a + t * d)
            .collect();
        let mut residuals = vec![];
        air.residuals(&point[..width], &point[width..], |scope, v| {
            residuals.push((scope, v))
        });
        samples.push(residuals);
    }
    let mut result = Degrees {
        all: 0,
        boundary: 0,
    };
    for i in 0..samples[0].len() {
        let mut differences: Vec<BabyBear> = samples.iter().map(|s| s[i].1).collect();
        let mut degree = 0;
        for k in 1..POINTS as usize {
            differences = differences.windows(2).map(|w| w[1] - w[0]).collect();
            if differences.iter().any(|&v| v != BabyBear::ZERO) {
                degree = k;
            }
        }
        result.all = result.all.max(degree);
        if !matches!(samples[0][i].0, Scope::Step | Scope::All) {
            result.boundary = result.boundary.max(degree);
        }
    }
    result
}

/// Protocol parameters. [`Parameters::implemented`] gives today's values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parameters {
    pub blowup: usize,
    pub queries: usize,
    pub final_size: usize,
    pub max_domain: usize,
    /// Proof-of-work bits before the query phase. No implemented protocol has any.
    pub grinding: u32,
    /// The challenge-field degree k, so that F_ch = F_{p^k}.
    pub extension: u32,
}

impl Parameters {
    /// `StarkConfig::default()`, the protocol's own challenge field and no grinding.
    pub fn implemented(protocol: Protocol) -> Self {
        let c = StarkConfig::default();
        Self {
            blowup: c.blowup,
            queries: c.queries,
            final_size: c.final_size,
            max_domain: c.max_domain,
            grinding: 0,
            extension: protocol.implemented_extension(),
        }
    }
}

/// How far a term can be trusted, strongest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Basis {
    /// A published theorem, applied as the cited tool applies it.
    Published,
    /// A computational assumption: the collision resistance of BLAKE3-256.
    Assumption,
    /// Derived in this repository and not externally reviewed. It holds only
    /// if the derivation and its premises do.
    Derived,
}

impl Basis {
    pub fn label(self) -> &'static str {
        match self {
            Self::Published => "published",
            Self::Assumption => "assumption",
            Self::Derived => "derived",
        }
    }
}

/// One soundness-error term.
#[derive(Clone, Debug, PartialEq)]
pub struct Term {
    pub name: String,
    /// The formula as evaluated, in the module's notation.
    pub formula: &'static str,
    /// The paper and theorem, or the repository document, behind the formula.
    pub source: &'static str,
    pub basis: Basis,
    /// log₂ ε for one interactive run. It is at most 0 whenever the bound is
    /// non-trivial.
    pub log2_error: f64,
    /// Proof-of-work bits that a Fiat–Shamir attacker pays for each retry of
    /// this round. They count only in the Fiat–Shamir figure: grinding changes
    /// no acceptance probability of one interactive run.
    pub grinding: f64,
    /// Counted only in the Fiat–Shamir figure.
    pub fiat_shamir_only: bool,
}

impl Term {
    fn new(
        name: impl Into<String>,
        formula: &'static str,
        source: &'static str,
        basis: Basis,
        log2_error: f64,
    ) -> Self {
        Self {
            name: name.into(),
            formula,
            source,
            basis,
            log2_error,
            grinding: 0.0,
            fiat_shamir_only: false,
        }
    }

    fn hash() -> Self {
        Self {
            fiat_shamir_only: true,
            ..Self::new("hash collision", "2^−128", HASH, Basis::Assumption, -128.0)
        }
    }

    /// Bits for one interactive run, without grinding.
    pub fn bits(&self) -> f64 {
        -self.log2_error
    }

    /// Bits in the Fiat–Shamir figure: [`Term::bits`] plus the grinding.
    pub fn fiat_shamir_bits(&self) -> f64 {
        self.bits() + self.grinding
    }
}

/// The terms of one estimate.
#[derive(Clone, Debug, PartialEq)]
pub struct Analysis {
    pub terms: Vec<Term>,
}

impl Analysis {
    /// −log₂ Σ ε over the interactive terms, or 0 if the sum exceeds 1. This
    /// bounds one execution of the interactive protocol with ideal commitments.
    /// Grinding does not enter it.
    pub fn interactive_bits(&self) -> f64 {
        let sum = log2_sum(
            self.terms
                .iter()
                .filter(|t| !t.fiat_shamir_only)
                .map(|t| t.log2_error),
        );
        (-sum).max(0.0)
    }

    /// The smallest term in bits, each with its grinding added and the hash
    /// cap included. The minimum over rounds is soundcalc's round-by-round
    /// convention, and the hash cap plays the role of `p3-security`'s
    /// commitment-collision term. It assumes round-by-round soundness, which
    /// is not proven here.
    pub fn fiat_shamir_bits(&self) -> f64 {
        self.terms
            .iter()
            .map(Term::fiat_shamir_bits)
            .fold(f64::INFINITY, f64::min)
            .max(0.0)
    }

    /// The weakest basis among the terms.
    pub fn basis(&self) -> Basis {
        self.terms
            .iter()
            .map(|t| t.basis)
            .max()
            .unwrap_or(Basis::Published)
    }

    pub fn term(&self, name: &str) -> Option<&Term> {
        self.terms.iter().find(|t| t.name == name)
    }
}

/// An estimate, or the premise that rules it out.
#[derive(Clone, Debug, PartialEq)]
pub enum Estimate {
    Applicable(Analysis),
    /// A premise fails for these parameters. No other bound is substituted.
    NotApplicable(&'static str),
}

impl Estimate {
    pub fn analysis(&self) -> Option<&Analysis> {
        match self {
            Self::Applicable(a) => Some(a),
            Self::NotApplicable(_) => None,
        }
    }
}

/// How the T1 attack's ceiling is supported for this mode and AIR.
///
/// The attack ran only at b = 4, with n = 16 and 32 for Fibonacci and n = 64
/// for the VM (`tests/query_point_attack.rs`). Elsewhere the ceiling is the
/// rate its construction predicts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evidence {
    /// The attack ran against this mode's verifier on this AIR.
    Measured,
    /// Not run. The mode runs the same IOP as a measured mode.
    SameIop,
    /// Not run for this mode and AIR. The argument in 061 H2 is unverified here.
    Unverified,
}

impl Evidence {
    pub fn label(self) -> &'static str {
        match self {
            Self::Measured => {
                "predicted rate; the attack was measured on this mode at b = 4 and n ≤ 64"
            }
            Self::SameIop => "predicted rate; not run, same IOP as a measured mode",
            Self::Unverified => "not run on this mode: unverified",
        }
    }
}

/// An upper bound on soundness from the T1 attack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ceiling {
    /// The probability that one query accepts the attack's false statement.
    pub per_query: f64,
    /// q·log₂(1/per_query): the attack wins one interactive run with
    /// probability 2^−bits, so no analysis can give more interactive bits.
    pub bits: f64,
    /// bits + g: the most any Fiat–Shamir figure can give.
    pub fiat_shamir_bits: f64,
    pub evidence: Evidence,
}

/// soundcalc's two proximity-gap regimes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Regime {
    /// Unique decoding: θ = (1 − ρ)/2 (BCHKS25 Cor. 1.4).
    Unique,
    /// Johnson bound with soundcalc's default gap (BCHKS25 Thm 4.2).
    Johnson,
}

impl Regime {
    pub fn name(self) -> &'static str {
        match self {
            Self::Unique => "unique decoding",
            Self::Johnson => "Johnson",
        }
    }
}

/// soundcalc's proximity-gap formulas at commit aa654545cf8c, in its operation
/// order, so that its floors are reproduced exactly
/// (`soundcalc/proxgaps/unique_decoding.py` and `johnson_bound.py`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Soundcalc {
    /// |F_ch|, computed as soundcalc does with `math.pow(p, k)`.
    pub field: f64,
    pub rate: f64,
}

impl Soundcalc {
    pub fn new(extension: u32, blowup: usize) -> Self {
        Self {
            field: f64::from(MODULUS).powf(f64::from(extension)),
            rate: 1.0 / blowup as f64,
        }
    }

    /// `get_proximity_parameter`: θ = (1 − ρ)/2, or θ = 1 − √ρ − η with
    /// η = max(ρ/20, √ρ/100) below |F| = 2^150 and √ρ/100 above.
    pub fn proximity(self, regime: Regime) -> f64 {
        match regime {
            Regime::Unique => (1.0 - self.rate) / 2.0,
            Regime::Johnson => {
                let s = self.rate.sqrt();
                let gap = if self.field > 2f64.powi(150) {
                    s / 100.0
                } else {
                    (self.rate / 20.0).max(s / 100.0)
                };
                1.0 - s - gap
            }
        }
    }

    /// `get_max_list_size`: 1, or L = 1/(2η√ρ).
    pub fn list_size(self, regime: Regime) -> f64 {
        match regime {
            Regime::Unique => 1.0,
            Regime::Johnson => {
                let s = self.rate.sqrt();
                let gap = 1.0 - s - self.proximity(regime);
                1.0 / (2.0 * gap * s)
            }
        }
    }

    /// `get_m`: m = max(⌈√ρ/(2η)⌉, 3). soundcalc recomputes η as 1 − √ρ − θ,
    /// so rounding can raise m by one: 51 instead of 50 with BabyBear⁵ at b = 2.
    pub fn multiplicity(self) -> u64 {
        let s = self.rate.sqrt();
        let eta = 1.0 - s - self.proximity(Regime::Johnson);
        ((s / (2.0 * eta)).ceil() as u64).max(3)
    }

    /// `get_error_linear` for a code of the given dimension.
    /// Unique decoding: (θ·dim/ρ + 1)/|F| (BCHKS25 Cor. 1.4).
    /// Johnson: ((2(m+½)⁵ + 3(m+½)θρ)·(dim/ρ)/(3ρ√ρ) + (m+½)/√ρ)/|F| (BCHKS25 Thm 4.2).
    pub fn linear(self, regime: Regime, dimension: f64) -> f64 {
        match regime {
            Regime::Unique => {
                let gamma = (1.0 - self.rate) / 2.0;
                let n = dimension / self.rate;
                (gamma * n + 1.0) / self.field
            }
            Regime::Johnson => {
                let s = self.rate.sqrt();
                let pp = self.proximity(regime);
                let m = self.multiplicity() as f64 + 0.5;
                let n = dimension / self.rate;
                let numerator = (2.0 * m.powf(5.0) + 3.0 * m * (pp * self.rate)) * n;
                let denominator = 3.0 * self.rate * s;
                (numerator / denominator + m / s) / self.field
            }
        }
    }
}

/// soundcalc's DEEP-ALI terms (`DeepAliCircuit` over `FRI`) for these
/// parameters: affine batching, binary folds and two opening points
/// (`max_combo` = 2). Each entry is a soundcalc term name and its raw error.
pub fn soundcalc_terms(
    regime: Regime,
    shape: Shape,
    parameters: Parameters,
    folds: usize,
) -> Result<Vec<(String, f64)>> {
    let s = Soundcalc::new(parameters.extension, parameters.blowup);
    let k = shape.height as f64;
    let size = k / s.rate;
    let theta = s.proximity(regime);
    if k + 2.0 >= (1.0 - theta) * size {
        return Err("soundcalc's multi-point condition n + 2 < (1 − θ)·|D| fails");
    }
    let mut terms = vec![("batching".to_string(), s.linear(regime, k))];
    let mut folded = 1.0;
    for i in 1..=folds {
        folded *= 2.0;
        terms.push((format!("commit round {i}"), s.linear(regime, k / folded)));
    }
    let grinding = 2f64.powi(-(parameters.grinding as i32));
    let query = (1.0 - theta).powf(parameters.queries as f64) * grinding;
    terms.push(("query phase".into(), query));
    let list = s.list_size(regime);
    terms.push(("ALI".into(), list * shape.constraints as f64 / s.field));
    let deep = shape.degree * (shape.height + 2 - 1) + (shape.height - 1);
    terms.push(("DEEP".into(), list * deep as f64 / (s.field - k - size)));
    Ok(terms)
}

fn deep_ali(regime: Regime, shape: Shape, parameters: Parameters, folds: usize) -> Estimate {
    match soundcalc_terms(regime, shape, parameters, folds) {
        Err(why) => Estimate::NotApplicable(why),
        Ok(terms) => {
            let grinding = f64::from(parameters.grinding);
            let mut terms: Vec<Term> = terms
                .into_iter()
                .map(|(name, error)| {
                    let (formula, source) = match name.as_str() {
                        "batching" => ("error_linear(ρ, n)", SC_BATCHING),
                        "query phase" => ("(1 − θ)^q; 2^−g in Fiat–Shamir", SC_QUERY),
                        "ALI" => ("L·C/|F_ch|", SC_ALI),
                        "DEEP" => ("L·(d(n + 1) + n − 1)/(|F_ch| − n − |D|)", SC_DEEP),
                        _ => ("error_linear(ρ, n/2^i)", SC_FOLD),
                    };
                    let mut term = Term::new(name, formula, source, Basis::Published, error.log2());
                    if term.name == "query phase" {
                        // soundcalc folds 2^−g into this term. One interactive
                        // run does not see it, so it moves to `grinding`.
                        term.log2_error += grinding;
                        term.grinding = grinding;
                    }
                    term
                })
                .collect();
            terms.push(Term::hash());
            Estimate::Applicable(Analysis { terms })
        }
    }
}

#[derive(Clone, Copy)]
enum Query {
    Elementary,
    Path,
}

/// The implemented protocol under unique decoding.
fn implemented(
    protocol: Protocol,
    shape: Shape,
    p: Parameters,
    folds: usize,
    query: Query,
) -> Estimate {
    use Estimate::NotApplicable;
    if shape.degree > 2 || shape.boundary_degree > 1 {
        return NotApplicable(
            "the 061 degree lemma needs Step and All constraints of degree at most 2, and First, Last, Deadline and LinearStep constraints of degree at most 1",
        );
    }
    let n = shape.height as f64;
    let size = (shape.height * p.blowup) as f64;
    let rho = 1.0 / p.blowup as f64;
    let unique = (1.0 - rho) / 2.0;
    let kappa = (2.0 * n - 1.0) / size;
    let field = f64::from(p.extension) * log2_p();
    let v1 = protocol == Protocol::V1;
    let (per_query, formula, source) = match query {
        Query::Elementary => {
            let delta = (1.0 - kappa) / if v1 { 6.0 } else { 3.0 };
            if delta <= 0.0 || delta > unique {
                return NotApplicable("the 061 bound needs 0 < δ ≤ (1 − ρ)/2");
            }
            if v1 && shape.air == AirKind::Vm && 2.0 * delta > unique {
                return NotApplicable("the 061 v1 VM case needs 2δ ≤ (1 − ρ)/2");
            }
            // In deep, 050 §3 needs only a common set larger than n. Here
            // |S| ≥ (1 − δ)|D| > n, because δ ≤ (1 − ρ)/2 < 1 − ρ.
            let formula = if v1 {
                "q·log₂((5+κ)/6)"
            } else {
                "q·log₂((2+κ)/3)"
            };
            ((-delta).ln_1p() / LN_2, formula, ELEMENTARY)
        }
        Query::Path => {
            if matches!(protocol, Protocol::V1 | Protocol::Mem) {
                return NotApplicable("the 050 path bound covers ext, extmp, deep and deepmp only");
            }
            if rho >= 0.5 {
                return NotApplicable("the 050 path bound needs ρ < 1/2");
            }
            ((0.5 + rho).log2(), "q·log₂(1/2 + ρ)", PATH)
        }
    };
    let mut query = Term::new(
        "query",
        formula,
        source,
        Basis::Derived,
        p.queries as f64 * per_query,
    );
    query.grinding = f64::from(p.grinding);
    let mut terms = vec![query];
    let close = |size: f64| (unique * size + 1.0).log2() - field;
    match (protocol, shape.air) {
        (Protocol::V1, AirKind::Fibonacci) => {}
        (Protocol::V1, AirKind::Vm) => terms.push(Term::new(
            "projection",
            "(δ_U·|D| + 1)/|F_ch|",
            PROJECTION,
            Basis::Derived,
            close(size),
        )),
        _ => terms.push(Term::new(
            "batching",
            "(δ_U·|D| + 1)/|F_ch|",
            BATCHING,
            Basis::Published,
            close(size),
        )),
    }
    let (columns, formula, source, basis) = if v1 {
        (
            3f64.log2(),
            "3·(δ_U·|D|/2^i + 1)/|F_ch|",
            FOLD_V1,
            Basis::Derived,
        )
    } else {
        (0.0, "(δ_U·|D|/2^i + 1)/|F_ch|", FOLD, Basis::Published)
    };
    for i in 1..=folds {
        let error = columns + close(size / 2f64.powi(i as i32));
        terms.push(Term::new(
            format!("fold {i}"),
            formula,
            source,
            basis,
            error,
        ));
    }
    terms.push(Term::new("ALI", "1/|F_ch|", ALI, Basis::Derived, -field));
    if protocol == Protocol::Mem {
        let error = (3.0 * n).log2() - field;
        terms.push(Term::new(
            "memory product",
            "3n/|F_ch|",
            MEMORY,
            Basis::Derived,
            error,
        ));
    }
    if protocol.deep() {
        let error = size.log2() - field;
        terms.push(Term::new(
            "DEEP mask",
            "|D|/|F_ch|",
            MASK,
            Basis::Derived,
            error,
        ));
    }
    terms.push(Term::hash());
    Estimate::Applicable(Analysis { terms })
}

fn ceiling(protocol: Protocol, shape: Shape, p: Parameters) -> Option<Ceiling> {
    use Protocol::{Deep, Deepmp, Ext, Extmp, V1};
    let n = shape.height;
    if n < 4 {
        return None;
    }
    let per_query = match shape.air {
        AirKind::Fibonacci => {
            let size = (n * p.blowup) as f64;
            let reserved = (n - 3) as f64 + (p.blowup - 1) as f64 * n as f64 / 2.0;
            reserved.max(size / 2.0) / size
        }
        AirKind::Vm => 0.5,
    };
    let evidence = match (protocol, shape.air) {
        (V1 | Ext | Deep, AirKind::Fibonacci) | (Ext, AirKind::Vm) => Evidence::Measured,
        (Extmp | Deepmp, AirKind::Fibonacci) | (Extmp, AirKind::Vm) => Evidence::SameIop,
        _ => Evidence::Unverified,
    };
    let bits = -(p.queries as f64) * per_query.log2();
    Some(Ceiling {
        per_query,
        bits,
        fiat_shamir_bits: bits + f64::from(p.grinding),
        evidence,
    })
}

/// Every estimate for one statement.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub protocol: Protocol,
    pub shape: Shape,
    pub parameters: Parameters,
    /// |D| = b·n.
    pub domain: usize,
    /// FRI folds r.
    pub folds: usize,
    /// How the parameters differ from what the code accepts today. Empty for
    /// a configuration the current proof format supports.
    pub changes: Vec<&'static str>,
    /// The headline: the implemented protocol with the 061 elementary query bound.
    pub elementary: Estimate,
    /// The 050 path bound in place of the query term.
    pub path: Estimate,
    /// The T1 ceiling. `None` below n = 4, where the attack does not apply.
    pub ceiling: Option<Ceiling>,
    /// q·log₂ b + g. T1 shows that it does not hold for these protocols.
    pub legacy: f64,
    /// soundcalc's DEEP-ALI estimate with these parameters, under unique
    /// decoding and then Johnson. No such protocol is implemented.
    pub deep_ali: [Estimate; 2],
}

/// Computes every estimate for one statement.
///
/// It fails only on parameters no estimate can describe: a height or blowup
/// that is not a power of two of at least 2, a domain above 2^27, no queries,
/// a zero-sized shape, or mem with the Fibonacci AIR. Parameters the code does
/// not accept today are still analysed and listed in [`Report::changes`].
pub fn analyze(protocol: Protocol, shape: Shape, parameters: Parameters) -> Result<Report> {
    let n = shape.height;
    let b = parameters.blowup;
    if n < 2 || !n.is_power_of_two() {
        return Err("the trace height must be a power of two of at least 2");
    }
    if b < 2 || !b.is_power_of_two() {
        return Err("the blowup must be a power of two of at least 2");
    }
    let domain = n
        .checked_mul(b)
        .filter(|&d| d <= 1 << 27)
        .ok_or("the domain exceeds 2^27, BabyBear's largest two-adic subgroup")?;
    if !parameters.final_size.is_power_of_two() {
        return Err("the final size must be a power of two");
    }
    if parameters.queries == 0 || parameters.extension == 0 {
        return Err("queries and the extension degree must be positive");
    }
    if shape.width == 0 || shape.constraints == 0 || shape.degree == 0 {
        return Err("width, constraint count and degree must be positive");
    }
    if protocol == Protocol::Mem && shape.air == AirKind::Fibonacci {
        return Err("mem proves VM programs only");
    }
    let folds = domain
        .ilog2()
        .saturating_sub(parameters.final_size.ilog2())
        .max(1) as usize;
    let mut changes = vec![];
    if parameters.grinding > 0 {
        changes.push("grinding: no proof-of-work exists (format change)");
    }
    if parameters.extension != protocol.implemented_extension() {
        changes.push("challenge field degree (format change)");
    }
    let config = StarkConfig {
        blowup: b,
        queries: parameters.queries,
        final_size: parameters.final_size,
        max_domain: parameters.max_domain,
        version: 1,
    };
    if config.domain(n).is_err() {
        changes.push("not a valid StarkConfig for this height (see StarkConfig::domain)");
    }
    Ok(Report {
        protocol,
        shape,
        parameters,
        domain,
        folds,
        changes,
        elementary: implemented(protocol, shape, parameters, folds, Query::Elementary),
        path: implemented(protocol, shape, parameters, folds, Query::Path),
        ceiling: ceiling(protocol, shape, parameters),
        legacy: parameters.queries as f64 * (b as f64).log2() + f64::from(parameters.grinding),
        deep_ali: [Regime::Unique, Regime::Johnson]
            .map(|regime| deep_ali(regime, shape, parameters, folds)),
    })
}

fn headline(estimate: &Estimate) -> String {
    match estimate {
        Estimate::Applicable(a) => format!("{:.2} bits", a.interactive_bits()),
        Estimate::NotApplicable(why) => format!("no applicable estimate ({why})"),
    }
}

impl Report {
    /// One line: the headline, the path bound and the ceiling.
    pub fn summary(&self) -> String {
        let ceiling = match self.ceiling {
            Some(c) => format!("{:.2} bits", c.bits),
            None => "none".into(),
        };
        format!(
            "n = 2^{}: headline {}; 050 path {}; T1 ceiling {ceiling}",
            self.shape.height.ilog2(),
            headline(&self.elementary),
            headline(&self.path),
        )
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let p = &self.parameters;
        writeln!(
            f,
            "{} · {} · n = 2^{}, b = {}, |D| = 2^{}, q = {}, g = {}, F_ch = BabyBear^{}, {} folds",
            self.protocol.name(),
            self.shape.air.name(),
            self.shape.height.ilog2(),
            p.blowup,
            self.domain.ilog2(),
            p.queries,
            p.grinding,
            p.extension,
            self.folds,
        )?;
        if self.changes.is_empty() {
            writeln!(f, "Parameters: valid today (StarkConfig and proof format).")?;
        } else {
            writeln!(f, "Parameters: hypothetical: {}.", self.changes.join("; "))?;
        }
        writeln!(f)?;
        writeln!(
            f,
            "Implemented protocol, unique decoding, 061 elementary query bound (headline, conditional):"
        )?;
        match &self.elementary {
            Estimate::Applicable(a) => {
                for t in &a.terms {
                    if t.name.starts_with("fold ") && t.name != "fold 1" {
                        continue;
                    }
                    let name = if t.name == "fold 1" {
                        format!("fold 1 of {}", self.folds)
                    } else {
                        t.name.clone()
                    };
                    writeln!(
                        f,
                        "  {name:<15} {:>7.2}  {:<10}  {:<27}  {}",
                        t.bits(),
                        t.basis.label(),
                        t.formula,
                        t.source
                    )?;
                }
                let grinding = if p.grinding > 0 {
                    format!(", with {} grinding bits on the query term", p.grinding)
                } else {
                    String::new()
                };
                writeln!(
                    f,
                    "  Interactive: {:.2} bits. Fiat–Shamir, round-by-round convention{grinding} (not proven here): {:.2} bits.",
                    a.interactive_bits(),
                    a.fiat_shamir_bits()
                )?;
            }
            Estimate::NotApplicable(why) => {
                writeln!(f, "  No applicable proven estimate: {why}.")?;
            }
        }
        match &self.path {
            Estimate::Applicable(a) => writeln!(
                f,
                "050 path bound in place of the query term (conditional, AI review only): {:.2} bits interactive.",
                a.interactive_bits()
            )?,
            Estimate::NotApplicable(why) => {
                writeln!(f, "050 path bound: not applicable: {why}.")?;
            }
        }
        match self.ceiling {
            Some(c) if p.grinding > 0 => writeln!(
                f,
                "T1 attack ceiling: at most {:.2} bits interactive and {:.2} Fiat–Shamir ({:.4} accepted per query; {}).",
                c.bits,
                c.fiat_shamir_bits,
                c.per_query,
                c.evidence.label()
            )?,
            Some(c) => writeln!(
                f,
                "T1 attack ceiling: at most {:.2} bits ({:.4} accepted per query; {}).",
                c.bits,
                c.per_query,
                c.evidence.label()
            )?,
            None => writeln!(f, "T1 attack ceiling: none, the attack needs n ≥ 4.")?,
        }
        writeln!(
            f,
            "Legacy q·log₂ b + g: {:.2} bits. It does not hold for these protocols (T1).",
            self.legacy
        )?;
        let parts: Vec<String> = [Regime::Unique, Regime::Johnson]
            .iter()
            .zip(&self.deep_ali)
            .map(|(regime, estimate)| match estimate {
                Estimate::Applicable(a) => format!(
                    "{} {:.2} bits interactive, {:.2} round-by-round",
                    regime.name(),
                    a.interactive_bits(),
                    a.fiat_shamir_bits()
                ),
                Estimate::NotApplicable(why) => format!("{} not applicable ({why})", regime.name()),
            })
            .collect();
        write!(
            f,
            "DEEP-ALI with these parameters, not implemented (soundcalc aa65454 formulas): {}.",
            parts.join("; ")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(protocol: Protocol, shape: Shape, blowup: usize) -> Report {
        let p = Parameters {
            blowup,
            ..Parameters::implemented(protocol)
        };
        analyze(protocol, shape, p).unwrap()
    }

    fn bits(e: &Estimate, term: &str) -> f64 {
        e.analysis().unwrap().term(term).unwrap().bits()
    }

    fn near(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "{actual} is not within {tolerance} of {expected}"
        );
    }

    /// The H2 table in 061: n = 2^12 and q = 32, rounded to two decimals.
    #[test]
    fn reproduces_the_h2_table() {
        let rows = [
            (4, 21.71, 13.28, 8.42, 4.02, 64.0),
            (8, 26.57, 21.70, 13.28, 6.16, 96.0),
            (16, 29.21, 26.56, 15.92, 7.28, 128.0),
        ];
        let fib = Shape::fibonacci(1 << 12);
        for (b, ceiling, path, quartic, v1, legacy) in rows {
            let ext = report(Protocol::Ext, fib, b);
            near(ext.ceiling.unwrap().bits, ceiling, 0.005);
            near(bits(&ext.path, "query"), path, 0.005);
            near(bits(&ext.elementary, "query"), quartic, 0.005);
            near(ext.legacy, legacy, 1e-9);
            let old = report(Protocol::V1, fib, b);
            near(bits(&old.elementary, "query"), v1, 0.005);
            near(old.ceiling.unwrap().bits, ext.ceiling.unwrap().bits, 1e-9);
        }
    }

    /// Hand values from the 061 handoff: about 111 and 103 bits for quartic
    /// batching, 18.3 and 10.3 bits for the v1 VM projection (H3).
    #[test]
    fn field_terms_match_hand_values() {
        let vm = |n| Shape {
            air: AirKind::Vm,
            height: n,
            width: 47,
            constraints: 85,
            degree: 2,
            boundary_degree: 1,
        };
        for (n, quartic, base) in [(1 << 12, 111.04, 18.32), (1 << 20, 103.04, 10.32)] {
            let ext = report(Protocol::Ext, vm(n), 4);
            near(bits(&ext.elementary, "batching"), quartic, 0.005);
            let old = report(Protocol::V1, vm(n), 4);
            near(bits(&old.elementary, "projection"), base, 0.005);
            near(
                bits(&old.elementary, "fold 1"),
                base + 1.0 - 3f64.log2(),
                0.01,
            );
        }
    }

    /// Every row of docs/results/061-soundcalc.csv, produced by soundcalc at
    /// aa654545cf8c with scripts/security/soundcalc_check.py.
    #[test]
    fn mirrors_soundcalc() {
        let csv = include_str!("../../../docs/results/061-soundcalc.csv");
        let mut rows = 0;
        for line in csv.lines().skip(1) {
            let f: Vec<&str> = line.split(',').collect();
            let num = |i: usize| f[i].parse::<usize>().unwrap();
            let (k, n, b, q, g) = (num(1) as u32, num(2), num(3), num(4), num(5) as u32);
            let shape = Shape {
                air: AirKind::Fibonacci,
                height: n,
                width: num(6),
                constraints: num(7),
                degree: num(8),
                boundary_degree: 1,
            };
            let p = Parameters {
                blowup: b,
                queries: q,
                grinding: g,
                extension: k,
                ..Parameters::implemented(Protocol::Ext)
            };
            let regime = if f[9] == "UDR" {
                Regime::Unique
            } else {
                Regime::Johnson
            };
            let folds = (n * b).ilog2().saturating_sub(4).max(1) as usize;
            let terms = soundcalc_terms(regime, shape, p, folds).unwrap();
            let floor = |e: f64| (-e.log2()).floor() as i64;
            let expected: i64 = f[12].parse().unwrap();
            match f[10] {
                "m" => assert_eq!(Soundcalc::new(k, b).multiplicity() as i64, expected),
                "total" => {
                    let min = terms.iter().map(|(_, e)| floor(*e)).min().unwrap();
                    assert_eq!(min, expected, "{line}");
                }
                name => {
                    let (_, error) = terms.iter().find(|(t, _)| t == name).unwrap();
                    assert_eq!(floor(*error), expected, "{line}");
                    if !f[11].is_empty() {
                        let theirs: f64 = f[11].parse().unwrap();
                        near(error / theirs, 1.0, 1e-12);
                    }
                }
            }
            rows += 1;
        }
        assert_eq!(rows, 480);
    }

    /// soundcalc's rounding of η can raise the Johnson multiplicity by one.
    #[test]
    fn johnson_multiplicity() {
        let m = |k, b| Soundcalc::new(k, b).multiplicity();
        assert_eq!([2, 4, 8, 16].map(|b| m(4, b)), [15, 20, 29, 40]);
        assert_eq!([2, 4, 8, 16, 32].map(|b| m(5, b)), [51, 50, 50, 51, 51]);
    }

    #[test]
    fn premises_are_checked() {
        let fib = Shape::fibonacci(1 << 12);
        // At b = 2 the path bound needs ρ < 1/2 and fails. The headline
        // applies in deep too: 050 §3 needs only |S| > n (critic finding 14).
        let deep = report(Protocol::Deep, fib, 2);
        assert!(matches!(deep.path, Estimate::NotApplicable(_)));
        let tiny = deep.elementary.analysis().unwrap().interactive_bits();
        assert!(tiny < 0.01, "{tiny}");
        assert!(
            report(Protocol::Ext, fib, 2)
                .elementary
                .analysis()
                .is_some()
        );
        assert!(report(Protocol::V1, fib, 4).path.analysis().is_none());
        let vm = Shape {
            air: AirKind::Vm,
            ..fib
        };
        assert!(report(Protocol::Mem, vm, 4).path.analysis().is_none());
        let cubic = Shape { degree: 3, ..vm };
        assert!(
            report(Protocol::Ext, cubic, 4)
                .elementary
                .analysis()
                .is_none()
        );
        // A quadratic boundary constraint pushes Z_H·R to degree 3n − 2.
        let boundary = Shape {
            degree: 2,
            boundary_degree: 2,
            ..vm
        };
        for estimate in [
            &report(Protocol::Ext, boundary, 4).elementary,
            &report(Protocol::Ext, boundary, 4).path,
        ] {
            assert!(
                matches!(estimate, Estimate::NotApplicable(why) if why.contains("degree lemma"))
            );
        }
        let p = Parameters::implemented(Protocol::Mem);
        assert!(analyze(Protocol::Mem, fib, p).is_err());
        assert!(analyze(Protocol::Ext, Shape::fibonacci(3), p).is_err());
        assert!(
            report(Protocol::Ext, Shape::fibonacci(2), 4)
                .ceiling
                .is_none()
        );
    }

    #[test]
    fn totals_and_labels() {
        for protocol in Protocol::ALL {
            let air = if protocol == Protocol::Mem {
                AirKind::Vm
            } else {
                AirKind::Fibonacci
            };
            let shape = Shape {
                air,
                ..Shape::fibonacci(1 << 12)
            };
            for b in [4, 8, 16] {
                let r = report(protocol, shape, b);
                assert!(r.changes.is_empty());
                let a = r.elementary.analysis().unwrap();
                assert_eq!(a.basis(), Basis::Derived);
                assert!(a.interactive_bits() <= a.fiat_shamir_bits());
                assert!(a.fiat_shamir_bits() <= r.ceiling.unwrap().bits);
                if let Some(path) = r.path.analysis() {
                    assert!(path.fiat_shamir_bits() <= r.ceiling.unwrap().bits);
                }
            }
        }
        let fib = Shape::fibonacci(1 << 12);
        let evidence = |p| report(p, fib, 4).ceiling.unwrap().evidence;
        assert_eq!(evidence(Protocol::Deep), Evidence::Measured);
        assert_eq!(evidence(Protocol::Deepmp), Evidence::SameIop);
        let vm = Shape {
            air: AirKind::Vm,
            ..fib
        };
        let evidence = |p| report(p, vm, 4).ceiling.unwrap().evidence;
        assert_eq!(evidence(Protocol::Ext), Evidence::Measured);
        assert_eq!(evidence(Protocol::V1), Evidence::Unverified);
        assert_eq!(evidence(Protocol::Mem), Evidence::Unverified);
    }

    /// Proof-of-work changes no acceptance probability of one interactive run,
    /// so grinding enters only the Fiat–Shamir figures (critic finding 2).
    #[test]
    fn grinding_counts_only_in_fiat_shamir() {
        let fib = Shape::fibonacci(1 << 12);
        let base = Parameters {
            blowup: 16,
            queries: 160,
            ..Parameters::implemented(Protocol::Ext)
        };
        let plain = analyze(Protocol::Ext, fib, base).unwrap();
        let ground = analyze(
            Protocol::Ext,
            fib,
            Parameters {
                grinding: 20,
                ..base
            },
        )
        .unwrap();
        let estimates = |r: &Report| {
            [&r.elementary, &r.path, &r.deep_ali[0], &r.deep_ali[1]]
                .map(|e| e.analysis().unwrap().clone())
        };
        for (a, b) in estimates(&plain).iter().zip(estimates(&ground).iter()) {
            near(b.interactive_bits(), a.interactive_bits(), 1e-9);
            assert!(b.fiat_shamir_bits() >= a.fiat_shamir_bits());
        }
        // The headline's query term binds before and after: 79.6 and 99.6 bits.
        let headline = |r: &Report| r.elementary.analysis().unwrap().fiat_shamir_bits();
        near(headline(&ground), headline(&plain) + 20.0, 1e-9);
        let (c, d) = (plain.ceiling.unwrap(), ground.ceiling.unwrap());
        near(d.bits, c.bits, 1e-9);
        near(d.fiat_shamir_bits, c.bits + 20.0, 1e-9);
        let query = |r: &Report| {
            r.elementary
                .analysis()
                .unwrap()
                .term("query")
                .unwrap()
                .clone()
        };
        near(
            query(&ground).fiat_shamir_bits(),
            query(&plain).bits() + 20.0,
            1e-9,
        );
    }

    /// The Fibonacci AIR's residuals: six linear constraints, all in boundary
    /// scopes (two LinearStep, two First, two Last).
    #[test]
    fn measures_residual_degrees() {
        let air = crate::FibonacciTrace::generate(BabyBear::ONE, BabyBear::ONE, 16)
            .unwrap()
            .public_inputs();
        assert_eq!(
            degrees(&air),
            Degrees {
                all: 1,
                boundary: 1
            }
        );
        let fib = Shape::fibonacci(16);
        assert_eq!((fib.degree, fib.boundary_degree), (1, 1));
    }

    #[test]
    fn hypothetical_parameters_are_flagged() {
        let fib = Shape::fibonacci(1 << 12);
        let base = Parameters::implemented(Protocol::Ext);
        let changes = |p| analyze(Protocol::Ext, fib, p).unwrap().changes.len();
        assert_eq!(changes(base), 0);
        assert_eq!(
            changes(Parameters {
                grinding: 16,
                ..base
            }),
            1
        );
        assert_eq!(
            changes(Parameters {
                extension: 5,
                ..base
            }),
            1
        );
        assert_eq!(
            changes(Parameters {
                queries: 300,
                ..base
            }),
            1
        );
        let more = analyze(
            Protocol::Ext,
            fib,
            Parameters {
                extension: 5,
                ..base
            },
        )
        .unwrap();
        let four = bits(
            &analyze(Protocol::Ext, fib, base).unwrap().elementary,
            "ALI",
        );
        near(bits(&more.elementary, "ALI") - four, log2_p(), 1e-9);
    }
}
