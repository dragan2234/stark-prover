//! CPU oracles for the optional Metal benchmark.
use stark_metal::Device;
pub(crate) use stark_metal::{active, dispatch};
use std::time::Instant;
pub fn screen(op: usize, n: usize) -> std::io::Result<()> {
    use crate::{BabyBear as F, merkle::Tree};
    use stark_polynomial::fft::{DEFAULT_FFT, FftPlan};
    assert!(n.is_power_of_two() && (2..=1 << 22).contains(&n) && op <= 3);
    let a: Vec<_> = (0..n)
        .map(|i| F::new((i as u32).wrapping_mul(1234567891)))
        .collect();
    let mut input = a.clone();
    let mut w = F::ONE;
    let root = F::root_of_unity(n);
    for i in 0..n {
        input.push(if op == 1 { w } else { a[n - 1 - i] });
        w *= root;
    }
    if op == 2 {
        input.extend_from_slice(&a);
    }
    let rows: Vec<_> = input.as_chunks::<2>().0.iter().take(n).copied().collect();
    let bytes: Vec<_> = input.iter().flat_map(|x| x.to_bytes()).collect();
    let mut device = None;
    let mut plan = None;
    let mut expected = vec![];
    for rep in 0..11 {
        let mut cpu = 0;
        let mut wall = 0;
        let mut stats = [0; 6];
        let mut output = vec![];
        for gpu in [rep % 2 == 0, rep % 2 != 0] {
            let t = Instant::now();
            if gpu {
                if device.is_none() {
                    device = Some(Device::start()?);
                }
                (stats, output) = device.as_mut().unwrap().run(op, n, 2, 1, &bytes)?;
                wall = t.elapsed().as_nanos();
            } else if op == 3 {
                let tree = Tree::cpu(rows.clone(), 1);
                cpu = t.elapsed().as_nanos();
                expected = tree.digest_bytes();
            } else {
                let out: Vec<F> = match op {
                    0 => (0..n).map(|i| input[i] * input[i + n]).collect(),
                    1 => plan
                        .get_or_insert_with(|| FftPlan::new(n, false, DEFAULT_FFT))
                        .transform(&a),
                    _ => {
                        let half = F::new(2).inverse().unwrap();
                        (0..n)
                            .map(|i| {
                                let (x, y) = (input[i], input[i + n]);
                                (x + y + input[i + 2 * n] * (x - y)) * half
                            })
                            .collect()
                    }
                };
                cpu = t.elapsed().as_nanos();
                expected = out.iter().flat_map(|x| x.to_bytes()).collect();
            }
        }
        assert!(output == expected, "Metal mismatch op {op} n {n}");
        let [setup, alloc, encode, wait, kernel, storage] = stats;
        println!("{op},{n},{rep},{cpu},{wall},{setup},{alloc},{encode},{wait},{kernel},{storage}");
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn retained_oracle() {
    if !cfg!(target_os = "macos") || std::env::var_os("STARK_METAL_HELPER").is_none() {
        return;
    }
    fn check<const W: usize>(device: &mut Device) {
        use crate::{BabyBear as F, merkle::Tree};
        for n in [128, 1024, 16384] {
            let rows: Vec<[F; W]> = (0..n)
                .map(|i| {
                    std::array::from_fn(|j| F::new(((i * W + j) as u32).wrapping_mul(24110121)))
                })
                .collect();
            let input: Vec<_> = rows.iter().flatten().flat_map(|x| x.to_bytes()).collect();
            for b in [1, 2, 4, 8, 16, 32, 64, 128] {
                let expected = Tree::cpu(rows.clone(), b).digest_bytes();
                let (_, actual) = device.run(3, n, W, b, &input).unwrap();
                assert!(expected == actual, "width {W} block {b}");
            }
        }
    }
    let mut d = Device::start().unwrap();
    check::<1>(&mut d);
    check::<2>(&mut d);
    check::<3>(&mut d);
}
