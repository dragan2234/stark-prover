//! Small Experiment 060 cost check. One warmup per case, alternating order.
use stark_prover::{
    BabyBear as F, StarkConfig,
    experimental::{Mode, prove, verify},
    quartic::Air,
    vm::{CpuAir, MemoryAir},
};
use std::time::Instant;

fn sample(air: &impl Air<16>, mode: Mode, case: &str, run: usize) {
    let c = StarkConfig::default();
    let start = Instant::now();
    let (proof, _) = prove(air, c, mode).unwrap();
    let prove_ns = start.elapsed().as_nanos();
    let start = Instant::now();
    verify(air, c, mode, &proof).unwrap();
    let verify_ns = start.elapsed().as_nanos();
    if run > 0 {
        println!(
            "{case},{mode:?},{run},{},{prove_ns},{verify_ns},{}",
            air.height(),
            proof.len()
        );
    }
}
fn main() {
    let program = |body: &str| {
        format!("SET R0, 1000\nloop: {body}\nSUB R0, R0, 1\nJNZ R0, loop\nHALT")
            .parse()
            .unwrap()
    };
    let plain = program("MOV R1, R0\nMOV R2, R1");
    let memory = program("STORE [0], R0\nLOAD R2, [0]");
    let mut cpu = CpuAir {
        program: &plain,
        initial: [F::ZERO; 8],
        final_registers: [F::ZERO; 8],
        limit: 4002,
    };
    cpu.final_registers[1..=2].fill(F::ONE);
    let plain_mem = MemoryAir::new(cpu);
    let mut rw = cpu;
    rw.program = &memory;
    rw.final_registers[1] = F::ZERO;
    let rw = MemoryAir::new(rw);
    println!("program,mode,run,rows,prove_ns,verify_ns,bytes");
    for run in 0..=4 {
        let ext = || sample(&cpu, Mode::Ext, "registers", run);
        let mem = || sample(&plain_mem, Mode::Mem, "registers", run);
        if run % 2 == 1 {
            ext();
            mem();
        } else {
            mem();
            ext();
        }
        sample(&rw, Mode::Mem, "read_write", run);
    }
}
