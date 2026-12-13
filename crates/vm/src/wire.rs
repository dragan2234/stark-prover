//! VM v1 wraps the fixed-width FRI codec with a statement and wide paths.
use super::{VmInputs, VmProof, proving::WideOpening};
use stark_core::{BabyBear as F, Result, StarkProof};
const MAGIC: &[u8; 8] = b"STARKVM\x01";

fn take<'a>(bytes: &mut &'a [u8], n: usize) -> Result<&'a [u8]> {
    let (part, rest) = bytes.split_at_checked(n).ok_or("truncated VM proof")?;
    *bytes = rest;
    Ok(part)
}
fn word(bytes: &mut &[u8]) -> Result<[u8; 4]> {
    Ok(take(bytes, 4)?.try_into().unwrap())
}
fn field(bytes: &mut &[u8]) -> Result<F> {
    F::from_bytes(word(bytes)?).ok_or("noncanonical VM residue")
}
impl VmProof {
    pub const MAX_BYTES: usize = 12 << 20;
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = MAGIC.to_vec();
        bytes.extend(self.inputs.steps.to_le_bytes());
        for x in self
            .inputs
            .initial
            .into_iter()
            .chain(self.inputs.final_registers)
        {
            bytes.extend(x.to_bytes());
        }
        bytes.extend(self.root);
        bytes.extend((self.rows[0][0].row.len() as u32).to_le_bytes());
        let inner = self.inner.to_bytes();
        bytes.extend((inner.len() as u32).to_le_bytes());
        bytes.extend(inner);
        for opening in self.rows.iter().flatten() {
            for x in &opening.row {
                bytes.extend(x.to_bytes());
            }
            for h in &opening.path {
                bytes.extend(h);
            }
        }
        bytes
    }

    pub fn from_bytes(mut bytes: &[u8]) -> Result<Self> {
        if bytes.len() > Self::MAX_BYTES || take(&mut bytes, 8)? != MAGIC {
            return Err("invalid VM header");
        }
        let steps = u32::from_le_bytes(word(&mut bytes)?);
        let mut registers = [[F::ZERO; 8]; 2];
        for x in registers.iter_mut().flatten() {
            *x = field(&mut bytes)?;
        }
        let [initial, final_registers] = registers;
        let inputs = VmInputs {
            steps,
            initial,
            final_registers,
        };
        let root = take(&mut bytes, 32)?.try_into().unwrap();
        let width = u32::from_le_bytes(word(&mut bytes)?) as usize;
        if !(38..=37 + super::MAX_PROGRAM_LEN).contains(&width) {
            return Err("invalid VM proof width");
        }
        let size = u32::from_le_bytes(word(&mut bytes)?) as usize;
        let inner = StarkProof::from_bytes(take(&mut bytes, size)?)?;
        let depth = inner.fri.queries[0].trace[0].path.len();
        let count = inner.fri.queries.len();
        if bytes.len() != 3 * count * (4 * width + 32 * depth) {
            return Err("invalid VM opening length");
        }
        let mut opening = || -> Result<WideOpening> {
            let row = (0..width)
                .map(|_| field(&mut bytes))
                .collect::<Result<_>>()?;
            let path = (0..depth)
                .map(|_| Ok(take(&mut bytes, 32)?.try_into().unwrap()))
                .collect::<Result<_>>()?;
            Ok(WideOpening { row, path })
        };
        let rows = (0..count)
            .map(|_| Ok([opening()?, opening()?, opening()?]))
            .collect::<Result<_>>()?;
        Ok(Self {
            inputs,
            root,
            inner,
            rows,
        })
    }
}
