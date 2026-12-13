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
