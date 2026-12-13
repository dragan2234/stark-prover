use stark_prover::{
    BabyBear as F, MODULUS,
    vm::{Error, Instruction, Interpreter, MAX_PROGRAM_LEN, Program, Register::*},
};
const ZERO: [F; 8] = [F::ZERO; 8];

#[test]
fn labels_and_errors() {
    let p: Program = "jump: jmp end ; skip\n NOP\n end: HALT # done"
        .parse()
        .unwrap();
    assert_eq!(p.instructions()[0], Instruction::Jmp(2));
    for source in [
        "",
        "JMP missing",
        "JMP 1",
        "JZ R1, end\nend:",
        "z: NOP\nz: HALT",
        "SET R8, 1",
        "MOV R0 R1",
        "ADD R0,,R1",
        "NOP 1",
        "HALT,",
        "SET R0, 2013265921",
        "SET R0, 1,",
        "BAD",
        "1: HALT",
    ] {
        assert!(source.parse::<Program>().is_err(), "{source}");
    }
    assert!(Program::new(vec![Instruction::Nop; MAX_PROGRAM_LEN + 1]).is_err());
    assert!(Program::new(vec![Instruction::Jnz(R0, 1)]).is_err());
}

#[test]
fn arithmetic_reads_before_write() {
    let p: Program =
        "NOP\nSET R0, -1\nADD R0, R0, 2\nMOV R7, R0\nSUB R0, R0, R7\nMUL R7, R7, 9\nHALT"
            .parse()
            .unwrap();
    let mut vm = Interpreter::new(&p, ZERO, 7).unwrap();
    assert_eq!(vm.step().unwrap().pc, 1);
    assert_eq!(vm.step().unwrap().read(R0), F::new(MODULUS - 1));
    assert_eq!(vm.step().unwrap().read(R0), F::ONE);
    let state = vm.run().unwrap();
    assert_eq!(state.clock, 7);
    assert_eq!(state.pc, 6);
    assert_eq!(
        state.registers,
        [
            F::ZERO,
            F::ZERO,
            F::ZERO,
            F::ZERO,
            F::ZERO,
            F::ZERO,
            F::ZERO,
            F::new(9)
        ]
    );
    assert_eq!(vm.step(), Err(Error::Halted));
    assert_eq!(vm.state(), state);
}

#[test]
fn limits_are_atomic() {
    let p: Program = "JMP 0".parse().unwrap();
    for limit in [0, MODULUS, u32::MAX] {
        assert!(Interpreter::new(&p, ZERO, limit).is_err());
    }
    let mut vm = Interpreter::new(&p, ZERO, 3).unwrap();
    assert_eq!(vm.run(), Err(Error::StepLimit));
    assert_eq!(vm.state().clock, 3);
    let p: Program = "SET R0, 1".parse().unwrap();
    let mut vm = Interpreter::new(&p, ZERO, 1).unwrap();
    let before = vm.state();
    assert_eq!(vm.step(), Err(Error::InvalidPc(1)));
    assert_eq!(vm.state(), before);
}

use stark_prover::vm::{Opcode, Row, Trace};
#[test]
fn padding_and_trace() {
    let p: Program = "SET R2, 3\nHALT".parse().unwrap();
    let t = Trace::generate(&p, ZERO, 2).unwrap();
    assert_eq!(t.rows.len(), 4);
    assert_eq!(Row::width(&p), 39);
    assert_eq!(t.rows[0].dst[2], F::ONE);
    assert_eq!(t.rows[1].ops[Opcode::Halt as usize], F::ONE);
    assert_eq!(t.rows[1].registers[2], F::new(3));
    assert_eq!(t.rows[1].halted, F::ZERO);
    assert_eq!(t.rows[2].clock, F::new(2));
    assert_eq!(t.rows[2].halted, F::ONE);
    assert_eq!(t.rows[2], t.rows[3]);
    assert!(t.to_string().contains("SET R2 3 0 3"));
    assert_eq!(Trace::generate(&p, ZERO, 1), Err(Error::StepLimit));
}

use stark_prover::vm::CpuAir;

