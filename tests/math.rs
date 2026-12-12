use stark_prover::{BabyBear as F, Domain, MODULUS, Polynomial as P, fft, ifft};
#[test]
fn canonical() {
    for x in [0, 1, MODULUS - 1] {
        assert_eq!(F::from_bytes(x.to_le_bytes()), Some(F::new(x)));
        assert_eq!(F::new(x) + -F::new(x), F::ZERO)
    }
    assert_eq!(F::from_bytes(MODULUS.to_le_bytes()), None);
}
#[test]
fn domains() {
    for log in 0..=9 {
        let n = 1 << log;
        let v: Vec<_> = (0..n).map(|i| F::new(i * i + 7)).collect();
        assert_eq!(ifft(&fft(&v)), v);
        assert_eq!(fft(&ifft(&v)), v);
        let h = Domain::new(v.len(), F::ONE).unwrap();
        let p = P::interpolate(h, &v).unwrap();
        for s in [F::ONE, F::new(31)] {
            let d = Domain::new(v.len(), s).unwrap().expand(4).unwrap();
            let y = d.lde(&v).unwrap();
            assert_eq!(d.fft(&d.ifft(&y).unwrap()).unwrap(), y);
            for (x, value) in d.points().zip(y) {
                assert_eq!(p.evaluate(x), value);
                if s != F::ONE {
                    assert_ne!(x.pow(n), F::ONE)
                }
            }
        }
    }
    assert!(Domain::new(8, F::ONE).unwrap().expand(usize::MAX).is_err());
}
#[test]
fn division() {
    let p = P::new(vec![F::ONE, F::new(2), F::ZERO]);
    let q = P::new(vec![F::new(3), F::ONE]);
    assert_eq!(p.degree(), Some(1));
    assert_eq!(
        p.mul(&q).unwrap().exact_div(&q).unwrap().sub(&p).degree(),
        None
    );
    assert!(p.exact_div(&q).is_err());
    assert!(p.div_rem(&p.sub(&p)).is_err());
}
