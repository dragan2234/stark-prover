use super::{CpuAir, Program, Registers, Trace, composition::Challenges, polynomial::extend};
use stark_core::{
    BabyBear as F, Domain, Result, StarkConfig, StarkProof, fri,
    merkle::{Digest, Tree},
};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VmInputs {
    pub initial: Registers,
    pub final_registers: Registers,
    /// Includes HALT and excludes padding.
    pub steps: u32,
}
impl VmInputs {
    pub(super) fn statement(
        self,
        program: &Program,
        c: StarkConfig,
    ) -> Result<(CpuAir<'_>, usize, Domain)> {
        if program.uses_memory() {
            return Err("LOAD and STORE require mem mode");
        }
        if self.steps == 0 || self.steps >= 1 << 27 {
            return Err("invalid VM length");
        }
        let n = (self.steps as usize + 1).next_power_of_two();
        let domain = c.domain(n)?;
        Ok((
            CpuAir {
                program,
                initial: self.initial,
                final_registers: self.final_registers,
                limit: self.steps,
            },
            n,
            domain,
        ))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct WideOpening {
    pub row: Vec<F>,
    pub path: Vec<Digest>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VmProof {
    pub(super) inputs: VmInputs,
    pub(super) root: Digest,
    pub(super) inner: StarkProof,
    pub(super) rows: Vec<[WideOpening; 3]>,
}
impl VmProof {
    pub fn inputs(&self) -> VmInputs {
        self.inputs
    }
}

#[derive(Debug)]
pub struct VmTimings {
    pub trace: Duration,
    pub lde: Duration,
    pub commitments: Duration,
    pub composition: Duration,
    pub fri: Duration,
}

// Embed the full BLAKE3 digest injectively in the existing fixed-width tree.
pub(super) fn digest(row: &[F]) -> [F; 16] {
    let bytes: Vec<_> = row.iter().flat_map(|x| x.to_bytes()).collect();
    let hash = blake3::hash(&bytes);
    std::array::from_fn(|i| {
        F::new(u16::from_le_bytes([hash.as_bytes()[2 * i], hash.as_bytes()[2 * i + 1]]) as u32)
    })
}

pub fn vm_prove(program: &Program, p: &VmInputs, c: &StarkConfig) -> Result<VmProof> {
    Ok(vm_prove_timed(program, p, c)?.0)
}

pub fn vm_prove_timed(
    program: &Program,
    p: &VmInputs,
    c: &StarkConfig,
) -> Result<(VmProof, VmTimings)> {
    let start = Instant::now();
    let (air, n, d) = p.statement(program, *c)?;
    let witness =
        Trace::generate(program, p.initial, p.steps).map_err(|_| "VM execution failed")?;
    if witness.rows.len() != n || witness.rows[n - 1].clock != F::new(p.steps) {
        return Err("wrong instruction count");
    }
    air.check(&witness)
        .map_err(|_| "invalid VM witness or outputs")?;
    let trace = start.elapsed();
    let start = Instant::now();
    let rows = extend(&witness, d)?;
    drop(witness);
    let lde = start.elapsed();
    let start = Instant::now();
    let wide = Tree::new(rows.iter().map(|r| digest(r)).collect())?;
    let root = wide.root();
    let mut commitments = start.elapsed();
    let start = Instant::now();
    let (mut t, ch) = Challenges::derive(&air, n, *c, root);
    let projected = rows.iter().map(|r| ch.project(r)).collect();
    let values = d
        .points()
        .enumerate()
        .map(|(i, x)| Ok([ch.evaluate(&air, x, &rows[i], &rows[(i + c.blowup) % d.size()])?]))
        .collect::<Result<_>>()?;
    let composition = start.elapsed();
    let start = Instant::now();
    let projected = Tree::new(projected)?;
    let values = Tree::new(values)?;
    let trace_root = projected.root();
    let composition_root = values.root();
    commitments += start.elapsed();
    let start = Instant::now();
    t.absorb(9, &trace_root);
    t.absorb(10, &composition_root);
    let (fri, indices) = fri::prove(fri::Parameters::new(*c, n)?, &mut t, &projected, &values)?;
    let mut next = vec![];
    let mut openings = Vec::with_capacity(indices.len());
    let open = |i: usize| -> Result<WideOpening> {
        Ok(WideOpening {
            row: rows[i].clone(),
            path: wide.open(i)?.path,
        })
    };
    for i in indices {
        let half = d.size() / 2;
        let j = i % half;
        let k = (i + c.blowup) % d.size();
        if n > 2 {
            next.push(projected.open(k)?);
        }
        openings.push([open(j)?, open(j + half)?, open(k)?]);
    }
    let inner = StarkProof {
        version: c.version,
        trace_root,
        composition_root,
        fri,
        next,
    };
    let proof = VmProof {
        inputs: *p,
        root,
        inner,
        rows: openings,
    };
    Ok((
        proof,
        VmTimings {
            trace,
            lde,
            commitments,
            composition,
            fri: start.elapsed(),
        },
    ))
}
