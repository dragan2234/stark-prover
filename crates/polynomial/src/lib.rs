#![forbid(unsafe_code)]
//! Dense polynomials and radix-two transforms over BabyBear.
use stark_field::{BabyBear, field};
pub type Result<T> = std::result::Result<T, &'static str>;
pub mod domain;
pub mod fft;
pub mod polynomial;
#[cfg(feature = "research")]
pub mod small;
pub use domain::Domain;
pub use fft::{fft, ifft};
pub use polynomial::Polynomial;
#[cfg(feature = "parallel")]
use stark_runtime::parallel;
