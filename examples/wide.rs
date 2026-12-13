#![forbid(unsafe_code)]
use stark_prover::air2::{Rule, Witness, prove, verify};
use std::time::Instant;
fn main() {
    let a: Vec<_> = std::env::args().collect();
    let n = a[1].parse().unwrap();
    let width: usize = a[2].parse().unwrap();
    let rule = match &a[3][..] {
        "fib" => Rule::Fibonacci,
        "quad" => Rule::Quadratic,
        _ => panic!(),
    };
    assert!(width.is_multiple_of(2));
    let t = Instant::now();
    let (p, w) = Witness::generate(rule, n, width / 2).unwrap();
    let trace = t.elapsed();
    let t = Instant::now();
    let (proof, s) = rayon::ThreadPoolBuilder::new()
        .build()
        .unwrap()
        .install(|| prove(&p, &w))
        .unwrap();
    let elapsed = t.elapsed();
    let t = Instant::now();
    verify(&p, &proof).unwrap();
    let verify = t.elapsed();
    let bytes = proof.to_bytes();
    println!(
        "{},{},{},{},{},{},{},{},{},{}",
        trace.as_nanos(),
        elapsed.as_nanos(),
        s.lde.as_nanos(),
        s.commit.as_nanos(),
        s.composition.as_nanos(),
        s.fri.as_nanos(),
        s.open.as_nanos(),
        verify.as_nanos(),
        bytes.len(),
        blake3::hash(&bytes)
    );
}
