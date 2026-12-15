#![forbid(unsafe_code)]
//! Experiment 061, H2: a cheating prover against the in-domain AIR check.
//!
//! Every mode checks the composition only at the query point x. It reads the
//! next row at ωx through a Merkle path alone, while FRI tests the trace at x
//! and −x, never at ωx. The cheater commits a low-degree trace P that meets
//! the boundary constraints of a false statement but not the transitions.
//! At odd positions of every ω-orbit it then stores, in place of P, the
//! honest successor of the row before.
//!
//! At an even position x the transitions then hold pointwise. The composition
//! equals a fixed low-degree polynomial G built from the other constraints.
//! At an odd position FRI sees the substituted rows and rejects. So each
//! query passes with probability 1/2, whatever the blowup and the field.
//!
//! The refinement keeps one ω-orbit unsubstituted and chooses P so that the
//! transitions hold at n − 3 of its points. A query then passes with
//! probability (n − 3 + (b − 1)·n/2)/(b·n), which tends to (1 + ρ)/2.
use stark_prover::{
    BabyBear as F, BabyBearExt4 as E, Domain, FibonacciTrace, PublicInputs, StarkConfig,
    StarkProof,
    challenge::Challenges,
    composition::Composition,
    domain::trace_lde,
    experimental::{Mode, verify as verify4},
    fft::DEFAULT_FFT,
    fri,
    merkle::Tree,
    quartic::{Air, Weights},
    transcript::Transcript,
    verify,
    vm::{CpuAir, Interpreter, Opcode, Program},
};

const P: u64 = 2013265921;

/// splitmix64, reduced into BabyBear.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> F {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        F::new(((z ^ (z >> 31)) % P) as u32)
    }
}

fn le(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|x| x.to_le_bytes()).collect()
}

/// Odd positions of every ω-orbit. Closed under x ↦ −x when n ≥ 4, so FRI
/// pairs are either both substituted or both untouched.
fn substituted(i: usize, blowup: usize) -> bool {
    (i / blowup) % 2 == 1
}

/// Rows stored by the cheater: P at even positions, the successor of the
/// previous row at odd ones. The `reserved` orbit, if any, keeps P throughout.
fn store<T: Clone>(
    honest: &[T],
    successor: &[T],
    blowup: usize,
    reserved: Option<usize>,
) -> Vec<T> {
    let size = honest.len();
    (0..size)
        .map(|i| {
            if Some(i % blowup) != reserved && substituted(i, blowup) {
                successor[(i + size - blowup) % size].clone()
            } else {
                honest[i].clone()
            }
        })
        .collect()
}

/// A false claim: the true Fibonacci end state with the last element plus one.
fn false_fibonacci(n: usize) -> PublicInputs {
    let mut p = FibonacciTrace::generate(F::ONE, F::ONE, n)
        .unwrap()
        .public_inputs();
    p.final_state[1] += F::ONE;
    p
}

/// Columns through the claimed first and last rows, random in between. Their
/// low-degree extension P meets every boundary constraint and almost no
/// transition.
fn table(p: &PublicInputs, rng: &mut Rng) -> [Vec<F>; 2] {
    let n = p.length;
    std::array::from_fn(|k| {
        (0..n)
            .map(|i| match i {
                0 => p.initial[k],
                i if i == n - 1 => p.final_state[k],
                _ => rng.next(),
            })
            .collect()
    })
}

fn fibonacci_step([a, b]: [F; 2]) -> [F; 2] {
    [b, a + b]
}

/// Solves a·x = y for an invertible 4×4 matrix over BabyBear.
fn solve(mut a: [[F; 4]; 4], mut y: [F; 4]) -> [F; 4] {
    for col in 0..4 {
        let pivot = (col..4).find(|&r| a[r][col] != F::ZERO).expect("singular");
        a.swap(col, pivot);
        y.swap(col, pivot);
        let inv = a[col][col].inverse().unwrap();
        let (row, value) = (a[col], y[col]);
        for (r, (target, out)) in a.iter_mut().zip(y.iter_mut()).enumerate() {
            if r != col && target[col] != F::ZERO {
                let f = target[col] * inv;
                for (t, &v) in target.iter_mut().zip(&row) {
                    *t -= f * v;
                }
                *out -= f * value;
            }
        }
    }
    std::array::from_fn(|r| y[r] * a[r][r].inverse().unwrap())
}

