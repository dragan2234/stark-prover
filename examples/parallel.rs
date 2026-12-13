//! Run with cargo run --release --features parallel,compact --example parallel -- 8
#![forbid(unsafe_code)]
use stark_prover::{BabyBear, FibonacciTrace, StarkConfig, prove, verify};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let workers: usize = std::env::args()
        .nth(1)
        .ok_or("expected a worker count")?
        .parse()?;
    if workers == 0 {
        return Err("worker count must be positive".into());
    }
    let trace = FibonacciTrace::generate(BabyBear::ONE, BabyBear::ONE, 1 << 20)?;
    let statement = trace.public_inputs();
    let cfg = StarkConfig::default();
    let start = std::time::Instant::now();
    let proof = rayon::ThreadPoolBuilder::new()
        .num_threads(workers)
        .build()?
        .install(|| prove(&trace, &statement, &cfg))?;
    let time = start.elapsed();
    verify(&statement, &proof, &cfg)?;
    println!(
        "Verified {} bytes, proving took {time:?}",
        proof.to_bytes().len()
    );
    if let Some(path) = std::env::args().nth(2) {
        std::fs::write(path, proof.to_bytes())?;
    }
    Ok(())
}
