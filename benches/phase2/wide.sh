set -eu
RUSTFLAGS="-C target-cpu=native" cargo build --locked --release --features research,parallel,metal --example wide