/// The refinement's P, evaluated on D. Orbit `orbit` of D is s·H with
/// s = d.point(orbit). Write Q(y) = P(s·y). Its values on H are q₀ = u,
/// q_{j+1} = step(q_j) for j < n − 3, then q_{n−2} = v and a random q_{n−1}.
/// The transitions therefore hold at s·ω^j for j < n − 3. The boundary
/// conditions P(1) = initial and P(ω^{n−1}) = final are affine in (u, v),
/// and four linear equations fix them.
fn reserved_trace(p: &PublicInputs, d: Domain, orbit: usize, rng: &mut Rng) -> Vec<[F; 2]> {
    let n = p.length;
    let h = Domain::new(n, F::ONE).unwrap();
    let blowup = d.size() / n;
    assert_eq!(h.point(1), d.generator().pow(blowup as u32), "ω mismatch");
    let free = [rng.next(), rng.next()];
    let coefficients = |unknown: [F; 4]| -> [Vec<F>; 2] {
        let mut q = vec![[F::ZERO; 2]; n];
        q[0] = [unknown[0], unknown[1]];
        for j in 0..n - 3 {
            q[j + 1] = fibonacci_step(q[j]);
        }
        q[n - 2] = [unknown[2], unknown[3]];
        q[n - 1] = free;
        std::array::from_fn(|k| h.ifft(&q.iter().map(|r| r[k]).collect::<Vec<_>>()).unwrap())
    };
    let eval = |c: &[F], y: F| c.iter().rev().fold(F::ZERO, |a, &x| a * y + x);
    let inv = d.point(orbit).inverse().unwrap();
    let ends = [inv, h.point(n - 1) * inv];
    let boundary = |unknown: [F; 4]| -> [F; 4] {
        let c = coefficients(unknown);
        [
            eval(&c[0], ends[0]),
            eval(&c[1], ends[0]),
            eval(&c[0], ends[1]),
            eval(&c[1], ends[1]),
        ]
    };
    let base = boundary([F::ZERO; 4]);
    let columns: [[F; 4]; 4] = std::array::from_fn(|i| {
        let mut e = [F::ZERO; 4];
        e[i] = F::ONE;
        let v = boundary(e);
        std::array::from_fn(|r| v[r] - base[r])
    });
    let matrix = std::array::from_fn(|r| std::array::from_fn(|i| columns[i][r]));
    let target = [
        p.initial[0],
        p.initial[1],
        p.final_state[0],
        p.final_state[1],
    ];
    let unknown = solve(matrix, std::array::from_fn(|r| target[r] - base[r]));
    let c = coefficients(unknown);
    d.points()
        .map(|x| [eval(&c[0], x * inv), eval(&c[1], x * inv)])
        .collect()
}

/// Per-query acceptance the refinement predicts: the n − 3 good points of the
/// reserved orbit plus half of every other orbit.
fn refined_rate(n: usize, blowup: usize) -> f64 {
    (n - 3 + (blowup - 1) * n / 2) as f64 / (blowup * n) as f64
}

/// The honest LDE of `table`, or the refinement's P when `reserved` is set.
fn fibonacci_rows(p: &PublicInputs, d: Domain, seed: u64, reserved: Option<usize>) -> Vec<[F; 2]> {
    let mut rng = Rng(seed);
    match reserved {
        Some(orbit) => reserved_trace(p, d, orbit, &mut rng),
        None => trace_lde(d, &table(p, &mut rng), DEFAULT_FFT).0,
    }
}

