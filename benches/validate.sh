#!/bin/sh
set -eu
cargo fmt --all --check
cargo check --workspace --all-targets
cargo test --workspace
cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --manifest-path comparisons/plonky3/Cargo.toml --check
cargo clippy --locked --manifest-path comparisons/plonky3/Cargo.toml --all-targets -- -D warnings
