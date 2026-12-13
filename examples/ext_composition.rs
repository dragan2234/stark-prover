#![allow(unexpected_cfgs)]
#![forbid(unsafe_code)]
use stark_prover::{
    BabyBear as F, FibonacciTrace, PublicInputs, StarkConfig,
    challenge::Challenges,
    composition::Composition,
    quartic::{Air, Weights},
    transcript::Transcript,
    vm::*,
};
use std::{hint::black_box, time::Instant};
fn measure<const W: usize, A: Air<W>>(a: &A, base: impl Fn(&[A::Row]) -> usize) {
    let c = StarkConfig::default();
    let d = c.domain(a.height()).unwrap();
    let rows = a.extend(d).unwrap();
    let w = Weights::draw(&mut Challenges::new(A::KIND, 2), a.count());
    let mode = std::env::args().nth(2).unwrap();
    for _ in 0..4 {
        #[cfg(count_ops)]
        stark_prover::field::counts::take();
        let start = Instant::now();
        let bytes = if mode == "base" {
            base(&rows)
        } else {
            black_box(w.evaluate(a, d, &rows, mode == "batch").unwrap()).len() * 16
        };
        let ns = start.elapsed().as_nanos();
        #[cfg(count_ops)]
        let (pow, inv, mul) = stark_prover::field::counts::take();
        #[cfg(not(count_ops))]
        let (pow, inv, mul) = (0, 0, 0);
        println!("{ns},{bytes},{pow},{inv},{mul}");
    }
}
fn main() {
    let n = 4096;
    if std::env::args().nth(1).unwrap() == "fib" {
        let p: PublicInputs = FibonacciTrace::generate(F::ONE, F::ONE, n)
            .unwrap()
            .public_inputs();
        let air = Composition::new(p, &mut Transcript::new(b"test")).unwrap();
        measure(&p, |r| {
            black_box(
                air.evaluations(StarkConfig::default().domain(n).unwrap(), r)
                    .unwrap(),
            )
            .len()
                * 4
        });
    } else {
        let program = "SET R0, 1500\nloop: SUB R0, R0, 1\nJNZ R0, loop\nHALT"
            .parse()
            .unwrap();
        let a = CpuAir {
            program: &program,
            initial: [F::ZERO; 8],
            final_registers: [F::ZERO; 8],
            limit: 3002,
        };
        measure(&a, |r| {
            black_box(
                a.legacy_composition_sample(StarkConfig::default(), r)
                    .unwrap(),
            )
            .len()
                * 4
        });
    }
}
