use stark_prover::{
    BabyBear as F, Domain, FibonacciTrace, MODULUS, StarkConfig, composition::Composition, prove,
    prover::prove_with_batch, transcript::Transcript, verify,
};

#[test]
fn batch_matches_scalar_and_reuses_scratch() {
    let mut scratch = Vec::new();
    let mut seed = 41u32;
    for n in [0, 1, 2, 3, 64, 1024, 65536, 17] {
        let original: Vec<_> = (0..n)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                F::new(1 + seed % (MODULUS - 1))
            })
            .collect();
        let mut inverted = original.clone();
        F::batch_inverse(&mut inverted, &mut scratch).unwrap();
        for (a, b) in original.into_iter().zip(inverted) {
            assert_eq!(a.inverse(), Some(b));
            assert_eq!(a * b, F::ONE);
        }
    }
}

#[test]
fn zero_rejects_entire_batch_before_writing() {
    let mut scratch = Vec::new();
    for i in 0..5 {
        let mut values = [F::new(MODULUS - 1); 5];
        values[i] = F::ZERO;
        let copy = values;
        assert!(F::batch_inverse(&mut values, &mut scratch).is_none());
        assert_eq!(values, copy);
    }
}

#[test]
fn every_coset_value_matches_including_partial_chunks() {
    let c = StarkConfig::default();
    let trace = FibonacciTrace::generate(F::new(3), F::new(7), 4096).unwrap();
    let d = c.domain(trace.length()).unwrap();
    let air = Composition::new(trace.public_inputs(), &mut Transcript::new(b"batch")).unwrap();
    let [a, b] = trace.columns().each_ref().map(|col| d.lde(col).unwrap());
    let rows: Vec<_> = a.into_iter().zip(b).map(|(a, b)| [a, b]).collect();
    let reference = air.evaluations_reference(d, &rows).unwrap();
    assert_eq!(air.evaluations(d, &rows).unwrap(), reference);
    for size in [1, 3, 64, 256, 1024, 4096, 16384, 65536, usize::MAX] {
        assert_eq!(air.evaluations_batched(d, &rows, size).unwrap(), reference);
    }
    assert!(air.evaluations_batched(d, &rows, 0).is_err());
    let subgroup = Domain::new(d.size(), F::ONE).unwrap();
    assert_eq!(
        air.evaluations_batched(subgroup, &rows, 64),
        Err("point on trace domain")
    );
}

#[test]
fn same_proof_bytes_as_scalar() {
    for (n, blowup) in [(2, 2), (64, 8), (4096, 4)] {
        let c = StarkConfig {
            blowup,
            ..Default::default()
        };
        let trace = FibonacciTrace::generate(F::ONE, F::ONE, n).unwrap();
        let p = trace.public_inputs();
        let reference = prove_with_batch(&trace, &p, &c, None).unwrap().0.to_bytes();
        assert_eq!(prove(&trace, &p, &c).unwrap().to_bytes(), reference);
        for size in [7, 64, 256, 1024, 4096, 16384, 65536, n * blowup] {
            let proof = prove_with_batch(&trace, &p, &c, Some(size)).unwrap().0;
            assert_eq!(proof.to_bytes(), reference);
            verify(&p, &proof, &c).unwrap();
        }
    }
}
