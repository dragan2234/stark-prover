#!/bin/sh
# From the repository root, use a fresh output directory for each comparison.
set -eu
mkdir -p target
out=$(mktemp -d target/workspace-039.XXXXXX)
echo "Writing comparison files to $out"
mkdir "$out/source" "$out/before" "$out/after"
git archive 79c2575 -- Cargo.toml Cargo.lock src examples benches > "$out/base.tar"
tar -xf "$out/base.tar" -C "$out/source"
cp examples/workspace_probe.rs "$out/source/examples/"
build() {
    CARGO_TARGET_DIR="$2/build" cargo build --manifest-path "$1/Cargo.toml" --locked --release \
        --example fibonacci --example vm_bench --example workspace_probe --bin vm
    cp "$2/build/release/vm" "$2/"
    for example in fibonacci vm_bench workspace_probe; do
        cp "$2/build/release/examples/$example" "$2/"
    done
    "$2/workspace_probe" > "$2/probe.txt"
    cut -d ' ' -f2- "$2/probe.txt" > "$2/fingerprint"
    "$2/fibonacci" --rows 65536 --save "$2/fib.bin"
    for name in fibonacci addition exponentiation polynomial conditional; do
        "$2/vm" prove "examples/programs/$name.asm" --output "$2/$name.bin"
    done
}
build "$out/source" "$out/before"
build . "$out/after"
cmp "$out/before/fingerprint" "$out/after/fingerprint"
for file in "$out/before/"*.bin; do
    cmp "$file" "$out/after/$(basename "$file")"
done
verify() {
    "$1/fibonacci" --rows 65536 --initial 1 1 --final 1460781267 1815679529 --verify "$2/fib.bin"
    for case in fibonacci:89 addition:42 exponentiation:243 polynomial:310 conditional:7; do
        name=${case%:*}
        "$1/vm" verify "examples/programs/$name.asm" "$2/$name.bin" --expected-r0 "${case#*:}"
    done
}
verify "$out/before" "$out/after"
verify "$out/after" "$out/before"
python3 scripts/workspace_pairs.py "$out/before" "$out/after" > "$out/paired.csv"
