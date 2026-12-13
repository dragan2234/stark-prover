#![forbid(unsafe_code)]
use std::time::Instant;
use winterfell::{
    crypto::{DefaultRandomCoin, MerkleTree, hashers::Blake3_256},
    math::{FieldElement, ToElements, fields::f64::BaseElement as F},
    matrix::ColMatrix,
    *,
};
struct Statement([F; 4]);
impl ToElements<F> for Statement {
    fn to_elements(&self) -> Vec<F> {
        self.0.to_vec()
    }
}
struct Fib(AirContext<F>, Statement);
impl Air for Fib {
    type BaseField = F;
    type PublicInputs = Statement;
    fn new(info: TraceInfo, p: Statement, opts: ProofOptions) -> Self {
        Self(
            AirContext::new(info, vec![TransitionConstraintDegree::new(1); 2], 4, opts),
            p,
        )
    }
    fn context(&self) -> &AirContext<F> {
        &self.0
    }
    fn evaluate_transition<E: FieldElement + From<F>>(
        &self,
        frame: &EvaluationFrame<E>,
        _: &[E],
        out: &mut [E],
    ) {
        let a = frame.current();
        let b = frame.next();
        out[0] = b[0] - a[1];
        out[1] = b[1] - a[0] - a[1];
    }
    fn get_assertions(&self) -> Vec<Assertion<F>> {
        self.1
            .0
            .iter()
            .enumerate()
            .map(|(i, &x)| {
                Assertion::single(i % 2, if i < 2 { 0 } else { self.trace_length() - 1 }, x)
            })
            .collect()
    }
}
type Hash = Blake3_256<F>;
struct Bench(ProofOptions);
impl Prover for Bench {
    type BaseField = F;
    type Air = Fib;
    type Trace = TraceTable<F>;
    type HashFn = Hash;
    type RandomCoin = DefaultRandomCoin<Hash>;
    type VC = MerkleTree<Hash>;
    type ConstraintEvaluator<'a, E: FieldElement<BaseField = F>> =
        DefaultConstraintEvaluator<'a, Fib, E>;
    type TraceLde<E: FieldElement<BaseField = F>> = DefaultTraceLde<E, Hash, Self::VC>;
    type ConstraintCommitment<E: FieldElement<BaseField = F>> =
        DefaultConstraintCommitment<E, Hash, Self::VC>;
    fn get_pub_inputs(&self, t: &Self::Trace) -> Statement {
        let last = t.length() - 1;
        Statement([t.get(0, 0), t.get(1, 0), t.get(0, last), t.get(1, last)])
    }
    fn options(&self) -> &ProofOptions {
        &self.0
    }
    fn new_trace_lde<E: FieldElement<BaseField = F>>(
        &self,
        t: &TraceInfo,
        m: &ColMatrix<F>,
        d: &StarkDomain<F>,
        o: PartitionOptions,
    ) -> (Self::TraceLde<E>, TracePolyTable<E>) {
        DefaultTraceLde::new(t, m, d, o)
    }
    fn build_constraint_commitment<E: FieldElement<BaseField = F>>(
        &self,
        c: CompositionPolyTrace<E>,
        n: usize,
        d: &StarkDomain<F>,
        o: PartitionOptions,
    ) -> (Self::ConstraintCommitment<E>, CompositionPoly<E>) {
        DefaultConstraintCommitment::new(c, n, d, o)
    }
    fn new_evaluator<'a, E: FieldElement<BaseField = F>>(
        &self,
        a: &'a Fib,
        r: Option<AuxRandElements<E>>,
        c: ConstraintCompositionCoefficients<E>,
    ) -> Self::ConstraintEvaluator<'a, E> {
        DefaultConstraintEvaluator::new(a, r, c)
    }
}
fn main() {
    let n = std::env::args().nth(2).unwrap().parse().unwrap();
    let t = Instant::now();
    let mut trace = TraceTable::<F>::new(2, n);
    trace.fill(
        |v| v.fill(F::ONE),
        |_, v| {
            let x = v[0] + v[1];
            v[0] = v[1];
            v[1] = x
        },
    );
    let tr = t.elapsed().as_nanos();
    let opts = ProofOptions::new(
        50,
        4,
        0,
        FieldExtension::Quadratic,
        8,
        31,
        BatchingMethod::Linear,
        BatchingMethod::Linear,
    );
    let prover = Bench(opts.clone());
    let p = prover.get_pub_inputs(&trace);
    let t = Instant::now();
    let proof = prover.prove(trace).unwrap();
    let prove = t.elapsed().as_nanos();
    let bytes = proof.to_bytes();
    let options = AcceptableOptions::OptionSet(vec![opts]);
    let t = Instant::now();
    verify::<Fib, Hash, DefaultRandomCoin<Hash>, MerkleTree<Hash>>(proof, p, &options).unwrap();
    println!(
        "{tr},{prove},{},{},{},,,,,,,",
        t.elapsed().as_nanos(),
        bytes.len(),
        blake3::hash(&bytes)
    );
}
