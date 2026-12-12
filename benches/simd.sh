set -eu
p=comparisons/plonky3
RUSTFLAGS='-C target-cpu=native -C no-vectorize-loops -C no-vectorize-slp' cargo build --release --manifest-path "$p/Cargo.toml" --locked
cp "$p/target/release/comparison" target/scalar
sh benches/build-study.sh auto ''
sh benches/build-study.sh wide simd
sh benches/build-study.sh vector pool,simd
sh benches/build-study.sh pool pool
cargo test --release --features wide
RUSTFLAGS='-C target-cpu=native' cargo rustc --lib --features wide --release -- --emit=asm
cases='serial:scalar:1 serial:auto:1 simdfft:wide:1 simd:wide:1'
OPS=plus,minus,times,fft python3 benches/study.py 011-micro 0 20 $cases
python3 benches/study.py 011-pilot 0 12,16,18,20 $cases m8pool:pool:8 m8pool:vector:8
