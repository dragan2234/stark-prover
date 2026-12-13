#![forbid(unsafe_code)]
//! Educational Fibonacci STARK over BabyBear. See docs/protocol.md.
//!
//! ```
//! use stark_prover::{BabyBear, FibonacciTrace, StarkConfig, StarkProof, prove, verify};
//! # fn main() -> stark_prover::Result<()> {
//! let config = StarkConfig::default();
//! let trace = FibonacciTrace::generate(BabyBear::ONE, BabyBear::ONE, 16)?;
//! let statement = trace.public_inputs();
//! let bytes = prove(&trace, &statement, &config)?.to_bytes();
//! verify(&statement, &StarkProof::from_bytes(&bytes)?, &config)?;
//! # Ok(()) }
//! ```

pub use stark_core::*;
pub use stark_vm as vm;
