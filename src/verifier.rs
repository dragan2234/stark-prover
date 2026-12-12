use crate::{
    PublicInputs, Result, StarkConfig, StarkProof, composition::Composition, fri, proof::transcript,
};

/// Checks a statement chosen independently of the proof. No trace generation.
pub fn verify(p: &PublicInputs, proof: &StarkProof, c: &StarkConfig) -> Result<()> {
    let d = c.domain(p.length)?;
    let params = fri::Parameters::new(*c, p.length)?;
    let next_count = if p.length == 2 { 0 } else { c.queries };
    if proof.version != c.version || proof.next.len() != next_count {
        return Err("invalid proof header or next row count");
    }
    let mut t = transcript(*c, *p, proof.trace_root);
    let air = Composition::new(*p, &mut t)?;
    t.absorb(4, &proof.composition_root);
    let indices = fri::verify(
        params,
        &mut t,
        proof.trace_root,
        proof.composition_root,
        &proof.fri,
    )?;
    for (k, i) in indices.into_iter().enumerate() {
        let query = &proof.fri.queries[k];
        let side = i / (d.size() / 2);
        let next = if p.length == 2 {
            query.trace[1 - side].row
        } else {
            let opening = &proof.next[k];
            opening.verify(proof.trace_root, d.size(), (i + c.blowup) % d.size())?;
            opening.row
        };
        let expected = air.evaluate(d.point(i), query.trace[side].row, next)?;
        if query.composition[side].row != [expected] {
            return Err("composition mismatch");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BabyBear as F, merkle::Tree};
    #[test]
    fn low_degree_alone_is_insufficient() {
        // All three committed functions are zero. Their folds are valid, but
        // the trace violates the supplied boundary conditions.
        let c = StarkConfig::default();
        let p = PublicInputs {
            length: 8,
            initial: [F::ONE; 2],
            final_state: [21, 34].map(F::new),
        };
        let size = c.domain(p.length).unwrap().size();
        let trace = Tree::new(vec![[F::ZERO; 2]; size]).unwrap();
        let composition = Tree::new(vec![[F::ZERO]; size]).unwrap();
        let mut t = transcript(c, p, trace.root());
        Composition::new(p, &mut t).unwrap();
        t.absorb(4, &composition.root());
        let (fri, indices) = fri::prove(
            fri::Parameters::new(c, p.length).unwrap(),
            &mut t,
            &trace,
            &composition,
        )
        .unwrap();
        let next = indices
            .iter()
            .map(|i| trace.open((i + c.blowup) % size).unwrap())
            .collect();
        let proof = StarkProof {
            version: 1,
            trace_root: trace.root(),
            composition_root: composition.root(),
            fri,
            next,
        };
        assert_eq!(verify(&p, &proof, &c), Err("composition mismatch"));
    }
}
