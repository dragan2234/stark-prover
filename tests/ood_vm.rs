#![forbid(unsafe_code)]
//! Experiment 066: the `ood` mode on the VM AIR, and the lift it relies on.
use stark_prover::{
    BabyBear as F, BabyBearExt4 as E, StarkConfig,
    experimental::ood,
    quartic::Air,
    vm::{CpuAir, Interpreter, Program},
};

fn setup() -> (Program, [F; 8], [F; 8], u32) {
    let program: Program = include_str!("../examples/programs/fibonacci.asm")
        .parse()
        .unwrap();
    let initial = [F::ZERO; 8];
    let end = Interpreter::new(&program, initial, 1000)
        .unwrap()
        .run()
        .unwrap();
    (program, initial, end.registers, end.clock)
}

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> F {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        F::new(((self.0 >> 33) % 2013265921) as u32)
    }
}

/// The residuals have total degree at most 2: the third finite difference along
/// a random line vanishes at random points. This is what `ood::lift` requires.
#[test]
fn vm_residuals_have_degree_at_most_two() {
    let (program, initial, registers, limit) = setup();
    let air = CpuAir {
        program: &program,
        initial,
        final_registers: registers,
        limit,
    };
    let w = air.width();
    let mut rng = Rng(11);
    for _ in 0..50 {
        let (x, v): (Vec<F>, Vec<F>) = (0..2 * w).map(|_| (rng.f(), rng.f())).unzip();
        let at = |t: u32| {
            let p: Vec<F> = x.iter().zip(&v).map(|(&a, &b)| a + b * F::new(t)).collect();
            let mut out = vec![];
            air.residuals(&p[..w], &p[w..], |_, r| out.push(r));
            out
        };
        let f: Vec<_> = (0..4).map(at).collect();
        for (((a, b), c), d) in f[0].iter().zip(&f[1]).zip(&f[2]).zip(&f[3]) {
            assert_eq!(*d - *c * F::new(3) + *b * F::new(3) - *a, F::ZERO);
        }
    }
}

/// `lift` agrees on a line with the univariate quadratic through three base-field
/// points, evaluated at the extension element t: an independent computation of
/// Q(r₀ + t·r₁), which is not what `lift` does (it uses all four coordinates).
#[test]
fn lift_matches_the_line_through_three_points() {
    let (program, initial, registers, limit) = setup();
    let air = CpuAir {
        program: &program,
        initial,
        final_registers: registers,
        limit,
    };
    let w = air.width();
    let mut rng = Rng(5);
    let t = E::new([F::ZERO, F::ONE, F::ZERO, F::ZERO]);
    for _ in 0..10 {
        let (x, v): (Vec<F>, Vec<F>) = (0..2 * w).map(|_| (rng.f(), rng.f())).unzip();
        let at = |s: u32| {
            let p: Vec<F> = x.iter().zip(&v).map(|(&a, &b)| a + b * F::new(s)).collect();
            let mut out = vec![];
            air.residuals(&p[..w], &p[w..], |_, r| out.push(r));
            out
        };
        let (f0, f1, f2) = (at(0), at(1), at(2));
        let row: Vec<E> = x
            .iter()
            .zip(&v)
            .map(|(&a, &b)| E::from(a) + t * b)
            .collect();
        let lifted = ood::lift(&air, &row[..w], &row[w..]);
        let half = F::new(2013265921u32.div_ceil(2));
        for i in 0..f0.len() {
            // Q(s) = c + b·s + a·s² through s = 0, 1, 2.
            let c = f0[i];
            let a = (f2[i] - f1[i] * F::new(2) + f0[i]) * half;
            let b = f1[i] - f0[i] - a;
            assert_eq!(lifted[i].1, E::from(c) + t * b + t * t * a, "residual {i}");
        }
    }
}

#[test]
fn honest_vm_proofs_verify_and_false_statements_do_not() {
    let (program, initial, registers, limit) = setup();
    let air = CpuAir {
        program: &program,
        initial,
        final_registers: registers,
        limit,
    };
    let c = StarkConfig::default();
    let proof = ood::prove(&air, c).unwrap();
    ood::verify(&air, c, &proof).unwrap();
    let mut false_air = air;
    false_air.final_registers[0] += F::ONE;
    assert_eq!(
        ood::verify(&false_air, c, &proof).err(),
        Some(ood::IDENTITY)
    );
    assert!(
        ood::prove(&false_air, c).is_err(),
        "prover refuses a false witness"
    );
    // Spot-check single-byte changes across the whole proof.
    let step = (proof.len() / 400).max(1);
    for i in (0..proof.len()).step_by(step) {
        let mut bad = proof.clone();
        bad[i] ^= 1;
        assert!(ood::verify(&air, c, &bad).is_err(), "byte {i}");
    }
}
