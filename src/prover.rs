use crate::{
    FibonacciTrace, PublicInputs, Result, StarkConfig, StarkProof,
    composition::{Composition, DEFAULT_BATCH_SIZE, DEFAULT_POWERS, DomainPowers},
    domain::{TransformTimes, trace_lde},
    fft::{DEFAULT_FFT, FftVariant},
    fri,
    merkle::Tree,
    proof::transcript,
};
use std::time::{Duration, Instant};
#[derive(Debug)]
pub struct Timings {
    pub lde: Duration,
    pub transforms: TransformTimes,
    pub trace_tree: Duration,
    pub composition: Duration,
    pub composition_tree: Duration,
    pub fri: Duration,
}
pub fn prove(trace: &FibonacciTrace, p: &PublicInputs, c: &StarkConfig) -> Result<StarkProof> {
    Ok(prove_timed(trace, p, c)?.0)
}
pub fn prove_timed(
    trace: &FibonacciTrace,
    p: &PublicInputs,
    c: &StarkConfig,
) -> Result<(StarkProof, Timings)> {
    prove_with_fft(trace, p, c, DEFAULT_FFT)
}

/// Benchmark hook. None selects the original pointwise composition evaluator.
pub fn prove_with_batch(
    trace: &FibonacciTrace,
    p: &PublicInputs,
    c: &StarkConfig,
    batch: Option<usize>,
) -> Result<(StarkProof, Timings)> {
    prove_inner(
        trace,
        p,
        c,
        batch,
        DomainPowers::Direct,
        FftVariant::Recursive,
    )
}

/// Compare domain power strategies at the standard inversion batch size.
pub fn prove_with_powers(
    trace: &FibonacciTrace,
    p: &PublicInputs,
    c: &StarkConfig,
    method: DomainPowers,
) -> Result<(StarkProof, Timings)> {
    prove_inner(
        trace,
        p,
        c,
        Some(DEFAULT_BATCH_SIZE),
        method,
        FftVariant::Recursive,
    )
}

/// Select a transform without changing any transcript or proof parameters.
pub fn prove_with_fft(
    trace: &FibonacciTrace,
    p: &PublicInputs,
    c: &StarkConfig,
    variant: FftVariant,
) -> Result<(StarkProof, Timings)> {
    prove_inner(
        trace,
        p,
        c,
        Some(DEFAULT_BATCH_SIZE),
        DEFAULT_POWERS,
        variant,
    )
}

fn prove_inner(
    trace: &FibonacciTrace,
    p: &PublicInputs,
    c: &StarkConfig,
    batch: Option<usize>,
    method: DomainPowers,
    variant: FftVariant,
) -> Result<(StarkProof, Timings)> {
    if batch == Some(0) {
        return Err("empty inversion batch");
    }
    let d = c.domain(p.length)?;
    let params = fri::Parameters::new(*c, p.length)?;
    trace.validate(p)?;
    let start = Instant::now();
    let (rows, transforms) = trace_lde(d, trace.columns(), variant);
    let lde = start.elapsed();
    let start = Instant::now();
    let trace_tree = Tree::new(rows)?;
    let trace_time = start.elapsed();
    let trace_root = trace_tree.root();
    let mut t = transcript(*c, *p, trace_root);
    let air = Composition::new(*p, &mut t)?;
    let start = Instant::now();
    let values = match batch {
        Some(size) => air.evaluations_with_powers(d, trace_tree.rows(), size, method)?,
        None => air.evaluations_reference(d, trace_tree.rows())?,
    };
    let composition = start.elapsed();
    let start = Instant::now();
    let composition_tree = Tree::new(values)?;
    let tree_time = start.elapsed();
    let composition_root = composition_tree.root();
    t.absorb(4, &composition_root);
    let start = Instant::now();
    let (fri, indices) =
        fri::prove_with_fft(params, &mut t, &trace_tree, &composition_tree, variant)?;
    let fri_time = start.elapsed();
    let next = if p.length == 2 {
        vec![]
    } else {
        indices
            .into_iter()
            .map(|i| trace_tree.open((i + c.blowup) % d.size()))
            .collect::<Result<_>>()?
    };
    Ok((
        StarkProof {
            version: c.version,
            trace_root,
            composition_root,
            fri,
            next,
        },
        Timings {
            lde,
            transforms,
            trace_tree: trace_time,
            composition,
            composition_tree: tree_time,
            fri: fri_time,
        },
    ))
}

#[cfg(all(test, feature = "parallel"))]
#[test]
fn pool_preserves_proof() {
    let x = FibonacciTrace::generate(crate::BabyBear::ONE, crate::BabyBear::ONE, 8192).unwrap();
    let p = x.public_inputs();
    let run = || prove(&x, &p, &StarkConfig::default()).unwrap().to_bytes();
    let reference = run();
    for threads in [1, 3] {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap();
        assert_eq!(reference, pool.install(run));
    }
}
