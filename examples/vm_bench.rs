//! One process per observation. See scripts/vm_bench.py for paired runs.
#![forbid(unsafe_code)]
use stark_prover::{
    BabyBear as F, FibonacciTrace, StarkConfig, prover::prove_timed, verify, vm::*,
};
use std::time::{Duration, Instant};

fn main() {
    let mut args = std::env::args().skip(1);
    let kind = args.next().unwrap();
    let rows: usize = args.next().unwrap().parse().unwrap();
    assert!(rows.is_power_of_two() && (256..=1 << 20).contains(&rows));
    let n = rows / 8;
    let iterations = n - 1;
    let c = StarkConfig::default();
    let mut initial = [F::ZERO; 8];
    initial[0] = F::ONE;
    initial[1] = F::ONE;
    initial[2] = F::new(iterations as u32);
    let program: Program =
        "loop: ADD R3, R0, R1\nMOV R0, R1\nMOV R1, R3\nSUB R2, R2, 1\nJNZ R2, loop\nHALT"
            .parse()
            .unwrap();
    let start = Instant::now();
    let end = Interpreter::new(&program, initial, rows as u32)
        .unwrap()
        .run()
        .unwrap();
    let interpreter = start.elapsed();
    let p = VmInputs {
        initial,
        final_registers: end.registers,
        steps: end.clock,
    };
    assert_eq!(end.clock as usize, 5 * iterations + 1);
    assert_eq!((end.clock as usize + 1).next_power_of_two(), rows);
    let air = CpuAir {
        program: &program,
        initial,
        final_registers: end.registers,
        limit: p.steps,
    };
    let start = Instant::now();
    let (height, width, count, trace, lde, commit, composition, fri, total, verification, size) =
        match kind.as_str() {
            "vm" => {
                let (proof, t) = vm_prove_timed(&program, &p, &c).unwrap();
                let total = start.elapsed();
                let check = Instant::now();
                vm_verify(&program, &p, &proof, &c).unwrap();
                let verification = check.elapsed();
                (
                    rows,
                    Row::width(&program),
                    air.constraint_count() + 1,
                    t.trace,
                    t.lde,
                    t.commitments,
                    t.composition,
                    t.fri,
                    total,
                    verification,
                    proof.to_bytes().len(),
                )
            }
            "fib" => {
                let witness = FibonacciTrace::generate(F::ONE, F::ONE, n).unwrap();
                let public = witness.public_inputs();
                let trace = start.elapsed();
                assert_eq!(public.final_state, p.final_registers[..2]);
                let (proof, t) = prove_timed(&witness, &public, &c).unwrap();
                let total = start.elapsed();
                let check = Instant::now();
                verify(&public, &proof, &c).unwrap();
                let verification = check.elapsed();
                (
                    n,
                    2,
                    6,
                    trace,
                    t.lde,
                    t.trace_tree + t.composition_tree,
                    t.composition,
                    t.fri,
                    total,
                    verification,
                    proof.to_bytes().len(),
                )
            }
            _ => panic!("expected vm or fib"),
        };
    let steps = if kind == "vm" { p.steps } else { 0 };
    let ns = |d: Duration| d.as_nanos();
    println!(
        "{kind},{rows},{iterations},{steps},{height},{width},{count},{},{},{},{},{},{},{},{},{size},{:.3},{:.3},{:.3}",
        ns(interpreter),
        ns(trace),
        ns(lde),
        ns(commit),
        ns(composition),
        ns(fri),
        ns(total),
        ns(verification),
        steps as f64 / total.as_secs_f64(),
        ns(total) as f64 / iterations as f64,
        ns(total) as f64 / height as f64
    );
}
