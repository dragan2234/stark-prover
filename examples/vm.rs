#![forbid(unsafe_code)]
use stark_prover::{
    BabyBear as F,
    vm::{CpuAir, Program, Row, Trace},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let name = args.next().unwrap_or_else(|| "fibonacci".into());
    let source = match name.as_str() {
        "fibonacci" => include_str!("programs/fibonacci.asm"),
        "addition" => include_str!("programs/addition.asm"),
        "exponentiation" => include_str!("programs/exponentiation.asm"),
        "polynomial" => include_str!("programs/polynomial.asm"),
        _ => return Err("expected fibonacci, addition, exponentiation or polynomial".into()),
    };
    let program: Program = source.parse()?;
    let initial = [F::ZERO; 8];
    let limit = 128;
    let trace = Trace::generate(&program, initial, limit)?;
    let end = trace.rows.last().unwrap();
    let air = CpuAir {
        program: &program,
        initial,
        final_registers: end.registers,
        limit,
    };
    air.check(&trace)?;
    if args.next().as_deref() == Some("--trace") {
        print!("{trace}");
    }
    println!(
        "{name}: R0={} ticks={} rows={} width={} constraints={} AIR=ok",
        end.registers[0],
        end.clock,
        trace.rows.len(),
        Row::width(&program),
        air.constraint_count()
    );
    Ok(())
}
