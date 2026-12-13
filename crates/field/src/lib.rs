#![forbid(unsafe_code)]
//! Canonical BabyBear arithmetic and encoding.
pub mod field;
pub use field::*;
mod ext4;
pub use ext4::BabyBearExt4;