/// How the cheater stores the trace.
#[derive(Clone, Copy)]
enum Cheat {
    /// P everywhere: the control, which every query should reject.
    Honest,
    /// Next-row substitution at the odd positions of every orbit.
    Substitute,
    /// Substitution outside one reserved orbit, with the refinement's P.
    Reserve,
}
impl Cheat {
    fn orbit(self, seed: u64, blowup: usize) -> Option<usize> {
        match self {
            Cheat::Reserve => Some(seed as usize % blowup),
            _ => None,
        }
    }
}

/// v1 Fibonacci: the honest prover's schedule (Stage 2 table), with FRI run on
/// P and G and the trace openings taken from the stored rows.
fn v1_attempt(p: &PublicInputs, c: StarkConfig, seed: u64, cheat: Cheat) -> bool {
    let d = c.domain(p.length).unwrap();
    let size = d.size();
    let reserved = cheat.orbit(seed, c.blowup);
    let honest = fibonacci_rows(p, d, seed, reserved);
    let successor: Vec<_> = honest.iter().map(|&r| fibonacci_step(r)).collect();
    let stored = match cheat {
        Cheat::Honest => honest.clone(),
        _ => store(&honest, &successor, c.blowup, reserved),
    };
    let real = Tree::new(honest.clone()).unwrap();
    let trace = Tree::new(stored).unwrap();
    let mut t = Transcript::new(b"fibonacci-stark");
    t.absorb(
        1,
        &le(&[
            c.version,
            c.blowup as u32,
            c.queries as u32,
            c.final_size as u32,
            c.max_domain as u32,
            p.length as u32,
        ]),
    );
    let statement: Vec<u8> = p
        .initial
        .iter()
        .chain(&p.final_state)
        .flat_map(|x| x.to_bytes())
        .collect();
    t.absorb(2, &statement);
    t.absorb(3, &trace.root());
    let air = Composition::new(*p, &mut t).unwrap();
    // G: the composition with every transition satisfied. Boundary terms only.
    let g = d
        .points()
        .zip(&honest)
        .map(|(x, &r)| [air.evaluate(x, r, fibonacci_step(r)).unwrap()])
        .collect();
    let composition = Tree::new(g).unwrap();
    t.absorb(4, &composition.root());
    let params = fri::Parameters::new(c, p.length).unwrap();
    let (mut fri, indices) = fri::prove(params, &mut t, &real, &composition).unwrap();
    let h = size / 2;
    for (q, &i) in fri.queries.iter_mut().zip(&indices) {
        q.trace = [trace.open(i % h).unwrap(), trace.open(i % h + h).unwrap()];
    }
    let next = indices
        .iter()
        .map(|&i| trace.open((i + c.blowup) % size).unwrap())
        .collect();
    let proof = StarkProof {
        version: c.version,
        trace_root: trace.root(),
        composition_root: composition.root(),
        fri,
        next,
    };
    verify(p, &proof, &c).is_ok()
}

// The quartic prover's folding and terminal steps, experimental.rs:95-124.
fn fold_layer(values: &[E], d: Domain, beta: E) -> Vec<E> {
    let half = F::new(P.div_ceil(2) as u32);
    let mut r = beta * d.offset().inverse().unwrap();
    let step = d.generator().inverse().unwrap();
    let (left, right) = values.split_at(d.size() / 2);
    left.iter()
        .zip(right)
        .map(|(&a, &b)| {
            let v = (a + b + (a - b) * r) * half;
            r = r * step;
            v
        })
        .collect()
}
fn interpolate(d: Domain, values: &[E], count: usize) -> Vec<E> {
    let mut coeffs = vec![E::ZERO; count];
    for j in 0..4 {
        let column: Vec<F> = values.iter().map(|v| v.0[j]).collect();
        let p = d.ifft(&column).unwrap();
        assert!(
            p[count..].iter().all(|&x| x == F::ZERO),
            "cheater's word is not low degree"
        );
        for (c, x) in coeffs.iter_mut().zip(p) {
            c.0[j] = x;
        }
    }
    coeffs
}
fn positions(indices: &[usize], size: usize) -> Vec<usize> {
    let h = size / 2;
    indices.iter().flat_map(|&i| [i % h, i % h + h]).collect()
}
fn trace_positions(indices: &[usize], size: usize, blowup: usize) -> Vec<usize> {
    let mut pos = positions(indices, size);
    pos.extend(indices.iter().map(|&i| (i + blowup) % size));
    pos
}

