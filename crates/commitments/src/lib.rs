#![forbid(unsafe_code)]
//! Indexed BLAKE3 trees and authenticated openings.
use stark_field::BabyBear;
use stark_runtime::study;
pub type Result<T> = std::result::Result<T, &'static str>;
pub mod merkle;
pub use merkle::{Digest, Opening, Tree};
#[cfg(feature = "metal")]
pub mod metal;
#[cfg(feature = "parallel")]
use stark_runtime::parallel;
