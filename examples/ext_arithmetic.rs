#![forbid(unsafe_code)]
use stark_prover::{BabyBear as F, BabyBearExt4 as E};
use std::{hint::black_box, time::Instant};
fn measure<T: Copy>(name: &str, op: &str, mut x: T, f: impl Fn(T) -> T) {
    let n = 100000;
    let start = Instant::now();
    for _ in 0..n {
        x = f(black_box(x));
    }
    black_box(x);
    println!("{name},{op},{n},{}", start.elapsed().as_nanos());
}
fn main() {
    println!("field,operation,count,ns");
    let a = F::new(19);
    let b = E::new([a, F::ONE, a, a]);
    for _ in 0..4 {
        macro_rules! run {
            ($name:expr,$x:expr) => {
                measure($name, "mul", $x, |v| v * black_box($x));
                measure($name, "square", $x, |v| v * v);
                measure($name, "pow65537", $x, |v| v.pow(65537));
                measure($name, "inverse", $x, |v| v.inverse().unwrap());
            };
        }
        run!("base", a);
        run!("ext4", b);
    }
}
