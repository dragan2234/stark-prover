set -eu
export RUSTFLAGS="-C target-cpu=native"
mkdir -p target
for pair in b9326d5:old 139d3d7:history; do
    revision=${pair%:*}
    dest=${pair#*:}
    temp=$(mktemp -d target/control.XXXXXX)
    git archive "$revision" | tar xf - -C "$temp"
    opts=''
    if [ "$dest" = history ]; then
        opts="--features pool,metal"
        xcrun swiftc -O "$temp/comparisons/metal/Study.swift" -o target/history-metal
    fi
    cargo build --locked --release --manifest-path "$temp/comparisons/plonky3/Cargo.toml" $opts
    install -m 755 "$temp/comparisons/plonky3/target/release/comparison" "target/$dest"
done
cargo build --release --locked --manifest-path comparisons/winterfell/Cargo.toml
install -m 755 comparisons/winterfell/target/release/winter-study target/winter-bin
sh benches/phase2/build.sh
sh benches/build-study.sh pserial research
sh benches/build-study.sh p3study parallel,research
sh benches/phase2/wide.sh
