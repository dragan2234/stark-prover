use stark_prover::{
    BabyBear as F, StarkConfig,
    experimental::{Mode, prove, verify},
    vm::{CpuAir, Interpreter, MemoryAir, Program, VmInputs, vm_prove},
};

#[test]
fn memory_round_trips() {
    for (src, expected) in [
        ("HALT", [7, 9, 0, 0]),
        ("LOAD R0, [R1]\nHALT", [0, 9, 0, 0]),
        (include_str!("../examples/programs/swap.asm"), [9, 7, 0, 0]),
        (
            include_str!("../examples/programs/array_sum.asm"),
            [0, 0, 1, 6],
        ),
        (
            "STORE [R1], R0\nSTORE [9], R1\nLOAD R0, [R1]\nHALT",
            [9, 9, 0, 0],
        ),
        (
            include_str!("../examples/programs/fibonacci.asm"),
            [89, 144, 0, 144],
        ),
    ] {
        let program: Program = src.parse().unwrap();
        let mut initial = [F::ZERO; 8];
        initial[0] = F::new(7);
        initial[1] = F::new(9);
        let end = Interpreter::new(&program, initial, 100)
            .unwrap()
            .run()
            .unwrap();
        assert_eq!(&end.registers[..4], &expected.map(F::new));
        let cpu = CpuAir {
            program: &program,
            initial,
            final_registers: end.registers,
            limit: end.clock,
        };
        let air = MemoryAir::new(cpu);
        let c = StarkConfig::default();
        let (proof, _) = prove(&air, c, Mode::Mem).unwrap();
        assert!(proof.starts_with(b"STK6\x04vmmem"));
        assert_eq!(proof, prove(&air, c, Mode::Mem).unwrap().0);
        verify(&air, c, Mode::Mem, &proof).unwrap();
        for m in [Mode::Ext, Mode::Extmp, Mode::Deep, Mode::Deepmp] {
            assert!(prove(&air, c, m).is_err());
            assert!(verify(&cpu, c, m, &proof).is_err());
            if program.uses_memory() {
                assert!(prove(&cpu, c, m).is_err());
            }
        }
        if program.uses_memory() {
            assert!(
                vm_prove(
                    &program,
                    &VmInputs {
                        initial,
                        final_registers: end.registers,
                        steps: end.clock
                    },
                    &c
                )
                .is_err()
            );
        }
        for j in [0, 4, 5, 10, 42, 74, proof.len() / 2, proof.len() - 1] {
            let mut bad = proof.clone();
            bad[j] ^= 1;
            assert!(verify(&air, c, Mode::Mem, &bad).is_err());
        }
        let mut bad = proof.clone();
        bad.push(0);
        assert!(verify(&air, c, Mode::Mem, &bad).is_err());
        assert!(verify(&air, c, Mode::Mem, &proof[..proof.len() - 1]).is_err());
        let mut wrong = cpu;
        wrong.final_registers[0] += F::ONE;
        assert!(verify(&MemoryAir::new(wrong), c, Mode::Mem, &proof).is_err());
    }
}

#[test]
fn product_root_requires_committed_main_trace() {
    use stark_prover::{challenge::Challenges, merkle::Tree, quartic::Air};
    let program = "SET R0, 7\nSTORE [5], R0\nSTORE [2], R0\nHALT"
        .parse()
        .unwrap();
    let mut end = [F::ZERO; 8];
    end[0] = F::new(7);
    let air = MemoryAir::new(CpuAir {
        program: &program,
        initial: [F::ZERO; 8],
        final_registers: end,
        limit: 4,
    });
    let c = StarkConfig::default();
    let d = c.domain(air.height()).unwrap();
    let (mut proof, _) = prove(&air, c, Mode::Mem).unwrap();
    let mut grid = vec![];
    let (rows, _) = air.extend_main(d, &mut grid).unwrap();
    let root = Tree::new(rows.iter().map(|r| air.leaf(r)).collect())
        .unwrap()
        .root();
    assert_eq!(root, proof[10..42]);
    let product_root = |early: bool| {
        let mut t = Challenges::new(b"vmmem", 4);
        let params = [
            1u32,
            4,
            32,
            16,
            1 << 22,
            8,
            air.width() as u32,
            air.count() as u32,
        ];
        t.bind(b"parameters", 0, &params.map(u32::to_le_bytes).concat());
        t.bind(b"statement", 0, &air.statement());
        if !early {
            t.bind(b"trace", 0, &root);
        }
        let bound = air
            .bind_memory(t.draw(b"memory-alpha", 0), t.draw(b"memory-gamma", 0))
            .unwrap();
        Tree::new(bound.append_product(d, &grid, &mut rows.clone()).unwrap())
            .unwrap()
            .root()
    };
    assert_eq!(product_root(false), proof[42..74]);
    let early = product_root(true);
    assert_ne!(early, proof[42..74]);
    proof[42..74].copy_from_slice(&early);
    assert!(verify(&air, c, Mode::Mem, &proof).is_err());
}
