#![forbid(unsafe_code)]
//! One process per proof so macOS time -l can isolate the RSS high-water mark.
use stark_prover::{BabyBear as F, FibonacciTrace, StarkConfig, prover::prove_with_batch, verify};
use std::time::Instant;

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(length) = args.next() else { return };
    if length == "--bench" {
        return;
    }
    let n: usize = length.parse().unwrap();
    let batch: usize = args.next().unwrap().parse().unwrap();
    let config = StarkConfig::default();
    config.domain(n).unwrap();
    let trace = FibonacciTrace::generate(F::ONE, F::ONE, n).unwrap();
    let public = trace.public_inputs();
    let start = Instant::now();
    let (proof, timings) =
        prove_with_batch(&trace, &public, &config, (batch != 0).then_some(batch)).unwrap();
    let elapsed = start.elapsed();
    verify(&public, &proof, &config).unwrap();
    let bytes = proof.to_bytes();
    println!(
        "{},{},{},{}",
        timings.composition.as_nanos(),
        elapsed.as_nanos(),
        bytes.len(),
        blake3::hash(&bytes)
    );
}
