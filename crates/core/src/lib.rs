#![forbid(unsafe_code)]
//! STARK protocol, Fibonacci AIR and optional research AIRs.
pub use stark_commitments::merkle;
#[cfg(feature = "metal")]
pub use stark_commitments::metal;
pub use stark_field::{BabyBear, GENERATOR, MODULUS, field};
#[cfg(feature = "research")]
pub use stark_polynomial::small;
pub use stark_polynomial::{Domain, Polynomial, domain, fft, ifft, polynomial};
#[cfg(feature = "research")]
pub mod air2;
#[cfg(feature = "parallel")]
use stark_runtime::parallel;

pub mod composition;
pub mod config;
pub mod fibonacci;
pub mod fri;
pub mod proof;
pub mod prover;
pub mod security;
pub mod trace;
pub mod transcript;
pub mod verifier;

pub use config::StarkConfig;
pub use fibonacci::FibonacciTrace;
pub use proof::StarkProof;
pub use prover::prove;
pub use trace::{PublicInputs, Trace};
pub use verifier::verify;

pub type Result<T> = std::result::Result<T, &'static str>;
pub use stark_field::BabyBearExt4;
pub mod challenge;
mod deep;
pub mod experimental;
pub mod quartic;
