use crate::{
    PublicInputs, StarkConfig,
    fri::FriProof,
    merkle::{Digest, Opening},
    transcript::Transcript,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StarkProof {
    pub version: u32,
    pub trace_root: Digest,
    pub composition_root: Digest,
    pub fri: FriProof,
    /// For two rows the opposite initial FRI opening already holds the next row.
    pub next: Vec<Opening<2>>,
}

pub(crate) fn transcript(c: StarkConfig, p: PublicInputs, trace: Digest) -> Transcript {
    let mut t = Transcript::new(b"fibonacci-stark");
    let settings = [
        c.version,
        c.blowup as u32,
        c.queries as u32,
        c.final_size as u32,
        c.max_domain as u32,
        p.length as u32,
    ];
    t.absorb(1, &settings.map(u32::to_le_bytes).concat());
    t.absorb(
        2,
        &[p.initial, p.final_state]
            .into_iter()
            .flatten()
            .flat_map(|x| x.to_bytes())
            .collect::<Vec<_>>(),
    );
    t.absorb(3, &trace);
    t
}

use crate::{BabyBear as F, Result, fri::Query};
pub const MAX_PROOF_BYTES: usize = 8 << 20;
fn write_opening<const W: usize>(out: &mut Vec<u8>, opening: &Opening<W>) {
    for x in opening.row {
        out.extend(x.to_bytes());
    }
    for hash in &opening.path {
        out.extend(hash);
    }
}
struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn read<const N: usize>(&mut self) -> Result<[u8; N]> {
        let (bytes, rest) = self.0.split_at_checked(N).ok_or("truncated proof")?;
        self.0 = rest;
        Ok(bytes.try_into().unwrap())
    }
    fn number(&mut self) -> Result<usize> {
        Ok(u32::from_le_bytes(self.read()?) as usize)
    }
    fn row<const W: usize>(&mut self) -> Result<[F; W]> {
        let mut row = [F::ZERO; W];
        for x in &mut row {
            *x = F::from_bytes(self.read()?).ok_or("noncanonical residue")?;
        }
        Ok(row)
    }
    fn hashes(&mut self, count: usize) -> Result<Vec<Digest>> {
        (0..count).map(|_| self.read()).collect()
    }
    fn opening<const W: usize>(&mut self, depth: usize) -> Result<Opening<W>> {
        Ok(Opening {
            row: self.row()?,
            path: self.hashes(depth)?,
        })
    }
    fn pair<const W: usize>(&mut self, depth: usize) -> Result<[Opening<W>; 2]> {
        Ok([self.opening(depth)?, self.opening(depth)?])
    }
}
impl StarkProof {
    /// Canonical encoding for proofs returned by the prover.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = self.version.to_le_bytes().to_vec();
        let depth = self
            .fri
            .queries
            .first()
            .map_or(0, |q| q.trace[0].path.len());
        for n in [
            depth,
            self.fri.roots.len(),
            self.fri.terminal.len(),
            self.fri.queries.len(),
            self.next.len(),
        ] {
            out.extend((n as u32).to_le_bytes());
        }
        out.extend(self.trace_root);
        out.extend(self.composition_root);
        for root in &self.fri.roots {
            out.extend(root);
        }
        for row in &self.fri.terminal {
            for x in row {
                out.extend(x.to_bytes());
            }
        }
        for q in &self.fri.queries {
            for opening in &q.trace {
                write_opening(&mut out, opening);
            }
            for opening in &q.composition {
                write_opening(&mut out, opening);
            }
            for layer in &q.layers {
                for opening in layer {
                    write_opening(&mut out, opening);
                }
            }
        }
        for opening in &self.next {
            write_opening(&mut out, opening);
        }
        out
    }
    /// Bounds all counts before allocation. Statement-specific checks are in verify.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_PROOF_BYTES {
            return Err("oversized proof");
        }
        let mut r = Reader(bytes);
        let version = u32::from_le_bytes(r.read()?);
        let depth = r.number()?;
        let layers = r.number()?;
        let count = r.number()?;
        let queries = r.number()?;
        let next_count = r.number()?;
        if version != 1
            || !(2..=27).contains(&depth)
            || layers >= depth
            || !count.is_power_of_two()
            || count > 512
            || !(1..=256).contains(&queries)
            || !(next_count == 0 || next_count == queries)
        {
            return Err("invalid proof dimensions");
        }
        // Each fold halves both the degree budget and evaluation count.
        // Thus the header also implies the blowup and whether n equals two.
        let terminal_size = 1usize << (depth - layers - 1);
        if terminal_size > 1024
            || terminal_size < 2 * count
            || (next_count == 0) != (layers == 0 && count == 1)
        {
            return Err("inconsistent FRI dimensions");
        }
        let trace_root = r.read()?;
        let composition_root = r.read()?;
        let roots = r.hashes(layers)?;
        let terminal = (0..count).map(|_| r.row()).collect::<Result<_>>()?;
        let mut openings = Vec::with_capacity(queries);
        for _ in 0..queries {
            let trace = r.pair(depth)?;
            let composition = r.pair(depth)?;
            let layers = (1..=layers)
                .map(|k| r.pair(depth - k))
                .collect::<Result<_>>()?;
            openings.push(Query {
                trace,
                composition,
                layers,
            });
        }
        let next = (0..next_count)
            .map(|_| r.opening(depth))
            .collect::<Result<_>>()?;
        if !r.0.is_empty() {
            return Err("trailing proof bytes");
        }
        Ok(Self {
            version,
            trace_root,
            composition_root,
            fri: FriProof {
                roots,
                terminal,
                queries: openings,
            },
            next,
        })
    }
}