/// ext or deep: the quartic schedule of the Stage 2 table. FRI and the DEEP
/// claim use P and G; the trace openings come from the stored rows.
/// `successor[i]` is a row that satisfies every transition from `honest[i]`.
fn quartic_attempt<const W: usize, A: Air<W>>(
    air: &A,
    c: StarkConfig,
    mode: Mode,
    honest: &[Vec<F>],
    successor: &[Vec<F>],
    stored: &[Vec<F>],
) -> bool {
    let (version, deep) = match mode {
        Mode::Ext => (2u8, false),
        Mode::Deep => (3u8, true),
        _ => unreachable!("encoding variants share these schedules"),
    };
    let n = air.height();
    let d = c.domain(n).unwrap();
    let size = d.size();
    let trace = Tree::new(stored.iter().map(|r| air.leaf(r)).collect()).unwrap();
    let mut t = Challenges::new(A::KIND, version);
    let params = [
        c.version,
        c.blowup as u32,
        c.queries as u32,
        c.final_size as u32,
        c.max_domain as u32,
        n as u32,
        air.width() as u32,
        air.count() as u32,
    ];
    t.bind(b"parameters", 0, &le(&params));
    t.bind(b"statement", 0, &air.statement());
    t.bind(b"trace", 0, &trace.root());
    let weights = Weights::draw(&mut t, air.count());
    let g: Vec<E> = d
        .points()
        .enumerate()
        .map(|(i, x)| weights.point(air, x, &honest[i], &successor[i]).unwrap())
        .collect();
    let composition = Tree::new(g.iter().map(|v| v.0).collect()).unwrap();
    t.bind(b"composition", 0, &composition.root());
    let lambda: Vec<E> = (0..air.width()).map(|i| t.draw(b"column", i)).collect();
    let mut values: Vec<E> = honest
        .iter()
        .zip(&g)
        .map(|(r, &v)| r.iter().zip(&lambda).fold(v, |s, (&x, &l)| s + l * x))
        .collect();
    let mut bytes = [b"STK4".as_slice(), &[version], A::KIND].concat();
    bytes.extend(trace.root());
    bytes.extend(composition.root());
    if deep {
        // deep.rs:29-44
        let z = loop {
            let z = t.draw(b"outside", 0);
            if z.0[1..] != [F::ZERO; 3] {
                break z;
            }
        };
        let sub = Domain::new(size / c.blowup, d.offset()).unwrap();
        let mut v = E::ZERO;
        for j in 0..4 {
            let limb: Vec<F> = values.iter().step_by(c.blowup).map(|y| y.0[j]).collect();
            let mut unit = E::ZERO;
            unit.0[j] = F::ONE;
            let coeffs = sub.ifft(&limb).unwrap();
            v += unit * coeffs.iter().rev().fold(E::ZERO, |a, &x| a * z + x);
        }
        t.bind(b"claim", 0, &v.to_bytes());
        let gamma = t.draw(b"mask", 0);
        for (x, y) in d.points().zip(values.iter_mut()) {
            *y = (*y - v) * (x + gamma) * (x - z).inverse().unwrap();
        }
        bytes.extend(v.to_bytes());
    }
    let mut layers: Vec<Tree<4>> = vec![];
    let mut domain = d;
    loop {
        let beta = t.draw(b"fold", layers.len());
        values = fold_layer(&values, domain, beta);
        domain = domain.square().unwrap();
        if domain.size() <= c.final_size {
            break;
        }
        let layer = Tree::new(values.iter().map(|v| v.0).collect()).unwrap();
        t.bind(b"layer", layers.len(), &layer.root());
        bytes.extend(layer.root());
        layers.push(layer);
    }
    let coeffs = interpolate(domain, &values, domain.size() / c.blowup);
    let terminal: Vec<u8> = coeffs.iter().flat_map(|x| x.to_bytes()).collect();
    t.bind(b"terminal", 0, &terminal);
    let indices: Vec<usize> = (0..c.queries).map(|i| t.query(i, size)).collect();
    bytes.extend(&terminal);
    for &i in &trace_positions(&indices, size, c.blowup) {
        bytes.extend(stored[i].iter().flat_map(|x| x.to_bytes()));
        for h in trace.open(i).unwrap().path {
            bytes.extend(h);
        }
    }
    for tree in std::iter::once(&composition).chain(&layers) {
        for &i in &positions(&indices, tree.rows().len()) {
            let o = tree.open(i).unwrap();
            bytes.extend(o.row.iter().flat_map(|x| x.to_bytes()));
            for h in o.path {
                bytes.extend(h);
            }
        }
    }
    verify4(air, c, mode, &bytes).is_ok()
}

