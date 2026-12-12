#![forbid(unsafe_code)]
use stark_prover::{
    BabyBear as F, FibonacciTrace, StarkConfig, fft, ifft, prover::prove_timed, verify,
};
use std::{
    hint::black_box,
    process::Command,
    time::{Duration, Instant},
};

fn measure(n: usize) -> ([Duration; 11], usize) {
    let c = StarkConfig::default();
    let start = Instant::now();
    let trace = FibonacciTrace::generate(F::ONE, F::ONE, n).unwrap();
    let generation = start.elapsed();
    let public = trace.public_inputs();
    let start = Instant::now();
    let y = black_box(fft(&trace.columns()[0]));
    let forward = start.elapsed();
    let start = Instant::now();
    let x = black_box(ifft(&y));
    let inverse = start.elapsed();
    assert_eq!(x, trace.columns()[0]);
    drop((x, y));
    let start = Instant::now();
    black_box(&trace).validate(black_box(&public)).unwrap();
    let constraints = start.elapsed();
    let start = Instant::now();
    let (proof, t) = prove_timed(&trace, &public, &c).unwrap();
    let proving = start.elapsed();
    let start = Instant::now();
    verify(&public, &proof, &c).unwrap();
    let verification = start.elapsed();
    (
        [
            generation,
            forward,
            inverse,
            t.lde,
            t.trace_tree,
            constraints,
            t.composition,
            t.composition_tree,
            t.fri,
            proving,
            verification,
        ],
        proof.to_bytes().len(),
    )
}

fn main() {
    if let Ok(value) = std::env::var("STARK_BENCH_LOG") {
        let log: u32 = value.parse().unwrap();
        assert!((8..=20).contains(&log));
        let n = 1 << log;
        let (_, size) = measure(n);
        let runs = std::array::from_fn::<_, 3, _>(|_| measure(n).0);
        print!("{n},3");
        for k in 0..runs[0].len() {
            let mut values = runs.map(|r| r[k]);
            values.sort();
            print!(",{:.6}", values[1].as_secs_f64() * 1000.);
        }
        println!(",{size}");
        return;
    }
    println!(
        "rows,repetitions,trace_ms,fft_ms,ifft_ms,lde_ms,trace_tree_ms,constraints_ms,composition_ms,composition_tree_ms,fri_ms,prove_ms,verify_ms,proof_bytes,peak_rss_bytes"
    );
    // Some macOS sandboxes disallow the sysctl used by time -l.
    let measure_rss = cfg!(target_os = "macos")
        && Command::new("/usr/bin/time")
            .args(["-l", "/usr/bin/true"])
            .output()
            .is_ok_and(|out| out.status.success());
    for log in (8..=20).step_by(2) {
        let exe = std::env::current_exe().unwrap();
        let mut cmd = if measure_rss {
            let mut time = Command::new("/usr/bin/time");
            time.arg("-l").arg(exe);
            time
        } else {
            Command::new(exe)
        };
        let out = cmd
            .env("STARK_BENCH_LOG", log.to_string())
            .output()
            .unwrap();
        let stats = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{stats}");
        let rss = stats
            .lines()
            .find(|line| line.contains("maximum resident set size"))
            .and_then(|line| line.split_whitespace().next())
            .unwrap_or("");
        println!("{},{rss}", String::from_utf8_lossy(&out.stdout).trim());
    }
}
