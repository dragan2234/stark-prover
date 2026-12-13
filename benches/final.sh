set -eu
mkdir -p target
export RUSTFLAGS='-C target-cpu=native'
old=$(mktemp -d target/baseline.XXXXXX)
git archive b9326d5 | tar xf - -C "$old"
cargo build --release --locked --manifest-path "$old/comparisons/plonky3/Cargo.toml"
install -m 755 "$old/comparisons/plonky3/target/release/comparison" target/old
cargo build --release --locked --manifest-path comparisons/winterfell/Cargo.toml
install -m 755 comparisons/winterfell/target/release/winter-study target/winter-bin
sh benches/build-study.sh latest research
sh benches/build-study.sh pool pool
sh benches/build-study.sh gpu pool,metal
sh benches/build-study.sh multi parallel
xcrun swiftc -O comparisons/metal/Study.swift -o target/metal-study
export STARK_METAL_HELPER="$PWD/target/metal-study"
cases='original:old:1 base:old:1 serial:latest:1 m256:latest:1 m8pool:pool:8 gpu:gpu:8 p3close:latest:1 p3:latest:1 p3:multi:8 winter:winter-bin:1'
python3 benches/study.py 013-paired 10 12,16,18,20 $cases
python3 benches/study.py 013-micro 0 10,12,14,16,18,20,22 base:old:1 serial:latest:1 p3:multi:8
