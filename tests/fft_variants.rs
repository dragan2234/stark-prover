use FftVariant::{Combined, Incremental, Precomputed, Recursive, Reuse};
use stark_prover::{
    BabyBear as F, Domain, FibonacciTrace, Polynomial, StarkConfig,
    fft::{FftPlan, FftVariant, bit_reverse, fft_reference, ifft_reference},
    prover::prove_with_fft,
    verify,
};
const METHODS: [FftVariant; 5] = [Recursive, Incremental, Precomputed, Reuse, Combined];

fn fixture(n: usize) -> Vec<F> {
    (0..n)
        .map(|i| F::new((i as u32).wrapping_mul(2654435761).wrapping_add(13)))
        .collect()
}

#[test]
fn exact_bit_order_and_involution() {
    let mut data = [0, 1, 2, 3, 4, 5, 6, 7].map(F::new);
    bit_reverse(&mut data);
    assert_eq!(data, [0, 4, 2, 6, 1, 5, 3, 7].map(F::new));
    for log in 0..=14 {
        let mut v = fixture(1 << log);
        let original = v.clone();
        bit_reverse(&mut v);
        for (i, &value) in v.iter().enumerate() {
            let j = (0..log).fold(0, |acc, k| 2 * acc + ((i >> k) & 1));
            assert_eq!(value, original[j]);
        }
        bit_reverse(&mut v);
        assert_eq!(v, original);
    }
}

#[test]
fn repeated_plans_match_recursive_transforms_in_both_directions() {
    for log in 0..=13 {
        let n = 1 << log;
        let original = fixture(n);
        let forward = fft_reference(&original);
        let inverse = ifft_reference(&original);
        for variant in METHODS {
            let f = FftPlan::new(n, false, variant);
            let g = FftPlan::new(n, true, variant);
            let mut data = original.clone();
            f.transform_in_place(&mut data);
            assert_eq!(data, forward);
            g.transform_in_place(&mut data);
            assert_eq!(data, original);
            g.transform_in_place(&mut data);
            assert_eq!(data, inverse);
            f.transform_in_place(&mut data);
            assert_eq!(data, original);
            assert_eq!(f.transform(&vec![F::ZERO; n]), vec![F::ZERO; n]);
        }
    }
}

#[test]
fn coset_transforms_and_extensions_are_natural_order() {
    for n in [1, 2, 8, 32, 128] {
        let coeffs = fixture(n);
        let p = Polynomial::new(coeffs.clone());
        let trace = fft_reference(&coeffs);
        for offset in [F::ONE, F::new(31), F::new(31).pow(13)] {
            for blowup in [1, 2, 4, 8] {
                let domain = Domain::new(n * blowup, offset).unwrap();
                let expected: Vec<_> = domain.points().map(|x| p.evaluate(x)).collect();
                let mut padded = coeffs.clone();
                padded.resize(n * blowup, F::ZERO);
                for method in METHODS {
                    assert_eq!(domain.fft_with(&coeffs, method).unwrap(), expected);
                    assert_eq!(domain.lde_with(&trace, method).unwrap(), expected);
                    assert_eq!(domain.ifft_with(&expected, method).unwrap(), padded);
                }
            }
        }
    }
}

#[test]
fn all_provers_produce_the_same_bytes() {
    for (n, blowup) in [(2, 2), (64, 8), (1024, 4)] {
        let config = StarkConfig {
            blowup,
            ..Default::default()
        };
        let trace = FibonacciTrace::generate(F::new(3), F::new(8), n).unwrap();
        let p = trace.public_inputs();
        let reference = prove_with_fft(&trace, &p, &config, Recursive)
            .unwrap()
            .0
            .to_bytes();
        for method in METHODS {
            let proof = prove_with_fft(&trace, &p, &config, method).unwrap().0;
            verify(&p, &proof, &config).unwrap();
            assert_eq!(proof.to_bytes(), reference);
        }
    }
}
