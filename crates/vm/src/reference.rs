//! Small coefficient oracle via polarization, independent of coset interpolation.
use super::{polynomial::Scope, *};
use stark_core::{BabyBear as F, Domain, Polynomial};

fn residuals(air: &CpuAir, v: &[F]) -> Vec<(Scope, F)> {
    let (r, s) = v.split_at(v.len() / 2);
    let mut out = vec![];
    air.identities(&Row::unpack(r), &Row::unpack(s), |k, x| out.push((k, x)));
    out
}

fn coefficients(air: &CpuAir, t: &Trace) -> Vec<(Scope, Polynomial)> {
    let n = t.rows.len();
    let d = Domain::new(n, F::ONE).unwrap();
    let packed: Vec<_> = t.rows.iter().map(Row::pack).collect();
    let w = packed[0].len();
    assert_eq!(w, Row::width(air.program));
    let mut v = vec![vec![F::ZERO; 2 * w]; n];
    for j in 0..w {
        let column: Vec<_> = packed.iter().map(|r| r[j]).collect();
        for (i, c) in d.ifft(&column).unwrap().into_iter().enumerate() {
            v[i][j] = c;
            v[i][j + w] = c * d.point(i);
        }
    }
    let c = residuals(air, &vec![F::ZERO; 2 * w]);
    assert_eq!(c.len(), air.constraint_count() + 1);
    let mut out = vec![vec![F::ZERO; 2 * n - 1]; c.len()];
    let half = F::new(2).inverse().unwrap();
    for (k, (_, x)) in c.iter().enumerate() {
        out[k][0] = *x;
    }
    let pos: Vec<_> = v.iter().map(|r| residuals(air, r)).collect();
    for i in 0..n {
        let neg = residuals(air, &v[i].iter().map(|&x| -x).collect::<Vec<_>>());
        for k in 0..c.len() {
            out[k][i] += (pos[i][k].1 - neg[k].1) * half;
            out[k][2 * i] += (pos[i][k].1 + neg[k].1) * half - c[k].1;
        }
        for j in 0..i {
            let sum: Vec<_> = v[i].iter().zip(&v[j]).map(|(&a, &b)| a + b).collect();
            for (k, (_, x)) in residuals(air, &sum).into_iter().enumerate() {
                out[k][i + j] += x - pos[i][k].1 - pos[j][k].1 + c[k].1;
            }
        }
    }
    c.into_iter()
        .zip(out)
        .map(|((s, _), p)| (s, Polynomial::new(p)))
        .collect()
}

fn divisor(scope: Scope, n: usize, steps: usize) -> Polynomial {
    use Scope::*;
    let d = Domain::new(n, F::ONE).unwrap();
    let end = match scope {
        All => n,
        Step => n - 1,
        First => 1,
        Last => n,
        Deadline => steps + 1,
    };
    let start = if matches!(scope, All | Step) {
        0
    } else {
        end - 1
    };
    (start..end).fold(Polynomial::new(vec![F::ONE]), |p, i| {
        p.mul(&Polynomial::new(vec![-d.point(i), F::ONE])).unwrap()
    })
}

#[test]
fn polynomial_identities() {
    for src in [
        "HALT",
        include_str!("../../../examples/programs/addition.asm"),
        include_str!("../../../examples/programs/polynomial.asm"),
        include_str!("../../../examples/programs/fibonacci.asm"),
    ] {
        let program = src.parse().unwrap();
        let initial = [F::ZERO; 8];
        let t = Trace::generate(&program, initial, 100).unwrap();
        let last = t.rows.last().unwrap();
        let steps = u32::from_le_bytes(last.clock.to_bytes());
        let air = CpuAir {
            program: &program,
            initial,
            final_registers: last.registers,
            limit: steps,
        };
        air.check(&t).unwrap();
        let n = t.rows.len();
        let polys = coefficients(&air, &t);
        let d = Domain::new(2 * n, F::new(31)).unwrap();
        let extended = polynomial::extend(&t, d).unwrap();
        let grid = polynomial::Grid::new(n, steps);
        let mut quotients = vec![];
        for (scope, p) in &polys {
            let q = p.exact_div(&divisor(*scope, n, steps as usize)).unwrap();
            let bound = if matches!(scope, Scope::All | Scope::Step) {
                2 * n - 2
            } else {
                n - 1
            };
            assert!(p.degree().is_none_or(|v| v <= bound));
            assert!(
                q.degree()
                    .is_none_or(|v| v <= n - 2 + usize::from(*scope == Scope::Step))
            );
            quotients.push(q);
        }
        let (_, ch) = composition::Challenges::derive(
            &air,
            n,
            stark_core::StarkConfig {
                blowup: 2,
                ..Default::default()
            },
            [7; 32],
        );
        use stark_core::{BabyBearExt4 as E, challenge::Challenges, quartic::Weights};
        let weights = Weights::draw(&mut Challenges::new(b"vm", 2), polys.len());
        let ext = weights.evaluate(&air, d, &extended, true).unwrap();
        assert_eq!(ext, weights.evaluate(&air, d, &extended, false).unwrap());
        for (v, x) in ext.iter().zip(d.points()) {
            let mut expected = E::ZERO;
            for (((scope, _), q), [a, b]) in polys.iter().zip(&quotients).zip(&weights.0) {
                expected +=
                    (*a + *b * if *scope == Scope::Step { F::ZERO } else { x }) * q.evaluate(x);
            }
            assert_eq!(*v, expected);
        }
        let mut combined = Polynomial::new(vec![]);
        for (((scope, _), q), &[a, b]) in polys.iter().zip(&quotients).zip(&ch.weights) {
            let multiplier = if *scope == Scope::Step {
                vec![a]
            } else {
                vec![a, b]
            };
            combined = combined.add(&q.mul(&Polynomial::new(multiplier)).unwrap());
        }
        assert!(combined.degree().is_none_or(|v| v < n));
        assert_eq!(ch.project(&extended[0]).len(), 2);
        for (i, x) in d.points().enumerate() {
            let r = &extended[i];
            let next = &extended[(i + 2) % (2 * n)];
            assert_eq!(ch.evaluate(&air, x, r, next).unwrap(), combined.evaluate(x));
            let pair = [r.as_slice(), next.as_slice()].concat();
            let mut actual = vec![];
            grid.quotients(&air, x, &Row::unpack(r), &Row::unpack(next), |_, v| {
                actual.push(v)
            })
            .unwrap();
            assert_eq!(
                actual,
                quotients.iter().map(|q| q.evaluate(x)).collect::<Vec<_>>()
            );
            for ((scope, p), (s, v)) in polys.iter().zip(residuals(&air, &pair)) {
                assert_eq!((*scope, p.evaluate(x)), (s, v));
            }
        }
    }
}

#[test]
fn nonzero_remainders_on_inconsistent_rows() {
    let program = "NOP\nHALT".parse().unwrap();
    let initial = [F::ZERO; 8];
    let air = CpuAir {
        program: &program,
        initial,
        final_registers: initial,
        limit: 2,
    };
    let mut t = Trace::generate(&program, initial, 2).unwrap();
    t.rows[0].pc += F::ONE;
    let bad: Vec<_> = coefficients(&air, &t)
        .into_iter()
        .filter_map(|(scope, p)| {
            p.exact_div(&divisor(scope, t.rows.len(), 2))
                .is_err()
                .then_some(scope)
        })
        .collect();
    for scope in [Scope::First, Scope::All, Scope::Step] {
        assert!(bad.contains(&scope));
    }
}
