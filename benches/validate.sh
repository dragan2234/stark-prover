#!/bin/sh
set -eu
cargo fmt --check
cargo check --all-targets
cargo test
cargo test --release
cargo clippy --all-targets -- -D warnings
cargo fmt --manifest-path comparisons/plonky3/Cargo.toml --check
cargo clippy --locked --manifest-path comparisons/plonky3/Cargo.toml --all-targets -- -D warnings
