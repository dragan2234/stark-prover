#![forbid(unsafe_code)]
use stark_prover::{
    BabyBear as F, FibonacciTrace, StarkConfig,
    experimental::{Mode, prove, verify},
    vm::*,
};
const MODES: &[Mode] = &[Mode::Ext, Mode::Deep, Mode::Extmp, Mode::Deepmp];
#[test]
fn fibonacci_versions() {
    for &mode in MODES {
        for n in [2, 4, 8, 64, 512] {
            let p = FibonacciTrace::generate(F::ONE, F::ONE, n)
                .unwrap()
                .public_inputs();
            for blowup in [2, 4, 8] {
                let c = StarkConfig {
                    blowup,
                    queries: 7,
                    ..Default::default()
                };
                let (proof, _) = prove(&p, c, mode).unwrap();
                verify(&p, c, mode, &proof).unwrap();
                assert_eq!(proof, prove(&p, c, mode).unwrap().0);
                for &other in MODES {
                    if other != mode {
                        assert!(verify(&p, c, other, &proof).is_err())
                    }
                }
                let mut bad = p;
                bad.final_state[0] += F::ONE;
                assert!(verify(&bad, c, mode, &proof).is_err());
                for at in [0, 4, 9, 40, 72, proof.len() / 2, proof.len() - 1] {
                    let mut v = proof.clone();
                    v[at] ^= 1;
                    assert!(verify(&p, c, mode, &v).is_err());
                }
                let mut v = proof.clone();
                v.push(0);
                assert!(verify(&p, c, mode, &v).is_err());
                assert!(verify(&p, c, mode, &proof[..proof.len() - 1]).is_err());
            }
        }
    }
}
#[test]
fn vm_versions() {
    let c = StarkConfig::default();
    for &mode in MODES {
        for s in [
            "HALT",
            include_str!("../examples/programs/fibonacci.asm"),
            include_str!("../examples/programs/addition.asm"),
            include_str!("../examples/programs/conditional.asm"),
            include_str!("../examples/programs/exponentiation.asm"),
            include_str!("../examples/programs/polynomial.asm"),
        ] {
            let program = s.parse().unwrap();
            let initial = [F::ZERO; 8];
            let end = Interpreter::new(&program, initial, 100)
                .unwrap()
                .run()
                .unwrap();
            let mut a = CpuAir {
                program: &program,
                initial,
                final_registers: end.registers,
                limit: end.clock,
            };
            let (b, _) = prove(&a, c, mode).unwrap();
            verify(&a, c, mode, &b).unwrap();
            a.limit += 1;
            assert!(verify(&a, c, mode, &b).is_err());
            a.limit -= 1;
            a.final_registers[1] += F::ONE;
            assert!(verify(&a, c, mode, &b).is_err());
        }
    }
}
#[test]
fn independent_cli() {
    for &mode in MODES {
        let mode = format!("{mode:?}").to_lowercase();
        for args in [
            vec!["fib", "8", "1", "1", "21", "34"],
            vec![
                "vm",
                "examples/programs/fibonacci.asm",
                "54",
                "0,0,0,0,0,0,0,0",
                "89,144,0,144,0,0,0,0",
            ],
        ] {
            let path = std::env::temp_dir().join(format!("phase4-{}.bin", std::process::id()));
            for op in ["prove", "verify"] {
                let result = std::process::Command::new(env!("CARGO_BIN_EXE_stark4"))
                    .arg(op)
                    .arg(&mode)
                    .arg(&path)
                    .args(&args)
                    .output()
                    .unwrap();
                assert!(result.status.success(), "{:?}", result.stderr);
            }
            std::fs::remove_file(path).unwrap();
        }
    }
}

#[test]
fn same_queries_and_roots() {
    let p = FibonacciTrace::generate(F::ONE, F::ONE, 4096)
        .unwrap()
        .public_inputs();
    let c = StarkConfig::default();
    for (plain, mp, claim) in [(Mode::Ext, Mode::Extmp, 0), (Mode::Deep, Mode::Deepmp, 16)] {
        let (a, s) = prove(&p, c, plain).unwrap();
        let (b, t) = prove(&p, c, mp).unwrap();
        // Two roots, nine intermediate roots, four terminal coefficients.
        let end = 8 + 11 * 32 + claim + 4 * 16;
        assert_eq!(a[4..end], b[4..end]);
        assert!(s.hashes > t.hashes && a.len() > b.len());
        verify(&p, c, mp, &b).unwrap();
    }
}

#[test]
fn binding_and_canonical_terminal() {
    let c = StarkConfig::default();
    let p = FibonacciTrace::generate(F::ONE, F::ONE, 8)
        .unwrap()
        .public_inputs();
    let a: Program = "JMP 2\nNOP\nHALT".parse().unwrap();
    let b: Program = "JMP 2\nHALT\nHALT".parse().unwrap();
    let statement = CpuAir {
        program: &a,
        initial: [F::ZERO; 8],
        final_registers: [F::ZERO; 8],
        limit: 2,
    };
    for &mode in MODES {
        let (mut proof, _) = prove(&p, c, mode).unwrap();
        let other = StarkConfig {
            max_domain: 1 << 21,
            ..c
        };
        assert!(verify(&p, other, mode, &proof).is_err());
        // One fold. The terminal starts after the two roots and optional claim.
        let offset = 72
            + if matches!(mode, Mode::Deep | Mode::Deepmp) {
                16
            } else {
                0
            };
        proof[offset..offset + 4].copy_from_slice(&stark_prover::MODULUS.to_le_bytes());
        assert!(verify(&p, c, mode, &proof).is_err());
        let (proof, _) = prove(&statement, c, mode).unwrap();
        let changed = CpuAir {
            program: &b,
            ..statement
        };
        assert!(verify(&changed, c, mode, &proof).is_err());
        assert!(verify(&p, c, mode, &proof).is_err());
    }
}

#[cfg(feature = "parallel")]
#[test]
fn quartic_pool_bytes() {
    let c = StarkConfig::default();
    let p = FibonacciTrace::generate(F::ONE, F::ONE, 4096)
        .unwrap()
        .public_inputs();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .unwrap();
    for &mode in &[Mode::Extmp, Mode::Deepmp] {
        let (serial, _) = prove(&p, c, mode).unwrap();
        let (parallel, _) = pool.install(|| prove(&p, c, mode)).unwrap();
        assert_eq!(serial, parallel);
        verify(&p, c, mode, &parallel).unwrap();
    }
}
