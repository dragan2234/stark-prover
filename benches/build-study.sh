#!/bin/sh
set -eu
mkdir -p target
p=comparisons/plonky3
build() {
  cargo build --locked --release --manifest-path "$p/Cargo.toml" --features "$2"
  install -m 755 "$p/target/release/comparison" "target/$1"
}
unset RUSTFLAGS
if [ "$#" -eq 0 ]; then build portable ""; fi
export RUSTFLAGS="-C target-cpu=native"
if [ "$#" -eq 0 ]; then build native ""; build multi parallel; else build "$1" "$2"; fi