fn fib4_attempt(p: &PublicInputs, c: StarkConfig, mode: Mode, seed: u64, cheat: Cheat) -> bool {
    let d = c.domain(p.length).unwrap();
    let reserved = cheat.orbit(seed, c.blowup);
    let honest: Vec<Vec<F>> = fibonacci_rows(p, d, seed, reserved)
        .iter()
        .map(|r| r.to_vec())
        .collect();
    let successor: Vec<Vec<F>> = honest
        .iter()
        .map(|r| fibonacci_step([r[0], r[1]]).to_vec())
        .collect();
    let stored = match cheat {
        Cheat::Honest => honest.clone(),
        _ => store(&honest, &successor, c.blowup, reserved),
    };
    quartic_attempt(p, c, mode, &honest, &successor, &stored)
}

fn config(queries: usize) -> StarkConfig {
    StarkConfig {
        queries,
        ..StarkConfig::default()
    }
}

/// Fraction of single-query proofs the verifier accepts, over `runs` seeds.
fn rate(runs: u64, attempt: impl Fn(u64) -> bool) -> f64 {
    (0..runs).filter(|&s| attempt(s)).count() as f64 / runs as f64
}

/// First seed whose forgery passes all queries, if any within `limit`.
fn forge(limit: u64, attempt: impl Fn(u64) -> bool) -> Option<u64> {
    (0..limit).find(|&s| attempt(s))
}

/// Asserts a measured single-query rate within about four standard errors.
fn near(measured: f64, expected: f64, runs: u64, what: &str) {
    let tolerance = 4.0 * (expected * (1.0 - expected) / runs as f64).sqrt();
    assert!(
        (measured - expected).abs() < tolerance,
        "{what}: {measured} vs {expected} ± {tolerance}"
    );
}

#[test]
fn v1_fibonacci() {
    let p = false_fibonacci(16);
    let one = config(1);
    let pass = rate(2000, |s| v1_attempt(&p, one, s, Cheat::Substitute));
    let control = rate(500, |s| v1_attempt(&p, one, s, Cheat::Honest));
    println!("v1 Fibonacci: per-query acceptance {pass:.3}, without substitution {control:.3}");
    near(pass, 0.5, 2000, "v1 substitution");
    assert_eq!(control, 0.0);
    let seed =
        forge(20_000, |s| v1_attempt(&p, config(8), s, Cheat::Substitute)).expect("no forgery");
    println!("v1 Fibonacci: false statement accepted with 8 queries at seed {seed}");
    let wide = false_fibonacci(32);
    let refined = rate(1000, |s| v1_attempt(&wide, one, s, Cheat::Reserve));
    let expected = refined_rate(32, one.blowup);
    println!(
        "v1 Fibonacci, reserved orbit: per-query acceptance {refined:.3}, predicted {expected:.3}"
    );
    near(refined, expected, 1000, "v1 reserved orbit");
}

