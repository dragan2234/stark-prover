set -eu
mkdir -p target/p4
RUSTFLAGS="--cfg count_ops" cargo build --release --workspace --example ext_composition --features stark-field/operation-counts
cp target/release/examples/ext_composition target/p4/count
cargo build --release --example ext_composition
python3 scripts/phase4/composition.py
