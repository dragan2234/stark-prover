use stark_prover::{
    BabyBear as F, Domain, FibonacciTrace, StarkConfig,
    composition::{Composition, DomainPowers},
    prover::{prove_with_batch, prove_with_powers},
    transcript::Transcript,
    verify,
};

const OPTIMIZED: [DomainPowers; 3] = [
    DomainPowers::Recurrence,
    DomainPowers::Periodic,
    DomainPowers::Inverse,
];

#[test]
fn coset_order_and_chunk_boundaries() {
    for (n, b) in [(2, 2), (8, 16), (16, 1024), (1024, 4), (2048, 2)] {
        let trace = FibonacciTrace::generate(F::new(17), F::new(11), n).unwrap();
        let air = Composition::new(trace.public_inputs(), &mut Transcript::new(b"coset")).unwrap();
        for s in [
            F::new(31),
            F::new(31).pow(7),
            F::new(31) * F::root_of_unity(n * b),
        ] {
            let d = Domain::new(n * b, s).unwrap();
            let rows: Vec<_> = d
                .points()
                .enumerate()
                .map(|(i, x)| [x + F::ONE, F::new(i as u32)])
                .collect();
            let reference = air.evaluations_batched(d, &rows, 1024).unwrap();
            for strategy in OPTIMIZED {
                for batch in [1, 7, 1023, 1024, 1025] {
                    assert_eq!(
                        air.evaluations_with_powers(d, &rows, batch, strategy)
                            .unwrap(),
                        reference
                    );
                }
            }
        }
    }
}

#[test]
fn intersecting_domain_still_rejected() {
    let trace = FibonacciTrace::generate(F::ONE, F::ONE, 8).unwrap();
    let air = Composition::new(trace.public_inputs(), &mut Transcript::new(b"invalid")).unwrap();
    let d = Domain::new(32, F::root_of_unity(32)).unwrap();
    for strategy in OPTIMIZED {
        assert_eq!(
            air.evaluations_with_powers(d, &[[F::ONE; 2]; 32], 3, strategy),
            Err("point on trace domain")
        );
    }
}

#[test]
fn every_strategy_preserves_serialization() {
    for (n, blowup) in [(2, 2), (16, 8), (1024, 4), (2048, 16)] {
        let c = StarkConfig {
            blowup,
            ..Default::default()
        };
        let trace = FibonacciTrace::generate(F::new(13), F::new(21), n).unwrap();
        let p = trace.public_inputs();
        let original = prove_with_batch(&trace, &p, &c, None).unwrap().0.to_bytes();
        for strategy in OPTIMIZED.into_iter().chain([DomainPowers::Direct]) {
            let proof = prove_with_powers(&trace, &p, &c, strategy).unwrap().0;
            verify(&p, &proof, &c).unwrap();
            assert_eq!(proof.to_bytes(), original);
        }
    }
}
