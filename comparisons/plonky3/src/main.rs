#![forbid(unsafe_code)]
use p3_air::{Air, AirBuilder, BaseAir, WindowAccess};
use p3_baby_bear::{BabyBear as P, Poseidon2BabyBear, default_babybear_poseidon2_16};
use p3_challenger::DuplexChallenger;
use p3_commit::{ExtensionMmcs, Mmcs};
use p3_dft::{Radix2DitParallel, TwoAdicSubgroupDft};
use p3_field::{
    Field, PrimeCharacteristicRing, PrimeField32, TwoAdicField, batch_multiplicative_inverse,
    extension::BinomialExtensionField,
};
use p3_fri::{FriParameters, TwoAdicFriPcs};
use p3_matrix::dense::RowMajorMatrix;
use p3_merkle_tree::MerkleTreeMmcs;
use p3_symmetric::{PaddingFreeSponge, TruncatedPermutation};
use p3_uni_stark::{StarkConfig, prove, verify};
use stark_prover::{
    BabyBear as F, Domain, FibonacciTrace,
    fft::{DEFAULT_FFT, FftPlan},
};
use std::{hint::black_box, time::Instant};
struct Fib;
impl<T> BaseAir<T> for Fib {
    fn width(&self) -> usize {
        2
    }
    fn num_public_values(&self) -> usize {
        4
    }
}
impl<B: AirBuilder> Air<B> for Fib {
    fn eval(&self, b: &mut B) {
        let m = b.main();
        let a = m.current_slice();
        let z = m.next_slice();
        let p = b.public_values();
        let (i, j, k, l) = (p[0], p[1], p[2], p[3]);
        b.when_first_row().assert_eq(a[0], i);
        b.when_first_row().assert_eq(a[1], j);
        b.when_last_row().assert_eq(a[0], k);
        b.when_last_row().assert_eq(a[1], l);
        b.when_transition().assert_eq(a[1], z[0]);
        b.when_transition().assert_eq(a[0] + a[1], z[1]);
    }
}
type Perm = Poseidon2BabyBear<16>;
type H = PaddingFreeSponge<Perm, 16, 8, 8>;
type C = TruncatedPermutation<Perm, 2, 8, 16>;
type M = MerkleTreeMmcs<<P as Field>::Packing, <P as Field>::Packing, H, C, 2, 8>;
type E = BinomialExtensionField<P, 4>;
type D = Radix2DitParallel<P>;
type Pcs<T> = TwoAdicFriPcs<P, T, M, ExtensionMmcs<P, E, M>>;
fn mmcs(perm: &Perm) -> M {
    M::new(H::new(perm.clone()), C::new(perm.clone()), 0)
}
#[cfg(feature = "research")]
mod matrix;
#[cfg(feature = "research")]
mod wide24;
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let v = args[1].as_str();
    let n: usize = args[2].parse().unwrap();
    #[cfg(feature = "research")]
    if matches!(v, "p3wide" | "p3widesmall") {
        let w = args[3].parse().unwrap();
        let quad = args[4] == "quad";
        return if v == "p3wide" {
            wide24::run::<D>(n, w, quad)
        } else {
            wide24::run::<p3_dft::Radix2DFTSmallBatch<P>>(n, w, quad)
        };
    }
    #[cfg(feature = "research")]
    if v == "matrix" {
        return matrix::measure(n, args[3].parse().unwrap(), args[4].parse().unwrap());
    }
    if args.len() > 3 {
        return match v {
            "small" => micro(n, &args[3], p3_dft::Radix2DFTSmallBatch::<P>::default()),
            "dit" => micro(n, &args[3], p3_dft::Radix2Dit::<P>::default()),
            _ => micro(n, &args[3], D::default()),
        };
    }
    let repeat = std::env::var("P2_REPEAT")
        .unwrap_or_else(|_| "1".into())
        .parse::<usize>()
        .unwrap();
    for _ in 0..repeat {
        one(v, n);
    }
}
fn one(v: &str, n: usize) {
    let start = Instant::now();
    if v.starts_with("p3") {
        if v == "p3small" {
            system::<p3_dft::Radix2DFTSmallBatch<P>>(n, v, start)
        } else {
            system::<D>(n, v, start)
        }
    } else {
        let x = FibonacciTrace::generate(F::ONE, F::ONE, n).unwrap();
        let p = x.public_inputs();
        let trace = start.elapsed().as_nanos();
        let c = Default::default();
        let t = Instant::now();
        let run = || {
            if v == "original" {
                stark_prover::prover::prove_with_batch(&x, &p, &c, None)
            } else {
                stark_prover::prover::prove_timed(&x, &p, &c)
            }
        };
        #[cfg(feature = "pool")]
        let (proof, s) = rayon::ThreadPoolBuilder::new()
            .num_threads(std::env::var("RAYON_NUM_THREADS").unwrap().parse().unwrap())
            .build()
            .unwrap()
            .install(run)
            .unwrap();
        #[cfg(not(feature = "pool"))]
        let (proof, s) = run().unwrap();
        let time = t.elapsed().as_nanos();
        let t = Instant::now();
        stark_prover::verify(&p, &proof, &c).unwrap();
        let ver = t.elapsed().as_nanos();
        let bytes = proof.to_bytes();
        println!(
            "{trace},{time},{ver},{},{},{},{},{},{},{},{},{}",
            bytes.len(),
            blake3::hash(&bytes),
            s.lde.as_nanos(),
            s.trace_tree.as_nanos(),
            s.composition.as_nanos(),
            s.composition_tree.as_nanos(),
            s.fri.as_nanos(),
            s.transforms.forward.as_nanos(),
            s.transforms.inverse.as_nanos()
        );
    }
}
fn micro(n: usize, op: &str, d: impl TwoAdicSubgroupDft<P>) {
    let x: Vec<_> = (1..=n as u32).map(F::new).collect();
    let y: Vec<_> = (1..=n as u32).map(P::from_u32).collect();
    for m in [n, n * 4] {
        assert_eq!(
            P::two_adic_generator(m.ilog2() as usize)
                .as_canonical_u32()
                .to_le_bytes(),
            F::root_of_unity(m).to_bytes()
        );
    }

    let mut plan = None;
    for i in 0..4 {
        let mut a = x.clone();
        let b = y.clone();
        let mut local = Vec::new();
        let mut other = Vec::new();
        for ours in [i % 2 == 0, i % 2 != 0] {
            let t = Instant::now();
            if ours {
                local = match op {
                    "add" => a.iter().map(|&z| z + black_box(F::new(97))).collect(),
                    "sub" => a.iter().map(|&z| z - black_box(F::new(97))).collect(),
                    "chain" => vec![a.iter().fold(F::ONE, |z, &q| z * q)],
                    "throughput" => a.iter().zip(a.iter().rev()).map(|(&x, &y)| x * y).collect(),
                    "mul" => a.iter().map(|&z| z * black_box(F::new(97))).collect(),
                    "inv" => a.iter().map(|z| z.inverse().unwrap()).collect(),
                    "batch" => {
                        F::batch_inverse(&mut a, &mut vec![]).unwrap();
                        std::mem::take(&mut a)
                    }
                    "fft" | "ifft" => plan
                        .get_or_insert_with(|| FftPlan::new(n, op == "ifft", DEFAULT_FFT))
                        .transform(&a),
                    "coset" => Domain::new(n, F::new(31)).unwrap().fft(&a).unwrap(),
                    "lde" => Domain::new(n * 4, F::new(31)).unwrap().lde(&a).unwrap(),
                    "tree" => {
                        black_box(
                            stark_prover::merkle::Tree::new(a.iter().map(|&z| [z, z]).collect())
                                .unwrap(),
                        );
                        vec![]
                    }
                    _ => panic!(),
                };
                black_box(&local);
            } else {
                other = match op {
                    "add" => b.iter().map(|&z| z + black_box(P::from_u32(97))).collect(),
                    "sub" => b.iter().map(|&z| z - black_box(P::from_u32(97))).collect(),
                    "chain" => vec![b.iter().fold(P::ONE, |z, &q| z * q)],
                    "throughput" => b.iter().zip(b.iter().rev()).map(|(&x, &y)| x * y).collect(),
                    "mul" => b.iter().map(|&z| z * black_box(P::from_u32(97))).collect(),
                    "inv" => b.iter().map(|z| z.inverse()).collect(),
                    "batch" => batch_multiplicative_inverse(&b),
                    "fft" => d.dft(b.clone()),
                    "ifft" => d.idft(b.clone()),
                    "coset" => d.coset_dft(b.clone(), P::from_u32(31)),
                    "lde" => d.coset_lde(b.clone(), 2, P::from_u32(31)),
                    "tree" => {
                        black_box(mmcs(&default_babybear_poseidon2_16()).commit_matrix(
                            RowMajorMatrix::new(b.iter().flat_map(|&z| [z, z]).collect(), 2),
                        ));
                        vec![]
                    }
                    _ => panic!(),
                };
                black_box(&other);
            }
            let ns = t.elapsed().as_nanos();
            println!("{op},{i},{ours},{ns}");
        }
        assert!(
            local
                .iter()
                .map(|z| z.to_bytes())
                .eq(other.iter().map(|z| z.as_canonical_u32().to_le_bytes()))
        );
    }
}
fn system<T: TwoAdicSubgroupDft<P> + Default + Sync>(n: usize, v: &str, start: Instant) {
    let mut rows = Vec::with_capacity(2 * n);
    let (mut a, mut b) = (P::ONE, P::ONE);
    for _ in 0..n {
        rows.extend([a, b]);
        (a, b) = (b, a + b);
    }
    let pv = [P::ONE, P::ONE, rows[n * 2 - 2], rows[n * 2 - 1]];
    let mat = RowMajorMatrix::new(rows, 2);
    let trace = start.elapsed().as_nanos();
    let t = Instant::now();
    let perm = default_babybear_poseidon2_16();
    let m = mmcs(&perm);
    let ext = ExtensionMmcs::new(m.clone());
    let params = if v == "p3close" {
        FriParameters {
            log_blowup: 2,
            ..FriParameters::new_benchmark(ext)
        }
    } else {
        FriParameters::new_benchmark_high_arity(ext)
    };
    let pcs = Pcs::new(T::default(), m, params);
    let config = StarkConfig::new(pcs, DuplexChallenger::<P, _, 16, 8>::new(perm));
    let proof = prove(&config, &Fib, mat, &pv).unwrap();
    let time = t.elapsed().as_nanos();
    let t = Instant::now();
    verify(&config, &Fib, &proof, &pv).unwrap();
    let ver = t.elapsed().as_nanos();
    let bytes = postcard::to_allocvec(&proof).unwrap();
    let expected = FibonacciTrace::generate(F::ONE, F::ONE, n)
        .unwrap()
        .public_inputs();
    assert_eq!(
        expected.final_state.map(F::to_bytes),
        [pv[2], pv[3]].map(|x| x.as_canonical_u32().to_le_bytes())
    );
    if n == 4096 {
        for i in 0..4 {
            let mut bad = pv;
            bad[i] += P::ONE;
            assert!(verify(&config, &Fib, &proof, &bad).is_err());
        }
    }
    println!(
        "{trace},{time},{ver},{},{},,,,,,,",
        bytes.len(),
        blake3::hash(&bytes)
    );
}
