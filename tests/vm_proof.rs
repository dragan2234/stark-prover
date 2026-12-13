use stark_prover::{BabyBear as F, StarkConfig, vm::*};

fn sample(src: &str) -> (Program, VmInputs) {
    let program = src.parse().unwrap();
    let initial = [F::new(9); 8];
    let end = Interpreter::new(&program, initial, 1000)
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
