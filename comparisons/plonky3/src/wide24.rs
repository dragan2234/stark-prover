use super::*;
struct Pairs(usize, bool);
impl<T> BaseAir<T> for Pairs {
    fn width(&self) -> usize {
        self.0
    }
    fn num_public_values(&self) -> usize {
        2 * self.0
    }
}
impl<B: AirBuilder> Air<B> for Pairs {
    fn eval(&self, b: &mut B) {
        let m = b.main();
        let x = m.current_slice();
        let y = m.next_slice();
        let p = b.public_values().to_vec();
        for j in (0..self.0).step_by(2) {
            for k in j..j + 2 {
                b.when_first_row().assert_eq(x[k], p[k]);
                b.when_last_row().assert_eq(x[k], p[k + self.0]);
            }
            if self.1 {
                b.when_transition().assert_eq(x[j] * x[j] + x[j + 1], y[j]);
                b.when_transition().assert_eq(x[j], y[j + 1]);
            } else {
                b.when_transition().assert_eq(x[j + 1], y[j]);
                b.when_transition().assert_eq(x[j] + x[j + 1], y[j + 1]);
            }
        }
    }
}
pub fn run<T: TwoAdicSubgroupDft<P> + Default + Sync>(n: usize, w: usize, quad: bool) {
    let start = Instant::now();
    let mut current: Vec<_> = (1..=w / 2)
        .flat_map(|i| [P::from_u32(i as u32), P::ONE])
        .collect();
    let mut public = current.clone();
    let mut values = Vec::with_capacity(n * w);
    for _ in 0..n {
        values.extend_from_slice(&current);
        for pair in current.as_chunks_mut::<2>().0 {
            let [a, b] = *pair;
            *pair = if quad { [a * a + b, a] } else { [b, a + b] };
        }
    }
    public.extend_from_slice(&values[(n - 1) * w..]);
    let mat = RowMajorMatrix::new(values, w);
    let trace = start.elapsed().as_nanos();
    let t = Instant::now();
    let perm = default_babybear_poseidon2_16();
    let m = mmcs(&perm);
    let ext = ExtensionMmcs::new(m.clone());
    let pcs = Pcs::new(
        T::default(),
        m,
        FriParameters::new_benchmark_high_arity(ext),
    );
    let config = StarkConfig::new(pcs, DuplexChallenger::<P, _, 16, 8>::new(perm));
    let air = Pairs(w, quad);
    let proof = prove(&config, &air, mat, &public).unwrap();
    let elapsed = t.elapsed().as_nanos();
    let t = Instant::now();
    verify(&config, &air, &proof, &public).unwrap();
    let v = t.elapsed().as_nanos();
    let bytes = postcard::to_allocvec(&proof).unwrap();
    let rule = if quad {
        stark_prover::air2::Rule::Quadratic
    } else {
        stark_prover::air2::Rule::Fibonacci
    };
    let (p, _) = stark_prover::air2::Witness::generate(rule, n, w / 2).unwrap();
    for (i, e) in p.endpoints.iter().enumerate() {
        for (j, row) in e.iter().enumerate() {
            for k in 0..2 {
                assert_eq!(
                    row[k].to_bytes(),
                    public[j * w + 2 * i + k].as_canonical_u32().to_le_bytes()
                );
            }
        }
    }
    println!(
        "{trace},{elapsed},,,,,,{v},{},{}",
        bytes.len(),
        blake3::hash(&bytes)
    );
}
