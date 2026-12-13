#!/bin/sh
# Compare actual serialized bytes with the published commit on macOS.
set -eu
mkdir -p target
out=$(mktemp -d "$PWD/target/bytes.XXXXXX")
git archive 94d245f | tar xf - -C "$out"
unset STARK_METAL_HELPER STUDY
cargo run --locked --manifest-path "$out/Cargo.toml" --release --example fibonacci -- --rows 1048576 --save "$out/reference.bin"
for feature in '' compact low-memory; do
    cargo run --locked --release --features "$feature" --example fibonacci -- --rows 1048576 --save "$out/current.bin"
    cmp "$out/reference.bin" "$out/current.bin"
done
cargo run --locked --release --features parallel,compact --example parallel -- 8 "$out/pool.bin"
cmp "$out/reference.bin" "$out/pool.bin"
if [ "$(uname -s)" = Darwin ]; then
    xcrun swiftc -O comparisons/metal/Study.swift -o "$out/helper"
    export STARK_METAL_HELPER="$out/helper"
    cargo run --locked --release --features parallel,compact,metal --example parallel -- 8 "$out/gpu.bin"
    cmp "$out/reference.bin" "$out/gpu.bin"
fi
echo "All serialized proofs match the published implementation."
