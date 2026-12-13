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
pub mod vm;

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
/// Process-local selectors for the isolated research driver only.
pub(crate) fn study() -> &'static str {
    #[cfg(feature = "research")]
    {
        static CASE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        CASE.get_or_init(|| std::env::var("STUDY").unwrap_or_default())
    }
    #[cfg(not(feature = "research"))]
    ""
}

#[cfg(feature = "parallel")]
fn parallel(stage: &str) -> bool {
    rayon::current_thread_index().is_some()
        && match study() {
            "trees" => matches!(stage, "leaves" | "parents"),
            "all" | "gpu" | "gpu256" | "m8pool" | "m256pool" | "" => true,
            name => stage == name,
        }
}

#[cfg(feature = "metal")]
pub mod metal;

#[cfg(feature = "research")]
pub mod small;

#[cfg(feature = "research")]
pub mod air2;
