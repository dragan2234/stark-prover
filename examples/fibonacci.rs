#![forbid(unsafe_code)]
use stark_prover::{
    BabyBear as F, FibonacciTrace, PublicInputs, StarkConfig, StarkProof, fri,
    proof::MAX_PROOF_BYTES, prove, verify,
};
use std::{error::Error, io::Read, time::Instant};
fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let mut length = None;
    let mut initial = None;
    let mut final_state = None;
    let mut save = None;
    let mut load = None;
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or("missing argument");
        match flag.as_str() {
            "--rows" => length = Some(value()?.parse()?),
            "--save" => save = Some(value()?),
            "--verify" => load = Some(value()?),
            "--initial" | "--final" => {
                let mut field = || -> Result<F, Box<dyn Error>> {
                    Ok(F::from_bytes(value()?.parse::<u32>()?.to_le_bytes())
                        .ok_or("expected canonical residue")?)
                };
                let pair = [field()?, field()?];
                if flag == "--initial" {
                    initial = Some(pair)
                } else {
                    final_state = Some(pair)
                }
            }
            _ => {
                return Err(
                    "use --rows N [--initial A B] [--save FILE | --verify FILE --final A B]".into(),
                );
            }
        }
    }
    let c = StarkConfig::default();
    let length = length.ok_or("supply --rows N")?;
    let d = c.domain(length)?;
    let (p, bytes) = if let Some(file) = load {
        if save.is_some() {
            return Err("cannot save while verifying".into());
        }
        let p = PublicInputs {
            length,
            initial: initial.ok_or("supply --initial A B")?,
            final_state: final_state.ok_or("supply --final A B")?,
        };
        let mut bytes = vec![];
        std::fs::File::open(file)?
            .take(MAX_PROOF_BYTES as u64 + 1)
            .read_to_end(&mut bytes)?;
        (p, bytes)
    } else {
        let [a, b] = initial.unwrap_or([F::ONE; 2]);
        let trace = FibonacciTrace::generate(a, b, length)?;
        let mut p = trace.public_inputs();
        if let Some(pair) = final_state {
            p.final_state = pair
        }
        let start = Instant::now();
        let proof = prove(&trace, &p, &c)?;
        println!("Proving time {:?}", start.elapsed());
        (p, proof.to_bytes())
    };
    let proof = StarkProof::from_bytes(&bytes)?;
    println!(
        "Field BabyBear\nTrace length {length}\nTrace width 2\nInitial {} {}\nClaimed final {} {}\nBlowup {}\nExtended size {}\nFRI rounds {}\nQueries {}\nProof bytes {}",
        p.initial[0],
        p.initial[1],
        p.final_state[0],
        p.final_state[1],
        c.blowup,
        d.size(),
        fri::Parameters::new(c, length)?.rounds(),
        c.queries,
        bytes.len()
    );
    let start = Instant::now();
    let result = verify(&p, &proof, &c);
    println!(
        "Verification time {:?}\nVerification {}",
        start.elapsed(),
        if result.is_ok() { "passed" } else { "failed" }
    );
    result?;
    if let Some(file) = save {
        std::fs::write(file, bytes)?;
    }
    Ok(())
}
