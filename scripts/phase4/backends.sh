#!/bin/sh
set -eu
out=$1
test ! -e "$out"
mkdir -p target/p4
cargo build --locked --release --features research,parallel,metal --example phase4
cp target/release/examples/phase4 target/p4/pool
xcrun swiftc -O comparisons/metal/Study.swift -o target/p4/helper
cargo build --locked --release --manifest-path comparisons/plonky3/Cargo.toml --features parallel
cp comparisons/plonky3/target/release/comparison target/p4/p3small
cargo build --locked --release --manifest-path comparisons/winterfell/Cargo.toml
cp comparisons/winterfell/target/release/winter-study target/p4/winter
python3 scripts/phase4/backends.py 3 > "$out"
