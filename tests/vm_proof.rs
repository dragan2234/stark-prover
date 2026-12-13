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

#[test]
fn canonical_wire_and_authentication() {
    let c = StarkConfig::default();
    for src in ["HALT", include_str!("../examples/programs/fibonacci.asm")] {
        let (program, p) = sample(src);
        let proof = vm_prove(&program, &p, &c).unwrap();
        let bytes = proof.to_bytes();
        let decoded = VmProof::from_bytes(&bytes).unwrap();
        assert_eq!(proof, decoded);
        assert_eq!(bytes, decoded.to_bytes());
        vm_verify(&program, &p, &decoded, &c).unwrap();
        assert!(VmProof::from_bytes(&bytes[..bytes.len() - 1]).is_err());
        let mut extra = bytes.clone();
        extra.push(0);
        assert!(VmProof::from_bytes(&extra).is_err());
        for at in [7, 12, 76, 140, bytes.len() / 2, bytes.len() - 1] {
            let mut bad = bytes.clone();
            bad[at] ^= 1;
            assert!(
                VmProof::from_bytes(&bad)
                    .and_then(|q| vm_verify(&program, &p, &q, &c))
                    .is_err()
            );
        }
    }
}

#[test]
fn separate_processes() {
    use std::process::Command;
    let file = std::env::temp_dir().join(format!("vm-{}.bin", std::process::id()));
    let run = |cmd: &str, expected: &str| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_vm"));
        child.args([cmd, "examples/programs/conditional.asm"]);
        if cmd == "prove" {
            child.arg("--output");
        }
        child
            .arg(&file)
            .args(["--initial", "1,0,0,0,0,0,0,0", "--expected-r0", expected])
            .output()
            .unwrap()
            .status
            .success()
    };
    assert!(run("prove", "11"));
    assert!(run("verify", "11"));
    assert!(!run("verify", "7"));
    std::fs::remove_file(file).unwrap();
}

#[test]
fn maximal_program_and_canonical_encoding() {
    let prefix = "JMP 255\n".to_owned() + &"NOP\n".repeat(254);
    let (program, p) = sample(&(prefix + "HALT"));
    let c = StarkConfig::default();
    let bytes = vm_prove(&program, &p, &c).unwrap().to_bytes();
    vm_verify(&program, &p, &VmProof::from_bytes(&bytes).unwrap(), &c).unwrap();
    let mut bad = bytes;
    bad[12..16].copy_from_slice(&stark_prover::MODULUS.to_le_bytes());
    assert!(VmProof::from_bytes(&bad).is_err());
}
