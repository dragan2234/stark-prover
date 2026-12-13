use stark_prover::{BabyBear as F, StarkConfig, vm::*};

fn sample(src: &str) -> (Program, VmInputs) {
    let program = src.parse().unwrap();
    let initial = [F::new(9); 8];
    let end = Interpreter::new(&program, initial, 2000)
        .unwrap()
        .run()
        .unwrap();
    (
        program,
        VmInputs {
            initial,
            final_registers: end.registers,
            steps: end.clock,
        },
    )
}

#[test]
fn deterministic_proving() {
    let (program, mut p) = sample(include_str!("../examples/programs/fibonacci.asm"));
    let c = StarkConfig::default();
    let proof = vm_prove(&program, &p, &c).unwrap();
    assert_eq!(proof, vm_prove(&program, &p, &c).unwrap());
    p.steps += 1;
    assert!(vm_prove(&program, &p, &c).is_err());
    p.steps -= 1;
    p.final_registers[0] += F::ONE;
    assert!(vm_prove(&program, &p, &c).is_err());
}

#[test]
fn verify_all_instructions() {
    for src in [
        "HALT",
        "NOP\nHALT",
        "NOP\nNOP\nHALT",
        include_str!("../examples/programs/fibonacci.asm"),
        include_str!("../examples/programs/addition.asm"),
        include_str!("../examples/programs/exponentiation.asm"),
        include_str!("../examples/programs/polynomial.asm"),
    ] {
        let (program, p) = sample(src);
        for blowup in [2, 4, 8] {
            let c = StarkConfig {
                blowup,
                ..Default::default()
            };
            let proof = vm_prove(&program, &p, &c).unwrap();
            vm_verify(&program, &p, &proof, &c).unwrap();
        }
    }
}

#[test]
fn statement_binding() {
    let (program, p) = sample("JMP 2\nNOP\nHALT");
    let c = StarkConfig::default();
    let proof = vm_prove(&program, &p, &c).unwrap();
    let changed = "JMP 2\nHALT\nHALT".parse().unwrap();
    assert!(vm_verify(&changed, &p, &proof, &c).is_err());
    {
        let mut other = p;
        other.initial[1] += F::ONE;
        assert!(vm_verify(&program, &other, &proof, &c).is_err());
        other = p;
        other.final_registers[7] += F::ONE;
        assert!(vm_verify(&program, &other, &proof, &c).is_err());
        other = p;
        other.steps += 1;
        assert!(vm_verify(&program, &other, &proof, &c).is_err());
    }
    assert!(
        vm_verify(
            &program,
            &p,
            &proof,
            &StarkConfig {
                max_domain: 1 << 21,
                ..c
            }
        )
        .is_err()
    );
}

#[cfg(feature = "parallel")]
#[test]
fn cpu_pool_equivalence() {
    let (program, p) = sample("SET R0, 600\nloop:\nSUB R0, R0, 1\nJNZ R0, loop\nHALT");
    let c = StarkConfig::default();
    let proof = vm_prove(&program, &p, &c).unwrap();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .unwrap();
    assert_eq!(pool.install(|| vm_prove(&program, &p, &c)).unwrap(), proof);
    vm_verify(&program, &p, &proof, &c).unwrap();
}
