#![forbid(unsafe_code)]
//! Command handling for the vm executable.
use stark_core::{BabyBear as F, StarkConfig};
use stark_vm::*;
use std::{env, fs, io::Read};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn field(s: &str) -> Result<F> {
    F::from_bytes(s.parse::<u32>()?.to_le_bytes()).ok_or_else(|| "invalid field value".into())
}
fn registers(s: &str) -> Result<Registers> {
    s.split(',')
        .map(field)
        .collect::<Result<Vec<_>>>()?
        .try_into()
        .map_err(|_| "supply eight registers".into())
}
pub fn run() -> Result<()> {
    let mut args = env::args().skip(1);
    let cmd = args
        .next()
        .ok_or("vm run|trace|prove|verify PROGRAM [PROOF]")?;
    let program: Program = fs::read_to_string(args.next().ok_or("missing program")?)?.parse()?;
    let verifying = cmd == "verify";
    let file = if verifying {
        Some(args.next().ok_or("missing proof")?)
    } else {
        None
    };
    let mut initial = [F::ZERO; 8];
    let (mut output, mut expected, mut r0, mut steps) = (None, None, None, None);
    while let Some(key) = args.next() {
        let value = args.next().ok_or("missing flag value")?;
        match key.as_str() {
            "--initial" => initial = registers(&value)?,
            "--expected" => expected = Some(registers(&value)?),
            "--expected-r0" => r0 = Some(field(&value)?),
            "--steps" => steps = Some(value.parse::<u32>()?),
            "--output" if cmd == "prove" => output = Some(value),
            _ => return Err("unknown or misplaced flag".into()),
        }
    }
    let config = StarkConfig::default();
    let limit = steps.unwrap_or(1_048_575);
    if limit > 1_048_575 {
        return Err("execution exceeds CLI limit".into());
    }
    let p = if let Some(file) = file {
        if expected.is_none() && r0.is_none() {
            return Err("supply --expected or --expected-r0".into());
        }
        let mut bytes = vec![];
        fs::File::open(file)?
            .take(VmProof::MAX_BYTES as u64 + 1)
            .read_to_end(&mut bytes)?;
        let proof = VmProof::from_bytes(&bytes)?;
        let p = VmInputs {
            initial,
            ..proof.inputs()
        };
        vm_verify(&program, &p, &proof, &config)?;
        p
    } else {
        if !matches!(cmd.as_str(), "run" | "trace" | "prove") {
            return Err("unknown command".into());
        }
        let end = Interpreter::new(&program, initial, limit)?.run()?;
        VmInputs {
            initial,
            final_registers: end.registers,
            steps: end.clock,
        }
    };
    if expected.is_some_and(|v| v != p.final_registers)
        || r0.is_some_and(|x| x != p.final_registers[0])
        || steps.is_some_and(|s| s != p.steps)
    {
        return Err("unexpected output or step count".into());
    }
    match cmd.as_str() {
        "prove" => fs::write(
            output.ok_or("missing --output")?,
            vm_prove(&program, &p, &config)?.to_bytes(),
        )?,
        "trace" => print!("{}", Trace::generate(&program, initial, limit)?),
        "verify" => println!("verified"),
        _ => {}
    }
    println!("steps={}", p.steps);
    for (i, x) in p.final_registers.iter().enumerate() {
        println!("R{i}={x}");
    }
    Ok(())
}
