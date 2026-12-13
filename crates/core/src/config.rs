use crate::{BabyBear as F, Domain, GENERATOR, Result};
#[derive(Debug, Clone, Copy)]
pub struct StarkConfig {
    /// Extended domain size divided by trace length.
    pub blowup: usize,
    /// Independent samples with replacement.
    pub queries: usize,
    /// Stop after at least one fold when this evaluation count is reached.
    pub final_size: usize,
    /// Verifier's resource limit on the initial evaluation count.
    pub max_domain: usize,
    /// Only wire protocol 1 is supported.
    pub version: u32,
}
impl Default for StarkConfig {
    fn default() -> Self {
        Self {
            blowup: 4,
            queries: 32,
            final_size: 16,
            max_domain: 1 << 22,
            version: 1,
        }
    }
}
impl StarkConfig {
    pub fn domain(self, n: usize) -> Result<Domain> {
        let size = n.checked_mul(self.blowup).ok_or("domain overflow")?;
        if n < 2
            || !n.is_power_of_two()
            || !self.blowup.is_power_of_two()
            || self.blowup < 2
            || size > self.max_domain
            || self.max_domain > 1 << 27
            || !self.final_size.is_power_of_two()
            || self.final_size < self.blowup
            || self.final_size > self.max_domain.min(1024)
            || !(1..=256).contains(&self.queries)
            || self.version != 1
        {
            return Err("invalid STARK configuration or length");
        }
        Domain::new(size, F::new(GENERATOR))
    }
}
