#![forbid(unsafe_code)]
use stark_prover::{
    BabyBear as F, FibonacciTrace, StarkConfig,
    fft::{FftPlan, FftVariant, bit_reverse},
    prover::{prove_with_batch, prove_with_fft},
    verify,
};
use std::{hint::black_box, time::Instant};

fn variant(label: &str) -> FftVariant {
    match label {
        "O" | "A" => FftVariant::Recursive,
        "B" => FftVariant::Incremental,
        "C" => FftVariant::Precomputed,
        "D" => FftVariant::Reuse,
        "E" => FftVariant::Combined,
        _ => panic!("expected O or A through E"),
    }
}

fn proof(n: usize, label: &str) {
    let config = StarkConfig::default();
    config.domain(n).unwrap();
    let trace = FibonacciTrace::generate(F::ONE, F::ONE, n).unwrap();
    let p = trace.public_inputs();
    let method = variant(label);
    let start = Instant::now();
    let (proof, t) = if label == "O" {
        prove_with_batch(&trace, &p, &config, None)
    } else {
        prove_with_fft(&trace, &p, &config, method)
    }
    .unwrap();
    let total = start.elapsed();
    let start = Instant::now();
    verify(&p, &proof, &config).unwrap();
    let verification = start.elapsed();
    let bytes = proof.to_bytes();
    println!(
        "{},{},{},{},{},{},{},{},{},{},{},{}",
        total.as_nanos(),
        t.lde.as_nanos(),
        t.transforms.forward.as_nanos(),
        t.transforms.inverse.as_nanos(),
        t.transforms.setup.as_nanos(),
        t.trace_tree.as_nanos(),
        t.composition.as_nanos(),
        t.composition_tree.as_nanos(),
        t.fri.as_nanos(),
        verification.as_nanos(),
        bytes.len(),
        blake3::hash(&bytes)
    );
}

fn micro() {
    println!(
        "length,direction,variant,plan,rep,setup_ns,transform_ns,total_ns,bit_reverse_ns,twiddle_bytes,temporary_vectors,result_vectors,workspace_bytes,ns_per_element,ns_per_butterfly"
    );
    for log in (10..=22).step_by(2) {
        let n = 1usize << log;
        let input: Vec<_> = (0..n)
            .map(|i| F::new((i as u32).wrapping_mul(2654435761)))
            .collect();
        for inverse in [false, true] {
            let dir = if inverse { "ifft" } else { "fft" };
            let expected = FftPlan::new(n, inverse, FftVariant::Recursive).transform(&input);
            let mut work = input.clone();
            for rep in 0..=3 {
                work.copy_from_slice(&input);
                let start = Instant::now();
                bit_reverse(black_box(&mut work));
                let permutation = start.elapsed().as_nanos();
                let labels = if rep % 2 == 0 {
                    ["A", "B", "C", "D", "E"]
                } else {
                    ["E", "D", "C", "B", "A"]
                };
                for label in labels {
                    let method = variant(label);
                    let reuse = method.reuses_buffer();
                    let recursive = method == FftVariant::Recursive;
                    let mut plan = None;
                    for mode in ["cold", "reused"] {
                        if mode == "reused" && !matches!(label, "C" | "E") {
                            continue;
                        }
                        if reuse {
                            work.copy_from_slice(&input);
                        }
                        let start = Instant::now();
                        if mode == "cold" {
                            plan = Some(FftPlan::new(n, inverse, method));
                        }
                        let setup = if mode == "cold" {
                            start.elapsed().as_nanos()
                        } else {
                            0
                        };
                        let active = plan.as_ref().unwrap();
                        let exec = Instant::now();
                        let owned;
                        let output = if reuse {
                            active.transform_in_place(black_box(&mut work));
                            &work
                        } else {
                            owned = active.transform(black_box(&input));
                            &owned
                        };
                        let transform = exec.elapsed().as_nanos();
                        let total = start.elapsed().as_nanos();
                        assert_eq!(output, &expected);
                        // Algorithmic Vec counts and extra payload beyond input/result.
                        let temporary = if recursive { 4 * n - 4 } else { 0 };
                        let out = usize::from(!reuse);
                        let extra = if recursive {
                            8 * n
                        } else {
                            active.twiddle_bytes()
                        };
                        let per_element = total as f64 / n as f64;
                        let per_butterfly = per_element * 2.0 / log as f64;
                        println!(
                            "{n},{dir},{label},{mode},{rep},{setup},{transform},{total},{permutation},{},{temporary},{out},{extra},{per_element:.5},{per_butterfly:.5}",
                            active.twiddle_bytes()
                        );
                    }
                }
            }
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        None | Some("--bench") => (),
        Some("micro") => micro(),
        Some(n) => proof(n.parse().unwrap(), &args.next().unwrap()),
    }
}
