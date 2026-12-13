use super::*;
use p3_matrix::Matrix;
use stark_prover::small::SmallPlan;
fn run<T: TwoAdicSubgroupDft<P> + Default>(
    a: &[P],
    w: usize,
    op: &str,
    label: &str,
    count: usize,
) -> Vec<P> {
    let mut d = None;
    let mut result = vec![];
    for i in 0..count {
        let x = RowMajorMatrix::new(a.to_vec(), w);
        let t = Instant::now();
        let p = d.get_or_insert_with(T::default);
        let y = match op {
            "fft" => p.dft_batch(x).to_row_major_matrix(),
            "ifft" => p.idft_batch(x),
            _ => p
                .coset_lde_batch(x, 2, P::from_u32(31))
                .to_row_major_matrix(),
        };
        println!("{op},{label},{i},{}", t.elapsed().as_nanos());
        result = y.values;
    }
    result
}
pub fn measure(n: usize, w: usize, count: usize) {
    let input: Vec<_> = (0..n * w)
        .map(|i| P::from_u32((i as u32).wrapping_mul(23456789)))
        .collect();
    let columns: Vec<Vec<_>> = (0..w)
        .map(|j| {
            input
                .iter()
                .skip(j)
                .step_by(w)
                .map(|v| F::new(v.as_canonical_u32()))
                .collect()
        })
        .collect();
    for op in ["fft", "ifft", "lde"] {
        let mut plan = None;
        let mut result = vec![];
        for i in 0..count {
            let mut x = columns.clone();
            let t = Instant::now();
            let p = plan.get_or_insert_with(|| {
                SmallPlan::new(n, if op == "lde" { 4 } else { 1 }, F::new(31))
            });
            for col in &mut x {
                if op == "lde" {
                    p.extend(col);
                } else {
                    p.transform(col, op == "ifft");
                }
            }
            println!("{op},local,{i},{}", t.elapsed().as_nanos());
            result = x;
        }
        let check = |v: Vec<P>| {
            assert_eq!(v.len(), result[0].len() * w);
            assert!(v.iter().enumerate().all(
                |(i, x)| x.as_canonical_u32().to_le_bytes() == result[i % w][i / w].to_bytes()
            ));
        };
        check(run::<D>(&input, w, op, "standard", count));
        check(run::<p3_dft::Radix2DFTSmallBatch<P>>(
            &input, w, op, "small", count,
        ));
    }
}
