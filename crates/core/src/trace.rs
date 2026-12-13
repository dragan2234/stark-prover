use crate::{BabyBear as F, Result};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublicInputs {
    pub length: usize,
    pub initial: [F; 2],
    pub final_state: [F; 2],
}

pub struct Trace<const W: usize> {
    columns: [Vec<F>; W],
}
impl<const W: usize> Trace<W> {
    pub fn new(columns: [Vec<F>; W]) -> Result<Self> {
        if W == 0
            || columns.iter().any(|c| c.len() != columns[0].len())
            || !columns[0].len().is_power_of_two()
            || !(2..=1 << 26).contains(&columns[0].len())
        {
            return Err("invalid trace dimensions");
        }
        Ok(Self { columns })
    }
    pub fn columns(&self) -> &[Vec<F>; W] {
        &self.columns
    }
    pub fn length(&self) -> usize {
        self.columns[0].len()
    }
    pub fn row(&self, i: usize) -> [F; W] {
        std::array::from_fn(|j| self.columns[j][i])
    }
}
