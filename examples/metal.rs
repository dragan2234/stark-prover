#![forbid(unsafe_code)]
fn main() -> std::io::Result<()> {
    let a: Vec<_> = std::env::args().collect();
    stark_prover::metal::screen(a[1].parse().unwrap(), a[2].parse().unwrap())
}
