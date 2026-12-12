#![forbid(unsafe_code)]
use stark_prover::{
    BabyBear as F, FibonacciTrace, StarkConfig,
    composition::DomainPowers,
    prover::{prove_with_batch, prove_with_powers},
    verify,
};
use std::time::Instant;

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(length) = args.next() else { return };
    if length == "--bench" {
        return;
    }
    let n = length.parse().unwrap();
    let method = match args.next().as_deref() {
        Some("O") => None,
        Some("A") => Some(DomainPowers::Direct),
        Some("B") => Some(DomainPowers::Recurrence),
        Some("C") => Some(DomainPowers::Periodic),
        Some("D") => Some(DomainPowers::Inverse),
        _ => panic!("expected O, A, B, C or D"),
    };
    let config = StarkConfig::default();
    config.domain(n).unwrap();
    let trace = FibonacciTrace::generate(F::ONE, F::ONE, n).unwrap();
    let p = trace.public_inputs();
    let start = Instant::now();
    let (proof, t) = match method {
        None => prove_with_batch(&trace, &p, &config, None),
        Some(strategy) => prove_with_powers(&trace, &p, &config, strategy),
    }
    .unwrap();
    let total = start.elapsed();
    verify(&p, &proof, &config).unwrap();
    let bytes = proof.to_bytes();
    println!(
        "{},{},{},{},{},{},{},{}",
        t.composition.as_nanos(),
        total.as_nanos(),
        t.lde.as_nanos(),
        t.trace_tree.as_nanos(),
        t.composition_tree.as_nanos(),
        t.fri.as_nanos(),
        bytes.len(),
        blake3::hash(&bytes)
    );
}
