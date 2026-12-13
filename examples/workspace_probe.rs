#![forbid(unsafe_code)]
use stark_prover::{BabyBear as F, fft, merkle::Tree, transcript::Transcript};
use std::time::Instant;
fn main() {
    let n = 1 << 20;
    let data: Vec<_> = (0..n)
        .map(|i| F::new((i as u32).wrapping_mul(1234567891)))
        .collect();
    let start = Instant::now();
    let out = fft(&data);
    let ns = start.elapsed().as_nanos();
    let mut hash = blake3::Hasher::new();
    for x in out {
        hash.update(&x.to_bytes());
    }
    let rows: Vec<_> = data[..4096]
        .iter()
        .map(|&x| [x, x * x + x, x.pow(17)])
        .collect();
    let tree = Tree::new(rows).unwrap();
    let mut t = Transcript::new(b"039");
    t.absorb(1, &tree.root());
    println!(
        "{} {} {:?} {:?} {}",
        ns,
        hash.finalize(),
        tree.root(),
        t.field(),
        t.index(n)
    );
}