#[test]
fn quartic_fibonacci() {
    let p = false_fibonacci(16);
    let wide = false_fibonacci(32);
    for mode in [Mode::Ext, Mode::Deep] {
        let pass = rate(2000, |s| {
            fib4_attempt(&p, config(1), mode, s, Cheat::Substitute)
        });
        let control = rate(500, |s| fib4_attempt(&p, config(1), mode, s, Cheat::Honest));
        println!(
            "{mode:?} Fibonacci: per-query acceptance {pass:.3}, without substitution {control:.3}"
        );
        near(pass, 0.5, 2000, "quartic substitution");
        assert_eq!(control, 0.0);
        let seed = forge(20_000, |s| {
            fib4_attempt(&p, config(8), mode, s, Cheat::Substitute)
        })
        .expect("no forgery");
        println!("{mode:?} Fibonacci: false statement accepted with 8 queries at seed {seed}");
        let refined = rate(1000, |s| {
            fib4_attempt(&wide, config(1), mode, s, Cheat::Reserve)
        });
        let expected = refined_rate(32, config(1).blowup);
        println!(
            "{mode:?} Fibonacci, reserved orbit: per-query acceptance {refined:.3}, predicted {expected:.3}"
        );
        near(refined, expected, 1000, "quartic reserved orbit");
    }
}

/// The CPU AIR: P is the honest trace with R0 raised by one in the last row
/// only, where the HALT instruction reads no register. The successor satisfies
/// the clock, halt, pc and register transitions (air.rs:99-113); its other
/// columns are free and are randomised to vary the transcript.
#[test]
fn quartic_vm() {
    let program: Program = include_str!("../examples/programs/fibonacci.asm")
        .parse()
        .unwrap();
    let initial = [F::ZERO; 8];
    let end = Interpreter::new(&program, initial, 1000)
        .unwrap()
        .run()
        .unwrap();
    let truth = CpuAir {
        program: &program,
        initial,
        final_registers: end.registers,
        limit: end.clock,
    };
    let mut claim = truth;
    claim.final_registers[0] += F::ONE;
    let n = truth.height();
    let c = StarkConfig::default();
    let d = c.domain(n).unwrap();
    // Row layout: polynomial.rs:29-46. R0 is column 11.
    let w = F::root_of_unity(n);
    let last = w.pow(n as u32 - 1);
    let mut honest = truth.extend(d).unwrap();
    for (x, row) in d.points().zip(honest.iter_mut()) {
        // Lagrange basis of the last row: last·(xⁿ − 1)/(n·(x − last)).
        let basis =
            last * (x.pow(n as u32) - F::ONE) * (F::new(n as u32) * (x - last)).inverse().unwrap();
        row[11] += basis;
    }
    let step = |r: &[F], template: &[F], extra: F| {
        let mut s = template.to_vec();
        let halt = r[19 + Opcode::Halt as usize];
        s[0] = r[0] + F::ONE - r[2];
        s[2] = halt;
        s[1] = r[1] + F::ONE - halt + r[10] * (r[5] - r[1] - F::ONE);
        for j in 0..8 {
            s[11 + j] = r[11 + j] + r[29 + j] * (r[7] - r[11 + j]);
        }
        s[9] = extra;
        s
    };
    let size = d.size();
    let attempt = |queries: usize, seed: u64, cheat: Cheat| {
        let mut rng = Rng(seed);
        let successor: Vec<Vec<F>> = (0..size)
            .map(|i| step(&honest[i], &honest[(i + c.blowup) % size], rng.next()))
            .collect();
        let stored = match cheat {
            Cheat::Honest => honest.clone(),
            _ => store(&honest, &successor, c.blowup, None),
        };
        quartic_attempt(
            &claim,
            config(queries),
            Mode::Ext,
            &honest,
            &successor,
            &stored,
        )
    };
    let pass = rate(400, |s| attempt(1, s, Cheat::Substitute));
    let control = rate(100, |s| attempt(1, s, Cheat::Honest));
    println!("ext VM: per-query acceptance {pass:.3}, without substitution {control:.3}");
    near(pass, 0.5, 400, "ext VM substitution");
    assert_eq!(control, 0.0);
    let seed = forge(5_000, |s| attempt(6, s, Cheat::Substitute)).expect("no forgery");
    println!("ext VM: false R0 accepted with 6 queries at seed {seed}");
}
