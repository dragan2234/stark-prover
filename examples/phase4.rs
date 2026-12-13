#![forbid(unsafe_code)]
use stark_prover::{
    BabyBear as F, FibonacciTrace, StarkConfig, StarkProof,
    experimental::{self as ex, Mode, Stats},
    prover::prove_timed,
    verify,
    vm::*,
};
use std::time::Instant;
fn run() {
    let args: Vec<_> = std::env::args().collect();
    let kind = &args[1];
    let n: usize = args[2].parse().unwrap();
    let mode = &args[3];
    let c = StarkConfig::default();
    let fib = FibonacciTrace::generate(F::ONE, F::ONE, n)
        .unwrap()
        .public_inputs();
    let program: Program =
        "loop: ADD R3, R0, R1\nMOV R0, R1\nMOV R1, R3\nSUB R2, R2, 1\nJNZ R2, loop\nHALT"
            .parse()
            .unwrap();
    let mut initial = [F::ZERO; 8];
    initial[0] = F::ONE;
    initial[1] = F::ONE;
    initial[2] = F::new((n / 8 - 1) as u32);
    let end = Interpreter::new(&program, initial, n as u32)
        .unwrap()
        .run()
        .unwrap();
    let p = VmInputs {
        initial,
        final_registers: end.registers,
        steps: end.clock,
    };
    let air = CpuAir {
        program: &program,
        initial,
        final_registers: end.registers,
        limit: end.clock,
    };
    let units = if kind == "vm" { end.clock as usize } else { n };
    for rep in 0..args[4].parse().unwrap() {
        let now = Instant::now();
        let mut t = Stats::default();
        let bytes = match (kind.as_str(), mode.as_str()) {
            ("fib", "legacy") => {
                let trace = FibonacciTrace::generate(F::ONE, F::ONE, n).unwrap();
                let trace_elapsed = now.elapsed();
                let (proof, s) = prove_timed(&trace, &fib, &c).unwrap();
                t.trace_lde = trace_elapsed + s.lde;
                t.lde = s.lde;
                let depth = (n * c.blowup).ilog2() as usize;
                let path_layers = (c.final_size.ilog2() as usize + 1..depth).sum::<usize>();
                t.hashes =
                    c.queries * ((if kind == "vm" { 8 } else { 5 }) * depth + 2 * path_layers);
                t.composition = s.composition;
                t.commit = s.trace_tree + s.composition_tree;
                t.fri = s.fri;
                let enc = Instant::now();
                let bytes = proof.to_bytes();
                t.encode = enc.elapsed();
                bytes
            }
            ("vm", "legacy") => {
                let (proof, s) = vm_prove_timed(&program, &p, &c).unwrap();
                t.trace_lde = s.trace + s.lde;
                t.lde = s.lde;
                let depth = (n * c.blowup).ilog2() as usize;
                let path_layers = (c.final_size.ilog2() as usize + 1..depth).sum::<usize>();
                t.hashes =
                    c.queries * ((if kind == "vm" { 8 } else { 5 }) * depth + 2 * path_layers);
                t.composition = s.composition;
                t.commit = s.commitments;
                t.fri = s.fri;
                let enc = Instant::now();
                let bytes = proof.to_bytes();
                t.encode = enc.elapsed();
                bytes
            }
            _ => {
                let mode = Mode::parse(mode).unwrap();
                let (b, s) = if kind == "fib" {
                    ex::prove(&fib, c, mode)
                } else {
                    ex::prove(&air, c, mode)
                }
                .unwrap();
                t = s;
                b
            }
        };
        let prove = now.elapsed();
        let check = Instant::now();
        match (kind.as_str(), mode.as_str()) {
            ("fib", "legacy") => verify(&fib, &StarkProof::from_bytes(&bytes).unwrap(), &c),
            ("vm", "legacy") => vm_verify(&program, &p, &VmProof::from_bytes(&bytes).unwrap(), &c),
            ("fib", _) => ex::verify(&fib, c, Mode::parse(mode).unwrap(), &bytes),
            ("vm", _) => ex::verify(&air, c, Mode::parse(mode).unwrap(), &bytes),
            _ => panic!(),
        }
        .unwrap();
        let verify = check.elapsed();
        println!(
            "{kind},{n},{mode},{rep},{},{},{},{},{},{:.2},{},{},{},{},{},{}",
            t.lde.as_nanos(),
            prove.as_nanos(),
            verify.as_nanos(),
            bytes.len(),
            t.hashes,
            units as f64 / prove.as_secs_f64(),
            t.trace_lde.as_nanos(),
            t.composition.as_nanos(),
            t.commit.as_nanos(),
            t.fri.as_nanos(),
            t.fold.as_nanos(),
            t.encode.as_nanos()
        );
    }
}
fn main() {
    #[cfg(feature = "parallel")]
    if let Ok(n) = std::env::var("PHASE4_THREADS") {
        rayon::ThreadPoolBuilder::new()
            .num_threads(n.parse().unwrap())
            .build()
            .unwrap()
            .install(run);
        return;
    }
    run()
}
