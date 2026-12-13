set -eu
cargo fmt --check
cargo check --all-targets
cargo test
cargo test --release
cargo test --all-features
cargo test --release --all-features
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --all-features -- -D warnings
python3 benches/audit.py
