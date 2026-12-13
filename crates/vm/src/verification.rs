use super::{Program, Row, VmInputs, VmProof, composition::Challenges, proving::digest};
use stark_core::{Result, StarkConfig, fri, merkle::Opening};

/// Check a caller-supplied statement using only authenticated samples.
pub fn vm_verify(program: &Program, p: &VmInputs, proof: &VmProof, c: &StarkConfig) -> Result<()> {
    let (air, n, d) = p.statement(program, *c)?;
    let inner = &proof.inner;
    if p != &proof.inputs
        || inner.version != c.version
        || proof.rows.len() != c.queries
        || inner.next.len() != if n == 2 { 0 } else { c.queries }
    {
        return Err("VM statement or dimensions mismatch");
    }
    let (mut t, ch) = Challenges::derive(&air, n, *c, proof.root);
    t.absorb(9, &inner.trace_root);
    t.absorb(10, &inner.composition_root);
    let indices = fri::verify(
        fri::Parameters::new(*c, n)?,
        &mut t,
        inner.trace_root,
        inner.composition_root,
        &inner.fri,
    )?;
    let half = d.size() / 2;
    for (q, i) in indices.into_iter().enumerate() {
        let side = i / half;
        let j = i % half;
        let k = (i + c.blowup) % d.size();
        let query = &inner.fri.queries[q];
        let next = if n == 2 {
            &query.trace[1 - side]
        } else {
            let next = &inner.next[q];
            next.verify(inner.trace_root, d.size(), k)?;
            next
        };
        let rows = &proof.rows[q];
        for ((r, index), projection) in
            rows.iter()
                .zip([j, j + half, k])
                .zip([&query.trace[0], &query.trace[1], next])
        {
            if r.row.len() != Row::width(program) {
                return Err("invalid VM width");
            }
            Opening {
                row: digest(&r.row),
                path: r.path.clone(),
            }
            .verify(proof.root, d.size(), index)?;
            if ch.project(&r.row) != projection.row {
                return Err("VM projection mismatch");
            }
        }
        let expected = ch.evaluate(&air, d.point(i), &rows[side].row, &rows[2].row)?;
        if query.composition[side].row != [expected] {
            return Err("VM composition mismatch");
        }
    }
    Ok(())
}