#[test]
fn cpu_residuals_and_boundaries() {
    let p: Program = "SET R0, 5\nMUL R1, R0, R0\nSUB R1, R1, 3\nHALT"
        .parse()
        .unwrap();
    let t = Trace::generate(&p, ZERO, 4).unwrap();
    let mut end = ZERO;
    end[0] = F::new(5);
    end[1] = F::new(22);
    let air = CpuAir {
        program: &p,
        initial: ZERO,
        final_registers: end,
        limit: 4,
    };
    air.check(&t).unwrap();
    for i in 0..t.rows.len() {
        for change in 0..9 {
            let mut bad = t.clone();
            let row = &mut bad.rows[i];
            match change {
                0 => row.clock += F::ONE,
                1 => row.pc += F::ONE,
                2 => row.halted += F::ONE,
                3 => row.registers[7] += F::ONE,
                4 => row.ops[0] += F::ONE,
                5 => row.product += F::ONE,
                6 => row.result += F::ONE,
                7 => row.registers[1] += F::ONE,
                _ => row.ops[1] = F::new(2),
            }
            assert!(air.check(&bad).is_err(), "row {i} change {change}");
        }
    }
    assert!(CpuAir { limit: 3, ..air }.check(&t).is_err());
    assert!(
        CpuAir {
            final_registers: ZERO,
            ..air
        }
        .check(&t)
        .is_err()
    );
    assert!(
        CpuAir {
            initial: end,
            ..air
        }
        .check(&t)
        .is_err()
    );
    assert!(air.check(&Trace { rows: vec![] }).is_err());
}

#[test]
fn public_fetch_is_binding() {
    let source = "SET R1, 7\nADD R2, R1, 4\nMOV R2, R0\nHALT";
    let p: Program = source.parse().unwrap();
    let t = Trace::generate(&p, ZERO, 4).unwrap();
    let mut end = ZERO;
    end[1] = F::new(7);
    let air = CpuAir {
        program: &p,
        initial: ZERO,
        final_registers: end,
        limit: 4,
    };
    air.check(&t).unwrap();
    // The write is overwritten, so the same final public state alone cannot detect this.
    for alt in [
        "ADD R2, R1, 5",
        "SUB R2, R1, 4",
        "ADD R2, R0, 4",
        "ADD R3, R1, 4",
    ] {
        let other: Program = source.replace("ADD R2, R1, 4", alt).parse().unwrap();
        assert!(
            CpuAir {
                program: &other,
                ..air
            }
            .check(&t)
            .is_err()
        );
    }
    for i in 0..t.rows.len() {
        for j in 0..7 {
            let mut bad = t.clone();
            let r = &mut bad.rows[i];
            match j {
                0 => r.fetch[0] += F::ONE,
                1 => r.dst[7] += F::ONE,
                2 => r.a += F::ONE,
                3 => r.b += F::ONE,
                4 => r.target += F::ONE,
                5 => r.fetch.clear(),
                _ => r.fetch = vec![F::ONE, -F::ONE, F::ONE, F::ZERO],
            }
            assert!(air.check(&bad).is_err());
        }
    }
}

#[test]
fn example_programs_match_integer_math() {
    let (mut a, mut b) = (1, 1);
    for _ in 0..10 {
        (a, b) = (b, a + b);
    }
    let x = 5u32;
    for (source, expected, steps) in [
        (
            include_str!("../examples/programs/fibonacci.asm"),
            [a, b, 0, b, 0, 0, 0, 0],
            54,
        ),
        (
            include_str!("../examples/programs/addition.asm"),
            [7 * 6, 0, 0, 0, 0, 0, 0, 0],
            28,
        ),
        (
            include_str!("../examples/programs/exponentiation.asm"),
            [3u32.pow(5), 3, 0, 0, 0, 0, 0, 0],
            19,
        ),
        (
            include_str!("../examples/programs/polynomial.asm"),
            [2 * x.pow(3) + 3 * x * x - 4 * x + 5, x, 0, 0, 0, 0, 0, 0],
            9,
        ),
    ] {
        let p: Program = source.parse().unwrap();
        let final_registers = expected.map(F::new);
        let state = Interpreter::new(&p, ZERO, steps).unwrap().run().unwrap();
        assert_eq!(state.registers, final_registers);
        assert_eq!(state.clock, steps);
        let t = Trace::generate(&p, ZERO, steps).unwrap();
        let air = CpuAir {
            program: &p,
            initial: ZERO,
            final_registers,
            limit: steps,
        };
        let n = t.rows.len();
        assert_eq!(n, (steps as usize + 1).next_power_of_two());
        let mut count = 0;
        air.evaluate(&t, |_, name, residual| {
            count += 1;
            assert_eq!(residual, F::ZERO, "{name}");
        })
        .unwrap();
        assert_eq!(count, n * (p.instructions().len() + 43) + (n - 1) * 11 + 20);
        assert_eq!(air.constraint_count(), p.instructions().len() + 74);
    }
}

