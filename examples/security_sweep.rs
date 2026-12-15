#![forbid(unsafe_code)]
//! Experiment 061: parameter sweep and proof costs for the security calculator.
//!
//!     cargo run --release --example security_sweep -- parameters > docs/results/061-parameters.csv
//!     cargo run --release --example security_sweep -- costs > docs/results/061-costs.csv
//!     cargo run --release --example security_sweep -- series > docs/results/061-bits.csv
//!
//! `parameters` is analytical. For each estimate, mode, AIR, height, blowup,
//! grinding and challenge field it finds the fewest queries (up to 1024) that
//! reach 100 and 128 bits. It counts interactive bits (the sum of all terms)
//! and the Fiat–Shamir figure (the minimum over terms, grinding added).
//! Grinding changes only the second, so rows with g > 0 give only that one.
//! Blowups above 16 raise final_size to the blowup, as StarkConfig requires.
//!
//! `costs` proves one statement per implementable setting (stark4 ext,
//! BabyBear⁴, no grinding, q ≤ 256) at n = 2¹², verifies it, and records the
//! proof size and one wall-clock prover time. It also times BLAKE3 to estimate
//! what grinding would cost; no proof-of-work exists in this repository.
use stark_prover::{
    BabyBear as F, FibonacciTrace, StarkConfig,
    experimental::{self as ex, Mode},
    quartic::Air,
    security::{AirKind, Degrees, Estimate, Parameters, Protocol, Report, Shape, analyze, degrees},
    vm::*,
};
use std::time::Instant;

const TARGETS: [f64; 2] = [100.0, 128.0];
const MAX_QUERIES: usize = 1024;
const BLOWUPS: [usize; 5] = [4, 8, 16, 32, 64];

/// StarkConfig needs blowup ≤ final_size, so blowups above 16 raise it.
fn final_size(blowup: usize) -> usize {
    blowup.max(StarkConfig::default().final_size)
}

#[derive(Clone, Copy)]
enum Notion {
    Interactive,
    FiatShamir,
}

impl Notion {
    fn name(self) -> &'static str {
        match self {
            Self::Interactive => "interactive",
            Self::FiatShamir => "fiat-shamir",
        }
    }
}

fn program() -> Program {
    "loop: ADD R3, R0, R1\nMOV R0, R1\nMOV R1, R3\nSUB R2, R2, 1\nJNZ R2, loop\nHALT"
        .parse()
        .unwrap()
}

/// The examples/phase4.rs statement: about 5n/8 steps, so the trace height is n.
fn vm_statement(program: &Program, n: usize) -> CpuAir<'_> {
    let mut initial = [F::ZERO; 8];
    initial[0] = F::ONE;
    initial[1] = F::ONE;
    initial[2] = F::new((n / 8 - 1) as u32);
    let end = Interpreter::new(program, initial, n as u32)
        .unwrap()
        .run()
        .unwrap();
    CpuAir {
        program,
        initial,
        final_registers: end.registers,
        limit: end.clock,
    }
}

fn shape(protocol: Protocol, air: AirKind, program: &Program, n: usize) -> Shape {
    let cpu = CpuAir {
        program,
        initial: [F::ZERO; 8],
        final_registers: [F::ZERO; 8],
        limit: (n - 1) as u32,
    };
    let (width, constraints, measured): (usize, usize, Degrees) = match (air, protocol) {
        (AirKind::Fibonacci, _) => return Shape::fibonacci(n),
        (AirKind::Vm, Protocol::Mem) => {
            let m = MemoryAir::new(cpu);
            (m.width(), m.count(), degrees(&m))
        }
        (AirKind::Vm, _) => (cpu.width(), cpu.count(), degrees(&cpu)),
    };
    Shape {
        air,
        height: n,
        width,
        constraints,
        degree: measured.all,
        boundary_degree: measured.boundary,
    }
}

const ESTIMATES: [&str; 5] = [
    "headline (061 elementary)",
    "050 path",
    "T1 ceiling",
    "DEEP-ALI unique decoding",
    "DEEP-ALI Johnson",
];

