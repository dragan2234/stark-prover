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
    if program.uses_memory() && cmd != "run" {
        return Err("LOAD and STORE require stark4 mem for proofs or vm run for execution".into());
    }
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

/// Experimental CLI always takes the complete public statement from the caller.
pub fn phase4() -> Result<()> {
    use stark_core::{
        PublicInputs,
        experimental::{Mode, deepali, ood, prove, verify},
        quartic::Air,
    };
    fn process<const W: usize>(
        air: &impl Air<W>,
        action: &str,
        mode: Mode,
        file: &str,
    ) -> Result<()> {
        let c = StarkConfig::default();
        match action {
            "prove" => fs::write(file, prove(air, c, mode)?.0)?,
            "verify" => {
                let mut bytes = vec![];
                fs::File::open(file)?
                    .take(32 << 20)
                    .read_to_end(&mut bytes)?;
                verify(air, c, mode, &bytes)?;
                println!("verified");
            }
            _ => return Err("expected prove or verify".into()),
        }
        Ok(())
    }
    /// The 066 mode has its own proof format and takes any AIR except memory.
    fn process_ood<const W: usize>(air: &impl Air<W>, action: &str, file: &str) -> Result<()> {
        let c = StarkConfig::default();
        match action {
            "prove" => fs::write(file, ood::prove(air, c)?)?,
            "verify" => {
                let mut bytes = vec![];
                fs::File::open(file)?
                    .take(32 << 20)
                    .read_to_end(&mut bytes)?;
                ood::verify(air, c, &bytes)?;
                println!("verified");
            }
            _ => return Err("expected prove or verify".into()),
        }
        Ok(())
    }
    /// The 062 prototype has its own proof format and supports the Fibonacci AIR only.
    fn process_deepali(air: &PublicInputs, action: &str, file: &str) -> Result<()> {
        let c = StarkConfig::default();
        match action {
            "prove" => fs::write(file, deepali::prove(air, c)?)?,
            "verify" => {
                let mut bytes = vec![];
                fs::File::open(file)?
                    .take(32 << 20)
                    .read_to_end(&mut bytes)?;
                deepali::verify(air, c, &bytes)?;
                println!("verified");
            }
            _ => return Err("expected prove or verify".into()),
        }
        Ok(())
    }
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, rest @ ..] if cmd == "security" => {
            println!("{}", security(rest)?);
            Ok(())
        }
        [cmd, m, file, kind, n, a, b, x, y] if kind == "fib" => {
            let p = PublicInputs {
                length: n.parse()?,
                initial: [field(a)?, field(b)?],
                final_state: [field(x)?, field(y)?],
            };
            if m == "deepali" {
                return process_deepali(&p, cmd, file);
            }
            if m == "ood" {
                return process_ood(&p, cmd, file);
            }
            process(&p, cmd, Mode::parse(m)?, file)
        }
        [cmd, m, file, kind, source, steps, initial, outputs] if kind == "vm" => {
            if m == "deepali" {
                return Err("deepali supports the Fibonacci AIR only".into());
            }
            let program: Program = fs::read_to_string(source)?.parse()?;

            let air = CpuAir {
                program: &program,
                initial: registers(initial)?,
                final_registers: registers(outputs)?,
                limit: steps.parse()?,
            };
            if m == "ood" {
                return if program.uses_memory() {
                    Err("ood does not support LOAD and STORE".into())
                } else {
                    process_ood(&air, cmd, file)
                };
            }
            let mode = Mode::parse(m)?;
            if mode == Mode::Mem {
                process(&MemoryAir::new(air), cmd, mode, file)
            } else if program.uses_memory() {
                Err("LOAD and STORE require stark4 mem for proofs or vm run for execution".into())
            } else {
                process(&air, cmd, mode, file)
            }
        }
        _ => Err(format!(
            "stark4 prove|verify MODE FILE (fib N A B X Y | vm SOURCE STEPS INPUTS OUTPUTS)\n{SECURITY}"
        )
        .into()),
    }
}

const SECURITY: &str = "stark4 security MODE (fib N | vm SOURCE STEPS) [--blowup B] [--queries Q] [--final-size F] [--grinding G] [--extension K]\n  MODE is v1, ext, extmp, deep, deepmp or mem";