#[test]
fn branch_truth_table_and_auxiliary_columns() {
    for op in ["JZ", "JNZ"] {
        let p: Program = format!("{op} R0, yes\nSET R1, 1\nJMP done\nyes: SET R1, 2\ndone: HALT")
            .parse()
            .unwrap();
        for a in [0, 1, MODULUS - 1] {
            let mut initial = ZERO;
            initial[0] = F::new(a);
            let mut end = initial;
            let jump = (a == 0) == (op == "JZ");
            end[1] = F::new(if jump { 2 } else { 1 });
            let t = Trace::generate(&p, initial, 8).unwrap();
            let air = CpuAir {
                program: &p,
                initial,
                final_registers: end,
                limit: 8,
            };
            air.check(&t).unwrap();
            assert_eq!(t.rows[1].pc, F::new(if jump { 3 } else { 1 }));
            for i in 0..t.rows.len() {
                for j in 0..3 {
                    let mut bad = t.clone();
                    let r = &mut bad.rows[i];
                    match j {
                        0 => r.taken = F::ONE - r.taken,
                        1 => r.zero = F::ONE - r.zero,
                        _ => r.inverse += F::ONE,
                    }
                    assert!(air.check(&bad).is_err());
                }
            }
        }
    }
}

#[test]
fn execution_limit_cannot_hide_in_padding() {
    let p: Program = "NOP\nHALT".parse().unwrap();
    let t = Trace::generate(&p, ZERO, 2).unwrap();
    let air = CpuAir {
        program: &p,
        initial: ZERO,
        final_registers: ZERO,
        limit: 2,
    };
    air.check(&t).unwrap();
    assert!(CpuAir { limit: 1, ..air }.check(&t).is_err());
    let mut bad = t.clone();
    bad.rows.truncate(2);
    assert!(air.check(&bad).is_err());
    bad.rows.push(t.rows[2].clone());
    assert!(air.check(&bad).is_err());
    let p: Program = "HALT".parse().unwrap();
    let t = Trace::generate(&p, ZERO, 1).unwrap();
    assert_eq!(t.rows.len(), 2);
    CpuAir {
        program: &p,
        limit: 1,
        ..air
    }
    .check(&t)
    .unwrap();
}

// On any affine line through witness space, quadratic residuals have zero third differences.
// Deliberately evaluate non-boolean values, as a future coset evaluator must.
#[test]
fn residuals_are_quadratic_on_affine_lines() {
    let p: Program = "SET R0, 1\nMUL R1, R0, R0\nJNZ R1, 3\nHALT"
        .parse()
        .unwrap();
    let mut end = ZERO;
    end[0] = F::ONE;
    end[1] = F::ONE;
    let air = CpuAir {
        program: &p,
        initial: ZERO,
        final_registers: end,
        limit: 4,
    };
    let t = Trace::generate(&p, ZERO, 4).unwrap();
    let samples = [0, 1, 2, 3].map(|factor| {
        let mut v = t.clone();
        let mut step = F::ONE;
        for r in &mut v.rows {
            for x in [
                &mut r.clock,
                &mut r.pc,
                &mut r.halted,
                &mut r.a,
                &mut r.b,
                &mut r.product,
                &mut r.result,
                &mut r.taken,
                &mut r.target,
                &mut r.inverse,
                &mut r.zero,
            ]
            .into_iter()
            .chain(&mut r.ops)
            .chain(&mut r.fetch)
            .chain(&mut r.dst)
            .chain(&mut r.registers)
            {
                step *= F::new(17);
                *x += F::new(factor) * step;
            }
        }
        let mut out = Vec::new();
        air.evaluate(&v, |_, _, x| out.push(x)).unwrap();
        out
    });
    for i in 0..samples[0].len() {
        let [a, b, c, d] = samples.each_ref().map(|s| s[i]);
        assert_eq!(d - F::new(3) * c + F::new(3) * b - a, F::ZERO);
    }
}

#[test]
fn field_arithmetic_matches_modular_integer_steps() {
    let p: Program = "ADD R1, R1, R0\nMUL R1, R1, R1\nSUB R0, R0, R1\nHALT"
        .parse()
        .unwrap();
    let m = MODULUS as u64;
    for a in [0, 1, 17, m / 2, m - 1] {
        for b in [0, 3, m - 2] {
            let mut initial = ZERO;
            initial[0] = F::new(a as u32);
            initial[1] = F::new(b as u32);
            let sum = (a + b) % m;
            let square = sum * sum % m;
            let mut end = ZERO;
            end[0] = F::new(((a + m - square) % m) as u32);
            end[1] = F::new(square as u32);
            let t = Trace::generate(&p, initial, 4).unwrap();
            assert_eq!(t.rows[1].registers[1], F::new(sum as u32));
            CpuAir {
                program: &p,
                initial,
                final_registers: end,
                limit: 4,
            }
            .check(&t)
            .unwrap();
        }
    }
}