/// Bits for one estimate, or the premise that rules it out.
fn bits(report: &Report, estimate: usize, notion: Notion) -> Result<f64, &'static str> {
    let of = |e: &Estimate| match (e, notion) {
        (Estimate::Applicable(a), Notion::Interactive) => Ok(a.interactive_bits()),
        (Estimate::Applicable(a), Notion::FiatShamir) => Ok(a.fiat_shamir_bits()),
        (Estimate::NotApplicable(why), _) => Err(*why),
    };
    match estimate {
        0 => of(&report.elementary),
        1 => of(&report.path),
        2 => report
            .ceiling
            .map(|c| match notion {
                Notion::Interactive => c.bits,
                Notion::FiatShamir => c.fiat_shamir_bits,
            })
            .ok_or("the attack needs n ≥ 4"),
        3 => of(&report.deep_ali[0]),
        _ => of(&report.deep_ali[1]),
    }
}

/// The fewest queries reaching `target`, and the bits there. Bits grow with q,
/// so a binary search applies. Unreachable targets return the bits at 1024.
fn fewest(
    protocol: Protocol,
    shape: Shape,
    p: Parameters,
    estimate: usize,
    target: f64,
    notion: Notion,
) -> Result<(Option<usize>, f64), &'static str> {
    let at = |queries| {
        bits(
            &analyze(protocol, shape, Parameters { queries, ..p }).unwrap(),
            estimate,
            notion,
        )
    };
    let cap = at(MAX_QUERIES)?;
    if cap < target {
        return Ok((None, cap));
    }
    let (mut lo, mut hi) = (1, MAX_QUERIES);
    while lo < hi {
        let mid = (lo + hi) / 2;
        if at(mid)? >= target {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    Ok((Some(lo), at(lo)?))
}

fn today(estimate: usize, protocol: Protocol, p: Parameters, queries: Option<usize>) -> String {
    let mut why = vec![];
    if queries.is_none() {
        return "no: the other terms cap the estimate below the target".into();
    }
    match estimate {
        2 => return "upper bound: fewer queries cannot reach the target".into(),
        3 | 4 => why.push("DEEP-ALI not implemented"),
        _ => {}
    }
    if p.grinding > 0 {
        why.push("grinding is a format change");
    }
    if p.extension != protocol.implemented_extension() {
        why.push("the challenge field is a format change");
    }
    if queries.is_some_and(|q| q > 256) {
        why.push("StarkConfig allows at most 256 queries");
    }
    if why.is_empty() {
        "yes".into()
    } else {
        format!("no: {}", why.join("; "))
    }
}

fn parameters() {
    println!(
        "estimate,mode,air,n,blowup,final_size,grinding,extension,target,notion,queries,bits,valid_today"
    );
    let program = program();
    let cases = [
        (Protocol::V1, AirKind::Fibonacci, 1),
        (Protocol::V1, AirKind::Vm, 1),
        (Protocol::Ext, AirKind::Fibonacci, 4),
        (Protocol::Ext, AirKind::Fibonacci, 5),
        (Protocol::Ext, AirKind::Vm, 4),
        (Protocol::Ext, AirKind::Vm, 5),
        (Protocol::Deep, AirKind::Fibonacci, 4),
        (Protocol::Deep, AirKind::Fibonacci, 5),
        (Protocol::Mem, AirKind::Vm, 4),
        (Protocol::Mem, AirKind::Vm, 5),
    ];
    for (protocol, air, extension) in cases {
        for blowup in BLOWUPS {
            let implemented = Parameters::implemented(protocol);
            for n in [1 << 12, implemented.max_domain / blowup] {
                let shape = shape(protocol, air, &program, n);
                for grinding in [0, 16, 20] {
                    let p = Parameters {
                        blowup,
                        final_size: final_size(blowup),
                        grinding,
                        extension,
                        ..implemented
                    };
                    let notions: &[Notion] = if grinding == 0 {
                        &[Notion::Interactive, Notion::FiatShamir]
                    } else {
                        &[Notion::FiatShamir]
                    };
                    for (estimate, name) in ESTIMATES.iter().enumerate() {
                        for target in TARGETS {
                            for &notion in notions {
                                let row = format!(
                                    "{name},{},{},{n},{blowup},{},{grinding},{extension},{target},{}",
                                    protocol.name(),
                                    air.name(),
                                    p.final_size,
                                    notion.name()
                                );
                                match fewest(protocol, shape, p, estimate, target, notion) {
                                    Ok((queries, bits)) => println!(
                                        "{row},{},{bits:.2},{}",
                                        queries.map_or("unreachable".into(), |q| q.to_string()),
                                        today(estimate, protocol, p, queries)
                                    ),
                                    Err(why) => println!("{row},,,not applicable: {why}"),
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn prove<const W: usize>(air: &impl Air<W>, c: StarkConfig) -> (usize, f64) {
    let now = Instant::now();
    let (bytes, _) = ex::prove(air, c, Mode::Ext).unwrap();
    let ms = now.elapsed().as_secs_f64() * 1e3;
    ex::verify(air, c, Mode::Ext, &bytes).unwrap();
    (bytes.len(), ms)
}

fn costs() {
    println!("air,mode,n,blowup,final_size,queries,proof_bytes,prove_ms,kind");
    let n = 1 << 12;
    let fib = FibonacciTrace::generate(F::ONE, F::ONE, n)
        .unwrap()
        .public_inputs();
    let program = program();
    let vm = vm_statement(&program, n);
    assert_eq!(vm.height(), n);
    prove(&fib, StarkConfig::default());
    prove(&vm, StarkConfig::default());
    let kind = "measured: one run, release, no Metal";
    for blowup in BLOWUPS {
        let final_size = final_size(blowup);
        let mut queries = vec![32, 256];
        for air in [AirKind::Fibonacci, AirKind::Vm] {
            let shape = shape(Protocol::Ext, air, &program, n);
            let p = Parameters {
                blowup,
                final_size,
                ..Parameters::implemented(Protocol::Ext)
            };
            for estimate in [0, 1] {
                if let Ok((Some(q), _)) = fewest(
                    Protocol::Ext,
                    shape,
                    p,
                    estimate,
                    100.0,
                    Notion::Interactive,
                ) {
                    queries.push(q);
                }
            }
        }
        queries.retain(|&q| q <= 256);
        queries.sort_unstable();
        queries.dedup();
        for q in queries {
            let c = StarkConfig {
                blowup,
                queries: q,
                final_size,
                ..StarkConfig::default()
            };
            let (bytes, ms) = prove(&fib, c);
            println!("Fibonacci,ext,{n},{blowup},{final_size},{q},{bytes},{ms:.1},{kind}");
            let (bytes, ms) = prove(&vm, c);
            println!("VM,ext,{n},{blowup},{final_size},{q},{bytes},{ms:.1},{kind}");
        }
    }
    let input = [7u8; 40];
    let count = 1u32 << 22;
    let now = Instant::now();
    let mut acc = 0u8;
    for i in 0..count {
        let mut h = blake3::Hasher::new();
        h.update(&input);
        h.update(&i.to_le_bytes());
        acc ^= h.finalize().as_bytes()[0];
    }
    let per_hash = now.elapsed().as_secs_f64() / f64::from(count);
    std::hint::black_box(acc);
    for g in [16, 20] {
        let ms = per_hash * 2f64.powi(g) * 1e3;
        println!(
            "grinding,{g} bits,,,,,,{ms:.1},estimate: 2^g BLAKE3 calls at the measured rate of {:.0} ns each",
            per_hash * 1e9
        );
    }
}

/// Bits for every estimate at q = 1..=256: ext, Fibonacci, n = 2¹², b = 16,
/// BabyBear⁴, no grinding. scripts/security/chart.py draws it.
fn series() {
    println!("estimate,queries,bits");
    let shape = Shape::fibonacci(1 << 12);
    let p = Parameters {
        blowup: 16,
        ..Parameters::implemented(Protocol::Ext)
    };
    for (estimate, name) in ESTIMATES.iter().enumerate() {
        for queries in 1..=256 {
            let report = analyze(Protocol::Ext, shape, Parameters { queries, ..p }).unwrap();
            println!(
                "{name},{queries},{:.3}",
                bits(&report, estimate, Notion::Interactive).unwrap()
            );
        }
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("parameters") => parameters(),
        Some("costs") => costs(),
        Some("series") => series(),
        _ => eprintln!("usage: security_sweep parameters|costs|series"),
    }
}
