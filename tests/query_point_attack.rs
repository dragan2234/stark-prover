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
//!
//! Experiment 062 runs the same cheater against the DEEP-ALI prototype, which
//! has no in-domain AIR check (`deepali_rejects_the_substitution`).
use stark_prover::{
    BabyBear as F, BabyBearExt4 as E, Domain, FibonacciTrace, PublicInputs, StarkConfig,
    StarkProof,
    challenge::Challenges,
    composition::Composition,
    domain::trace_lde,
    experimental::{Mode, deepali, ood, verify as verify4},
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
#[derive(Clone, Copy, Debug)]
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
fn quartic_proof<const W: usize, A: Air<W>>(
    air: &A,
    c: StarkConfig,
    mode: Mode,
    honest: &[Vec<F>],
    successor: &[Vec<F>],
    stored: &[Vec<F>],
) -> Vec<u8> {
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
    bytes
}

/// Whether the verifier accepts the proof `quartic_proof` writes.
fn quartic_attempt<const W: usize, A: Air<W>>(
    air: &A,
    c: StarkConfig,
    mode: Mode,
    honest: &[Vec<F>],
    successor: &[Vec<F>],
    stored: &[Vec<F>],
) -> bool {
    let bytes = quartic_proof(air, c, mode, honest, successor, stored);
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
    // The proof the cheater writes. `config` carries the number of queries.
    let proof = |c: StarkConfig, seed: u64, cheat: Cheat| {
        let mut rng = Rng(seed);
        let successor: Vec<Vec<F>> = (0..size)
            .map(|i| step(&honest[i], &honest[(i + c.blowup) % size], rng.next()))
            .collect();
        let stored = match cheat {
            Cheat::Honest => honest.clone(),
            _ => store(&honest, &successor, c.blowup, None),
        };
        quartic_proof(&claim, c, Mode::Ext, &honest, &successor, &stored)
    };
    let attempt = |queries: usize, seed: u64, cheat: Cheat| {
        let c = config(queries);
        verify4(&claim, c, Mode::Ext, &proof(c, seed, cheat)).is_ok()
    };
    // The honest-rows cheater stores no successor row, so its proof does not
    // depend on the seed: unseeded, the 100 control runs were one proof (067).
    // The seed also moves max_domain, a verifier limit bound into the
    // transcript, so each control run has its own challenges.
    let seeded = |s: u64| StarkConfig {
        max_domain: config(1).max_domain + s as usize,
        ..config(1)
    };
    let control_proofs: Vec<Vec<u8>> = (0..100)
        .map(|s| proof(seeded(s), s, Cheat::Honest))
        .collect();
    assert_eq!(
        distinct(&control_proofs),
        100,
        "control runs must be 100 distinct proofs"
    );
    // Every control proof is well formed and fails for the reason 061 gives: the
    // composition the AIR demands at the query differs from the committed one.
    for (s, bytes) in control_proofs.iter().enumerate() {
        assert_eq!(
            verify4(&claim, seeded(s as u64), Mode::Ext, bytes).err(),
            Some("inconsistent composition")
        );
    }
    let pass = rate(400, |s| attempt(1, s, Cheat::Substitute));
    let control = rate(100, |s| {
        verify4(&claim, seeded(s), Mode::Ext, &control_proofs[s as usize]).is_ok()
    });
    println!("ext VM: per-query acceptance {pass:.3}, without substitution {control:.3}");
    near(pass, 0.5, 400, "ext VM substitution");
    assert_eq!(control, 0.0);
    let seed = forge(5_000, |s| attempt(6, s, Cheat::Substitute)).expect("no forgery");
    println!("ext VM: false R0 accepted with 6 queries at seed {seed}");
}

/// Evaluates at `x` the polynomial of degree below `n` whose values on `d` are
/// `values`, from every `blowup`-th value (those on the subcoset offset·H).
fn evaluate(d: Domain, n: usize, blowup: usize, values: &[E], x: E) -> E {
    let sub = Domain::new(n, d.offset()).unwrap();
    (0..4).fold(E::ZERO, |sum, j| {
        let limb: Vec<F> = values.iter().step_by(blowup).map(|v| v.0[j]).collect();
        let mut unit = E::ZERO;
        unit.0[j] = F::ONE;
        let coeffs = sub.ifft(&limb).unwrap();
        sum + unit * coeffs.iter().rev().fold(E::ZERO, |a, &c| a * x + c)
    })
}

/// A cheater's terminal polynomial when its last layer is not low degree: the
/// one of degree below `count` that agrees with the layer at its first `count`
/// points. No other choice agrees with the layer at more than `count` points.
/// When the layer is low degree this is the layer's own polynomial.
fn matched(d: Domain, values: &[E], count: usize) -> Vec<E> {
    let xs: Vec<F> = d.points().take(count).collect();
    let mut coeffs = vec![E::ZERO; count];
    for j in 0..count {
        // The Lagrange basis polynomial of point j, lowest coefficient first.
        let mut basis = vec![F::ONE];
        let mut denominator = F::ONE;
        for k in (0..count).filter(|&k| k != j) {
            let mut next = vec![F::ZERO; basis.len() + 1];
            for (i, &b) in basis.iter().enumerate() {
                next[i + 1] += b;
                next[i] -= b * xs[k];
            }
            basis = next;
            denominator *= xs[j] - xs[k];
        }
        let scale = values[j] * denominator.inverse().unwrap();
        for (c, &b) in coeffs.iter_mut().zip(&basis) {
            *c += scale * b;
        }
    }
    coeffs
}

/// What the prover committed in 062 sends outside the domain.
#[derive(Clone, Copy, Debug)]
enum Claim {
    /// What an honest prover with these rows sends: P at z and ωz, G at z.
    Polynomials,
    /// P's values, with C(z) replaced by what the AIR identity demands at z.
    Patched,
    /// The attack lifted to z: T(ωz) is claimed to be the Fibonacci successor
    /// of T(z), and C(z) stays G(z). The AIR identity then holds at z.
    Successor,
}

/// Who writes the deepali proof.
#[derive(Clone, Copy)]
enum Prover {
    /// The true statement and its true trace, written out by this harness. It
    /// must reproduce the honest prover's bytes: the control for the harness.
    Truth,
    /// The false statement of 061 with one of its storage choices.
    Cheater(Cheat),
}

/// The deepali schedule (deepali.rs, steps 1 to 4) written independently, with
/// the cheater's rows and claims. FRI runs on P and G with the claimed values;
/// the openings come from the stored rows. Returns the statement and the proof.
fn deepali_proof(
    n: usize,
    c: StarkConfig,
    seed: u64,
    prover: Prover,
    claim: Claim,
) -> (PublicInputs, Vec<u8>) {
    let d = c.domain(n).unwrap();
    let size = d.size();
    let (p, honest, successor, stored) = match prover {
        Prover::Truth => {
            let trace = FibonacciTrace::generate(F::ONE, F::ONE, n).unwrap();
            let rows = trace_lde(d, trace.columns(), DEFAULT_FFT).0;
            let next: Vec<[F; 2]> = (0..size).map(|i| rows[(i + c.blowup) % size]).collect();
            (trace.public_inputs(), rows.clone(), next, rows)
        }
        Prover::Cheater(cheat) => {
            let p = false_fibonacci(n);
            let honest = fibonacci_rows(&p, d, seed, None);
            let successor: Vec<[F; 2]> = honest.iter().map(|&r| fibonacci_step(r)).collect();
            let stored = match cheat {
                Cheat::Honest => honest.clone(),
                _ => store(&honest, &successor, c.blowup, None),
            };
            (p, honest, successor, stored)
        }
    };
    let trace = Tree::new(stored.clone()).unwrap();
    let mut t = Challenges::new(<PublicInputs as Air<2>>::KIND, deepali::VERSION);
    let params = [
        c.version,
        c.blowup as u32,
        c.queries as u32,
        c.final_size as u32,
        c.max_domain as u32,
        n as u32,
        p.width() as u32,
        p.count() as u32,
    ];
    t.bind(b"parameters", 0, &le(&params));
    t.bind(b"statement", 0, &p.statement());
    t.bind(b"trace", 0, &trace.root());
    let weights = Weights::draw(&mut t, p.count());
    // The composition the cheater commits: transitions hold pointwise between
    // P and its successor, so this is the boundary-only polynomial G.
    let g: Vec<E> = d
        .points()
        .enumerate()
        .map(|(i, x)| weights.point(&p, x, &honest[i], &successor[i]).unwrap())
        .collect();
    let composition = Tree::new(g.iter().map(|v| v.0).collect()).unwrap();
    t.bind(b"composition", 0, &composition.root());
    let z = loop {
        let z = t.draw(b"outside", 0);
        if z.0[1..] != [F::ZERO; 3] {
            break z;
        }
    };
    let wz = z * F::root_of_unity(n);
    let column = |k: usize| -> Vec<E> { honest.iter().map(|r| E::from(r[k])).collect() };
    let at = |x: E| -> [E; 2] { [0, 1].map(|k| evaluate(d, n, c.blowup, &column(k), x)) };
    let at_z = at(z);
    let mut at_wz = at(wz);
    let mut comp = evaluate(d, n, c.blowup, &g, z);
    match claim {
        Claim::Polynomials => {}
        Claim::Patched => {
            comp = deepali::expected_composition(&p, &weights, z, at_z, at_wz).unwrap();
        }
        Claim::Successor => at_wz = [at_z[1], at_z[0] + at_z[1]],
    }
    let claims: Vec<u8> = at_z
        .iter()
        .chain(&at_wz)
        .chain([&comp])
        .flat_map(|v| v.to_bytes())
        .collect();
    t.bind(b"claims", 0, &claims);
    let lambda: Vec<E> = (0..5).map(|i| t.draw(b"deep", i)).collect();
    let mut values: Vec<E> = d
        .points()
        .enumerate()
        .map(|(i, x)| {
            let mut over_z = lambda[4] * (g[i] - comp);
            let mut over_wz = E::ZERO;
            for k in 0..2 {
                over_z += lambda[k] * (honest[i][k] - at_z[k]);
                over_wz += lambda[2 + k] * (honest[i][k] - at_wz[k]);
            }
            over_z * (x - z).inverse().unwrap() + over_wz * (x - wz).inverse().unwrap()
        })
        .collect();
    let mut bytes = [
        deepali::MAGIC.as_slice(),
        &[deepali::VERSION],
        <PublicInputs as Air<2>>::KIND,
    ]
    .concat();
    bytes.extend(trace.root());
    bytes.extend(composition.root());
    bytes.extend(&claims);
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
    let coeffs = matched(domain, &values, domain.size() / c.blowup);
    let terminal: Vec<u8> = coeffs.iter().flat_map(|x| x.to_bytes()).collect();
    t.bind(b"terminal", 0, &terminal);
    let indices: Vec<usize> = (0..c.queries).map(|i| t.query(i, size)).collect();
    bytes.extend(&terminal);
    for &i in &positions(&indices, size) {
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
    (p, bytes)
}

/// Experiment 062: the 061 cheater against DEEP-ALI. The AIR is no longer read
/// at a query point, so the next-row substitution has nothing to act on. The
/// cheater must lie about T(ωz), and FRI links the claims to the commitments.
#[test]
fn deepali_rejects_the_substitution() {
    const IDENTITY: &str = "AIR identity fails at the out-of-domain point";
    let full = StarkConfig::default();
    // Control: this harness writes the honest prover's proof byte for byte, so
    // a rejection below is not a malformed proof.
    for n in [16, 32] {
        let (p, bytes) = deepali_proof(n, full, 0, Prover::Truth, Claim::Polynomials);
        assert_eq!(bytes, deepali::prove(&p, full).unwrap(), "n = {n}");
        deepali::verify(&p, full, &bytes).unwrap();
    }
    // All 32 queries: no forgery is accepted. The identity check stops the
    // honest-looking claims. The patched and lifted claims pass the identity
    // and are stopped by FRI.
    for n in [16, 32] {
        for cheat in [Cheat::Honest, Cheat::Substitute] {
            for claim in [Claim::Polynomials, Claim::Patched, Claim::Successor] {
                for seed in 0..25 {
                    let (p, bytes) = deepali_proof(n, full, seed, Prover::Cheater(cheat), claim);
                    let err = deepali::verify(&p, full, &bytes).expect_err("forgery accepted");
                    match claim {
                        Claim::Polynomials => assert_eq!(err, IDENTITY),
                        _ => assert!(
                            matches!(err, "inconsistent FRI layer" | "terminal mismatch"),
                            "n {n}, {cheat:?}, {claim:?}, seed {seed}: {err}"
                        ),
                    }
                }
            }
        }
    }
    // One query. ext and deep accept the substitution with probability 1/2,
    // from the in-domain AIR check, and a cheater without it with probability 0.
    // Here the honest-looking claims never pass. The patched and lifted claims
    // pass only when the queried final-layer position is one of the 4 of 16 that
    // the cheater's terminal polynomial matches: ρ = 1/4, with or without the
    // substitution. That is FRI's own per-query error, and the substitution adds
    // nothing to it.
    let one = config(1);
    for cheat in [Cheat::Honest, Cheat::Substitute] {
        for claim in [Claim::Polynomials, Claim::Patched, Claim::Successor] {
            let pass = rate(400, |s| {
                let (p, bytes) = deepali_proof(16, one, s, Prover::Cheater(cheat), claim);
                deepali::verify(&p, one, &bytes).is_ok()
            });
            println!("deepali, {cheat:?}, {claim:?}: per-query acceptance {pass:.3}");
            match claim {
                Claim::Polynomials => assert_eq!(pass, 0.0),
                _ => near(pass, 0.25, 400, "deepali per query"),
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Experiment 066: the same cheater against the `ood` mode, for any AIR.
// ---------------------------------------------------------------------------

/// Which rows the `ood` cheater writes: the honest prover's (the control), or
/// the cheater's P with its stored rows.
struct Rows {
    /// P on D: the rows FRI is run on.
    honest: Vec<Vec<F>>,
    /// For each i, a row that satisfies every transition from `honest[i]`.
    successor: Vec<Vec<F>>,
    /// What the Merkle tree holds and the queries open.
    stored: Vec<Vec<F>>,
}

type Step = dyn Fn(&[E], &[E]) -> Vec<E>;

/// The `ood` schedule (ood.rs, steps 1 to 4) written independently, for the
/// cheater's rows and claims. FRI runs on P and G; the openings are the stored
/// rows. `step` maps the row at z to a row at ωz that satisfies every transition
/// from it, given the template row P(ωz) for the unconstrained columns.
fn ood_proof<const W: usize, A: Air<W>>(
    air: &A,
    c: StarkConfig,
    rows: &Rows,
    claim: Claim,
    step: &Step,
) -> Vec<u8> {
    let n = air.height();
    let d = c.domain(n).unwrap();
    let size = d.size();
    let width = air.width();
    let (honest, successor, stored) = (&rows.honest, &rows.successor, &rows.stored);
    let trace = Tree::new(stored.iter().map(|r| air.leaf(r)).collect()).unwrap();
    let mut t = Challenges::new(A::KIND, ood::VERSION);
    let params = [
        c.version,
        c.blowup as u32,
        c.queries as u32,
        c.final_size as u32,
        c.max_domain as u32,
        n as u32,
        width as u32,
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
    let z = loop {
        let z = t.draw(b"outside", 0);
        if z.0[1..] != [F::ZERO; 3] {
            break z;
        }
    };
    let wz = z * F::root_of_unity(n);
    let column = |k: usize| -> Vec<E> { honest.iter().map(|r| E::from(r[k])).collect() };
    let columns: Vec<Vec<E>> = (0..width).map(column).collect();
    let at = |x: E| -> Vec<E> {
        columns
            .iter()
            .map(|v| evaluate(d, n, c.blowup, v, x))
            .collect()
    };
    let at_z = at(z);
    let mut at_wz = at(wz);
    let mut comp = evaluate(d, n, c.blowup, &g, z);
    match claim {
        Claim::Polynomials => {}
        Claim::Patched => {
            comp = ood::expected_composition(air, &weights, z, &at_z, &at_wz).unwrap();
        }
        Claim::Successor => at_wz = step(&at_z, &at_wz),
    }
    let claims: Vec<u8> = at_z
        .iter()
        .chain(&at_wz)
        .chain([&comp])
        .flat_map(|v| v.to_bytes())
        .collect();
    t.bind(b"claims", 0, &claims);
    let lambda: Vec<E> = (0..2 * width + 1).map(|i| t.draw(b"deep", i)).collect();
    let mut values: Vec<E> = d
        .points()
        .enumerate()
        .map(|(i, x)| {
            let mut over_z = lambda[2 * width] * (g[i] - comp);
            let mut over_wz = E::ZERO;
            for k in 0..width {
                over_z += lambda[k] * (honest[i][k] - at_z[k]);
                over_wz += lambda[width + k] * (honest[i][k] - at_wz[k]);
            }
            over_z * (x - z).inverse().unwrap() + over_wz * (x - wz).inverse().unwrap()
        })
        .collect();
    let mut bytes = [ood::MAGIC.as_slice(), &[ood::VERSION], A::KIND].concat();
    bytes.extend(trace.root());
    bytes.extend(composition.root());
    bytes.extend(&claims);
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
    let coeffs = matched(domain, &values, domain.size() / c.blowup);
    let terminal: Vec<u8> = coeffs.iter().flat_map(|x| x.to_bytes()).collect();
    t.bind(b"terminal", 0, &terminal);
    let indices: Vec<usize> = (0..c.queries).map(|i| t.query(i, size)).collect();
    bytes.extend(&terminal);
    for &i in &positions(&indices, size) {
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
    let _ = size;
    bytes
}

fn fib_step_e(r: &[E], _template: &[E]) -> Vec<E> {
    vec![r[1], r[0] + r[1]]
}

/// The Fibonacci cheater's rows for a false statement of length `n`.
fn fib_rows(p: &PublicInputs, c: StarkConfig, seed: u64, cheat: Cheat) -> Rows {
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
    Rows {
        honest,
        successor,
        stored,
    }
}

fn fib_ood(
    n: usize,
    c: StarkConfig,
    seed: u64,
    cheat: Cheat,
    claim: Claim,
) -> (PublicInputs, Vec<u8>) {
    let p = false_fibonacci(n);
    let rows = fib_rows(&p, c, seed, cheat);
    let bytes = ood_proof(&p, c, &rows, claim, &fib_step_e);
    (p, bytes)
}

/// The VM cheater of `quartic_vm`, for the `ood` mode. The false claim raises
/// R0; P is the honest trace with R0 raised in the last row only.
struct VmCheater<'a> {
    claim: CpuAir<'a>,
    honest: Vec<Vec<F>>,
}
impl<'a> VmCheater<'a> {
    fn new(program: &'a Program, c: StarkConfig) -> (Self, CpuAir<'a>) {
        let initial = [F::ZERO; 8];
        let end = Interpreter::new(program, initial, 1000)
            .unwrap()
            .run()
            .unwrap();
        let truth = CpuAir {
            program,
            initial,
            final_registers: end.registers,
            limit: end.clock,
        };
        let mut claim = truth;
        claim.final_registers[0] += F::ONE;
        let n = truth.height();
        let d = c.domain(n).unwrap();
        let last = F::root_of_unity(n).pow(n as u32 - 1);
        let mut honest = truth.extend(d).unwrap();
        for (x, row) in d.points().zip(honest.iter_mut()) {
            let basis = last
                * (x.pow(n as u32) - F::ONE)
                * (F::new(n as u32) * (x - last)).inverse().unwrap();
            row[11] += basis;
        }
        (Self { claim, honest }, truth)
    }
    /// The successor row of `r`: every transition holds, the other columns are
    /// those of `template` (column 9 is replaced by `extra`).
    fn step<
        T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + std::ops::Mul<Output = T>,
    >(
        r: &[T],
        template: &[T],
        extra: T,
        one: T,
    ) -> Vec<T> {
        let mut s = template.to_vec();
        let halt = r[19 + Opcode::Halt as usize];
        s[0] = r[0] + one - r[2];
        s[2] = halt;
        s[1] = r[1] + one - halt + r[10] * (r[5] - r[1] - one);
        for j in 0..8 {
            s[11 + j] = r[11 + j] + r[29 + j] * (r[7] - r[11 + j]);
        }
        s[9] = extra;
        s
    }
    fn rows(&self, c: StarkConfig, seed: u64, cheat: Cheat) -> Rows {
        let size = self.honest.len();
        let mut rng = Rng(seed);
        let successor: Vec<Vec<F>> = (0..size)
            .map(|i| {
                Self::step(
                    &self.honest[i],
                    &self.honest[(i + c.blowup) % size],
                    rng.next(),
                    F::ONE,
                )
            })
            .collect();
        let stored = match cheat {
            Cheat::Honest => self.honest.clone(),
            _ => store(&self.honest, &successor, c.blowup, None),
        };
        Rows {
            honest: self.honest.clone(),
            successor,
            stored,
        }
    }
    fn proof(&self, c: StarkConfig, seed: u64, cheat: Cheat, claim: Claim) -> Vec<u8> {
        let mut rng = Rng(seed ^ 0xABCD);
        let extra = rng.next();
        let step = move |r: &[E], t: &[E]| Self::step(r, t, E::from(extra), E::ONE);
        ood_proof(&self.claim, c, &self.rows(c, seed, cheat), claim, &step)
    }
}

/// The number of byte-distinct proofs among `proofs`.
fn distinct(proofs: &[Vec<u8>]) -> usize {
    proofs
        .iter()
        .collect::<std::collections::HashSet<_>>()
        .len()
}

/// One line of the raw data in docs/results/066-attack.csv.
fn record(air: &str, claim: &str, cheat: &str, queries: usize, runs: u64, accepted: u64) {
    println!(
        "csv,{air},{claim},{cheat},{queries},{runs},{accepted},{:.4}",
        accepted as f64 / runs as f64
    );
}
fn count(runs: u64, attempt: impl Fn(u64) -> bool) -> u64 {
    (0..runs).filter(|&s| attempt(s)).count() as u64
}
/// The acceptance bound of criterion 2: 1/b + 4 standard errors.
fn floor(runs: u64, blowup: usize) -> f64 {
    let p = 1.0 / blowup as f64;
    p + 4.0 * (p * (1.0 - p) / runs as f64).sqrt()
}

#[test]
fn ood_fibonacci_control_reproduces_the_honest_prover() {
    let full = StarkConfig::default();
    for n in [16, 32] {
        let p = FibonacciTrace::generate(F::ONE, F::ONE, n)
            .unwrap()
            .public_inputs();
        let d = full.domain(n).unwrap();
        let rows: Vec<Vec<F>> = trace_lde(
            d,
            FibonacciTrace::generate(F::ONE, F::ONE, n)
                .unwrap()
                .columns(),
            DEFAULT_FFT,
        )
        .0
        .iter()
        .map(|r| r.to_vec())
        .collect();
        let size = rows.len();
        let next = (0..size)
            .map(|i| rows[(i + full.blowup) % size].clone())
            .collect();
        let r = Rows {
            honest: rows.clone(),
            successor: next,
            stored: rows,
        };
        let bytes = ood_proof(&p, full, &r, Claim::Polynomials, &fib_step_e);
        assert_eq!(bytes, ood::prove(&p, full).unwrap(), "n = {n}");
        ood::verify(&p, full, &bytes).unwrap();
    }
}

#[test]
fn ood_fibonacci() {
    let wide = 32;
    // Criterion 1: the 061 attack, with 061's runs.
    let one = config(1);
    for (cheat, runs) in [(Cheat::Honest, 500u64), (Cheat::Substitute, 2000)] {
        let k = count(runs, |s| {
            let (p, b) = fib_ood(16, one, s, cheat, Claim::Polynomials);
            ood::verify(&p, one, &b).is_ok()
        });
        record("fib16", "polynomials", &format!("{cheat:?}"), 1, runs, k);
        assert_eq!(k, 0, "{cheat:?}: the 061 attack must not pass a query");
    }
    let k = count(1000, |s| {
        let (p, b) = fib_ood(wide, one, s, Cheat::Reserve, Claim::Polynomials);
        ood::verify(&p, one, &b).is_ok()
    });
    record("fib32", "polynomials", "Reserve", 1, 1000, k);
    assert_eq!(k, 0, "reserved orbit");
    let eight = config(8);
    let k = count(20_000, |s| {
        let (p, b) = fib_ood(16, eight, s, Cheat::Substitute, Claim::Polynomials);
        ood::verify(&p, eight, &b).is_ok()
    });
    record("fib16", "polynomials", "Substitute", 8, 20_000, k);
    assert_eq!(k, 0, "no forgery with 8 queries");
    // Criterion 2: claims written for the new check.
    let runs = 400;
    for claim in [Claim::Patched, Claim::Successor] {
        let mut rates = vec![];
        for cheat in [Cheat::Honest, Cheat::Substitute, Cheat::Reserve] {
            let n = if matches!(cheat, Cheat::Reserve) {
                wide
            } else {
                16
            };
            let k = count(runs, |s| {
                let (p, b) = fib_ood(n, one, s, cheat, claim);
                ood::verify(&p, one, &b).is_ok()
            });
            record(
                &format!("fib{n}"),
                &format!("{claim:?}"),
                &format!("{cheat:?}"),
                1,
                runs,
                k,
            );
            let r = k as f64 / runs as f64;
            assert!(r <= floor(runs, one.blowup), "{claim:?} {cheat:?}: {r}");
            rates.push(r);
        }
        let se = (0.25f64 * 0.75 / runs as f64).sqrt();
        assert!(
            rates[1] - rates[0] <= 4.0 * se,
            "{claim:?}: substitution helps"
        );
    }
}

#[test]
fn ood_vm_control_and_attack() {
    let program: Program = include_str!("../examples/programs/fibonacci.asm")
        .parse()
        .unwrap();
    let full = StarkConfig::default();
    let (cheater, truth) = VmCheater::new(&program, full);
    // Control: the honest prover's bytes, rebuilt independently.
    let d = full.domain(truth.height()).unwrap();
    let rows: Vec<Vec<F>> = truth.extend(d).unwrap();
    let size = rows.len();
    let next = (0..size)
        .map(|i| rows[(i + full.blowup) % size].clone())
        .collect();
    let r = Rows {
        honest: rows.clone(),
        successor: next,
        stored: rows,
    };
    let step = |_: &[E], _: &[E]| unreachable!();
    let bytes = ood_proof(&truth, full, &r, Claim::Polynomials, &step);
    assert_eq!(bytes, ood::prove(&truth, full).unwrap());
    ood::verify(&truth, full, &bytes).unwrap();
    // Criterion 1.
    let n = truth.height();
    println!("VM height {n}");
    // The VM cheater's rows do not depend on the seed unless it substitutes, so
    // the seed also moves the transcript through max_domain (a verifier limit
    // bound into the parameters). Without it the control runs are one run.
    let seeded = |c: StarkConfig, s: u64| StarkConfig {
        max_domain: c.max_domain + s as usize,
        ..c
    };
    let one = config(1);
    for (cheat, runs) in [(Cheat::Honest, 100u64), (Cheat::Substitute, 400)] {
        // Each run is its own proof (067): the control has no other source of
        // randomness, so it is also guarded here.
        let proofs: Vec<Vec<u8>> = (0..runs)
            .map(|s| cheater.proof(seeded(one, s), s, cheat, Claim::Polynomials))
            .collect();
        assert_eq!(
            distinct(&proofs),
            runs as usize,
            "{cheat:?}: repeated proofs"
        );
        let k = count(runs, |s| {
            ood::verify(&cheater.claim, seeded(one, s), &proofs[s as usize]).is_ok()
        });
        record("vm", "polynomials", &format!("{cheat:?}"), 1, runs, k);
        assert_eq!(k, 0, "{cheat:?}");
    }
    let six = config(6);
    let k = count(5000, |s| {
        ood::verify(
            &cheater.claim,
            six,
            &cheater.proof(six, s, Cheat::Substitute, Claim::Polynomials),
        )
        .is_ok()
    });
    record("vm", "polynomials", "Substitute", 6, 5000, k);
    assert_eq!(k, 0, "no forgery with 6 queries");
    // Criterion 2.
    let runs = 400;
    for claim in [Claim::Patched, Claim::Successor] {
        let mut rates = vec![];
        for cheat in [Cheat::Honest, Cheat::Substitute] {
            let k = count(runs, |s| {
                ood::verify(
                    &cheater.claim,
                    seeded(one, s),
                    &cheater.proof(seeded(one, s), s, cheat, claim),
                )
                .is_ok()
            });
            record(
                "vm",
                &format!("{claim:?}"),
                &format!("{cheat:?}"),
                1,
                runs,
                k,
            );
            let r = k as f64 / runs as f64;
            assert!(r <= floor(runs, one.blowup), "{claim:?} {cheat:?}: {r}");
            rates.push(r);
        }
        let se = (0.25f64 * 0.75 / runs as f64).sqrt();
        assert!(
            rates[1] - rates[0] <= 4.0 * se,
            "{claim:?}: substitution helps"
        );
    }
}

/// Every Fibonacci control and attack draws its trace from `fibonacci_rows`,
/// whose interior is random in the seed, so its proofs differ per seed (067).
#[test]
fn fibonacci_controls_are_distinct_per_seed() {
    let c = config(1);
    let p = false_fibonacci(16);
    let d = c.domain(16).unwrap();
    let rows: Vec<Vec<u8>> = (0..100)
        .map(|s| {
            fibonacci_rows(&p, d, s, None)
                .iter()
                .flatten()
                .flat_map(|x| x.to_bytes())
                .collect()
        })
        .collect();
    assert_eq!(distinct(&rows), 100);
}