fn vm_shape(
    protocol: stark_core::security::Protocol,
    program: &Program,
    steps: u32,
) -> Result<stark_core::security::Shape> {
    use stark_core::{
        quartic::Air,
        security::{AirKind, Protocol, Shape, degrees},
    };
    fn shape<const W: usize, A: Air<W>>(air: &A) -> Result<Shape> {
        let measured = degrees(air);
        match air.height() {
            0 => Err("invalid VM length".into()),
            height => Ok(Shape {
                air: AirKind::Vm,
                height,
                width: air.width(),
                constraints: air.count(),
                degree: measured.all,
                boundary_degree: measured.boundary,
            }),
        }
    }
    let air = CpuAir {
        program,
        initial: [F::ZERO; 8],
        final_registers: [F::ZERO; 8],
        limit: steps,
    };
    if protocol == Protocol::Mem {
        shape(&MemoryAir::new(air))
    } else if program.uses_memory() {
        Err("LOAD and STORE require mem".into())
    } else {
        shape(&air)
    }
}

/// `stark4 security`: the Experiment 061 estimates for one statement, then a
/// summary for the largest statement the configuration accepts.
pub fn security(args: &[String]) -> Result<String> {
    use stark_core::security::{Parameters, Protocol, Shape, analyze};
    let (mode, rest) = args.split_first().ok_or(SECURITY)?;
    let protocol = Protocol::parse(mode).ok_or(SECURITY)?;
    let mut program = None;
    let (shape, options) = match rest {
        [kind, n, options @ ..] if kind == "fib" => (Shape::fibonacci(n.parse()?), options),
        [kind, source, steps, options @ ..] if kind == "vm" => {
            let parsed: Program = fs::read_to_string(source)?.parse()?;
            let shape = vm_shape(protocol, &parsed, steps.parse()?)?;
            program = Some(parsed);
            (shape, options)
        }
        _ => return Err(SECURITY.into()),
    };
    let mut p = Parameters::implemented(protocol);
    let mut options = options.iter();
    while let Some(flag) = options.next() {
        let value = options.next().ok_or(SECURITY)?;
        match flag.as_str() {
            "--blowup" => p.blowup = value.parse()?,
            "--queries" => p.queries = value.parse()?,
            "--final-size" => p.final_size = value.parse()?,
            "--grinding" => p.grinding = value.parse()?,
            "--extension" => p.extension = value.parse()?,
            _ => return Err(SECURITY.into()),
        }
    }
    let mut out = analyze(protocol, shape, p)?.to_string();
    let largest = p.max_domain / p.blowup;
    if largest > shape.height {
        let shape = match &program {
            Some(program) => vm_shape(protocol, program, u32::try_from(largest - 1)?)?,
            None => Shape::fibonacci(largest),
        };
        let report = analyze(protocol, shape, p)?;
        out += &format!(
            "\n\nLargest statement this configuration accepts (|D| = max_domain):\n{}",
            report.summary()
        );
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{Program, security, vm_shape};
    use stark_core::security::Protocol;

    fn run(args: &str) -> String {
        let args: Vec<String> = args.split(' ').map(String::from).collect();
        security(&args).unwrap()
    }

    #[test]
    fn security_reports() {
        let out = run("ext fib 4096");
        assert!(out.contains("Parameters: valid today"), "{out}");
        assert!(out.contains("Interactive: 8.42 bits"), "{out}");
        assert!(out.contains("at most 21.71 bits"), "{out}");
        assert!(out.contains("n = 2^20: headline"), "{out}");
        // At b = 2 the path bound's premise ρ < 1/2 fails. The headline
        // applies, since 050 §3 needs only |S| > n, but gives almost nothing.
        let out = run("deep fib 4096 --blowup 2");
        assert!(out.contains("050 path bound: not applicable"), "{out}");
        assert!(out.contains("Interactive: 0.00 bits"), "{out}");
        let out = run("ext fib 4096 --blowup 32 --final-size 32");
        assert!(out.contains("Parameters: valid today"), "{out}");
        let out = run("ext fib 4096 --extension 5 --grinding 16");
        assert!(out.contains("hypothetical"), "{out}");
        let source = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../examples/programs/fibonacci.asm"
        );
        for mode in ["v1", "ext", "mem"] {
            let out = run(&format!("{mode} vm {source} 100"));
            assert!(out.contains("VM · n = 2^7"), "{out}");
            assert!(!out.contains("No applicable proven estimate"), "{out}");
        }
        let program: Program = std::fs::read_to_string(source).unwrap().parse().unwrap();
        for mode in [Protocol::Ext, Protocol::Mem] {
            let shape = vm_shape(mode, &program, 100).unwrap();
            assert_eq!((shape.degree, shape.boundary_degree), (2, 1));
        }
        assert!(security(&["ext".into(), "fib".into()]).is_err());
        assert!(security(&["v2".into(), "fib".into(), "16".into()]).is_err());
    }
}
