use stark_prover::{BabyBear as F, FibonacciTrace, StarkConfig, prove, verify};
#[test]
fn end_to_end() {
    for (n, b, t) in [
        (2, 2, 2),
        (4, 8, 32),
        (16, 4, 4),
        (128, 2, 4),
        (1024, 4, 16),
    ] {
        let c = StarkConfig {
            blowup: b,
            final_size: t,
            ..Default::default()
        };
        let trace = FibonacciTrace::generate(F::new(4), F::new(9), n).unwrap();
        let mut p = trace.public_inputs();
        let proof = prove(&trace, &p, &c).unwrap();
        let proof = stark_prover::StarkProof::from_bytes(&proof.to_bytes()).unwrap();
        verify(&p, &proof, &c).unwrap();
        p.final_state[1] += F::ONE;
        assert!(verify(&p, &proof, &c).is_err());
        assert!(prove(&trace, &p, &c).is_err());
    }
}
#[test]
fn malformed() {
    let trace = FibonacciTrace::generate(F::ONE, F::ONE, 32).unwrap();
    let p = trace.public_inputs();
    let c = StarkConfig::default();
    let proof = prove(&trace, &p, &c).unwrap();
    let check = |proof: &stark_prover::StarkProof| assert!(verify(&p, proof, &c).is_err());
    let mut bad = proof.clone();
    bad.fri.queries[0].trace[0].row[1] += F::ONE;
    check(&bad);
    let mut bad = proof.clone();
    bad.fri.queries[0].composition[1].path.pop();
    check(&bad);
    let mut bad = proof.clone();
    bad.fri.queries[0].layers.clear();
    check(&bad);
    let mut bad = proof.clone();
    bad.next[0].path[0][0] ^= 1;
    check(&bad);
    let mut bad = proof.clone();
    bad.fri.terminal.push([F::ZERO; 3]);
    check(&bad);
    assert!(verify(&p, &proof, &StarkConfig { blowup: 8, ..c }).is_err());
}

#[test]
fn encoding() {
    use stark_prover::{MODULUS, StarkProof};
    let t = FibonacciTrace::generate(F::ONE, F::ONE, 64).unwrap();
    let c = StarkConfig::default();
    let p = t.public_inputs();
    let proof = prove(&t, &p, &c).unwrap();
    let mut bytes = proof.to_bytes();
    assert_eq!(bytes, prove(&t, &p, &c).unwrap().to_bytes());
    assert_eq!(StarkProof::from_bytes(&bytes).unwrap(), proof);
    for len in [0, 1, 10, 87, bytes.len() - 1] {
        assert!(StarkProof::from_bytes(&bytes[..len]).is_err())
    }
    bytes.push(0);
    assert!(StarkProof::from_bytes(&bytes).is_err());
    bytes.pop();
    let offset = 88 + proof.fri.roots.len() * 32;
    bytes[offset..offset + 4].copy_from_slice(&MODULUS.to_le_bytes());
    assert!(StarkProof::from_bytes(&bytes).is_err());
    bytes[4..8].fill(255);
    assert!(StarkProof::from_bytes(&bytes).is_err());
}
#[test]
fn invalid_parameters() {
    for n in [0, 1, 3, usize::MAX, 1 << 27] {
        assert!(StarkConfig::default().domain(n).is_err())
    }
    for b in [0, 1, 3, usize::MAX] {
        assert!(
            StarkConfig {
                blowup: b,
                ..Default::default()
            }
            .domain(8)
            .is_err()
        )
    }
}

#[test]
fn terminal_retains_redundancy() {
    for final_size in [1, 2, 2048] {
        let c = StarkConfig {
            final_size,
            ..Default::default()
        };
        assert!(c.domain(64).is_err());
    }
}

#[test]
fn invalid_witness_with_correct_endpoints() {
    let t = FibonacciTrace::generate(F::ONE, F::ONE, 8).unwrap();
    let mut columns = t.columns().clone();
    columns[0][4] += F::ONE;
    let bad = FibonacciTrace::new(columns).unwrap();
    assert_eq!(bad.public_inputs(), t.public_inputs());
    assert!(prove(&bad, &t.public_inputs(), &StarkConfig::default()).is_err());
}
