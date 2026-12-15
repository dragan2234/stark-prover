//! Experiment 061, Stage 3c: run `p3-security` 0.9.0-rc.2 and `winter-air`
//! 0.13.1 on the configurations of `scripts/security/soundcalc_check.py`, and
//! print every term as CSV.
//!
//!     cd comparisons/security
//!     cargo run --release > ../../docs/results/061-references.csv
//!
//! Inputs, chosen to describe a DEEP-ALI protocol with this repository's
//! parameters (see 061, Stage 3c, for why each one is what it is):
//! - `p3-security`: binary folds, final polynomial length 16/b, one quotient
//!   chunk, `max_combo` 2, and 2 batched functions, so that its power batching
//!   charges what independent weights cost. Field bits are ⌊k·log₂ p⌋: 30, 123
//!   or 154. This is the assembly `p3-uni-stark`'s `StarkSecurityParams` does in
//!   private, written out.
//! - `winter-air`: it offers no 31-bit field and no quartic extension. BabyBear⁴
//!   is modelled as f62 with a quadratic extension (124 bits). k = 1 and k = 5
//!   have no model and are reported as unsupported.

use p3_security::{
    GrindingSites,
    fri::FriRegime,
    report::RegimeReport,
    shape::{InstanceShape, StarkAirParams},
    stark::{conjectured_security_report, legacy_security_report, proven_security_report},
};
use winter_air::{
    BatchingMethod, FieldExtension, ProofOptions, TraceInfo,
    proof::{Context, Proof},
};
use winter_crypto::hashers::Blake3_256;
use winter_math::fields::f62::BaseElement as F62;

/// label, k, log₂ n, b, q, g, width, constraints, degree: as in soundcalc_check.py.
const CONFIGS: [(&str, u32, u32, usize, usize, usize, usize, usize, usize); 14] = [
    ("fib-n12-b4", 4, 12, 4, 32, 0, 2, 6, 1),
    ("fib-n12-b8", 4, 12, 8, 32, 0, 2, 6, 1),
    ("fib-n12-b16", 4, 12, 16, 32, 0, 2, 6, 1),
    ("fib-n12-b2", 4, 12, 2, 32, 0, 2, 6, 1),
    ("fib-n20-b4", 4, 20, 4, 32, 0, 2, 6, 1),
    ("vm-n12-b4", 4, 12, 4, 32, 0, 47, 85, 2),
    ("vm-n20-b4", 4, 20, 4, 32, 0, 47, 85, 2),
    ("fib-n12-b4-q100-g16", 4, 12, 4, 100, 16, 2, 6, 1),
    ("fib-n12-b4-k1", 1, 12, 4, 32, 0, 2, 6, 1),
    ("fib-n12-b2-k5", 5, 12, 2, 32, 0, 2, 6, 1),
    ("fib-n12-b4-k5", 5, 12, 4, 32, 0, 2, 6, 1),
    ("fib-n12-b8-k5", 5, 12, 8, 32, 0, 2, 6, 1),
    ("fib-n12-b16-k5", 5, 12, 16, 32, 0, 2, 6, 1),
    ("fib-n12-b32-k5", 5, 12, 32, 32, 0, 2, 6, 1),
];

/// StarkConfig::default().final_size: FRI stops at a 16-point domain.
const FINAL_SIZE: usize = 16;

fn rows(config: &str, source: &str, report: &RegimeReport) {
    for t in report.terms() {
        let label = match t.component {
            Some(c) => format!("{} ({c})", t.label),
            None => t.label.to_string(),
        };
        println!("{config},{source},{label},{}", t.bits.bits());
    }
    println!("{config},{source},total,{}", report.security_bits());
}

fn main() {
    println!("config,source,term,bits");
    for (config, k, log_n, b, q, g, w, c, d) in CONFIGS {
        let log_b = b.ilog2() as usize;
        let regime = FriRegime {
            log_blowup: log_b,
            num_queries: q,
            log_final_poly_len: (FINAL_SIZE.ilog2() as usize).saturating_sub(log_b),
            max_log_arity: 1,
            commit_pow_bits: 0,
            query_pow_bits: g,
        };
        let air = StarkAirParams {
            num_constraints: c,
            max_constraint_degree: d,
            num_quotient_chunks: 1,
            max_combo: 2,
        };
        let modulus_bits = (f64::from(k) * 2013265921f64.log2()).floor() as usize;
        let shape = InstanceShape {
            log_trace_length: log_n as usize,
            modulus_bits,
            collision_resistance: 128,
            num_batched_functions: 2,
        };
        let none = GrindingSites::NONE;
        let proven = proven_security_report(&regime, &air, &shape, &[], &none);
        rows(config, "p3 proven unique", &proven.udr);
        match &proven.ldr {
            Some(ldr) => rows(config, "p3 proven Johnson", ldr),
            None => println!("{config},p3 proven Johnson,unsupported,"),
        }
        let conjectured = conjectured_security_report(&regime, &air, &shape, &[], &none);
        rows(config, "p3 conjectured random words", &conjectured);
        match legacy_security_report(&regime, &air, &shape, &[], &none) {
            Some(legacy) => rows(config, "p3 legacy", &legacy),
            None => println!("{config},p3 legacy,unsupported,"),
        }
        if k != 4 {
            println!("{config},winterfell,unsupported,");
            continue;
        }
        let remainder = (FINAL_SIZE / b).max(1) - 1;
        let options = ProofOptions::new(
            q,
            b,
            g as u32,
            FieldExtension::Quadratic,
            2,
            remainder,
            BatchingMethod::Linear,
            BatchingMethod::Linear,
        );
        let mut proof = Proof::new_dummy();
        proof.context = Context::new::<F62>(TraceInfo::new(w, 1 << log_n), options, c);
        let proven = proof.proven_security::<Blake3_256<F62>>();
        let conjectured = proof.conjectured_security::<Blake3_256<F62>>();
        println!("{config},winterfell proven unique,total,{}", proven.udr_bits());
        println!("{config},winterfell proven Johnson,total,{}", proven.ldr_bits());
        println!("{config},winterfell conjectured,total,{}", conjectured.bits());
    }
}
