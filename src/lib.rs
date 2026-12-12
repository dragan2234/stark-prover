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

pub mod composition;
pub mod config;
pub mod domain;
pub mod fft;
pub mod fibonacci;
pub mod field;
pub mod fri;
pub mod merkle;
pub mod polynomial;
pub mod proof;
pub mod prover;
pub mod trace;
pub mod transcript;
pub mod verifier;

pub use config::StarkConfig;
pub use domain::Domain;
pub use fft::{fft, ifft};
pub use fibonacci::FibonacciTrace;
pub use field::{BabyBear, GENERATOR, MODULUS};
pub use polynomial::Polynomial;
pub use proof::StarkProof;
pub use prover::prove;
pub use trace::{PublicInputs, Trace};
pub use verifier::verify;

pub type Result<T> = std::result::Result<T, &'static str>;
